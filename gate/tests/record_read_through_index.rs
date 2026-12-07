//! Nothing reads the record whole, and the page and the waits read nothing from disk (spec 08, R5's check, R6 and
//! R7 as a whole). Three things are held here, once every reader is moved:
//!
//! 1. No code of the Gate outside the Ledger's own module calls the whole read, apart from its test modules.
//! 2. While a Runner's granted command runs and the watcher ticks, while the page's state and record list are loaded
//!    ten times each, while the Orc's `wait_for` is woken on a Runner still at work and the engine's wait for a step
//!    on a step still under way, no byte is read from any part or side file.
//! 3. After the index is deleted and the Gate opens the record again, `where_am_i`, `runner_record`, `past` and the
//!    page's state and record list give the same answers as before, among them the text kept in a side file.
//!
//! (2) and (3) are done on a record this build began, and on a record that began as a made-up older record, whose
//! first part is the older one, closed. The count of bytes read is the process's, so the tests here take turns.

mod common;
use common::book::call;
use common::world::*;
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::ledger::{self, IndexState, Ledger};
use cope_gate::names::kinds;
use cope_gate::{api, caps, engine, past};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

const STANDIN: &str = env!("CARGO_BIN_EXE_standin-program");

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// How long the command is allowed to run, in seconds.
const LIMIT: u64 = 7;

/// A text over the limit for an entry's own line, so that the record keeps it in a side file.
fn big() -> String {
    "a text of more than eight kilobytes, kept in a side file. ".repeat(300)
}

// ---------------------------------------------------------------------------------------------------------------
// 1. The source

/// The source of one file without its test modules: a `#[cfg(test)]` line and what follows it down to the closing
/// brace in the first column.
fn without_tests(source: &str) -> String {
    let mut out = String::new();
    let mut skipping = false;
    for line in source.lines() {
        if skipping {
            if line == "}" {
                skipping = false;
            }
            continue;
        }
        if line.trim() == "#[cfg(test)]" {
            skipping = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn sources(dir: &Path, into: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, into);
        } else if p.extension().is_some_and(|x| x == "rs") {
            into.push(p);
        }
    }
}

// shows: R5 no code outside the Ledger's module reads the whole record
#[test]
fn no_code_of_the_gate_outside_the_ledger_module_reads_the_record_whole() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    assert!(files.len() > 40, "the Gate's source was found: {}", files.len());
    let mut found = Vec::new();
    for f in files {
        if f.file_name().is_some_and(|n| n == "ledger.rs") {
            continue;
        }
        let text = without_tests(&fs::read_to_string(&f).unwrap());
        for (i, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            if code.contains(".entries()") || code.contains("ledger::read_all") {
                found.push(format!("{}:{}: {}", f.file_name().unwrap().to_string_lossy(), i + 1, code));
            }
        }
    }
    assert!(found.is_empty(), "code outside the Ledger's module reads the record whole: {found:#?}");
}

#[test]
fn the_check_for_the_whole_read_sees_one_in_code_and_not_one_in_a_test_module() {
    let seen = without_tests("fn a() {\n    l.entries();\n}\n#[cfg(test)]\nmod t {\n    fn b() { l.entries(); }\n}\nfn c() {}\n");
    assert!(seen.contains("l.entries()") && !seen.contains("fn b") && seen.contains("fn c"), "{seen}");
}

// ---------------------------------------------------------------------------------------------------------------
// The two kinds of record

fn sha(bytes: &[u8]) -> String {
    cope_gate::secret::hex(&Sha256::digest(bytes))
}

fn gate_dir(w: &World) -> PathBuf {
    w.project.join(".cope").join("gate")
}

/// Open the record of `w` again, as the Gate does when it starts: through a new Ledger in the Gate, the old one
/// let go first so that no file of the record is held open while the folder is changed.
fn reopen(w: &World, change: impl FnOnce(&Path)) -> IndexState {
    let dir = gate_dir(w);
    let elsewhere = std::env::temp_dir().join(format!("cope-through-index-aside-{}-{}", std::process::id(), w.project.file_name().unwrap().to_string_lossy()));
    let _ = fs::remove_dir_all(&elsewhere);
    {
        let mut g = lock(&w.shared);
        g.ledger = Ledger::open(&elsewhere).unwrap();
    }
    change(&dir);
    let mut g = lock(&w.shared);
    let mut l = Ledger::open(&dir).unwrap();
    l.set_part_size(caps::part_size(&g.settings));
    let state = l.index_state.clone();
    g.ledger = l;
    drop(g);
    let _ = fs::remove_dir_all(&elsewhere);
    state
}

/// A record as an older Gate wrote it: no seal, no marker, no index, a large text inside an entry.
fn lay_older_record(dir: &Path) {
    for f in fs::read_dir(dir).unwrap().flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        if name.starts_with("ledger") {
            let _ = fs::remove_file(f.path());
        }
    }
    let _ = fs::remove_dir_all(dir.join(ledger::TEXT_DIR));
    let entries = [
        ("old-1", "call", json!({ "tool": "read", "args": { "path": "a.txt" } })),
        ("old-1", "result", json!({ "exit_code": 0, "content": big() })),
        ("old-2", "call", json!({ "tool": "run", "args": { "program": "git", "args": ["status"] } })),
        ("old-2", "result", json!({ "exit_code": 1, "failed": true })),
        ("old-2", "refusal", json!({ "rule": "7.4", "why": "not in your read set" })),
    ];
    let (mut chain, mut out) = (String::new(), String::new());
    for (i, (session, kind, body)) in entries.iter().enumerate() {
        let e = json!({ "n": i + 1, "when": 1_700_000_000 + i, "session": session, "kind": kind, "body": body }).to_string();
        chain = sha(format!("{chain}{e}").as_bytes());
        out.push_str(&format!("{{\"chain\":\"{chain}\",\"e\":{e}}}\n"));
    }
    fs::write(dir.join(ledger::FILE), out).unwrap();
}

/// A world on a record this build begins, or on one that began as the older record.
fn made(name: &str, older: bool) -> World {
    // The page reads the person's projects from their home folder: a made-up one is given for the whole test.
    let home = std::env::temp_dir().join(format!("cope-through-index-home-{}", std::process::id()));
    fs::create_dir_all(&home).unwrap();
    std::env::set_var("USERPROFILE", &home);
    std::env::set_var("HOME", &home);
    let w = world_with(name, json!({ "command_limit_secs": LIMIT }));
    if older {
        reopen(&w, lay_older_record);
        let g = lock(&w.shared);
        assert_eq!(ledger::part_files(&g.ledger.dir).len(), 2, "the older record is the first closed part, and a new part is open");
        assert_eq!(g.ledger.select_count(&ledger::Query::all().kind(kinds::SEAL)), 1);
    }
    w
}

// ---------------------------------------------------------------------------------------------------------------
// 2. Nothing is read

struct Place {
    at: PathBuf,
    program: PathBuf,
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::write(self.at.join("hangs.end"), "");
        std::thread::sleep(Duration::from_millis(400));
        let _ = fs::remove_dir_all(&self.at);
    }
}

/// A copy of the stand-in named 'hangs', which for `--hang` prints and waits for ever.
fn hangs(name: &str) -> Place {
    let at = std::env::temp_dir().join(format!("cope-through-index {name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(&at).unwrap();
    let program = at.join(format!("hangs{}", std::env::consts::EXE_SUFFIX));
    fs::copy(STANDIN, &program).unwrap();
    let answers = json!([{ "begin": ["--hang"], "answers": [{ "stdout": "waiting\n", "code": 0, "waits_for_ever": true }] }]);
    fs::write(at.join("hangs.answers"), answers.to_string()).unwrap();
    Place { at, program }
}

fn wait_until(what: &str, secs: u64, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !done() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn running(w: &World) -> bool {
    lock(&w.shared).sessions.values().any(|s| s.running.is_some() && s.running_since.is_some())
}

/// Every count of bytes read of the record that the Gate keeps: the Ledger's, the engine's and the past tool's.
fn read_so_far() -> u64 {
    ledger::bytes_read() + engine::bytes_read() + past::bytes_read()
}

fn reset_counts() {
    ledger::reset_read_count();
    engine::reset_bytes_read();
    past::reset_read_count();
}

fn limits(w: &World) -> Limits {
    Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }
}

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// A record with a text kept in a side file, in a session of its own, which the Orc has not yet handled.
fn put_the_big_text(w: &World, session: &str) -> u64 {
    let n = lock(&w.shared).ledger.add(session, kinds::EVENT_FOR_THE_ORC, json!({ "why": "a large note", "more": big() })).unwrap();
    let texts = gate_dir(w).join(ledger::TEXT_DIR);
    let kept: Vec<u64> = fs::read_dir(&texts).unwrap().flatten().map(|f| f.metadata().unwrap().len()).collect();
    assert!(kept.contains(&(big().len() as u64)), "the text is kept in a side file: {kept:?}");
    n
}

/// Run the granted command of a Runner that is a checker, so that the watcher ticks, and read the count while it does.
fn the_watcher_ticks_and_reads_nothing(w: &World) -> String {
    let place = hangs("watch");
    let program = place.program.to_string_lossy().into_owned();
    {
        let mut g = lock(&w.shared);
        for _ in 0..20 {
            let c = g.ledger.add("earlier", kinds::CALL, json!({ "tool": "run", "args": { "program": program, "args": ["--hang"] } })).unwrap();
            g.ledger.add("earlier", kinds::RESULT, json!({ "exit_code": 0, "of": c })).unwrap();
        }
    }
    cope_gate::overrun::watch(&w.shared);
    let t = w.ticket(&program, &["--hang"]);
    let (builder, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    let checker = w.start("checker", Some(&t), Some(&builder), json!([{ "call": "run", "args": { "program": program, "args": ["--hang"] } }, report(json!({ "outcome": "ran" }))]));
    wait_until("the command did not start", 30, || running(w));
    reset_counts();
    let began = Instant::now();
    let noted = || lock(&w.shared).ledger.select_views(&ledger::Query::all().kind(kinds::OVER_WHAT_IS_USUAL));
    wait_until("the command was not noted", 4, || !noted().is_empty());
    std::thread::sleep(Duration::from_millis(3500));
    assert!(running(w), "the command was still running over those ticks");
    assert!(began.elapsed() < Duration::from_secs(LIMIT), "the ticks were counted while the command ran");
    assert_eq!(read_so_far(), 0, "the watcher read part of the record or a side file");
    assert_eq!(ledger::largest_read(), 0);
    assert_eq!(w.ended(&checker), "the report was accepted");
    builder
}

fn the_page_loads_read_nothing(w: &World) {
    reset_counts();
    let (mut state, mut record) = (Value::Null, Value::Null);
    for _ in 0..10 {
        let g = lock(&w.shared);
        state = api::state(&g);
        record = api::record(&g);
    }
    assert_eq!(read_so_far(), 0, "ten loads of the page's state and of its record list read part of the record or a side file");
    assert_eq!(record["entries"].as_array().unwrap().len(), 300.min(record["total"].as_u64().unwrap() as usize));
    assert!(state["situation"]["inbox"].as_array().is_some_and(|i| i.iter().any(|e| e["more"] == big().as_str())), "the page's state holds the large text");
}

fn a_wake_of_wait_for_reads_nothing(w: &World) {
    let task = lock(&w.shared).ledger.add("runner-9", kinds::TASK, json!({ "role": { "name": "builder" }, "write_set": ["src/**"] })).unwrap();
    assert!(task > 1);
    lock(&w.shared).sessions.insert("secret-runner-9".into(), Session::new("runner-9", "builder", limits(w)));
    let shared = w.shared.clone();
    let waiting = std::thread::spawn(move || cope_gate::orc::handle(&shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "wait_for", "arguments": { "session": "runner-9" } } })));
    std::thread::sleep(Duration::from_millis(600));
    reset_counts();
    for _ in 0..3 {
        w.shared.1.notify_all();
        std::thread::sleep(Duration::from_millis(200));
    }
    let read = read_so_far();
    assert!(!waiting.is_finished(), "the Runner is still at work, so the wait goes on");
    {
        let mut g = lock(&w.shared);
        let s = g.session_mut("runner-9").unwrap();
        s.closed = true;
        s.ended = true;
        s.cause = Some("the report was accepted".into());
        s.report = Some(json!({ "outcome": "done" }));
    }
    w.shared.1.notify_all();
    waiting.join().unwrap().unwrap();
    assert_eq!(read, 0, "a wake of wait_for read {read} bytes");
}

fn a_wake_of_wait_for_step_reads_nothing(w: &World) {
    let notes = json!({ "reporter": script(json!([{ "sleep_ms": 600_000 }])) });
    let (said, refused) = orc(w, "start_step", json!({ "pattern": "report", "notes": notes }));
    assert!(!refused, "{said}");
    let step = said["step"].as_str().unwrap().to_string();
    let session = {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(s) = lock(&w.shared).runs[&step].sessions.get("reporter").cloned() {
                break s;
            }
            assert!(Instant::now() < end, "the reporter was not started");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let waiting = {
        let (shared, step) = (w.shared.clone(), step.clone());
        std::thread::spawn(move || engine::wait(&shared, &step))
    };
    std::thread::sleep(Duration::from_millis(500));
    reset_counts();
    for _ in 0..5 {
        w.shared.1.notify_all();
        std::thread::sleep(Duration::from_millis(100));
    }
    let read = read_so_far();
    assert!(!waiting.is_finished(), "the step is still under way, and the wait with it");
    {
        let mut g = lock(&w.shared);
        cope_gate::dispatch::stop(&mut g, &session, "the test ended");
    }
    w.shared.1.notify_all();
    waiting.join().unwrap().unwrap();
    assert_eq!(read, 0, "a wake of the wait for a step read {read} bytes");
}

// ---------------------------------------------------------------------------------------------------------------
// 3. The same answers from an index made again

/// What the Orc's `where_am_i` and `runner_record` say, for the finished Runner `builder`. Asking them puts a call and
/// a result on the record, so they are asked before and after the others, which are asked of one same record.
fn the_orcs_answers(w: &World, builder: &str) -> Value {
    let (where_am_i, refused) = call(w, "where_am_i", &json!({}));
    assert!(!refused, "{where_am_i}");
    let (mut runner_record, refused) = call(w, "runner_record", &json!({ "session": builder }));
    assert!(!refused, "{runner_record}");
    // How long a Runner took is a figure of its own run, not of the record.
    if let Some(end) = runner_record["end"].as_object_mut() {
        end.remove("tokens");
    }
    json!({ "where_am_i": where_am_i, "runner_record": runner_record })
}

/// What the past tool and the page say, for the entry `note` that holds the large text.
fn the_others_answers(w: &World, note: u64) -> Value {
    let g = lock(&w.shared);
    json!({
        "past_entry": past::asked_in(&g.ledger, &json!({ "entry": note })).unwrap(),
        "past_overview": past::asked_in(&g.ledger, &json!({})).unwrap(),
        "past_kind": past::asked_in(&g.ledger, &json!({ "kind": kinds::EVENT_FOR_THE_ORC })).unwrap(),
        "state": api::state(&g), "record": api::record(&g),
    })
}

fn the_readers_answer_the_same_from_an_index_made_again(w: &World, builder: &str, note: u64) {
    let orc_before = the_orcs_answers(w, builder);
    let before = the_others_answers(w, note);
    // The text kept in a side file is given back by the readers that give whole entries.
    let text = big();
    assert!(orc_before["where_am_i"].to_string().contains(&text), "where_am_i gives back the large text");
    assert_eq!(before["past_entry"]["body"]["more"], text.as_str(), "past gives back the large text");
    assert!(before["state"]["situation"]["inbox"].to_string().contains(&text), "the page's state gives back the large text");
    let state = reopen(w, |dir| {
        fs::remove_file(dir.join(ledger::INDEX_FILE)).unwrap();
    });
    assert_eq!(state, IndexState::Rebuilt, "the index was made again");
    assert!(gate_dir(w).join(ledger::INDEX_FILE).exists());
    let after = the_others_answers(w, note);
    let orc_after = the_orcs_answers(w, builder);
    for key in ["past_entry", "past_overview", "past_kind", "state", "record"] {
        assert_eq!(after[key], before[key], "{key} gave something else once the index was made again");
    }
    for key in ["where_am_i", "runner_record"] {
        assert_eq!(orc_after[key], orc_before[key], "{key} gave something else once the index was made again");
    }
    assert_eq!(after["past_entry"]["body"]["more"], text.as_str());
}

fn the_case(name: &str, older: bool) {
    let _t = turn();
    let w = made(name, older);
    // A text kept in a side file, in a session of its own.
    let note = put_the_big_text(&w, "noter-1");
    let builder = the_watcher_ticks_and_reads_nothing(&w);
    the_page_loads_read_nothing(&w);
    a_wake_of_wait_for_reads_nothing(&w);
    a_wake_of_wait_for_step_reads_nothing(&w);
    the_readers_answer_the_same_from_an_index_made_again(&w, &builder, note);
}

// shows: R5 R6 R7 on a record this build began
#[test]
fn on_a_record_this_build_began_nothing_is_read_where_nothing_is_asked_for_and_an_index_made_again_gives_the_same_answers() {
    the_case("through-index-new", false);
}

// shows: R5 R6 R7 R9 on a record that began as an older record
#[test]
fn on_a_record_that_began_as_an_older_record_nothing_is_read_where_nothing_is_asked_for_and_an_index_made_again_gives_the_same_answers() {
    the_case("through-index-older", true);
}
