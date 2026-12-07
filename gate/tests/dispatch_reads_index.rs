//! The Dispatcher reads the record through the index (spec 08, R6): starting a Runner, resuming one, taking its
//! report and restoring the sessions of an earlier sitting each give what they gave before, and read fewer bytes than
//! one large entry that none of them asks for holds.
//!
//! The count of bytes read is the Gate's own and is shared by the whole process, so the tests here take turns.

mod common;
use common::world::*;
use cope_gate::dispatch;
use cope_gate::gate::{lock, Gate};
use cope_gate::ledger::{self, Ledger};
use cope_gate::names::kinds;
use serde_json::json;
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Pad the record with one large entry, of a kind none of the Dispatcher's readers asks for. Returns the bytes its
/// line holds, side file and all.
fn pad(w: &World) -> u64 {
    let mut g = lock(&w.shared);
    let n = g.ledger.add("pad", kinds::HANDLED, json!({ "event": "pad", "text": "p".repeat(1_000_000) })).unwrap();
    ledger::reset_read_count();
    let whole = g.ledger.entry(n).unwrap();
    assert_eq!(whole["body"]["text"].as_str().unwrap().len(), 1_000_000);
    let held = ledger::bytes_read();
    assert!(held >= 1_000_000, "the padded entry holds {held} bytes");
    held
}

fn git_program() -> String {
    let out = std::process::Command::new("where.exe").arg("git").output().unwrap();
    String::from_utf8_lossy(&out.stdout).lines().next().unwrap().trim().replace('\\', "/")
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn starting_a_runner_and_taking_its_report_read_less_than_the_padded_entry_holds() {
    let _t = turn();
    let w = world("dispatch-reads-start");
    let held = pad(&w);
    let (program, args) = (git_program(), ["diff", "--quiet", "--no-index", "src/expected.txt", "src/made.txt"]);
    let t = w.ticket(&program, &args);
    ledger::reset_read_count();
    // A builder writes, and a checker shares its worktree: its task says what was written there.
    let (b, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    let (c, cause) = w.run("checker", Some(&t), Some(&b), json!([report(json!({ "outcome": "ran" }))]));
    assert_eq!(cause, "the report was accepted");
    let read = ledger::bytes_read();
    assert_eq!(w.kept(&c, kinds::TASK)[0]["written"], json!(["src/made.txt"]));
    assert_eq!(lock(&w.shared).session(&b).unwrap().report, Some(json!({ "outcome": "done", "files_changed": ["src/made.txt"] })));
    assert!(read < held, "starting and reporting read {read} bytes; the padded entry holds {held}");
}

// shows: starting-state:resumed-session
#[test]
fn resuming_runners_reads_less_than_the_padded_entry_holds() {
    let _t = turn();
    let w = world("dispatch-reads-resume");
    let held = pad(&w);
    let (program, args) = (git_program(), ["diff", "--quiet", "--no-index", "src/expected.txt", "src/made.txt"]);
    let t = w.ticket(&program, &args);
    let check = json!({ "call": "run", "args": { "program": program, "args": args } });
    let (b1, _) = w.run("builder", Some(&t), None, json!([
        write("src/made.txt", "wrong\n"),
        { "on_resume": [write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))] },
        report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] })),
    ]));
    let (c1, _) = w.run("checker", Some(&t), Some(&b1), json!([check, report(json!({ "outcome": "ran" }))]));
    ledger::reset_read_count();
    let round = dispatch::fix_round(&w.shared, &b1, &c1, None).unwrap();
    let b2 = round["session"].as_str().unwrap().to_string();
    assert_eq!(round["round"], 1);
    assert_eq!(w.ended(&b2), "the report was accepted");
    let fix = ledger::bytes_read();
    let task = &w.kept(&b2, kinds::TASK)[0];
    assert_eq!(task["session"], "resumed");
    assert!(task["task"].as_str().unwrap().contains("Exit code 1"));
    assert_eq!(task["program_tools"], json!([]));
    // A session that handed in a report is resumed on its own word.
    let (r, _) = w.run("reporter", None, None, json!([{ "on_resume": [report(json!({ "outcome": "again" }))] }, report(json!({ "outcome": "done" }))]));
    ledger::reset_read_count();
    let again = dispatch::resume_session(&w.shared, &r, "once more").unwrap()["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&again), "the report was accepted");
    let resumed = ledger::bytes_read();
    assert_eq!(lock(&w.shared).session(&again).unwrap().report, Some(json!({ "outcome": "again" })));
    assert!(fix < held, "a fix round read {fix} bytes; the padded entry holds {held}");
    assert!(resumed < held, "a resume read {resumed} bytes; the padded entry holds {held}");
}

// shows: starting-state:read-back-after-restart
#[test]
fn restoring_the_sessions_of_an_earlier_sitting_reads_less_than_the_padded_entry_holds() {
    let _t = turn();
    let w = world("dispatch-reads-restore");
    let (id, _) = w.run("reader", None, None, json!([read(".git/config"), report(json!({ "outcome": "done" }))]));
    let (id2, _) = w.run("reporter", None, None, json!([report(json!({ "wrong": 1 })), report(json!({ "still": "wrong" }))]));
    let held = pad(&w);
    let dir = w.project.join(".cope").join("gate");
    let ledger = Ledger::open(&dir).unwrap();
    let mut later = Gate::new(ledger, w.project.clone(), json!({ "machine_settings": common::made_up_machine_settings(&w.project) }));
    ledger::reset_read_count();
    dispatch::restore(&mut later);
    let read = ledger::bytes_read();
    let s = later.session(&id).unwrap();
    assert!(s.closed && s.ended);
    assert_eq!((s.role.as_str(), s.report.clone(), s.cause.as_deref(), s.plain), ("reader", Some(json!({ "outcome": "done" })), Some("the report was accepted"), 1));
    let s2 = later.session(&id2).unwrap();
    assert!(s2.marked);
    assert_eq!(s2.report, Some(json!({ "still": "wrong" })));
    assert!(read < held, "restoring read {read} bytes; the padded entry holds {held}");
}
