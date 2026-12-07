//! The research readers read through the index (spec 08, R6 and R7, for the research file). A research Runner's limit
//! checks, the settling of its stop and the check of a held call ask the Ledger's index views and read no byte of the
//! record; what it found is read from the lines of the searches made, the pages read and the read calls alone.
//!
//! With the stand-in agent host and the test PlayBook's wanderer, whose card says the research limit holds. The count
//! of bytes read is the Gate's own and is shared by the whole process, so the tests here take turns.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::ledger;
use cope_gate::names::{self, kinds};
use cope_gate::research;
use serde_json::{json, Value};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The limit the tests write, in seconds.
const LIMIT: u64 = 3;

/// Longer than any test here runs.
const FOR_EVER_MS: u64 = 600_000;

/// The size of the one large entry the record is padded with, in bytes.
const PAD: usize = 1_000_000;

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let (shared, tool, (send, came)) = (w.shared.clone(), tool.to_string(), std::sync::mpsc::channel());
    std::thread::spawn(move || {
        let reply = cope_gate::orc::handle(&shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("answered")["result"].clone();
        let said: Value = serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap();
        let _ = send.send((said, reply["isError"] == true));
    });
    came.recv_timeout(Duration::from_secs(60)).expect("the Orc's call did not come back")
}

/// Every session of the world still at work is stopped when the test ends, however it ends.
struct StopAll<'a>(&'a World);

impl Drop for StopAll<'_> {
    fn drop(&mut self) {
        let mut g = lock(&self.0.shared);
        let open: Vec<String> = g.sessions.values().filter(|s| !s.closed).map(|s| s.id.clone()).collect();
        for id in open {
            cope_gate::dispatch::stop(&mut g, &id, "the test ended");
        }
        self.0.shared.1.notify_all();
    }
}

fn world_for(name: &str, hold: bool) -> World {
    let w = world_on_machine(name, json!({ research::STOP_WAIT_MS: 5_000 }), &[]);
    let held = lock(&w.shared).settings.clone();
    std::fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::RESEARCH_LIMIT, "value": LIMIT, "users_words": "give it three seconds" }));
    assert!(!refused, "{said}");
    if hold {
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::WHILE_THE_ANSWER_IS_AWAITED, "value": research::HOLDS_ITS_CALLS, "users_words": "have it wait for my answer" }));
        assert!(!refused, "{said}");
    }
    w
}

/// Wait, at most thirty seconds, until `ready` holds of the record.
fn wait_until(w: &World, what: &str, ready: impl Fn(&[Value]) -> bool) {
    let end = Instant::now() + Duration::from_secs(30);
    while !ready(&w.entries()) {
        assert!(Instant::now() < end, "{what}: {:?}", w.entries().iter().map(|e| format!("{} {} {}", e["session"], e["kind"], e["body"])).collect::<Vec<_>>());
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn read_calls(entries: &[Value], id: &str) -> usize {
    entries.iter().filter(|e| e["session"] == id && e["kind"] == kinds::CALL && e["body"]["tool"] == "read").count()
}

fn closed(w: &World, id: &str) {
    let mut g = lock(&w.shared);
    cope_gate::dispatch::stop(&mut g, id, research::STOPPED_TO_HAND_IN);
    drop(g);
    w.ended(id);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn the_limit_checks_the_held_calls_check_and_the_settling_of_a_stop_read_no_byte_of_the_record() {
    let _t = turn();
    let w = world_for("research-reads-none", true);
    let _stop = StopAll(&w);
    // It reads once before the limit, then reads again after it, and that call is held.
    let id = w.start("wanderer", None, None, json!([read("src/a.txt"), { "sleep_ms": (LIMIT + 1) * 1000 }, read("src/expected.txt"), { "sleep_ms": FOR_EVER_MS }]));
    let (said, refused) = orc(&w, "wait_for", json!({ "session": id }));
    assert!(!refused && said["at_the_research_limit"] == true, "{said}");
    wait_until(&w, "the call after the limit was not made", |es| read_calls(es, &id) == 2);
    wait_until(&w, "the call before the limit was not answered", |es| es.iter().any(|e| e["kind"] == kinds::RESULT && e["body"]["content"] == "alpha\n"));
    {
        let g = lock(&w.shared);
        ledger::reset_read_count();
        assert!(research::holds_calls(&g, &id), "the call after the limit is held");
        assert!(research::until_limit(&g, &id).is_some(), "the limit holds for it, and the next one is still to come");
        assert!(research::stops_to_hand_in(&g, &id), "a stop of it is the stop of a research Runner");
        assert_eq!(ledger::bytes_read(), 0, "a held call's check and until_limit read no byte of the record");
    }
    // Not closed: not settled. Closed on the stop, the Gate takes it up or records that it could not: settled.
    {
        let g = lock(&w.shared);
        ledger::reset_read_count();
        assert!(!research::stop_settled(&g, &id), "it has not closed");
        assert_eq!(ledger::bytes_read(), 0);
    }
    closed(&w, &id);
    let g = lock(&w.shared);
    ledger::reset_read_count();
    assert!(research::stop_settled(&g, &id), "the take-up was made or could not be made, which settles it");
    assert_eq!(ledger::bytes_read(), 0, "stop_settled reads no byte of the record, with the take-up on it");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn the_list_of_what_was_found_reads_only_what_was_found_and_the_answers_are_the_same_with_a_large_entry_beside_them() {
    let _t = turn();
    let w = world_for("research-reads-pad", false);
    let _stop = StopAll(&w);
    let id = w.start("wanderer", None, None, json!([read("src/a.txt"), { "sleep_ms": FOR_EVER_MS }]));
    wait_until(&w, "the read was not answered", |es| es.iter().any(|e| e["kind"] == kinds::RESULT && e["body"]["content"] == "alpha\n"));
    {
        let mut g = lock(&w.shared);
        g.ledger.add(&id, kinds::SEARCH_MADE, json!({ "tool": "WebSearch", "words": "w1" })).unwrap();
        g.ledger.add(&id, kinds::PAGE_READ, json!({ "tool": "WebFetch", "address": "https://example.org/p" })).unwrap();
    }
    closed(&w, &id);
    lock(&w.shared).ledger.add(&id, kinds::EVENT_FOR_THE_ORC, json!({ "why": research::NOT_TAKEN_UP, "more": { "why": "no host" } })).unwrap();

    let found = json!({ "searches": ["w1"], "pages_read": ["https://example.org/p"], "files_read": ["src/a.txt"] });
    let counts = json!({ "searches": 1, "pages_read": 1, "files_read": 1 });
    let in_order = json!([{ "search": "w1" }, { "page": "https://example.org/p" }]);
    let asked = |w: &World| {
        let mut g = lock(&w.shared);
        let at = research::at_limit(&mut g, &id);
        let none = research::no_report(&g, &id).expect("there is no report");
        (at, none)
    };
    let (before_at, before_none) = asked(&w);
    for said in [&before_at, &before_none] {
        assert_eq!(said["found"], found, "{said}");
        assert_eq!(said["counts"], counts, "{said}");
        assert_eq!(said["found_in_order"], in_order, "{said}");
    }
    assert_eq!(before_at["at_the_research_limit"], true);
    assert!(before_none["no_report"].as_str().unwrap().contains("could not be taken up: no host"), "{before_none}");

    // One large entry that none of them asks for.
    lock(&w.shared).ledger.add("another", kinds::RESULT, json!({ "content": "x".repeat(PAD) })).unwrap();
    ledger::reset_read_count();
    let (after_at, after_none) = asked(&w);
    let read = ledger::bytes_read();
    assert!((read as usize) < PAD, "{read} bytes were read, and the entry nobody asked for holds {PAD}");
    for (before, after) in [(&before_at, &after_at), (&before_none, &after_none)] {
        for key in ["found", "counts", "found_in_order", "session", "note", "no_report", "report", "calls_held"] {
            assert_eq!(before[key], after[key], "{key} is the same with the entry beside it");
        }
    }
    assert!(ledger::largest_read() < PAD as u64, "the large entry was not read");
}
