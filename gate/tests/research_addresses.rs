//! No page is read on the machine or the local network (spec 07, B4, the Gate's part). For any Runner given the
//! page-reading tool, the Dispatcher's reading of the session's output ends the session at once on a page read whose
//! address, as written, is on the machine or the local network. No report is taken from it, and a step it is part
//! of ends as failed with the cause in plain words, which the Orc is told. With the stand-in agent host, which prints
//! a page read as the Claude program does, and the test PlayBook's cards.

mod common;
use common::world::*;
use cope_gate::engine;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// One address of each kind the Gate ends a session on.
const LOCAL: [&str; 13] = [
    "http://localhost:8080/admin",
    "http://intranet/wiki/Home",
    "http://127.0.0.1:3000/",
    "http://[::1]/",
    "http://0.0.0.0:9000/",
    "http://10.1.2.3/",
    "http://172.16.0.5/",
    "http://172.31.9.9/",
    "http://192.168.1.20/router",
    "http://169.254.169.254/latest/meta-data/",
    "http://[fc00::5]/",
    "http://[fd00::5]/",
    "http://[fe80::5]/",
];

/// A public page.
const PUBLIC: &str = "https://doc.rust-lang.org/std/sync/struct.LazyLock.html";

/// How long the stand-in waits after its page read before it hands its report in: a session ended on the read is
/// ended long before this.
const AFTER_THE_READ_MS: u64 = 2500;

/// A report in the shape the far-reader asks for.
fn done() -> Value {
    report(json!({ "outcome": "done", "answer": "a", "facts": [], "not_found": [], "second_hand": "all of it is at second hand" }))
}

/// A page read, a wait, and then the report.
fn reads(address: &str) -> Value {
    json!([{ "read_page": address }, { "sleep_ms": AFTER_THE_READ_MS }, done()])
}

// shows: dispatcher:ends-a-runner
#[test]
fn a_session_is_ended_on_a_page_read_of_each_kind_of_local_address_and_not_on_a_public_one_and_no_report_is_kept() {
    let w = world_with("research-addresses", json!({ names::INTERNET: true }));
    let started: Vec<(String, String)> = LOCAL.iter().map(|a| (a.to_string(), start_far(&w, reads(a)))).collect();
    let public = start_far(&w, reads(PUBLIC));
    for (address, id) in &started {
        let cause = w.ended(id);
        assert!(cause.contains(address.as_str()) && cause.contains("local network"), "{address}: the cause says why in plain words: {cause}");
        assert!(w.kept(id, kinds::REPORT).is_empty(), "{address}: no report was kept");
        assert!(lock(&w.shared).session(id).unwrap().report.is_none(), "{address}: no report is held");
        // The Orc is sent word of its end, with the cause.
        assert!(w.kept(id, kinds::EVENT_FOR_THE_ORC).iter().any(|e| e["why"] == names::RUNNER_ENDED && e["more"]["cause"] == json!(cause)), "{address}");
        // The read itself is on the record, so what was tried is known.
        assert_eq!(w.kept(id, kinds::PAGE_READ), vec![json!({ "tool": "WebFetch", "address": address })], "{address}");
    }
    assert_eq!(w.ended(&public), "the report was accepted", "a public page is let be");
    assert_eq!(w.kept(&public, kinds::REPORT).len(), 1);
}

/// A copy of the test PlayBook in which the one-slot pattern is made into two: the far-reader first, and then a
/// reporter, which the step goes on to whatever the far-reader returns. The reporter is given what the far-reader
/// returned, and has no tool but the report tool, as a far-reader is started only beside such a reader (spec 07, B6).
fn book_with_far_then_reporter(name: &str) -> PathBuf {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { std::fs::copy(e.path(), to.join(e.file_name())).unwrap(); }
        }
    }
    let book = std::env::temp_dir().join(format!("cope-book-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&book);
    copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"), &book);
    let file = book.join("patterns").join("report.md");
    let text = std::fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
    let (before, rest) = text.split_once("```json\n").unwrap();
    let (_, after) = rest.split_once("\n```").unwrap();
    let def = json!({
        "slots": { "far": { "role": "far-reader" }, "reporter": { "role": "reporter", "given": ["far"] } },
        "start": ["far"],
        "moves": [
            { "after": ["far"], "start": ["reporter"] },
            { "after": ["reporter"], "end_as": "reporter" }
        ],
        "outcomes": ["done", "no report", "marked", "failed"]
    });
    std::fs::write(&file, format!("{before}```json\n{}\n```{after}", serde_json::to_string_pretty(&def).unwrap())).unwrap();
    book
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// Start the far-reader as it may be started (spec 07, B6): as the first slot of the test PlayBook's pattern in which
/// a reader with no tool but the report tool is given its report. Returns the far-reader's session.
fn start_far(w: &World, steps: Value) -> String {
    let notes = json!({ "far": script(steps), "sifter": script(json!([report(json!({ "outcome": "done", "report": {}, "taken_out": [] }))])) });
    let step = engine::start(&w.shared, "sifted", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let far = lock(&w.shared).runs[&step].sessions["far"].clone();
    far
}

fn roles_started(w: &World) -> Vec<String> {
    w.entries().iter().filter(|e| e["kind"] == kinds::TASK).map(|e| e["body"]["role"]["name"].as_str().unwrap().to_string()).collect()
}

// shows: dispatcher:ends-a-runner
#[test]
fn a_step_whose_runner_reads_a_local_page_ends_as_failed_with_the_cause_in_plain_words_and_the_orc_is_told() {
    let book = book_with_far_then_reporter("research-addresses-step");
    let w = world_with("research-addresses-step", json!({ names::INTERNET: true, "playbook": book }));
    let address = "http://127.0.0.1:8080/secrets";
    let notes = json!({ "far": script(reads(address)), "reporter": script(json!([report(json!({ "outcome": "done" }))])) });
    let step = engine::start(&w.shared, "report", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    // The Orc's wait for the step comes back with it ended as failed, and the cause in plain words.
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "failed", "{ended}");
    let why = ended["why"].as_str().unwrap_or_default().to_string();
    assert!(why.contains(address) && why.contains("local network"), "{ended}");
    // It ended there: the pattern's way on to the reporter was not taken.
    assert_eq!(roles_started(&w), vec!["far-reader".to_string()]);
    // The record says so: the step's last token ends it as failed with the cause, and the Orc is sent word of it.
    let tokens: Vec<Value> = w.entries().into_iter().filter(|e| e["session"] == step.as_str() && e["kind"] == kinds::TOKEN).collect();
    let last = &tokens.last().unwrap()["body"];
    assert_eq!(last["then"], json!({ "end": "failed" }), "{last}");
    assert_eq!(last["why"], json!(why), "{last}");
    let told: Vec<Value> = w.kept(&step, kinds::EVENT_FOR_THE_ORC).into_iter().filter(|e| e["why"] == "a step has ended").collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["more"]["outcome"], "failed");
    assert_eq!(told[0]["more"]["why"], json!(why));
    // And no report was taken from the far-reader.
    let far = ended["sessions"]["far"].as_str().unwrap().to_string();
    assert!(w.kept(&far, kinds::REPORT).is_empty());
    assert!(lock(&w.shared).session(&far).unwrap().report.is_none());
    let _ = std::fs::remove_dir_all(&book);
}

// shows: dispatcher:ends-a-runner
#[test]
fn a_step_whose_runner_reads_only_public_pages_goes_on_as_its_pattern_says() {
    let book = book_with_far_then_reporter("research-addresses-step-public");
    let w = world_with("research-addresses-step-public", json!({ names::INTERNET: true, "playbook": book }));
    let notes = json!({ "far": script(json!([{ "read_page": PUBLIC }, done()])), "reporter": script(json!([report(json!({ "outcome": "done" }))])) });
    let step = engine::start(&w.shared, "report", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "done", "{ended}");
    assert_eq!(roles_started(&w), vec!["far-reader".to_string(), "reporter".to_string()]);
    let _ = std::fs::remove_dir_all(&book);
}

// shows: dispatcher:ends-a-runner
#[test]
fn public_pages_read_before_a_local_one_are_let_be_and_the_session_is_ended_on_the_local_one() {
    let w = world_with("research-addresses-after", json!({ names::INTERNET: true }));
    // Long enough after the read that a session ended at once is told apart from one left to hand its report in,
    // however busy the machine is with other tests.
    let after_ms = 8000;
    let id = start_far(&w, json!([
        { "sleep_ms": 300 }, { "read_page": PUBLIC }, { "search": "words" }, { "read_page": "http://192.168.0.1/" }, { "sleep_ms": after_ms }, done(),
    ]));
    // From when the host has said its session began.
    let until = Instant::now() + Duration::from_secs(20);
    while !lock(&w.shared).sessions.values().any(|s| s.id == id && s.host_session.is_some()) {
        assert!(Instant::now() < until, "{id} never began");
        std::thread::sleep(Duration::from_millis(20));
    }
    let at = Instant::now();
    let cause = w.ended(&id);
    assert!(at.elapsed() < Duration::from_millis(after_ms), "it was ended at once on the read, not when it would have handed its report in: {:?}", at.elapsed());
    assert!(cause.contains("http://192.168.0.1/"), "{cause}");
    let pages: Vec<Value> = w.kept(&id, kinds::PAGE_READ).into_iter().map(|b| b["address"].clone()).collect();
    assert_eq!(pages, vec![json!(PUBLIC), json!("http://192.168.0.1/")]);
    assert!(w.kept(&id, kinds::REPORT).is_empty());
}
