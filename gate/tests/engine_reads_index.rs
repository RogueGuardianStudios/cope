//! The pattern engine reads through the index (spec 08, R6 and R7, for the engine). A wake of the Orc's wait for a step
//! reads no byte of the record, and a build step of the test PlayBook run to its end asks the Ledger only for the
//! entries its readers need, so one large entry none of them asks for is not read and the step's tokens are the same
//! with it beside them as without it.
//!
//! With the stand-in agent host and the test PlayBook. The count of bytes read is the Gate's own and is shared by the
//! whole process, so the tests here take turns.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::ledger;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The size of the one large entry the record is padded with, in bytes.
const PAD: usize = 1_000_000;

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// A check that is a program of the test's own: the stand-in for any program, told to end cleanly.
fn check_program(w: &World) -> String {
    let program = w.project.join(format!("check{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_standin-program"), &program).unwrap();
    std::fs::write(w.project.join("check.answers"), json!([{ "begin": ["all"], "answers": [{ "stdout": "all is well\n", "stderr": "", "code": 0 }] }]).to_string()).unwrap();
    program.to_string_lossy().replace('\\', "/")
}

/// Run a build step of the test PlayBook to its end. Returns what the wait said and the step's tokens, as the words
/// that say how it moved.
fn build_step(w: &World) -> (Value, Vec<Value>) {
    let program = check_program(w);
    let t = w.ticket(&program, &["all"]);
    let notes = json!({
        "builder": script(json!([write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))])),
        "checker": script(json!([{ "call": "run", "args": { "program": program, "args": ["all"] } }, report(json!({ "outcome": "ran" }))])),
        "reviewer": script(json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))])),
    });
    let (said, refused) = orc(w, "start_step", json!({ "pattern": "build", "ticket": t, "notes": notes }));
    assert!(!refused, "{said}");
    let step = said["step"].as_str().unwrap().to_string();
    let (ended, refused) = orc(w, "wait_for_step", json!({ "step": step }));
    assert!(!refused, "{ended}");
    let trail = lock(&w.shared).ledger.select_entries(&ledger::Query::all().session(&step).kind(kinds::TOKEN));
    let moves = trail.iter().map(|k| {
        let b = &k["body"];
        json!({ "move": b["move"], "after": b["after"], "outcomes": b["outcomes"], "then": b["then"], "taking": b["taking"], "why": b["why"] })
    }).collect();
    (ended, moves)
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_wake_of_the_wait_for_a_step_still_under_way_reads_no_byte_of_the_record() {
    let _t = turn();
    let w = world("engine-wake");
    let notes = json!({ "reporter": script(json!([{ "sleep_ms": 600_000 }])) });
    let (said, refused) = orc(&w, "start_step", json!({ "pattern": "report", "notes": notes }));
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
        std::thread::spawn(move || cope_gate::engine::wait(&shared, &step))
    };
    // The wait is in, and the step is under way. Nothing else of the test reads the record from here.
    std::thread::sleep(Duration::from_millis(500));
    ledger::reset_read_count();
    for _ in 0..5 {
        w.shared.1.notify_all();
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(!waiting.is_finished(), "the step is still under way, and the wait with it");
    assert_eq!(ledger::bytes_read(), 0, "a wake of the wait read part of the record");
    assert_eq!(ledger::largest_read(), 0);
    {
        let mut g = lock(&w.shared);
        cope_gate::dispatch::stop(&mut g, &session, "the test ended");
    }
    w.shared.1.notify_all();
    let ended = waiting.join().unwrap().unwrap();
    assert_ne!(ended["outcome"], json!(null), "{ended}");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_build_step_with_one_large_entry_beside_it_reads_less_than_that_entry_and_moves_as_it_did_without() {
    let _t = turn();
    let plain = world("engine-plain");
    let (before, tokens_before) = build_step(&plain);
    assert_eq!(before["outcome"], "landed", "{before}");

    let padded = world("engine-padded");
    // One large entry that none of the engine's readers asks for.
    lock(&padded.shared).ledger.add("another", kinds::RESULT, json!({ "content": "x".repeat(PAD) })).unwrap();
    cope_gate::engine::reset_bytes_read();
    let (after, tokens_after) = build_step(&padded);
    // What the engine's own readers read of the record: the Dispatcher's and the Orc's readers of the same step are
    // other files', and are counted by none of this.
    let read = cope_gate::engine::bytes_read();
    assert_eq!(after["outcome"], "landed", "{after}");
    assert_eq!(tokens_before, tokens_after, "the tokens of the step are the same with the entry beside it");
    assert!(tokens_after.len() >= 3, "the step moved: {tokens_after:?}");
    assert!((read as usize) < PAD, "{read} bytes were read, and the entry nobody asked for holds {PAD}");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn no_reader_of_the_engine_takes_the_whole_record() {
    let source = include_str!("../src/engine.rs");
    let before_tests = source.split("#[cfg(test)]").next().unwrap();
    let calls: Vec<(usize, &str)> = before_tests.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with("//") && l.contains(".entries()")).collect();
    assert!(calls.is_empty(), "the engine reads the whole record at: {calls:?}");
}
