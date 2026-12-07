//! What a research Runner does while the user's answer at its research limit is awaited (spec 07, B11, the setting).
//! It is the project's setting `names::WHILE_THE_ANSWER_IS_AWAITED`. Where it is absent the Runner keeps working, as
//! built: its calls to the Gate are carried out at once. With its other value, `research::HOLDS_ITS_CALLS`, written
//! here through the Orc's act for writing a setting, the Runner's calls to the Gate are held from the limit until the
//! user's answer: then carried out where the user says go on, and not carried out where the user says stop.
//!
//! With the stand-in agent host and the test PlayBook's wanderer, whose card says the research limit holds and which
//! reads files. The limit is set to seconds through the Orc's act. Every wait is bounded, so a mistake fails and does
//! not hang.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use cope_gate::research;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// The limit the tests write, in seconds.
const LIMIT: u64 = 6;

/// Longer than any test here runs.
const FOR_EVER_MS: u64 = 600_000;

/// One call of the Orc's, as the Orc makes it, on its own thread: the reply and whether it was refused, or nothing
/// where no reply has come within `within`.
fn orc_within(w: &World, tool: &str, args: Value, within: Duration) -> Option<(Value, bool)> {
    let (shared, tool, (send, came)) = (w.shared.clone(), tool.to_string(), std::sync::mpsc::channel());
    std::thread::spawn(move || {
        let reply = cope_gate::orc::handle(&shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("answered")["result"].clone();
        let said: Value = serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap();
        let _ = send.send((said, reply["isError"] == true));
    });
    came.recv_timeout(within).ok()
}

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    orc_within(w, tool, args, Duration::from_secs(60)).unwrap_or_else(|| panic!("the Orc's {tool} did not come back"))
}

/// Every session of the world still at work is stopped when the test ends, however it ends.
struct StopAll<'a>(&'a World);

impl Drop for StopAll<'_> {
    fn drop(&mut self) {
        // Bounded, so that a Gate left held fails the test and does not hang it.
        let end = Instant::now() + Duration::from_secs(10);
        let mut g = loop {
            match self.0.shared.0.try_lock() {
                Ok(g) => break g,
                Err(std::sync::TryLockError::Poisoned(p)) => break p.into_inner(),
                Err(std::sync::TryLockError::WouldBlock) if Instant::now() < end => std::thread::sleep(Duration::from_millis(50)),
                Err(std::sync::TryLockError::WouldBlock) => panic!("the Gate was held for ten seconds at the end of the test"),
            }
        };
        let open: Vec<String> = g.sessions.values().filter(|s| !s.closed).map(|s| s.id.clone()).collect();
        for id in open {
            cope_gate::dispatch::stop(&mut g, &id, "the test ended");
        }
        self.0.shared.1.notify_all();
    }
}

/// A world whose settings file holds what its Gate holds, with the research limit written to `LIMIT` seconds through
/// the Orc's act, and, where `hold` is given, what a research Runner does while the answer is awaited written to it
/// through the same act.
fn world_for(name: &str, hold: Option<&str>) -> World {
    let w = world_on_machine(name, json!({ research::STOP_WAIT_MS: 5_000 }), &[]);
    let held = lock(&w.shared).settings.clone();
    std::fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::RESEARCH_LIMIT, "value": LIMIT, "users_words": "give it six seconds" }));
    assert!(!refused, "{said}");
    if let Some(hold) = hold {
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::WHILE_THE_ANSWER_IS_AWAITED, "value": hold, "users_words": "have it wait for my answer" }));
        assert!(!refused, "{said}");
    }
    w
}

/// The number of the entry that records the session's `nth` call of the read tool (from 1), once it is there.
fn nth_read_call(w: &World, id: &str, nth: usize) -> u64 {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        let calls: Vec<u64> = w.entries().iter().filter(|e| e["session"] == id && e["kind"] == kinds::CALL && e["body"]["tool"] == "read").filter_map(|e| e["n"].as_u64()).collect();
        if let Some(n) = calls.get(nth - 1) {
            return *n;
        }
        assert!(Instant::now() < end, "{id} did not make its read call {nth}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// What came of the call recorded as entry `n`: its result, or its refusal, where either is on the record.
fn outcome_of(w: &World, n: u64) -> Option<Value> {
    w.entries().into_iter().find(|e| (e["kind"] == kinds::RESULT || e["kind"] == kinds::REFUSAL) && e["body"]["of"] == n)
}

/// Wait, at most `within`, for what came of the call recorded as entry `n`.
fn outcome_within(w: &World, n: u64, within: Duration) -> Option<Value> {
    let end = Instant::now() + within;
    loop {
        if let Some(o) = outcome_of(w, n) {
            return Some(o);
        }
        if Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The wanderer, scripted to read once before the limit, then once after it, then to work on.
fn start_reading_across_the_limit(w: &World) -> String {
    w.start("wanderer", None, None, json!([read("src/a.txt"), { "sleep_ms": (LIMIT + 2) * 1000 }, read("src/expected.txt"), { "sleep_ms": FOR_EVER_MS }]))
}

/// The Orc's wait comes back at the limit, with the session still at work.
fn the_wait_comes_back_at_the_limit(w: &World, id: &str) {
    let (said, refused) = orc(w, "wait_for", json!({ "session": id }));
    assert!(!refused, "{said}");
    assert_eq!(said["at_the_research_limit"], true, "{said}");
}

#[test]
fn where_the_setting_is_absent_a_call_made_after_the_limit_is_carried_out_with_no_answer_given() {
    let w = world_for("calls-held-absent", None);
    let _stop = StopAll(&w);
    let id = start_reading_across_the_limit(&w);
    the_wait_comes_back_at_the_limit(&w, &id);
    let after = nth_read_call(&w, &id, 2);
    let done = outcome_within(&w, after, Duration::from_secs(10)).unwrap_or_else(|| panic!("the call after the limit was not answered, with the setting absent"));
    assert_eq!(done["kind"], kinds::RESULT, "{done}");
    assert_eq!(done["body"]["content"], "right\n", "{done}");
}

#[test]
fn with_the_other_value_a_call_after_the_limit_is_not_answered_until_the_user_says_go_on_and_is_then_carried_out() {
    let w = world_for("calls-held-go-on", Some(research::HOLDS_ITS_CALLS));
    let _stop = StopAll(&w);
    let id = start_reading_across_the_limit(&w);
    // A call before the limit is not held.
    let before = nth_read_call(&w, &id, 1);
    let done = outcome_within(&w, before, Duration::from_secs(10)).unwrap_or_else(|| panic!("the call before the limit was held"));
    assert_eq!(done["body"]["content"], "alpha\n", "{done}");

    the_wait_comes_back_at_the_limit(&w, &id);
    let after = nth_read_call(&w, &id, 2);
    // Held: not answered while the user's answer is awaited, however long that is, and the Gate is not held by it.
    std::thread::sleep(Duration::from_millis(1500));
    assert!(outcome_of(&w, after).is_none(), "the call after the limit was answered before the user's answer: {:?}", outcome_of(&w, after));
    let gate_free = (0..40).any(|_| { let free = w.shared.0.try_lock().is_ok(); if !free { std::thread::sleep(Duration::from_millis(50)); } free });
    assert!(gate_free, "a held call holds the Gate");
    assert!(lock(&w.shared).session(&id).is_ok_and(|s| !s.ended && !s.closed), "the Runner is still at work");

    // The user's answer: go on. The held call is then carried out.
    let (said, refused) = orc_within(&w, research::GO_ON, json!({ "session": id, "users_words": "let it carry on" }), Duration::from_secs(30)).expect("the Orc's go on came back");
    assert!(!refused, "{said}");
    let done = outcome_within(&w, after, Duration::from_secs(10)).unwrap_or_else(|| panic!("the held call was not carried out on the user's go on"));
    assert_eq!(done["kind"], kinds::RESULT, "{done}");
    assert_eq!(done["body"]["content"], "right\n", "{done}");
    // The record keeps the user's words.
    let went_on: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == research::WENT_ON).collect();
    assert_eq!(went_on.len(), 1, "{went_on:?}");
    assert_eq!(went_on[0]["body"]["session"], id.as_str());
    assert_eq!(went_on[0]["body"]["users_words"], "let it carry on");
}

#[test]
fn with_the_other_value_a_call_held_at_the_limit_is_not_carried_out_on_a_stop() {
    let w = world_for("calls-held-stop", Some(research::HOLDS_ITS_CALLS));
    let _stop = StopAll(&w);
    let id = start_reading_across_the_limit(&w);
    the_wait_comes_back_at_the_limit(&w, &id);
    let after = nth_read_call(&w, &id, 2);
    std::thread::sleep(Duration::from_millis(1000));
    assert!(outcome_of(&w, after).is_none(), "the call after the limit was answered before the user's answer");

    let (said, refused) = orc(&w, "stop_runner", json!({ "session": id }));
    assert!(!refused && said["stopped"] == true, "{said}");
    // The held call is answered as refused, the session having ended, and is not carried out.
    let done = outcome_within(&w, after, Duration::from_secs(10)).unwrap_or_else(|| panic!("the held call was not let go on the stop"));
    assert_eq!(done["kind"], kinds::REFUSAL, "the held call was carried out on a stop: {done}");
    assert_eq!(done["body"]["rule"], "11.2", "{done}");
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::RESULT && e["body"]["of"] == after), "the held call was carried out on a stop");
}

#[test]
fn go_on_is_refused_without_the_users_words_or_for_a_runner_not_at_its_limit() {
    let w = world_for("calls-held-go-on-refused", Some(research::HOLDS_ITS_CALLS));
    let _stop = StopAll(&w);
    // A limit far off, so that it is not reached while this test runs.
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::RESEARCH_LIMIT, "value": 600, "users_words": "give it ten minutes" }));
    assert!(!refused, "{said}");
    let id = w.start("wanderer", None, None, json!([{ "sleep_ms": FOR_EVER_MS }]));
    let (said, refused) = orc(&w, research::GO_ON, json!({ "session": id }));
    assert!(refused, "{said}");
    let (said, refused) = orc(&w, research::GO_ON, json!({ "session": id, "users_words": "carry on" }));
    assert!(refused, "it is not at its limit: {said}");
    assert!(!w.entries().iter().any(|e| e["kind"] == research::WENT_ON), "nothing was recorded as the user's go on");
}
