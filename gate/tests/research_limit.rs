//! The research limit (spec 07, B11, the limit). A Runner whose card says the research limit holds has a limit of
//! its own, the setting the Orc writes on the user's words, 20 minutes where it is absent. At the limit the Gate does
//! not end it: the Orc's wait, for the Runner and for its step, comes back saying how long it has run and what the
//! Gate's own record holds of what it has found, the searches made and the pages or files read, with how many of each.
//! The Runner keeps working, the wait comes back again each time the same length of time passes, and the session is
//! ended only on the user's stop.
//!
//! With the stand-in agent host and the test PlayBook's cards: the far-reader, given the Claude program's search and
//! page reader, in the pattern that screens it, and the wanderer, which reads files. The limit is set to seconds
//! through the Orc's act for writing a setting. Nothing reaches the Internet: the stand-in only prints that it
//! searched and read.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// The limit the tests write, in seconds.
const LIMIT: u64 = 4;

/// The user's words the tests pass on.
const WORDS: &str = "give it four seconds";

/// Longer than any test here runs: the stand-in works this long, and so for as long as the test looks.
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

/// Every session of the world still at work is stopped when the test ends, however it ends, so no stand-in is left
/// working.
struct StopAll<'a>(&'a World);

impl Drop for StopAll<'_> {
    fn drop(&mut self) {
        let mut g = lock(&self.0.shared);
        let open: Vec<String> = g.sessions.values().filter(|s| !s.closed).map(|s| s.id.clone()).collect();
        for id in open {
            cope_gate::dispatch::stop(&mut g, &id, "the test ended");
        }
    }
}

/// A world whose settings file holds what its Gate holds, as a project that is set up has, with the research limit
/// written to `LIMIT` seconds through the Orc's act.
fn with_limit(w: World) -> World {
    let held = lock(&w.shared).settings.clone();
    std::fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::RESEARCH_LIMIT, "value": LIMIT, "users_words": WORDS }));
    assert!(!refused, "{said}");
    w
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// Wait until the record holds `count` searches, pages read and files read of a session: on a busy machine the
/// stand-in may take a while to start.
fn found_in_the_record(w: &World, id: &str, count: usize) {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        let entries = w.entries();
        let mine = entries.iter().filter(|e| e["session"] == id && (e["kind"] == cope_gate::names::kinds::SEARCH_MADE || e["kind"] == cope_gate::names::kinds::PAGE_READ || (e["kind"] == cope_gate::names::kinds::RESULT && e["body"]["of"].is_u64()))).count();
        if mine >= count {
            return;
        }
        assert!(Instant::now() < end, "{id} did not make its {count} searches and reads");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Whether a session is still at work: not ended, and not closed.
fn running(w: &World, id: &str) -> bool {
    let g = lock(&w.shared);
    let s = g.session(id).unwrap();
    !s.ended && !s.closed
}

/// What the wait at the limit is to hold of the far-reader: the two searches and three pages it was scripted to
/// make, in that order, and their counts.
fn far_found() -> Value {
    json!({
        "searches": ["Rust 1.80 release notes", "LazyLock stabilised"],
        "pages_read": ["https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/", "https://releases.rs/docs/1.80.0/", "https://doc.rust-lang.org/std/sync/struct.LazyLock.html"],
        "files_read": [],
    })
}

fn far_counts() -> Value {
    json!({ "searches": 2, "pages_read": 3, "files_read": 0 })
}

/// Assert one coming back at the limit: the session, the limit, how long it has run (at least `at_least` whole
/// seconds, and less than one limit more), and what it has found.
fn at_the_limit(said: &Value, id: &str, at_least: u64, found: &Value, counts: &Value) {
    assert_eq!(said["at_the_research_limit"], true, "{said}");
    assert_eq!(said["session"], id, "{said}");
    assert_eq!(said["state"], "running", "{said}");
    assert_eq!(said["research_limit_secs"], LIMIT, "the limit is the one the Orc's act wrote: {said}");
    let ran = said["has_run_secs"].as_u64().unwrap_or_else(|| panic!("how long it has run is said: {said}"));
    assert!(ran >= at_least && ran < at_least + LIMIT, "it has run {ran} seconds, and was to have run at least {at_least}: {said}");
    assert_eq!(&said["found"], found, "{said}");
    assert_eq!(&said["counts"], counts, "{said}");
    // What it has found is the Gate's own record, and none of the Runner's own words: no report is handed.
    assert!(said["report"].is_null(), "{said}");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn at_the_limit_the_wait_comes_back_with_what_was_found_the_runner_goes_on_and_ends_only_on_the_stop() {
    let w = with_limit(world_with("research-limit", json!({ names::INTERNET: true })));
    let _stop = StopAll(&w);
    let far = json!([
        { "search": "Rust 1.80 release notes" },
        { "read_page": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/" },
        { "read_page": "https://releases.rs/docs/1.80.0/" },
        { "search": "LazyLock stabilised" },
        { "read_page": "https://doc.rust-lang.org/std/sync/struct.LazyLock.html" },
        { "sleep_ms": FOR_EVER_MS },
    ]);
    let began = Instant::now();
    let (started, refused) = orc(&w, "start_step", json!({ "pattern": "sifted", "notes": { "far": script(far), "sifter": script(json!([report(json!({ "outcome": "done", "report": {}, "taken_out": [] }))])) } }));
    assert!(!refused, "{started}");
    let step = started["step"].as_str().unwrap().to_string();
    let id = lock(&w.shared).runs[&step].sessions["far"].clone();
    // The stand-in has made its searches and read its pages, as the record holds them, before the wait is asked.
    found_in_the_record(&w, &id, 5);

    // The wait for the Runner comes back at the limit, and not before it.
    let (said, refused) = orc(&w, "wait_for", json!({ "session": id }));
    assert!(!refused, "{said}");
    assert!(began.elapsed() >= Duration::from_secs(LIMIT), "it came back after {:?}, before the limit", began.elapsed());
    at_the_limit(&said, &id, LIMIT, &far_found(), &far_counts());
    assert!(running(&w, &id), "the Gate did not end it at the limit");

    // The same again one limit later, and not at once.
    let first = Instant::now();
    let (said, _) = orc(&w, "wait_for", json!({ "session": id }));
    assert!(first.elapsed() >= Duration::from_secs(LIMIT - 1), "the second came back {:?} after the first", first.elapsed());
    at_the_limit(&said, &id, 2 * LIMIT, &far_found(), &far_counts());
    assert!(running(&w, &id), "the Gate did not end it at the second limit");

    // The wait for its step comes back the same way, one limit later again, with the step still going on.
    let second = Instant::now();
    let (said, refused) = orc(&w, "wait_for_step", json!({ "step": step }));
    assert!(!refused, "{said}");
    assert!(second.elapsed() >= Duration::from_secs(LIMIT - 1), "the step's wait came back {:?} after the second", second.elapsed());
    assert!(said["outcome"].is_null(), "the step has not ended: {said}");
    let limits = said["at_the_research_limit"].as_array().unwrap_or_else(|| panic!("the step's wait says which Runner is at the limit: {said}"));
    assert_eq!(limits.len(), 1, "{said}");
    at_the_limit(&limits[0], &id, 3 * LIMIT, &far_found(), &far_counts());
    assert!(running(&w, &id), "the Gate did not end it at the third limit");

    // Only the user's stop ends it.
    let (said, refused) = orc(&w, "stop_runner", json!({ "session": id }));
    assert!(!refused && said["stopped"] == true, "{said}");
    let (said, _) = orc(&w, "wait_for", json!({ "session": id }));
    // Ended on the stop, and taken up once more to hand in what it has (spec 07, B11, the stop; gate/tests/research_stop.rs).
    let ends: Vec<Value> = w.entries().into_iter().filter(|e| e["session"] == id.as_str() && e["kind"] == cope_gate::names::kinds::END).collect();
    assert_eq!(ends[0]["body"]["cause"], cope_gate::research::STOPPED_TO_HAND_IN, "{ends:?}");
    assert_eq!(said["taken_up_from"], id.as_str(), "{said}");
    assert!(said["at_the_research_limit"].is_null(), "an ended session is not at the limit: {said}");
}

#[test]
fn a_runner_that_reads_files_comes_back_at_the_limit_with_the_files_it_read() {
    let place = std::env::temp_dir().join(format!("cope-research-limit-place-{}", std::process::id()));
    std::fs::create_dir_all(&place).unwrap();
    let w = with_limit(world_on_machine("research-limit-files", json!({}), &[place.clone()]));
    let _stop = StopAll(&w);
    let id = w.start("wanderer", None, None, json!([read("src/a.txt"), read("src/expected.txt"), { "sleep_ms": FOR_EVER_MS }]));
    found_in_the_record(&w, &id, 2);
    let (said, refused) = orc(&w, "wait_for", json!({ "session": id }));
    assert!(!refused, "{said}");
    at_the_limit(&said, &id, LIMIT, &json!({ "searches": [], "pages_read": [], "files_read": ["src/a.txt", "src/expected.txt"] }), &json!({ "searches": 0, "pages_read": 0, "files_read": 2 }));
    assert!(running(&w, &id));
    drop(_stop);
    let _ = std::fs::remove_dir_all(&place);
}

#[test]
fn a_runner_whose_card_does_not_say_the_limit_holds_is_waited_for_until_it_ends() {
    let w = with_limit(world("research-limit-none"));
    let _stop = StopAll(&w);
    // The reporter's card says nothing of the research limit. It works for twice the limit, then reports.
    let id = w.start("reporter", None, None, json!([{ "sleep_ms": 2 * LIMIT * 1000 }, report(json!({ "outcome": "done" }))]));
    let (said, _) = orc(&w, "wait_for", json!({ "session": id }));
    assert!(said["at_the_research_limit"].is_null(), "{said}");
    assert_eq!(said["cause"], "the report was accepted", "{said}");
}

#[test]
fn where_the_setting_is_absent_the_limit_is_twenty_minutes() {
    assert_eq!(cope_gate::research::limit_secs(&json!({})), 20 * 60);
    assert_eq!(cope_gate::research::limit_secs(&json!({ names::RESEARCH_LIMIT: LIMIT })), LIMIT);
}
