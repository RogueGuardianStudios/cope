//! The Orc's tools in orc.rs read the record through the index (spec 08, R6 and R7).
//!
//! `where_am_i` and a wake of `wait_for` on a Runner still at work read no byte of the record. `runner_record`, a fix
//! round refused for a check that could not start, and `wait_for` on a closed Runner give the same answers on a record
//! padded with one large entry that none of them asks for, and read fewer bytes than that entry holds. The count of
//! bytes read is the Gate's own, shared by the whole process, so the tests take turns.

mod common;
use common::book::call;
use common::world::*;
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::ledger;
use cope_gate::names::{kinds, senders};
use serde_json::{json, Value};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// What one run of a tool came to: what it gave, the bytes of the record it read, and the size of the large entry.
struct Run {
    gave: Value,
    read: u64,
    pad: u64,
}

/// The record's first entry: a large one, many texts each under the limit for a side file, or a small one.
fn pad(w: &World, big: bool) -> u64 {
    let lines: Vec<String> = if big { (0..1500).map(|i| format!("{i}-{}", "x".repeat(1000))).collect() } else { vec!["x".into()] };
    let mut g = lock(&w.shared);
    let n = g.ledger.add("pad", kinds::RESULT, json!({ "lines": lines })).unwrap();
    assert_eq!(n, 1, "the pad is the first entry");
    ledger::read_index(&g.ledger.dir).iter().find(|e| e.n == 1).unwrap().len
}

/// The act done on both records. It gives the same, and on the large one reads fewer bytes than the large entry holds.
fn same_and_smaller(act: fn(bool) -> Run) {
    let _t = turn();
    let plain = act(false);
    let padded = act(true);
    assert_eq!(padded.gave, plain.gave, "what the tool gives does not depend on an entry it does not ask for");
    assert!(padded.pad > 1_000_000, "the entry is large: {}", padded.pad);
    assert!(padded.read < padded.pad, "the tool read {} bytes of a record whose large entry holds {}", padded.read, padded.pad);
}

fn limits(w: &World) -> Limits {
    Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }
}

fn finished(w: &World) -> String {
    let t = w.ticket(HOST, &[]);
    let (id, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    id
}

// desk:lists-open-decision-tickets, orc.rs situation: the inbox and the map brought in are built from index views.
#[test]
fn where_am_i_reads_no_byte() {
    let _t = turn();
    let w = world("orc-reads-where");
    pad(&w, true);
    finished(&w);
    // An event for the Orc that nothing handled, one that was handled, and a map brought in.
    let (open, done) = {
        let mut g = lock(&w.shared);
        let open = g.ledger.add("s9", kinds::EVENT_FOR_THE_ORC, json!({ "why": "open one", "more": { "k": 1 } })).unwrap();
        let done = g.ledger.add("s9", kinds::EVENT_FOR_THE_ORC, json!({ "why": "done one", "more": {} })).unwrap();
        g.ledger.add(senders::ORC, kinds::HANDLED, json!({ "event": done })).unwrap();
        g.ledger.add(senders::GATE, kinds::MAP_BROUGHT_IN, json!({ "original": "elsewhere", "folder": "f", "on": "2026-11-27" })).unwrap();
        (open, done)
    };
    ledger::reset_read_count();
    let (said, refused) = call(&w, "where_am_i", &json!({}));
    let read = ledger::bytes_read();
    assert!(!refused, "{said}");
    let inbox = said["inbox"].as_array().unwrap();
    let whys: Vec<&Value> = inbox.iter().map(|e| &e["why"]).collect();
    assert!(inbox.iter().any(|e| e["event"] == open && e["why"] == "open one" && e["more"] == json!({ "k": 1 })), "{inbox:?}");
    assert!(!inbox.iter().any(|e| e["event"] == done), "a handled event is not in the inbox: {whys:?}");
    assert_eq!(said["brought_in"]["original"], "elsewhere", "{said}");
    assert_eq!(read, 0, "where_am_i read {read} bytes of the record");
}

// orc.rs wait_for: a wake on a Runner still at work asks the index and nothing else.
#[test]
fn a_wake_of_wait_for_on_a_runner_at_work_reads_no_byte() {
    let _t = turn();
    let w = world("orc-reads-wake");
    pad(&w, true);
    let task = lock(&w.shared).ledger.add("runner-9", kinds::TASK, json!({ "role": { "name": "builder" }, "write_set": ["src/**"] })).unwrap();
    assert!(task > 1);
    lock(&w.shared).sessions.insert("secret-runner-9".into(), Session::new("runner-9", "builder", limits(&w)));
    let shared = w.shared.clone();
    let waiting = std::thread::spawn(move || cope_gate::orc::handle(&shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "wait_for", "arguments": { "session": "runner-9" } } })));
    std::thread::sleep(Duration::from_millis(600));
    ledger::reset_read_count();
    w.shared.1.notify_all();
    std::thread::sleep(Duration::from_millis(600));
    let read = ledger::bytes_read();
    assert!(!waiting.is_finished(), "the Runner is still at work, so the wait goes on");
    // Let it close, so that the wait ends.
    {
        let mut g = lock(&w.shared);
        let s = g.session_mut("runner-9").unwrap();
        s.closed = true;
        s.ended = true;
        s.cause = Some("the report was accepted".into());
        s.report = Some(json!({ "outcome": "done" }));
    }
    w.shared.1.notify_all();
    let reply = waiting.join().unwrap().unwrap();
    assert!(reply["result"]["content"][0]["text"].as_str().unwrap().contains("runner-9"), "{reply}");
    assert_eq!(read, 0, "a wake of wait_for read {read} bytes of the record");
}

// orc.rs runner_record: only that session's entries, and the tasks and reports the one check needs.
#[test]
fn runner_record_reads_only_that_sessions_entries() {
    fn act(big: bool) -> Run {
        let w = world("orc-reads-record");
        let pad = pad(&w, big);
        let id = finished(&w);
        finished(&w);
        ledger::reset_read_count();
        let (said, refused) = call(&w, "runner_record", &json!({ "session": id }));
        let read = ledger::bytes_read();
        assert!(!refused, "{said}");
        assert_eq!(said["role"], "builder", "{said}");
        assert_eq!(said["report_its_own_account"]["outcome"], "done", "{said}");
        assert_eq!(said["end"]["cause"], "the report was accepted", "{said}");
        // How long it took is not what is compared.
        let mut said = said;
        said["end"].as_object_mut().unwrap().remove("tokens");
        Run { gave: said, read, pad }
    }
    same_and_smaller(act);
}

// orc.rs no_fix_round_for: only the checker's calls and their results.
#[test]
fn a_fix_round_refused_for_a_check_that_could_not_start_reads_only_the_checkers_calls() {
    fn act(big: bool) -> Run {
        let w = world("orc-reads-fix");
        let pad = pad(&w, big);
        let program = std::env::temp_dir().join(format!("no such checker {}.exe", std::process::id())).to_string_lossy().into_owned();
        let t = w.ticket(&program, &["--all"]);
        let (builder, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
        assert_eq!(cause, "the report was accepted");
        let (checker, cause) = w.run("checker", Some(&t), Some(&builder), json!([{ "call": "run", "args": { "program": program, "args": ["--all"] } }, report(json!({ "outcome": "ran" }))]));
        assert_eq!(cause, "the report was accepted");
        ledger::reset_read_count();
        let (said, refused) = call(&w, "fix_round", &json!({ "builder": builder, "checker": checker }));
        let read = ledger::bytes_read();
        let why = said["why"].as_str().unwrap_or_else(|| panic!("{said}")).to_string();
        assert!(refused && why.contains("could not start") && why.contains("No fix round is spent"), "{said}");
        Run { gave: json!(why), read, pad }
    }
    same_and_smaller(act);
}

// orc.rs wait_for on a closed Runner: the reply is the same, and only what it asks of the record is read.
#[test]
fn wait_for_on_a_closed_runner_reads_only_what_it_asks() {
    fn act(big: bool) -> Run {
        let w = world("orc-reads-closed");
        let pad = pad(&w, big);
        let id = finished(&w);
        finished(&w);
        // The event that it ended is not yet handled, and is handled by the wait.
        let open = |w: &World| w.entries().iter().filter(|e| e["kind"] == kinds::EVENT_FOR_THE_ORC && e["session"] == id.as_str()).count();
        assert!(open(&w) > 0, "the Runner's end is an event for the Orc");
        ledger::reset_read_count();
        let (said, refused) = call(&w, "wait_for", &json!({ "session": id }));
        let read = ledger::bytes_read();
        assert!(!refused, "{said}");
        assert_eq!(said["report"]["outcome"], "done", "{said}");
        let handled: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == kinds::HANDLED && e["body"]["by"] == "wait_for").collect();
        assert_eq!(handled.len(), 1, "the event of its end is handled: {handled:?}");
        let mut said = said;
        said.as_object_mut().unwrap().remove("used");
        Run { gave: said, read, pad }
    }
    same_and_smaller(act);
}

// orc.rs stop_runner and builds_on: no reader of the Orc's tools takes the whole record.
#[test]
fn no_reader_of_the_orcs_tools_takes_the_whole_record() {
    let source = include_str!("../src/orc.rs");
    let before_tests = source.split("#[cfg(test)]").next().unwrap();
    let calls: Vec<(usize, &str)> = before_tests.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with("//") && l.contains(".entries()")).collect();
    assert!(calls.is_empty(), "orc.rs reads the whole record at: {calls:?}");
}
