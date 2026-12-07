//! Every command a Runner runs has a time limit (spec 07, A5, the limit). Every command a Runner asks the Gate to run
//! has a limit: a setting of the project, 10 minutes where the setting is absent. At the limit the Gate ends that
//! command and everything it started, and answers the Runner 'ran past its limit' with whatever the command had
//! printed; the Runner's session stays open and it goes on. A line 'for the Retro' goes on the work's record, as in
//! A4. A Runner itself gets no time limit here and nothing ends one.
//!
//! The command is the stand-in program, named by its whole path, told to print, start a child, and wait for ever.
//! The limit is set to a few seconds.

mod common;
use common::world::*;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The stand-in program the tests copy under a name of their own.
const STANDIN: &str = env!("CARGO_BIN_EXE_standin-program");

/// The words the Runner is answered with at the limit, as the spec gives them.
const WORDS: &str = "ran past its limit";

/// What the command prints before it waits for ever.
const PRINTED: &str = "printed before the wait\n";
const PRINTED_ON_ERRORS: &str = "a warning before the wait\n";

/// The limit the tests set, in seconds.
const LIMIT: u64 = 3;

/// A folder holding a copy of the stand-in program, under the system's temp folder. When dropped it tells any
/// stand-in still waiting there to end, and is taken away.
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

/// A copy of the stand-in named 'hangs', which for the arguments `ARGS` prints, starts a child, and waits for ever.
fn hangs(name: &str) -> Place {
    let at = std::env::temp_dir().join(format!("cope-command-limit {name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    let program = at.join(format!("hangs{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(STANDIN, &program).unwrap();
    let answers = json!([
        { "begin": ["--hang"], "answers": [{ "stdout": PRINTED, "stderr": PRINTED_ON_ERRORS, "code": 0, "starts_a_child": true, "waits_for_ever": true }] },
        { "begin": ["--quick"], "answers": [{ "stdout": "done at once\n", "code": 0 }] },
        { "begin": ["--leave"], "answers": [{ "stdout": PRINTED, "code": 0, "starts_a_child": true }] },
    ]);
    std::fs::write(at.join("hangs.answers"), answers.to_string()).unwrap();
    Place { at, program }
}

/// The arguments the command that waits for ever is given.
const ARGS: [&str; 2] = ["--hang", "two words"];

/// A ticket whose one check is the stand-in with `args`, built by a builder that writes one file, and a checker in
/// its worktree that runs that check, then reads a file, then hands in its report. Returns the ticket and the checker.
fn checked(w: &World, program: &str, args: &[&str]) -> (String, String, String) {
    let t = w.ticket(program, args);
    let (builder, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    let (checker, cause) = w.run("checker", Some(&t), Some(&builder), json!([{ "call": "run", "args": { "program": program, "args": args } }, read("src/made.txt"), report(json!({ "outcome": "ran" }))]));
    (t, checker, cause)
}

/// What the record holds as the result of the one command a session asked for.
fn result_of_its_run(w: &World, session: &str) -> Value {
    let entries = w.entries();
    let call = entries.iter().find(|e| e["session"] == session && e["kind"] == kinds::CALL && e["body"]["tool"] == "run").unwrap()["n"].clone();
    entries.iter().find(|e| e["session"] == session && e["kind"] == kinds::RESULT && e["body"]["of"] == call).unwrap_or_else(|| panic!("no result of the run")).clone()
}

/// The number last written in one of the stand-in's marks that it is still there.
fn mark(place: &Place, file: &str) -> Option<u64> {
    std::fs::read_to_string(place.at.join(file)).ok().and_then(|t| t.trim().parse().ok())
}

/// Whether the mark has stopped moving on, over a while far longer than the stand-in takes between two marks.
fn has_stopped(place: &Place, file: &str) -> bool {
    let before = mark(place, file);
    std::thread::sleep(Duration::from_millis(800));
    before.is_some() && mark(place, file) == before
}

// shows: tool-runner:runs-it
#[test]
fn at_the_limit_the_command_and_the_child_it_started_are_both_ended() {
    let place = hangs("both-ended");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("command-limit-both", json!({ "command_limit_secs": LIMIT }));
    let started = Instant::now();
    let (_, _, cause) = checked(&w, &program, &ARGS);
    assert_eq!(cause, "the report was accepted");
    assert!(started.elapsed() < Duration::from_secs(60), "the command did not hold the Runner for ever");
    // Both were there: each kept its mark more than once.
    assert!(mark(&place, "hangs.alive").is_some_and(|n| n > 1), "the command waited");
    assert!(mark(&place, "hangs.child.alive").is_some_and(|n| n > 1), "the child it started waited");
    assert!(has_stopped(&place, "hangs.alive"), "the command was ended");
    assert!(has_stopped(&place, "hangs.child.alive"), "the child it started was ended too");
}

// shows: tool-runner:captures-raw-result
#[test]
fn the_answer_says_it_ran_past_its_limit_and_holds_what_it_had_printed() {
    let place = hangs("answer");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("command-limit-answer", json!({ "command_limit_secs": LIMIT }));
    let started = Instant::now();
    let (_, checker, _) = checked(&w, &program, &ARGS);
    let result = result_of_its_run(&w, &checker);
    let body = &result["body"];
    assert_eq!(body["ending"], WORDS, "{body}");
    let text = body.to_string();
    assert!(text.contains(WORDS), "{body}");
    let printed = body["printed"].as_str().unwrap_or_else(|| panic!("{body}"));
    assert!(printed.contains(PRINTED.trim_end()) && printed.contains(PRINTED_ON_ERRORS.trim_end()), "what it had printed is in the answer: {printed}");
    assert_ne!(body["exit_code"], 0, "a command ended at its limit did not end clean: {body}");
    assert_ne!(body["ending"], cope_gate::names::COULD_NOT_START);
    assert_eq!(body["limit_secs"], LIMIT, "{body}");
    // It was ended at the limit: not before, and not long after.
    assert!(started.elapsed() >= Duration::from_secs(LIMIT));
}

// shows: dispatcher:ends-a-runner
#[test]
fn the_runners_session_stays_open_after_the_answer_and_it_goes_on() {
    let place = hangs("goes-on");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("command-limit-goes-on", json!({ "command_limit_secs": LIMIT }));
    let (_, checker, cause) = checked(&w, &program, &ARGS);
    let run = result_of_its_run(&w, &checker)["n"].as_u64().unwrap();
    // After the answer its next call was carried out, and it ended on its own report, not stopped.
    let entries = w.entries();
    let next = entries.iter().find(|e| e["session"] == checker.as_str() && e["kind"] == kinds::CALL && e["n"].as_u64() > Some(run) && e["body"]["tool"] == "read").expect("it made its next call");
    let read = entries.iter().find(|e| e["session"] == checker.as_str() && e["kind"] == kinds::RESULT && e["body"]["of"] == next["n"]).expect("its next call was carried out");
    assert!(read["body"].to_string().contains("made"), "{read}");
    assert!(!entries.iter().any(|e| e["session"] == checker.as_str() && e["kind"] == kinds::REFUSAL), "nothing it asked after was refused");
    assert_eq!(cause, "the report was accepted", "its session went on to its report");
}

// shows: ledger:keeps-every-entry
#[test]
fn a_line_for_the_retro_goes_on_the_works_record() {
    let place = hangs("retro");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("command-limit-retro", json!({ "command_limit_secs": LIMIT }));
    let (t, checker, _) = checked(&w, &program, &ARGS);
    let run = result_of_its_run(&w, &checker);
    let lines: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == kinds::FOR_THE_RETRO).collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["session"], checker.as_str(), "it is on the record of the work it happened in");
    let body = &lines[0]["body"];
    assert_eq!(body["ticket"], t.as_str());
    assert_eq!(body["check"], json!({ "program": program, "args": ARGS }));
    assert_eq!(body["of"], run["body"]["of"], "it names the call");
    assert!(body["cause"].as_str().unwrap().contains(WORDS), "{body}");
    let line = body["line"].as_str().unwrap();
    assert!(line.starts_with("for the Retro"), "{line}");
    assert!(line.contains(WORDS) && line.contains(&program) && line.contains("two words"), "the line names the command and what came of it: {line}");
}

// shows: tool-runner:runs-it
#[test]
fn a_command_that_ends_within_the_limit_is_answered_as_before_with_no_line() {
    let place = hangs("within");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("command-limit-within", json!({ "command_limit_secs": LIMIT }));
    let (_, checker, cause) = checked(&w, &program, &["--quick"]);
    assert_eq!(cause, "the report was accepted");
    let body = result_of_its_run(&w, &checker)["body"].clone();
    assert_eq!(body["exit_code"], 0, "{body}");
    assert!(!body.to_string().contains(WORDS), "{body}");
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::FOR_THE_RETRO));
}

// shows: dispatcher:ends-a-runner
#[test]
fn a_runner_itself_has_no_limit_and_is_not_ended_for_living_longer_than_the_command_limit() {
    let place = hangs("runner");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("command-limit-runner", json!({ "command_limit_secs": 1 }));
    let t = w.ticket(&program, &["--quick"]);
    // It runs a command, then lives on well past the command limit, then goes on.
    let steps = json!([{ "call": "run", "args": { "program": program, "args": ["--quick"] } }, { "sleep_ms": 3500 }, write("src/made.txt", "made
"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]);
    let (id, cause) = w.run("builder", Some(&t), None, steps);
    assert_eq!(cause, "the report was accepted", "{id} went on to its report");
    assert_eq!(result_of_its_run(&w, &id)["body"]["exit_code"], 0);
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::FOR_THE_RETRO));
}

/// One day, the ceiling of every command's limit, as the ticket gives it: 86,400 seconds.
const ONE_DAY: Duration = Duration::from_secs(86_400);

// shows: tool-runner:runs-it
#[test]
fn a_wait_given_a_limit_too_large_to_add_to_now_still_returns_with_the_commands_result() {
    let place = hangs("no-ceiling");
    // Started straight, with nothing of this machine's own passed to it.
    let child = std::process::Command::new(&place.program).arg("--quick").env_clear().stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    let started = Instant::now();
    let (out, past) = cope_gate::command::wait_within(child, Duration::MAX).unwrap();
    assert!(started.elapsed() < Duration::from_secs(60), "it returned as the command ended");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "done at once\n");
    assert!(!past, "it did not run past its limit");
}

// shows: tool-runner:runs-it
#[test]
fn a_settings_file_holding_a_huge_command_limit_gives_a_limit_of_one_day() {
    // A settings file of a made-up project, holding the largest whole number there is, read as the Gate reads it.
    let at = std::env::temp_dir().join(format!("cope-command-limit huge-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(at.join(".cope")).unwrap();
    std::fs::write(at.join(".cope").join("settings.json"), format!("{{ \"command_limit_secs\": {} }}\n", u64::MAX)).unwrap();
    let settings: Value = serde_json::from_str(&std::fs::read_to_string(at.join(".cope").join("settings.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&at);
    assert_eq!(settings["command_limit_secs"], u64::MAX, "the file holds it as written");
    assert_eq!(cope_gate::command::limit(&settings), ONE_DAY);
    assert_eq!(cope_gate::command::limit(&json!({ "command_limit_secs": 86_401 })), ONE_DAY);
    // A limit within the ceiling is the setting as it is.
    assert_eq!(cope_gate::command::limit(&json!({ "command_limit_secs": 86_400 })), ONE_DAY);
}

// shows: tool-runner:runs-it
#[test]
fn a_command_that_ends_and_leaves_a_child_holding_its_output_is_answered_soon_after_the_limit_and_the_next_command_runs() {
    use cope_gate::tracker::Tickets;
    let place = hangs("leaves");
    let program = place.program.to_string_lossy().into_owned();
    let w = world_with("command-limit-leaves", json!({ "command_limit_secs": LIMIT }));
    // A ticket with two checks: one that ends at once and leaves a child holding its output, and one that is quick.
    let t = w.store.create("T", "what T delivers", &json!({ "checks": [{ "program": program, "args": ["--leave"] }, { "program": program, "args": ["--quick"] }], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[t.clone()]).unwrap();
    let (builder, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    let steps = json!([{ "call": "run", "args": { "program": program, "args": ["--leave"] } }, { "call": "run", "args": { "program": program, "args": ["--quick"] } }, report(json!({ "outcome": "ran" }))]);
    let started = Instant::now();
    let checker = w.start("checker", Some(&t), Some(&builder), steps);
    let cause = w.ended(&checker);
    let took = started.elapsed();
    assert_eq!(cause, "the report was accepted");
    assert!(took >= Duration::from_secs(LIMIT), "it was answered at the limit, not before: {took:?}");
    assert!(took < Duration::from_secs(LIMIT + 10), "it was answered soon after the limit: {took:?}");

    let entries = w.entries();
    let runs: Vec<&Value> = entries.iter().filter(|e| e["session"] == checker.as_str() && e["kind"] == kinds::CALL && e["body"]["tool"] == "run").collect();
    assert_eq!(runs.len(), 2);
    let result_of = |call: &Value| entries.iter().find(|e| e["session"] == checker.as_str() && e["kind"] == kinds::RESULT && e["body"]["of"] == call["n"]).unwrap_or_else(|| panic!("no result of {call}"))["body"].clone();
    let first = result_of(runs[0]);
    assert_eq!(first["ending"], WORDS, "{first}");
    assert!(first["printed"].as_str().is_some_and(|p| p.contains(PRINTED.trim_end())), "what was read so far is in the answer: {first}");
    // The Runner's next command is not refused: it is carried out and ends clean.
    let second = result_of(runs[1]);
    assert_eq!(second["exit_code"], 0, "{second}");
    assert!(!second.to_string().contains("still running"), "{second}");
    let lines: Vec<Value> = entries.iter().filter(|e| e["kind"] == kinds::FOR_THE_RETRO).cloned().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0]["body"]["line"].as_str().unwrap().contains(WORDS));
    assert!(mark(&place, "hangs.child.alive").is_some_and(|n| n > 1), "the child was started and waited");
    // Everything it started is ended at its limit, the child whose parent had already ended among them.
    assert!(has_stopped(&place, "hangs.child.alive"), "the child left holding the output was ended");
    // A command that ran past its limit never reads as passed, whatever its own program ended with.
    assert_ne!(first["exit_code"], 0, "{first}");
    assert!(first["exit_code"].is_i64(), "it reads as failed with a code, as a failed check does: {first}");
}
