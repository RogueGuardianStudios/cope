//! The stop of a research Runner (spec 07, B11, the stop). If the user says stop to a Runner whose card says the
//! research limit holds, the Gate ends the session and takes it up once more, through the taking up used for a fix
//! round, with one instruction: to hand in its report with what it has. That report is checked, screened, marked and
//! kept like any other (B6, B7, B8). If the session cannot be taken up, or hands in no report, the Orc's reply holds
//! the list from the record and the words that there is no report, and no research record card is written. A stop of
//! any other Runner is a plain stop, as before.
//!
//! With the stand-in agent host and the test PlayBook's cards: the far-reader, given the Claude program's search and
//! page reader, in the pattern that screens it with the sifter, and the wanderer, which reads files. The stand-in is
//! taught to be one that cannot be taken up. Nothing reaches the Internet: the stand-in only prints that it searched
//! and read.

mod common;
use common::world::*;
use cope_gate::names::{self, kinds};
use cope_gate::research;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Longer than any test here runs.
const FOR_EVER_MS: u64 = 600_000;

/// One call of the Orc's, as the Orc makes it, on its own thread: the reply and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let (shared, name, (send, came)) = (w.shared.clone(), tool.to_string(), std::sync::mpsc::channel());
    std::thread::spawn(move || {
        let reply = cope_gate::orc::handle(&shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } })).expect("answered")["result"].clone();
        let text = reply["content"][0]["text"].as_str().unwrap().to_string();
        let _ = send.send((serde_json::from_str(&text).unwrap_or(json!(text)), reply["isError"] == true));
    });
    came.recv_timeout(Duration::from_secs(60)).unwrap_or_else(|_| panic!("the Orc's {tool} did not come back"))
}

/// The Gate, held, or nothing where it could not be held within `within`: no wait of this file is without an end.
fn held_within(w: &World, within: Duration) -> Option<std::sync::MutexGuard<'_, cope_gate::gate::Gate>> {
    let end = Instant::now() + within;
    loop {
        match w.shared.0.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
            Err(std::sync::TryLockError::WouldBlock) => return None,
        }
    }
}

/// The Gate, held, within 30 seconds, or the test fails saying so.
fn held(w: &World) -> std::sync::MutexGuard<'_, cope_gate::gate::Gate> {
    held_within(w, Duration::from_secs(30)).expect("the Gate could not be held within 30 seconds: something holds it and does not let go")
}

fn entries(w: &World) -> Vec<Value> {
    held(w).ledger.entries()
}

fn kept(w: &World, id: &str, kind: &str) -> Vec<Value> {
    entries(w).into_iter().filter(|e| e["session"] == id && e["kind"] == kind).map(|e| e["body"].clone()).collect()
}

/// Every session of the world still at work is stopped, plainly, when the test ends. Where the Gate cannot be held
/// within ten seconds, nothing is stopped and the test ends all the same.
struct StopAll<'a>(&'a World);

impl Drop for StopAll<'_> {
    fn drop(&mut self) {
        let Some(mut g) = held_within(self.0, Duration::from_secs(10)) else { return };
        let open: Vec<String> = g.sessions.values().filter(|s| !s.closed).map(|s| s.id.clone()).collect();
        for id in open {
            cope_gate::dispatch::stop(&mut g, &id, "the test ended");
        }
    }
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// A world whose project has a made-up map as its cards, with the Internet allowed, so a research record card can be
/// written.
fn world_with_map(name: &str, machine: &[PathBuf]) -> World {
    let w = world_on_machine(name, json!({ names::INTERNET: true, "cards": "map" }), machine);
    let map = w.project.join("map");
    std::fs::create_dir_all(&map).unwrap();
    std::fs::write(map.join("index.md"), "---\nokf_version: \"0.2\"\n---\n\n# Node\n\n* [Made-up project](cope.md) - A project made up for a test.\n").unwrap();
    std::fs::write(map.join("cope.md"), "---\ntype: Node\ntitle: \"Made-up project\"\ndescription: \"A project made up for a test.\"\nkind: project\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA project made up for a test.\n").unwrap();
    w
}

/// The research record cards on the map, by their file names.
fn record_cards(w: &World) -> Vec<String> {
    let dir = w.project.join("map").join(names::RESEARCH_RECORDS);
    let mut found: Vec<String> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".md") && n != "index.md").collect();
    found.sort();
    found
}

/// Wait until the record holds `count` searches, pages read and files read of a session.
fn found_in_the_record(w: &World, id: &str, count: usize) {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        let mine = entries(w).iter().filter(|e| e["session"] == id && (e["kind"] == kinds::SEARCH_MADE || e["kind"] == kinds::PAGE_READ || (e["kind"] == kinds::RESULT && e["body"]["of"].is_u64()))).count();
        if mine >= count {
            return;
        }
        assert!(Instant::now() < end, "{id} did not make its {count} searches and reads");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The tasks on the record of sessions taken up from `session`.
fn taken_up_from(w: &World, session: &str) -> Vec<(String, Value)> {
    entries(w).into_iter().filter(|e| e["kind"] == kinds::TASK && e["body"]["resumed_from"] == session).map(|e| (e["session"].as_str().unwrap().to_string(), e["body"].clone())).collect()
}

fn five_steps() -> Vec<Value> {
    vec![
        json!({ "search": "Rust 1.80 release notes" }),
        json!({ "read_page": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/" }),
        json!({ "read_page": "https://releases.rs/docs/1.80.0/" }),
        json!({ "search": "LazyLock stabilised" }),
        json!({ "read_page": "https://doc.rust-lang.org/std/sync/struct.LazyLock.html" }),
    ]
}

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

/// A report in the shape the far-reader's card gives, as it hands it in with what it has.
fn what_it_has() -> Value {
    json!({ "outcome": "done", "answer": "LazyLock was made stable in Rust 1.80, so far as was read.", "facts": [{ "fact": "LazyLock is stable", "source": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/", "read_on": "2026-11-26", "words": "LazyLock is now stable" }], "not_found": ["what the other pages said"], "second_hand": "all of it is at second hand" })
}

/// Start the pattern that screens the far-reader, with these steps for each. Returns the step and the far-reader's
/// session, once it has made its five searches and reads.
fn sifted(w: &World, far: Vec<Value>, sifter: Value) -> (String, String) {
    let mut steps = five_steps();
    steps.extend(far);
    steps.push(json!({ "sleep_ms": FOR_EVER_MS }));
    let (started, refused) = orc(w, "start_step", json!({ "pattern": "sifted", "notes": { "far": script(json!(steps)), "sifter": script(sifter) } }));
    assert!(!refused, "{started}");
    let step = started["step"].as_str().unwrap().to_string();
    let id = held(&w).runs[&step].sessions["far"].clone();
    found_in_the_record(w, &id, 5);
    (step, id)
}

/// Assert a reply that says there is no report: none is handed, the words say so, and it holds the record's list.
fn says_no_report(said: &Value, found: &Value, counts: &Value) {
    assert!(said["report"].is_null(), "{said}");
    let words = said["no_report"].as_str().unwrap_or_else(|| panic!("the reply says there is no report: {said}"));
    assert!(words.to_lowercase().contains("there is no report"), "{words}");
    assert_eq!(&said["found"], found, "the list from the record: {said}");
    assert_eq!(&said["counts"], counts, "{said}");
}

/// Assert a no-report reply says, in plain words, that the session could not be taken up, and not that it was.
fn says_it_could_not_be_taken_up(said: &Value) {
    let words = said["no_report"].as_str().unwrap_or_default();
    assert!(words.contains("could not be taken up"), "{words}");
    assert!(!words.contains("handed in none"), "{words}");
}

/// Assert a no-report reply says, in plain words, that the session was taken up and handed in nothing.
fn says_it_was_taken_up_and_handed_in_none(said: &Value) {
    let words = said["no_report"].as_str().unwrap_or_default();
    assert!(words.contains("was taken up once more and handed in none"), "{words}");
    assert!(!words.contains("could not be taken up"), "{words}");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn on_the_stop_the_session_is_taken_up_once_with_the_one_instruction_and_what_it_hands_in_is_checked_screened_marked_and_kept() {
    let w = world_with_map("research-stop", &[]);
    let _stop = StopAll(&w);
    let kept_start = w.project.join("kept-start.json");
    // Taken up, it keeps what it was started with, hands in a report that is not in the shape asked for, and then one
    // that is.
    let on_resume = json!({ "on_resume": [
        { "keep_start_in": kept_start.to_string_lossy() },
        report(json!({ "outcome": "done", "facts": [], "not_found": [], "second_hand": "all of it is at second hand" })),
        report(what_it_has()),
    ] });
    let (step, far) = sifted(&w, vec![on_resume], json!([report(json!({ "outcome": "done", "report": what_it_has(), "taken_out": [] }))]));

    // The stop ends the session and takes it up once more.
    let (said, refused) = orc(&w, "stop_runner", json!({ "session": far }));
    assert!(!refused && said["stopped"] == true, "{said}");
    let taken: Vec<(String, Value)> = taken_up_from(&w, &far);
    assert_eq!(taken.len(), 1, "taken up once: {taken:?}");
    let (again, task) = &taken[0];
    assert_eq!(said["taken_up_as"], again.as_str(), "{said}");
    assert_eq!(kept(&w, &far, kinds::END)[0]["cause"], research::STOPPED_TO_HAND_IN, "the session was ended on the stop");
    // With the one instruction: to hand in its report with what it has.
    assert!(research::HAND_IN_WHAT_YOU_HAVE.contains("hand in your report") && research::HAND_IN_WHAT_YOU_HAVE.contains("what you have"), "{}", research::HAND_IN_WHAT_YOU_HAVE);
    assert_eq!(task["task"], research::HAND_IN_WHAT_YOU_HAVE, "{task}");
    assert_eq!(task[research::TAKEN_UP_AT_STOP], far.as_str(), "{task}");
    // Through the taking up used for a fix round: the agent host's own session, resumed, given the instruction alone.
    let end = Instant::now() + Duration::from_secs(30);
    while !kept_start.is_file() {
        assert!(Instant::now() < end, "the taken-up session was never started");
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(200));
    let start: Value = serde_json::from_str(&std::fs::read_to_string(&kept_start).unwrap()).unwrap();
    assert!(start["start_line"].as_array().unwrap().iter().any(|a| a == "--resume"), "{start}");
    assert_eq!(start["input_text"], research::HAND_IN_WHAT_YOU_HAVE, "{start}");

    // The Orc's wait for the stopped session follows it to the session taken up, and is handed the screener's return,
    // marked as outside text, and never the report the Runner handed in.
    let (said, refused) = orc(&w, "wait_for", json!({ "session": far }));
    assert!(!refused, "{said}");
    assert_eq!(said["session"], again.as_str(), "{said}");
    assert_eq!(said["taken_up_from"], far.as_str(), "{said}");
    assert!(said["report"].is_null(), "the first report is not handed to the Orc: {said}");
    let sifter = held(&w).runs[&step].sessions["sifter"].clone();
    assert_eq!(said[research::SCREENED_RETURN]["screened_by"], sifter.as_str(), "{said}");
    assert_eq!(said[research::SCREENED_RETURN]["return"]["report"], what_it_has(), "{said}");
    assert!(said[research::OUTSIDE_TEXT].as_str().is_some_and(|m| m.contains("outside text")), "{said}");
    // The screener was started inside the step, given the report of the session taken up.
    assert_eq!(kept(&w, &sifter, kinds::TASK)[0][names::SCREENS], json!([again]));
    // Checked: the report not in the shape asked for was sent back.
    assert_eq!(kept(&w, again, kinds::REPORT_REFUSED).len(), 1);
    assert_eq!(kept(&w, again, kinds::REPORT), vec![what_it_has()]);
    // Kept: the research record card, from the screener's return.
    let kept = kept(&w, names::senders::LIBRARY, kinds::RESEARCH_RECORD_KEPT);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!((&kept[0]["session"], &kept[0]["screened_by"]), (&json!(again), &json!(sifter)));
    assert_eq!(record_cards(&w), vec![format!("{again}.md")]);
    // Taken up once only.
    assert_eq!(taken_up_from(&w, &far).len(), 1);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn with_a_stand_in_that_cannot_be_taken_up_the_reply_holds_the_records_list_and_says_there_is_no_report_and_no_card_is_written() {
    let w = world_with_map("research-stop-cannot", &[]);
    let _stop = StopAll(&w);
    let (step, far) = sifted(&w, vec![json!({ "cannot_be_taken_up": true })], json!([report(json!({ "outcome": "done", "report": what_it_has(), "taken_out": [] }))]));
    let (said, refused) = orc(&w, "stop_runner", json!({ "session": far }));
    assert!(!refused && said["stopped"] == true, "{said}");
    // The Orc's wait: the record's list, and the words that there is no report, and that it could not be taken up.
    let (said, refused) = orc(&w, "wait_for", json!({ "session": far }));
    assert!(!refused, "{said}");
    says_no_report(&said, &far_found(), &far_counts());
    says_it_could_not_be_taken_up(&said);
    // The host would not resume it: the session the Gate started to take it up never began. It made no call of its
    // own, and its end, as the Gate keeps it, is that of a session that could not start, with what the host printed.
    let again = said["session"].as_str().unwrap_or_else(|| panic!("{said}")).to_string();
    assert_ne!(again, far, "{said}");
    assert!(kept(&w, &again, kinds::CALL).is_empty(), "{:?}", kept(&w, &again, kinds::CALL));
    let ends = kept(&w, &again, kinds::END);
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert_eq!(ends[0]["ending"], names::COULD_NOT_START, "{ends:?}");
    assert!(ends[0]["could_not_start"]["error_output"].as_str().is_some_and(|t| t.contains("No conversation found")), "{ends:?}");
    assert!(ends[0]["could_not_start"]["windows_said"].as_str().is_some_and(|t| t.contains("exit code 1")), "{ends:?}");
    // The step ends on no report, and its wait says the same; it does not wait for the user's word.
    let (said, _) = orc(&w, "wait_for_step", json!({ "step": step }));
    assert_eq!(said["outcome"], "no report", "{said}");
    let stopped = said["stopped_with_no_report"].as_array().unwrap_or_else(|| panic!("{said}"));
    assert_eq!(stopped.len(), 1, "{said}");
    says_no_report(&stopped[0], &far_found(), &far_counts());
    says_it_could_not_be_taken_up(&stopped[0]);
    // The screener was never started, and no research record card was written.
    assert!(said["sessions"]["sifter"].is_null(), "{said}");
    assert!(record_cards(&w).is_empty(), "{:?}", record_cards(&w));
    assert!(kept(&w, names::senders::LIBRARY, kinds::RESEARCH_RECORD_KEPT).is_empty());
    assert!(kept(&w, names::senders::LIBRARY, kinds::RESEARCH_RECORD_NOT_KEPT).is_empty());
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_session_taken_up_that_hands_in_no_report_is_stopped_plainly_and_the_reply_holds_the_files_it_read() {
    let place = std::env::temp_dir().join(format!("cope-research-stop-place-{}", std::process::id()));
    std::fs::create_dir_all(&place).unwrap();
    let w = world_with_map("research-stop-files", &[place.clone()]);
    let _stop = StopAll(&w);
    let id = w.start("wanderer", None, None, json!([read("src/a.txt"), read("src/expected.txt"), { "on_resume": [{ "sleep_ms": FOR_EVER_MS }] }, { "sleep_ms": FOR_EVER_MS }]));
    found_in_the_record(&w, &id, 2);
    let (said, _) = orc(&w, "stop_runner", json!({ "session": id }));
    let again = said["taken_up_as"].as_str().unwrap_or_else(|| panic!("{said}")).to_string();
    // The session taken up works on, and is stopped too: a plain stop, and it is not taken up again.
    let (said, _) = orc(&w, "stop_runner", json!({ "session": again }));
    assert!(said["stopped"] == true && said["taken_up_as"].is_null(), "{said}");
    let (said, _) = orc(&w, "wait_for", json!({ "session": id }));
    assert_eq!(said["session"], again.as_str(), "{said}");
    says_no_report(&said, &json!({ "searches": [], "pages_read": [], "files_read": ["src/a.txt", "src/expected.txt"] }), &json!({ "searches": 0, "pages_read": 0, "files_read": 2 }));
    says_it_was_taken_up_and_handed_in_none(&said);
    assert_eq!(taken_up_from(&w, &id).len(), 1);
    assert!(taken_up_from(&w, &again).is_empty());
    assert!(record_cards(&w).is_empty(), "{:?}", record_cards(&w));
    drop(_stop);
    let _ = std::fs::remove_dir_all(&place);
}

// shows: dispatcher:ends-a-runner
#[test]
fn where_the_take_up_is_not_settled_within_the_bound_the_stop_comes_back_with_what_is_known_and_says_it_is_still_being_settled() {
    // The bound is nought, so the stop does not wait at all: the session cannot have closed by the time the stop's
    // reply is made, so the take-up cannot have settled in time.
    let w = world_on_machine("research-stop-bound", json!({ names::INTERNET: true, research::STOP_WAIT_MS: 0 }), &[]);
    let _stop = StopAll(&w);
    let on_resume = json!({ "on_resume": [report(what_it_has())] });
    let (_step, far) = sifted(&w, vec![on_resume], json!([report(json!({ "outcome": "done", "report": what_it_has(), "taken_out": [] }))]));
    let began = Instant::now();
    let (said, refused) = orc(&w, "stop_runner", json!({ "session": far }));
    assert!(began.elapsed() < Duration::from_secs(20), "the stop came back within its bound");
    assert!(!refused && said["stopped"] == true, "{said}");
    // What is known: the stop, and the record's list so far, and the words that the take-up is still being settled.
    assert!(said["taken_up_as"].is_null(), "{said}");
    assert!(said["still_being_settled"].as_str().is_some_and(|t| t.contains("still being settled")), "{said}");
    assert_eq!(said["found"], far_found(), "{said}");
    assert_eq!(said["counts"], far_counts(), "{said}");
    // The take-up goes on, and the Orc's wait follows the stopped session to the session taken up.
    let (said, refused) = orc(&w, "wait_for", json!({ "session": far }));
    assert!(!refused, "{said}");
    assert_eq!(said["taken_up_from"], far.as_str(), "{said}");
    assert_eq!(taken_up_from(&w, &far).len(), 1);
}

// shows: dispatcher:ends-a-runner
#[test]
fn a_stop_of_a_runner_whose_card_does_not_say_the_limit_holds_is_a_plain_stop() {
    let w = world("research-stop-plain");
    let _stop = StopAll(&w);
    let id = w.start("reporter", None, None, json!([{ "sleep_ms": FOR_EVER_MS }]));
    let (said, refused) = orc(&w, "stop_runner", json!({ "session": id }));
    assert!(!refused && said["stopped"] == true, "{said}");
    assert!(said["taken_up_as"].is_null(), "{said}");
    let (said, _) = orc(&w, "wait_for", json!({ "session": id }));
    assert_eq!(said["cause"], "the user said stop", "{said}");
    assert!(said["no_report"].is_null(), "{said}");
    assert!(taken_up_from(&w, &id).is_empty());
}
