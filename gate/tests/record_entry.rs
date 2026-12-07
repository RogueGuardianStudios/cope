//! One record entry by its number, as the page asks for it over the Gate's listener (spec 09, G6).
//!
//! The count of bytes read is the Gate's own, for its tests, and is shared by the whole process, so the tests here
//! take turns.

mod common;
use common::world::{world, World};
use cope_gate::gate::lock;
use cope_gate::ledger;
use cope_gate::names::{kinds, SCREENS, WITHHELD_UNSCREENED};
use serde_json::{json, Value};
use std::io::Write;
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// GET `route` on the Gate's listener, as a browser asks: the status and what came back.
fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

fn add(w: &World, session: &str, kind: &str, body: Value) -> u64 {
    lock(&w.shared).ledger.add(session, kind, body).unwrap()
}

/// The size of entry `n`'s line, as the index holds it.
fn line_of(w: &World, n: u64) -> u64 {
    let dir = lock(&w.shared).ledger.dir.clone();
    ledger::read_index(&dir).iter().find(|e| e.n == n).unwrap().len
}

// shows: frontend:one-record-entry-by-its-number
#[test]
fn an_entry_holding_a_9_kb_text_comes_back_whole_with_only_its_own_bytes_counted() {
    let _t = turn();
    let w = world("record-entry-whole");
    let big = "z".repeat(9 * 1024);
    add(&w, "a-1", kinds::CALL, json!({ "tool": "read", "args": { "path": "x.txt" } }));
    let n = add(&w, "a-1", kinds::RESULT, json!({ "exit_code": 0, "output": big }));
    add(&w, "a-2", kinds::CALL, json!({ "tool": "read", "args": { "path": "y.txt" } }));
    let line = line_of(&w, n);
    ledger::reset_read_count();
    let (code, text) = get(&w, &format!("/api/entry?n={n}"));
    let read = ledger::bytes_read();
    assert_eq!(code, 200, "{text}");
    let said: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(said["n"], n);
    assert_eq!(said["session"], "a-1");
    assert_eq!(said["kind"], kinds::RESULT);
    assert!(said["when"].is_number(), "{said}");
    assert_eq!(said["body"]["output"].as_str().unwrap(), big, "the large text is put back, whole");
    assert_eq!(said["body"]["exit_code"], 0);
    assert_eq!(read, line + big.len() as u64, "its line and its side file, and nothing else");
}

// shows: frontend:one-record-entry-by-its-number
#[test]
fn a_report_not_yet_screened_and_a_screeners_task_come_back_withheld_with_nothing_of_them() {
    let _t = turn();
    let w = world("record-entry-withheld");
    add(&w, "gate", kinds::START, json!({}));
    add(&w, "u-1", kinds::TASK, json!({ "role": { "name": "scout" }, "program_tools": ["WebSearch"], "task": "look" }));
    let report = add(&w, "u-1", kinds::REPORT, json!({ "outcome": "found", "said": "SECRET-OF-THE-REPORT" }));
    let screener = add(&w, "u-2", kinds::TASK, json!({ "role": { "name": "checker" }, "task": "SECRET-OF-THE-SCREENER", SCREENS: ["u-1"] }));
    let plain = add(&w, "u-2", kinds::CALL, json!({ "tool": "read", "args": { "path": "x.txt" } }));
    for n in [report, screener] {
        ledger::reset_read_count();
        let (code, text) = get(&w, &format!("/api/entry?n={n}"));
        assert_eq!(ledger::bytes_read(), 0, "a withheld entry is not read");
        assert_eq!(code, 200, "{text}");
        assert!(!text.contains("SECRET"), "nothing of it is sent: {text}");
        let said: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(said["n"], n);
        assert_eq!(said["withheld"], WITHHELD_UNSCREENED);
        assert!(said.get("body").is_none(), "{said}");
    }
    // The task of the unscreened session holds nothing handed in, and an ordinary entry is sent.
    let (_, text) = get(&w, &format!("/api/entry?n={plain}"));
    let said: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(said["body"]["tool"], "read");
    assert!(said.get("withheld").is_none(), "{said}");
}

// shows: frontend:one-record-entry-by-its-number
#[test]
fn the_numbers_before_and_after_are_those_of_the_same_sessions_entries() {
    let _t = turn();
    let w = world("record-entry-neighbours");
    let a1 = add(&w, "a-1", kinds::TASK, json!({ "role": { "name": "r" } }));
    let b1 = add(&w, "b-1", kinds::TASK, json!({ "role": { "name": "r" } }));
    let a2 = add(&w, "a-1", kinds::CALL, json!({ "tool": "read", "args": { "path": "x" } }));
    let b2 = add(&w, "b-1", kinds::CALL, json!({ "tool": "read", "args": { "path": "y" } }));
    let a3 = add(&w, "a-1", kinds::RESULT, json!({ "exit_code": 0 }));
    let numbers = |n: u64| {
        let (code, text) = get(&w, &format!("/api/entry?n={n}"));
        assert_eq!(code, 200, "{text}");
        let said: Value = serde_json::from_str(&text).unwrap();
        (said["before"].clone(), said["after"].clone())
    };
    assert_eq!(numbers(a2), (json!(a1), json!(a3)));
    assert_eq!(numbers(a1), (Value::Null, json!(a2)), "none before the first of its session");
    assert_eq!(numbers(a3), (json!(a2), Value::Null), "none after the last of its session");
    assert_eq!(numbers(b2), (json!(b1), Value::Null));
    // The numbers come from the index's views: they cost no byte of the record beyond the entry's own line.
    ledger::reset_read_count();
    let _ = numbers(b1);
    assert_eq!(ledger::bytes_read(), line_of(&w, b1), "only its own line");
}

// shows: frontend:one-record-entry-by-its-number
#[test]
fn a_number_the_record_does_not_hold_is_refused_in_words_and_nothing_is_read() {
    let _t = turn();
    let w = world("record-entry-unknown");
    let n = add(&w, "a-1", kinds::CALL, json!({ "tool": "read", "args": { "path": "x" } }));
    for route in [format!("/api/entry?n={}", n + 100), "/api/entry?n=0".to_string(), "/api/entry?n=abc".to_string(), "/api/entry".to_string()] {
        ledger::reset_read_count();
        let (code, text) = get(&w, &route);
        assert_eq!(code, 404, "{route}: {text}");
        assert_eq!(ledger::bytes_read(), 0, "{route}");
        let said: Value = serde_json::from_str(&text).unwrap();
        assert!(said["why"].as_str().is_some_and(|s| s.contains("entry")), "{route}: {text}");
        assert!(said.get("body").is_none());
    }
}
