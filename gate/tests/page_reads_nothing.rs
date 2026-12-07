//! The page's record list, standing and PlayBook tab read nothing of the record's bytes, and a landing reads only
//! what its guards and its list of what was written need (spec 08, R6 and R7).
//!
//! The count of bytes read is the Gate's own and is shared by the whole process, so the tests here take turns.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, states, INTEGRATION, WITHHELD_UNSCREENED};
use cope_gate::tracker::Tickets;
use cope_gate::{dispatch, engine, git, land, ledger, research};
use serde_json::{json, Value};
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The size of the one large entry the landing tests put in the record, which none of the readers asks for.
const PAD: usize = 2_000_000;

fn git_program() -> String {
    let out = std::process::Command::new("where.exe").arg("git").output().unwrap();
    String::from_utf8_lossy(&out.stdout).lines().next().unwrap().trim().replace('\\', "/")
}

/// The check every ticket here has: the file the builder makes is the same as the one that says what is wanted.
fn check_args() -> [&'static str; 5] {
    ["diff", "--quiet", "--no-index", "src/expected.txt", "src/made.txt"]
}

/// A large entry no reader of the page and no part of a landing asks for: an event for the Orc.
fn pad(w: &World) {
    lock(&w.shared).ledger.add("orc", kinds::EVENT_FOR_THE_ORC, json!({ "why": "a large note", "more": "z".repeat(PAD) })).unwrap();
}

/// The brief of an entry as the page gave it before the change, from the whole record: the rules, copied here.
fn brief_of(e: &Value) -> String {
    let b = &e["body"];
    match e["kind"].as_str().unwrap_or("") {
        kinds::CALL => format!("{} {}", b["tool"].as_str().unwrap_or(""), b["args"].to_string().chars().take(140).collect::<String>()),
        kinds::REFUSAL => format!("{}: {}", b["rule"].as_str().unwrap_or(""), b["why"].as_str().unwrap_or("")),
        kinds::END => b["cause"].as_str().unwrap_or("").to_string(),
        kinds::EVENT_FOR_THE_ORC => b["why"].as_str().unwrap_or("").to_string(),
        _ => b.to_string().chars().take(160).collect(),
    }
}

/// The record list as the page gave it before the change, from the whole record.
fn record_before(all: &[Value]) -> Value {
    let unscreened = research::unscreened_sessions(all);
    let list: Vec<Value> = all.iter().rev().take(300).map(|e| {
        let held = (unscreened.contains(e["session"].as_str().unwrap_or("")) || e["kind"] == kinds::TASK) && research::holds_unscreened(all, e);
        let brief = if held { WITHHELD_UNSCREENED.to_string() } else { brief_of(e) };
        json!({ "n": e["n"], "when": e["when"], "session": e["session"], "kind": e["kind"], "brief": brief })
    }).collect();
    json!({ "total": all.len(), "entries": list })
}

/// The ticket and notes of a build whose builder is sent back once: it writes `made.txt` wrongly, and when it is
/// resumed it writes it right. Each of its writes is to a file of its own besides.
fn build_case(w: &World) -> (String, Value) {
    let program = git_program();
    let t = w.ticket(&program, &check_args());
    let done = json!({ "report": { "outcome": "done", "files_changed": ["src/made.txt"] } });
    let make = |path: &str, content: &str| json!({ "call": "write", "args": { "path": path, "content": content } });
    let script = |steps: Value| format!("<<<standin {steps} standin>>>");
    let notes = json!({
        "builder": script(json!([make("src/made.txt", "wrong\n"), make("src/one.txt", "one\n"), { "on_resume": [make("src/made.txt", "right\n"), make("src/two.txt", "two\n"), done.clone()] }, done])),
        "checker": script(json!([{ "call": "run", "args": { "program": program, "args": check_args() } }, { "report": { "outcome": "ran" } }])),
        "reviewer": script(json!([{ "report": { "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" } }])),
    });
    (t, notes)
}

// shows: R6 the record list, standing and playbooks read no byte, and give what they gave before
#[test]
fn the_record_list_standing_and_playbooks_each_asked_for_ten_times_read_no_byte_and_answer_as_before() {
    let _t = turn();
    let w = world("page-reads");
    let (t, notes) = build_case(&w);
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    assert_eq!(engine::wait(&w.shared, &step).unwrap()["outcome"], "landed");
    {
        // A report not yet screened, whose task is older than the newest 300 entries, and the screener's task.
        let mut g = lock(&w.shared);
        let task = |role: &str, extra: Value| {
            let mut b = json!({ "role": { "name": role }, "root": "elsewhere", "write_set": [] });
            for (k, v) in extra.as_object().into_iter().flatten() {
                b[k] = v.clone();
            }
            b
        };
        g.ledger.add("r1", kinds::TASK, task("researcher", json!({ "program_tools": ["WebSearch"] }))).unwrap();
        for i in 0..350 {
            g.ledger.add("orc", kinds::EVENT_FOR_THE_ORC, json!({ "why": format!("note {i}"), "more": "m" })).unwrap();
        }
        g.ledger.add("r1", kinds::REPORT, json!({ "outcome": "done", "findings": "what the web said" })).unwrap();
        g.ledger.add("r1", kinds::END, json!({ "cause": "the report was accepted" })).unwrap();
        g.ledger.add("s1", kinds::TASK, task("screener", json!({ "screens": ["r1"] }))).unwrap();
        g.ledger.add("s1", kinds::CALL, json!({ "tool": "report", "args": { "outcome": "screened" } })).unwrap();
    }
    pad(&w);

    // The record list, standing and the PlayBook tab, as they were told before the change.
    let all = w.entries();
    let before_record = record_before(&all);
    let tokens_before: Vec<Value> = all.iter().filter(|e| e["kind"] == kinds::TOKEN).map(|e| {
        let mut k = e["body"].clone();
        k["n"] = e["n"].clone();
        k["when"] = e["when"].clone();
        k.as_object_mut().unwrap().remove("details");
        k
    }).collect();
    assert!(tokens_before.len() >= 4, "the step left its tokens in the record");

    ledger::reset_read_count();
    let mut record = Value::Null;
    let mut standing = Value::Null;
    let mut playbooks = Value::Null;
    for _ in 0..10 {
        let g = lock(&w.shared);
        record = cope_gate::api::record(&g);
        standing = land::standing(&g).unwrap();
        playbooks = cope_gate::api::playbooks(&g);
    }
    assert_eq!(ledger::bytes_read(), 0, "ten asks for each of the three read no byte of the record");
    assert_eq!(ledger::largest_read(), 0);

    // The record list holds the same number, time, session, kind and brief for each entry, and the same total.
    assert_eq!(record, before_record);
    let held: Vec<&Value> = record["entries"].as_array().unwrap().iter().filter(|e| e["brief"] == WITHHELD_UNSCREENED).collect();
    assert_eq!(held.len(), 2, "the report not yet screened, and the screener's task: {held:?}");
    assert_eq!(record["entries"].as_array().unwrap().len(), 300);

    // Standing names each ticket that landed, with its commit.
    assert_eq!(standing["anything_landed"], true);
    assert_eq!(standing["tickets_landed"], json!([{ "ticket": t, "commit": standing["commit"] }]));

    // The PlayBook tab gives the same trail of each step as the tokens in the record.
    let build = playbooks["patterns"].as_array().unwrap().iter().find(|p| p["name"] == "build").unwrap();
    let steps = build["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0]["tokens"].as_array().unwrap(), &tokens_before);
    assert_eq!(steps[0]["outcome"], "landed");
    assert_eq!(build["sound"], true);
}

/// The record of a ticket's builder, checker and reviewer, all ended, and what each of them was named.
fn built_and_checked(w: &World, with_fix_round: bool) -> (String, String, String, String) {
    let program = git_program();
    let t = w.ticket(&program, &check_args());
    let check = json!({ "call": "run", "args": { "program": program, "args": check_args() } });
    let delivered = report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }));
    let make = |path: &str, content: &str| json!({ "call": "write", "args": { "path": path, "content": content } });
    let done = report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }));
    if !with_fix_round {
        let (b, _) = w.run("builder", Some(&t), None, json!([make("src/made.txt", "right\n"), done]));
        let (c, _) = w.run("checker", Some(&t), Some(&b), json!([check, report(json!({ "outcome": "ran" }))]));
        let (r, _) = w.run("ticket-reviewer", Some(&t), Some(&b), json!([delivered]));
        return (t, b, c, r);
    }
    let (b1, _) = w.run("builder", Some(&t), None, json!([
        make("src/made.txt", "wrong\n"), make("src/one.txt", "one\n"),
        { "on_resume": [make("src/made.txt", "right\n"), make("src/two.txt", "two\n"), done.clone()] },
        done,
    ]));
    let (c1, _) = w.run("checker", Some(&t), Some(&b1), json!([check.clone(), report(json!({ "outcome": "ran" }))]));
    let round = dispatch::fix_round(&w.shared, &b1, &c1, None).unwrap();
    let b2 = round["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&b2), "the report was accepted");
    let (c2, _) = w.run("checker", Some(&t), Some(&b2), json!([check, report(json!({ "outcome": "ran" }))]));
    let (r2, _) = w.run("ticket-reviewer", Some(&t), Some(&b2), json!([delivered]));
    (t, b2, c2, r2)
}

// shows: R7 an ordinary landing reads less than the large entry holds, and lands as before
#[test]
fn an_ordinary_landing_reads_fewer_bytes_than_the_large_entry_holds_and_lands_what_the_builder_wrote() {
    let _t = turn();
    let w = world("page-landing");
    let (t, b, c, r) = built_and_checked(&w, false);
    pad(&w);
    ledger::reset_read_count();
    let landed = land::land(&w.shared, &t, &b, &c, &r).unwrap();
    let read = ledger::bytes_read();
    assert!(read < PAD as u64, "the landing read {read} bytes, and the large entry holds {PAD}");
    assert_eq!(landed["landed"], true);
    assert_eq!(landed["ticket"], t.as_str());
    assert_eq!(landed["files"], json!(["src/made.txt"]));
    assert_eq!(w.store.get(&t).unwrap()["state"], states::LANDED);
    assert_eq!(git::run(&w.project, &["show", &format!("{INTEGRATION}:src/made.txt")]).unwrap(), "right");
}

// shows: R7 a landing after a fix round holds what both builders wrote, and reads less than the large entry holds
#[test]
fn a_landing_after_a_fix_round_holds_what_both_builders_wrote_and_reads_fewer_bytes_than_the_large_entry_holds() {
    let _t = turn();
    let w = world("page-fix-round");
    let (t, b2, c2, r2) = built_and_checked(&w, true);
    pad(&w);
    ledger::reset_read_count();
    let landed = land::land(&w.shared, &t, &b2, &c2, &r2).unwrap();
    let read = ledger::bytes_read();
    assert!(read < PAD as u64, "the landing read {read} bytes, and the large entry holds {PAD}");
    let mut files: Vec<String> = landed["files"].as_array().unwrap().iter().map(|f| f.as_str().unwrap().to_string()).collect();
    files.sort();
    assert_eq!(files, ["src/made.txt", "src/one.txt", "src/two.txt"], "what the first builder wrote and what the resumed one wrote");
    assert_eq!(git::run(&w.project, &["show", &format!("{INTEGRATION}:src/one.txt")]).unwrap(), "one");
    assert_eq!(git::run(&w.project, &["show", &format!("{INTEGRATION}:src/two.txt")]).unwrap(), "two");
    assert_eq!(git::run(&w.project, &["show", &format!("{INTEGRATION}:src/made.txt")]).unwrap(), "right");
}

// shows: R7 a landing refused because another session on the root has not ended is refused as before, reading less than the large entry holds
#[test]
fn a_landing_refused_for_a_session_on_the_root_that_has_not_ended_is_refused_as_before_and_reads_fewer_bytes_than_the_large_entry_holds() {
    let _t = turn();
    let w = world("page-refused");
    let (t, b, c, r) = built_and_checked(&w, false);
    let root = w.kept(&b, kinds::TASK)[0]["root"].as_str().unwrap().to_string();
    // Another session was given the same worktree and has not ended.
    lock(&w.shared).ledger.add("c9", kinds::TASK, json!({ "role": { "name": "checker" }, "root": root, "write_set": [] })).unwrap();
    pad(&w);
    ledger::reset_read_count();
    let why = land::land(&w.shared, &t, &b, &c, &r).unwrap_err();
    let read = ledger::bytes_read();
    assert!(read < PAD as u64, "the refusal read {read} bytes, and the large entry holds {PAD}");
    assert_eq!(why, "c9 has not ended, and it works in the same worktree");
    assert_ne!(w.store.get(&t).unwrap()["state"], states::LANDED);
}
