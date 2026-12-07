//! The overrun watcher reads only the index (spec 08, R6 and R7). While a Runner's granted command is running, the
//! watcher ticks once a second and works out what is usual from the Ledger's index views: it reads no byte of any
//! part or side file. What it notes is as before (R10): an 'over what is usual' entry, then an event for the Orc
//! holding the same body, whose why adds the sentence '<command> has been running for <N> seconds; what is usual
//! is <M> seconds'.
//!
//! The command is the stand-in program, named by its whole path, told to wait for ever. The command limit is a few
//! seconds, so the command ends by itself. The count of bytes read is the process's, so the tests here take turns.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::ledger;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

const STANDIN: &str = env!("CARGO_BIN_EXE_standin-program");

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// How long the command is allowed to run, in seconds.
const LIMIT: u64 = 7;

struct Place {
    at: PathBuf,
    program: PathBuf,
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::write(self.at.join("hangs.end"), "");
        std::thread::sleep(Duration::from_millis(400));
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// A copy of the stand-in named 'hangs', which for `--hang` prints and waits for ever.
fn hangs(name: &str) -> Place {
    let at = std::env::temp_dir().join(format!("cope-overrun-reads {name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    let program = at.join(format!("hangs{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(STANDIN, &program).unwrap();
    let answers = json!([{ "begin": ["--hang"], "answers": [{ "stdout": "waiting\n", "code": 0, "waits_for_ever": true }] }]);
    std::fs::write(at.join("hangs.answers"), answers.to_string()).unwrap();
    Place { at, program }
}

/// `count` earlier runs of the command, each a run call and its result, put on the record through the Ledger.
fn earlier_runs(w: &World, program: &str, count: u64) {
    let mut g = lock(&w.shared);
    for _ in 0..count {
        let call = g.ledger.add("earlier", kinds::CALL, json!({ "tool": "run", "args": { "program": program, "args": ["--hang"] } })).unwrap();
        g.ledger.add("earlier", kinds::RESULT, json!({ "exit_code": 0, "of": call })).unwrap();
    }
}

/// A builder that has handed in, and a checker, started and left running, whose one check is the command.
fn start_checker(w: &World, program: &str) -> String {
    let t = w.ticket(program, &["--hang"]);
    let (builder, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    w.start("checker", Some(&t), Some(&builder), json!([{ "call": "run", "args": { "program": program, "args": ["--hang"] } }, report(json!({ "outcome": "ran" }))]))
}

fn kept(w: &World, kind: &str) -> Vec<Value> {
    lock(&w.shared).ledger.select_entries(&ledger::Query::all().kind(kind))
}

fn running(w: &World) -> bool {
    lock(&w.shared).sessions.values().any(|s| s.running.is_some() && s.running_since.is_some())
}

fn wait_until(what: &str, secs: u64, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !done() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

// shows: ledger:keeps-every-entry
#[test]
fn while_a_command_runs_and_the_watcher_ticks_no_byte_of_the_record_is_read() {
    let _t = turn();
    let place = hangs("reads");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("overrun-reads", json!({ "command_limit_secs": LIMIT }));
    earlier_runs(&w, &program, 20);
    cope_gate::overrun::watch(&w.shared);
    let checker = start_checker(&w, &program);
    wait_until("the command did not start", 30, || running(&w));
    // From here to the end of the sampling nothing else of the test reads the record.
    ledger::reset_read_count();
    let began = Instant::now();
    // The command has run past its usual time of next to nothing, so the first tick notes it; several ticks follow.
    wait_until("the command was not noted", 4, || !kept_views(&w).is_empty());
    std::thread::sleep(Duration::from_millis(3500));
    assert!(running(&w), "the command was still running over those ticks");
    assert!(began.elapsed() < Duration::from_secs(LIMIT), "the ticks were counted while the command ran");
    assert_eq!(ledger::bytes_read(), 0, "the watcher read part of the record");
    assert_eq!(ledger::largest_read(), 0);
    assert_eq!(w.ended(&checker), "the report was accepted");
}

fn kept_views(w: &World) -> Vec<Value> {
    lock(&w.shared).ledger.select_views(&ledger::Query::all().kind(kinds::OVER_WHAT_IS_USUAL))
}

// shows: ledger:keeps-every-entry
#[test]
fn with_20_earlier_runs_a_command_over_its_usual_time_is_noted_once_and_the_note_is_written_twice() {
    let _t = turn();
    let place = hangs("noted");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("overrun-noted", json!({ "command_limit_secs": 5 }));
    earlier_runs(&w, &program, 20);
    cope_gate::overrun::watch(&w.shared);
    let checker = start_checker(&w, &program);
    wait_until("the command was not noted", 30, || !kept_views(&w).is_empty());
    assert_eq!(w.ended(&checker), "the report was accepted");
    // The command ran for several ticks after it was noted, and was not noted again.
    let over = kept(&w, kinds::OVER_WHAT_IS_USUAL);
    assert_eq!(over.len(), 1, "{over:?}");
    assert_eq!(over[0]["body"]["program"], program.as_str());
    assert_eq!(over[0]["body"]["args"], json!(["--hang"]));
    // First the 'over what is usual' entry, then the event for the Orc with the same body.
    // The Orc is told of other things too (a Runner ended); only the notes of a command running long are looked at.
    let events: Vec<Value> = kept(&w, kinds::EVENT_FOR_THE_ORC).into_iter().filter(|e| e["body"]["why"].as_str().is_some_and(|w| w.contains("has been running for"))).collect();
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(over[0]["n"].as_u64() < events[0]["n"].as_u64());
    assert_eq!(events[0]["body"]["more"], over[0]["body"]);
    let why = events[0]["body"]["why"].as_str().unwrap();
    let was = format!("{program} --hang has been running for ");
    let rest = why.strip_prefix(was.as_str()).unwrap_or_else(|| panic!("{why}"));
    let (seconds, usual) = rest.split_once(" seconds; what is usual is ").unwrap_or_else(|| panic!("{why}"));
    let usual = usual.strip_suffix(" seconds").unwrap_or_else(|| panic!("{why}"));
    assert_eq!(seconds.parse::<f64>().unwrap(), over[0]["body"]["time"].as_f64().unwrap(), "{why}");
    assert_eq!(usual.parse::<f64>().unwrap(), over[0]["body"]["usual"].as_f64().unwrap(), "{why}");
}
