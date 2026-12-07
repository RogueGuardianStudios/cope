//! The past tool reads through the index (spec 08, R6): what it gives is what it gave, and what it reads of the
//! record is only what the answer holds.
//!
//! The count of bytes read is the Gate's own, shared by the whole process, so the tests here take turns.

use cope_gate::ledger::{self, Ledger};
use cope_gate::names::kinds;
use cope_gate::{past, research};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-past-reads-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

/// The length of the texts an entry's line stands for in side files, as the line itself says.
fn side_lengths(v: &Value) -> u64 {
    if let (Some(_), Some(len)) = (v["side_file"].as_str(), v["length"].as_u64()) {
        return len;
    }
    match v {
        Value::Array(a) => a.iter().map(side_lengths).sum(),
        Value::Object(o) => o.values().map(side_lengths).sum(),
        _ => 0,
    }
}

/// What reading one whole entry costs: its line, and its side files. Worked out from the files, with no count kept.
/// Call it before `reset_read_count`, as it reads the index.
fn line_of(d: &Path, n: u64) -> u64 {
    let at = ledger::read_index(d).into_iter().find(|e| e.n == n).unwrap();
    let part = ledger::part_files(d).into_iter().nth(at.part as usize - 1).unwrap();
    let bytes = fs::read(part).unwrap();
    let line: Value = serde_json::from_slice(&bytes[at.pos as usize..(at.pos + at.len) as usize]).unwrap();
    at.len + side_lengths(&line)
}

fn lines_of(d: &Path, numbers: &[u64]) -> u64 {
    numbers.iter().map(|n| line_of(d, *n)).sum()
}

/// A record of several sessions: tasks (one resumed, one of a session that holds an unscreened report, one of its
/// screener), calls, refusals, reports, ends, marks, and long results that the answers do not hold.
fn record(name: &str) -> (PathBuf, Ledger) {
    record_in_parts(name, None)
}

fn record_in_parts(name: &str, part_size: Option<u64>) -> (PathBuf, Ledger) {
    let d = dir(name);
    fs::create_dir_all(d.join("memory")).unwrap();
    fs::write(d.join("memory").join("m1.md"), "The builder's rules.").unwrap();
    let mut l = Ledger::open(&d).unwrap();
    if let Some(size) = part_size {
        l.set_part_size(size);
    }
    let big = "r".repeat(20_000);
    l.add("gate", kinds::START, json!({})).unwrap();
    l.add("mapper-2", kinds::TASK, json!({ "role": { "name": "mapper" }, "session": "fresh", "task": "Propose the parts.", "guidance": { "snapshot": "memory/m1.md", "units": ["a"] } })).unwrap();
    for i in 0..8 {
        l.add("mapper-2", kinds::CALL, json!({ "tool": "read", "args": { "path": format!("a{i}.cpp") } })).unwrap();
        l.add("mapper-2", kinds::RESULT, json!({ "content": big, "exit_code": 0 })).unwrap();
    }
    l.add("mapper-2", kinds::REFUSAL, json!({ "rule": "7.4", "why": "not in your read set" })).unwrap();
    l.add("mapper-2", kinds::REPORT, json!({ "outcome": "mapped", "said": "x".repeat(5000) })).unwrap();
    l.add("mapper-2", kinds::END, json!({ "cause": "the report was accepted", "tokens": { "turns": 4, "ms": 31000 } })).unwrap();
    l.add("library", kinds::MAP_PROPOSED, json!({ "session": "mapper-2", "problems": ["A connection joins Glad to itself."] })).unwrap();
    l.add("library", kinds::MAP_PROPOSED, json!({ "session": "mapper-2", "problems": [] })).unwrap();
    l.add("mapper-8", kinds::TASK, json!({ "role": { "name": "mapper" }, "session": "resumed", "resumed_from": "mapper-2", "task": "The Gate held your report against the files.\n\n- A connection joins Glad to itself.", "guidance": { "snapshot": "memory/m1.md" } })).unwrap();
    l.add("mapper-8", kinds::MARK_FOR_A_RETRO, json!({ "why": "refusals" })).unwrap();
    l.add("mapper-8", kinds::REPORT_GIVEN_BACK, json!({ "problems": ["A connection joins Glad to itself."], "times_left": 2 })).unwrap();
    // A session handed a tool of the Claude program's own: what it handed in is not yet screened.
    l.add("web-1", kinds::TASK, json!({ "role": { "name": "researcher" }, "session": "fresh", "task": "Find the thing.", "program_tools": ["WebSearch"] })).unwrap();
    l.add("web-1", kinds::CALL, json!({ "tool": "hand_in", "args": { "text": "the secret" } })).unwrap();
    l.add("web-1", kinds::REPORT, json!({ "outcome": "found", "said": "NOT YET SCREENED" })).unwrap();
    l.add("web-1", kinds::END, json!({ "cause": "the report was accepted", "tokens": { "turns": 2, "ms": 5000 } })).unwrap();
    l.add("screen-1", kinds::TASK, json!({ "role": { "name": "screener" }, "session": "fresh", "task": "Screen it.", "screens": ["web-1"] })).unwrap();
    l.add("screen-1", kinds::END, json!({ "cause": "the report was accepted" })).unwrap();
    for i in 0..70 {
        l.add("mapper-8", kinds::REFUSAL, json!({ "rule": "7.4", "why": format!("refusal {i}") })).unwrap();
    }
    (d, l)
}

/// What the tool gave before it was moved: the record read whole, what is not yet screened left out, and the
/// answer made from that.
fn before(l: &Ledger, a: &Value) -> Result<Value, String> {
    past::asked(&research::without_unscreened(&l.entries()), a)
}

fn asks() -> Vec<Value> {
    vec![
        json!({}),
        json!({ "from": 10 }),
        json!({ "session": "mapper-2" }),
        json!({ "session": "mapper-2", "from": 6 }),
        json!({ "session": "mapper-8" }),
        json!({ "session": "web-1" }),
        json!({ "session": "nobody" }),
        json!({ "kind": kinds::REFUSAL }),
        json!({ "kind": kinds::REFUSAL, "from": 40 }),
        json!({ "kind": kinds::TASK }),
        json!({ "kind": kinds::REPORT }),
        json!({ "kind": "no such kind" }),
        json!({ "entry": 3 }),
        json!({ "entry": 19 }),
        json!({ "entry": 99 }),
    ]
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn past_gives_the_same_answers_through_the_index_as_it_gave_reading_the_whole_record() {
    let _t = turn();
    let (d, l) = record("same");
    for a in asks() {
        assert_eq!(past::asked_in(&l, &a), before(&l, &a), "asked {a}");
    }
    // A report not yet screened is still left out, as before: it is not there to be asked for.
    let hidden = l.entries().iter().find(|e| e["kind"] == kinds::REPORT && e["session"] == "web-1").unwrap()["n"].as_u64().unwrap();
    let err = past::asked_in(&l, &json!({ "entry": hidden })).unwrap_err();
    assert!(err.contains(&format!("has no entry {hidden}")), "{err}");
    let all = past::asked_in(&l, &json!({})).unwrap().to_string() + &past::asked_in(&l, &json!({ "session": "web-1" })).unwrap().to_string();
    assert!(!all.contains("NOT YET SCREENED") && !all.contains("the secret") && !all.contains("Screen it."));
    // And the answers hold what they held: literal checks of the overview.
    let over = past::asked_in(&l, &json!({})).unwrap();
    assert_eq!(over["marked_for_a_retro"][0]["why"], "refusals");
    assert_eq!(over["reports_given_back_as_they_were_handed_in"][0]["times_left"], 2);
    assert_eq!(over["the_gate_did_not_write"].as_array().unwrap().len(), 1);
    assert_eq!(over["calls_refused"].as_array().unwrap().len(), 60);
    assert_eq!(over["sessions"][0]["outcome"], "mapped");
    assert_eq!(over["sessions"][0]["seconds"], 31);
    assert_eq!(over["sessions"][0]["calls"], 8);
    assert_eq!(over["runners_sent_back_with_what_did_not_hold"][0]["resumed_from"], "mapper-2");
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn past_with_memory_of_gives_the_same_as_before() {
    let _t = turn();
    let (d, l) = record("memory-same");
    for session in ["mapper-2", "mapper-8", "web-1", "nobody"] {
        let was = past::memory_of(&research::without_unscreened(&l.entries()), &d, session);
        assert_eq!(past::memory_in(&l, session), was, "memory of {session}");
    }
    assert_eq!(past::memory_in(&l, "mapper-2").unwrap()["memory"], "The builder's rules.");
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn asking_for_one_entry_by_number_counts_only_that_entrys_bytes() {
    let _t = turn();
    let (d, l) = record("one");
    drop(l);
    let l = Ledger::open(&d).unwrap();
    for n in [1, 3, 4, 19] {
        let cost = line_of(&d, n);
        past::reset_read_count();
        let got = past::asked_in(&l, &json!({ "entry": n })).unwrap();
        assert_eq!(got["n"], n);
        assert_eq!(past::bytes_read(), cost, "entry {n}");
    }
    // A text kept in a side file is read with the entry's line, and nothing else.
    drop(l);
    let mut l = Ledger::open(&d).unwrap();
    let long = "side ".repeat(5_000);
    let n = l.add("mapper-2", kinds::REPORT, json!({ "outcome": "again", "said": long })).unwrap();
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let cost = line_of(&d, n);
    assert!(cost > 25_000, "the side file counts");
    past::reset_read_count();
    let got = past::asked_in(&l, &json!({ "entry": n })).unwrap();
    assert_eq!(got["body"]["said"].as_str().unwrap().len(), 25_000, "the text is put back");
    assert_eq!(past::bytes_read(), cost);
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn asking_for_a_session_or_a_kind_reads_only_those_entries() {
    let _t = turn();
    let (d, l) = record("session-kind");
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let numbers = |f: &dyn Fn(&Value) -> bool| -> Vec<u64> { ledger::read_parts(&d).iter().filter(|e| f(e)).map(|e| e["n"].as_u64().unwrap()).collect() };

    let mine = numbers(&|e| e["session"] == "mapper-2");
    let cost = lines_of(&d, &mine);
    past::reset_read_count();
    let got = past::asked_in(&l, &json!({ "session": "mapper-2" })).unwrap();
    assert_eq!(got["entries"].as_array().unwrap().len(), mine.len());
    assert_eq!(past::bytes_read(), cost, "only that session's lines");

    let reports = numbers(&|e| e["kind"] == kinds::REPORT && e["session"] != "web-1");
    let cost = lines_of(&d, &reports);
    past::reset_read_count();
    let got = past::asked_in(&l, &json!({ "kind": kinds::REPORT })).unwrap();
    assert_eq!(got["entries"].as_array().unwrap().len(), reports.len());
    assert_eq!(past::bytes_read(), cost, "only that kind's lines");
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn the_overview_reads_no_call_result_or_other_entry_it_does_not_quote() {
    let _t = turn();
    let (d, l) = record("overview");
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let all = ledger::read_parts(&d);
    let total: u64 = all.iter().map(|e| line_of(&d, e["n"].as_u64().unwrap())).sum();
    let quoted = |e: &Value| {
        let k = e["kind"].as_str().unwrap();
        [kinds::TASK, kinds::REPORT, kinds::END, kinds::MARK_FOR_A_RETRO, kinds::FOR_THE_RETRO, kinds::REPORT_GIVEN_BACK, kinds::MAP_PROPOSED, kinds::MAP_CHANGE_REFUSED, kinds::REFUSAL].contains(&k)
    };
    let most: u64 = all.iter().filter(|e| quoted(e)).map(|e| line_of(&d, e["n"].as_u64().unwrap())).sum();
    let was = before(&l, &json!({})).unwrap();
    past::reset_read_count();
    let over = past::asked_in(&l, &json!({})).unwrap();
    let read = past::bytes_read();
    assert_eq!(over, was);
    assert!(read <= most, "read {read}, of the kinds it quotes {most}");
    assert!(read * 4 < total, "read {read} of {total}: the long results are not read");
    // The first 60 refusals only.
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn memory_of_reads_only_that_sessions_task() {
    let _t = turn();
    let (d, l) = record("memory-reads");
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let task = ledger::read_parts(&d).iter().find(|e| e["kind"] == kinds::TASK && e["session"] == "mapper-2").unwrap()["n"].as_u64().unwrap();
    let cost = line_of(&d, task);
    past::reset_read_count();
    let got = past::memory_in(&l, "mapper-2").unwrap();
    assert_eq!(got["role"], "mapper");
    // The task's line, and the memory file it names, which is not a part of the record and not counted.
    assert_eq!(past::bytes_read(), cost);
    let _ = fs::remove_dir_all(&d);
}

fn owns_what_it_holds<T: Send + 'static>(_: &T) {}

// shows: ledger:shows-a-runner-the-record
#[test]
fn past_takes_what_it_needs_under_the_lock_and_reads_the_lines_after_the_lock_is_let_go() {
    let _t = turn();
    let (d, l) = record("lock");
    let shared = std::sync::Arc::new(Mutex::new(l));
    // What the Gate does: under its lock, take the views and the folder. The hold borrows nothing from the Ledger, so
    // it can outlive the lock and be used on another thread.
    let held = past::Held::of(&shared.lock().unwrap());
    owns_what_it_holds(&held);
    let was = held.asked(&json!({})).unwrap();
    // The lock is free while the lines are read: another session adds to the record, and is not waited on.
    let reader = std::thread::spawn({
        let held = held;
        move || {
            let mut answers = Vec::new();
            for _ in 0..6 {
                answers.push(held.asked(&json!({})).unwrap());
            }
            answers
        }
    });
    let mut added = 0;
    while !reader.is_finished() {
        let waited = std::time::Instant::now();
        let mut l = shared.lock().unwrap();
        l.add("other", kinds::HANDLED, json!({ "event": added })).unwrap();
        drop(l);
        assert!(waited.elapsed() < std::time::Duration::from_secs(2), "another session waited on the reading");
        added += 1;
    }
    for answer in reader.join().unwrap() {
        assert_eq!(answer, was, "what was taken under the lock is what is read, whatever is added after");
    }
    let _ = fs::remove_dir_all(&d);
}

/// Point the index's place for entry `n` at the place of entry `other`, as a stale index left on disk would.
fn point_at_another(d: &Path, n: u64, other: u64) {
    let file = d.join(ledger::INDEX_FILE);
    let at = ledger::read_index(d);
    let theirs = at.iter().find(|e| e.n == other).unwrap();
    let (part, pos, len) = (theirs.part, theirs.pos, theirs.len);
    let text = fs::read_to_string(&file).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        let mut v: Value = serde_json::from_str(line).unwrap();
        if v["n"].as_u64() == Some(n) {
            v["part"] = json!(part);
            v["pos"] = json!(pos);
            v["len"] = json!(len);
        }
        out += &(v.to_string() + "\n");
    }
    fs::write(&file, out).unwrap();
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn a_stale_index_whose_place_is_another_entrys_line_never_gives_that_other_entry() {
    let _t = turn();
    let (d, l) = record("stale");
    let hidden = l.entries().iter().find(|e| e["kind"] == kinds::REPORT && e["session"] == "web-1").unwrap()["n"].as_u64().unwrap();
    drop(l);
    let l = Ledger::open(&d).unwrap();
    // Entry 3 (a call) is given the place of entry 4 (its result), then the place of a report not yet screened.
    for other in [4, hidden] {
        point_at_another(&d, 3, other);
        for a in [json!({ "entry": 3 }), json!({ "session": "mapper-2" }), json!({}), json!({ "kind": kinds::CALL })] {
            let got = past::asked_in(&l, &a);
            assert_eq!(got, before(&l, &a), "asked {a}, entry 3 placed at entry {other}");
            assert!(!got.unwrap().to_string().contains("NOT YET SCREENED"));
        }
        assert_eq!(past::asked_in(&l, &json!({ "entry": 3 })).unwrap()["n"], 3);
    }
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn with_no_index_file_the_overview_reads_each_part_at_most_once() {
    let _t = turn();
    let (d, l) = record_in_parts("no-index", Some(2_000));
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let parts = ledger::part_files(&d);
    assert!(parts.len() >= 3, "the record is in several parts");
    let once: u64 = parts.iter().map(|p| fs::metadata(p).unwrap().len()).sum();
    let was = before(&l, &json!({})).unwrap();
    fs::remove_file(d.join(ledger::INDEX_FILE)).unwrap();
    past::reset_read_count();
    let over = past::asked_in(&l, &json!({})).unwrap();
    assert_eq!(over, was);
    assert!(past::bytes_read() <= once, "read {} of parts that are {once} in all", past::bytes_read());
    assert!(past::bytes_read() > 0, "the fallback read the parts");
    // The same for one session, call by call.
    past::reset_read_count();
    assert_eq!(past::asked_in(&l, &json!({ "session": "mapper-2" })), before(&l, &json!({ "session": "mapper-2" })));
    assert!(past::bytes_read() <= once, "read {} of parts that are {once} in all", past::bytes_read());
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn the_past_branch_of_the_runner_lets_go_of_the_gate_before_it_reads() {
    // What is read of the record is read with the Gate let go of. This holds the branch to that order, so putting a
    // read back under the lock fails here: the views are taken, then the guard is dropped, then the answer is made.
    let src = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("runner.rs")).unwrap().replace("\r\n", "\n");
    let from = src.find("if name == \"past\" {").expect("the past branch");
    let branch = &src[from..];
    let branch = &branch[..branch.find("\n    }\n").expect("the end of the past branch")];
    let at = |needle: &str| branch.find(needle).unwrap_or_else(|| panic!("the past branch has no {needle}"));
    let (taken, dropped) = (at("Held::of(&gate.ledger)"), at("drop(gate)"));
    assert!(taken < dropped, "the views are taken under the lock, and then it is let go of");
    for read in ["held.asked(", "held.memory("] {
        assert!(dropped < at(read), "{read} is called after the guard is dropped");
    }
    // Under the guard nothing else of the record is read: no whole entries, no query that reads lines.
    let under = &branch[..dropped];
    for read in ["entries()", "select_entries", "read_parts", "past::asked(", "memory_of("] {
        assert!(!under.contains(read), "{read} is called under the Gate's lock");
    }
    // After it, the guard is not taken again until the answer is settled.
    let after = &branch[dropped..];
    assert_eq!(after.matches("lock(shared)").count(), 1, "the lock is taken once more, to settle");
    assert!(after.find("held.asked(").unwrap() < after.find("lock(shared)").unwrap());
    assert!(after.find("held.memory(").unwrap() < after.find("lock(shared)").unwrap());
}

/// Set the index's place for entry `n` to `part`, `pos` and `len`, as given by `f` from its right place.
fn place_at(d: &Path, n: u64, f: &dyn Fn(u64, u64, u64) -> (u64, u64, u64)) {
    let file = d.join(ledger::INDEX_FILE);
    let text = fs::read_to_string(&file).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        let mut v: Value = serde_json::from_str(line).unwrap();
        if v["n"].as_u64() == Some(n) {
            let (part, pos, len) = f(v["part"].as_u64().unwrap(), v["pos"].as_u64().unwrap(), v["len"].as_u64().unwrap());
            v["part"] = json!(part);
            v["pos"] = json!(pos);
            v["len"] = json!(len);
        }
        out += &(v.to_string() + "
");
    }
    fs::write(&file, out).unwrap();
}

/// The bytes of all the parts, which a fall back to reading the record whole reads once.
fn parts_size(d: &Path) -> u64 {
    ledger::part_files(d).iter().map(|p| fs::metadata(p).unwrap().len()).sum()
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn a_place_that_stops_short_of_the_end_of_the_line_is_not_taken() {
    // The line less its end of line is still whole JSON of entry 3, so the answer is the same either way. What the
    // end of line decides is whether the line is taken: it is not, and the record is read whole instead, which the
    // count of what was read shows.
    let _t = turn();
    let (d, l) = record("short");
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let a = json!({ "entry": 3 });
    let want = before(&l, &a);
    let whole_cost = parts_size(&d);
    let short = ledger::read_index(&d).into_iter().find(|e| e.n == 3).unwrap().len - 1;
    place_at(&d, 3, &|part, pos, len| (part, pos, len - 1));
    past::reset_read_count();
    assert_eq!(past::asked_in(&l, &a), want);
    assert_eq!(past::bytes_read(), short + whole_cost, "the short line was read, not taken, and the record was read whole");
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn a_place_at_bytes_that_are_not_json_gives_the_right_entry() {
    let _t = turn();
    let (d, l) = record("not-json");
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let a = json!({ "entry": 3 });
    let want = before(&l, &a);
    // The middle of the line, with the line's own length, then a place past the end of the part.
    let right = ledger::read_index(&d).into_iter().find(|e| e.n == 3).map(|e| (e.part, e.pos, e.len)).unwrap();
    let middle = |part: u64, pos: u64, len: u64| (part, pos + 7, len);
    // The tail of the line, up to and with its own end of line: it ends rightly, and is not JSON.
    let tail = |part: u64, pos: u64, len: u64| (part, pos + 7, len - 7);
    let past_the_end = |part: u64, pos: u64, len: u64| (part, pos + 1_000_000, len);
    for place in [&middle as &dyn Fn(u64, u64, u64) -> (u64, u64, u64), &tail, &past_the_end] {
        place_at(&d, 3, &|_, _, _| right);
        place_at(&d, 3, place);
        assert_eq!(past::asked_in(&l, &a), want);
        assert_eq!(past::asked_in(&l, &a).unwrap()["n"], 3);
    }
    // Bytes that are valid but not an entry at all (not JSON of a line): the length cut to a stump.
    place_at(&d, 3, &|part, pos, _| (part, pos, 5));
    assert_eq!(past::asked_in(&l, &a), want);
    let _ = fs::remove_dir_all(&d);
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn memory_of_with_a_stale_place_for_its_task_gives_the_memory_of_the_right_task() {
    let _t = turn();
    let (d, l) = record("memory-stale");
    let task = l.entries().iter().find(|e| e["kind"] == kinds::TASK && e["session"] == "mapper-2").unwrap()["n"].as_u64().unwrap();
    drop(l);
    let l = Ledger::open(&d).unwrap();
    let want = past::memory_of(&research::without_unscreened(&l.entries()), &d, "mapper-2");
    assert_eq!(want.as_ref().unwrap()["memory"], "The builder's rules.");
    // The task's place is the place of the entry after it, a call that holds no memory.
    point_at_another(&d, task, task + 1);
    assert_eq!(past::memory_in(&l, "mapper-2"), want);
    let _ = fs::remove_dir_all(&d);
}
