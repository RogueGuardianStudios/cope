//! A check may name a longer limit (spec 07, A5, the rest). A check of a ticket may name a longer limit for itself:
//! the plan's proposing keeps it with the check, the grant made from the check carries it, and the Gate lets that
//! check run past the setting up to its own limit. A check that ran past its limit is an ordinary failed check and
//! goes to a fix round.
//!
//! The check is the stand-in program, named by its whole path. The setting is a few seconds, and the check's own
//! limit a few seconds more.

mod common;
use common::world::*;
use cope_gate::engine;
use cope_gate::names::{kinds, states, RAN_PAST_ITS_LIMIT};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const STANDIN: &str = env!("CARGO_BIN_EXE_standin-program");

/// The project's setting for every command, in seconds.
const SETTING: u64 = 2;

/// The longer limit the check names for itself, in seconds.
const ITS_OWN: u64 = 5;

/// The key of a check that names its own limit, in seconds.
const KEY: &str = "limit_secs";

/// A folder holding a copy of the stand-in named 'slow', with the answers given. When dropped it tells any stand-in
/// still waiting there to end, and is taken away.
struct Place {
    at: PathBuf,
    program: String,
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::write(self.at.join("slow.end"), "");
        std::thread::sleep(Duration::from_millis(400));
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn slow(name: &str, answers: Value) -> Place {
    let at = std::env::temp_dir().join(format!("cope-check-longer-limit {name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    let program = at.join(format!("slow{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(STANDIN, &program).unwrap();
    std::fs::write(at.join("slow.answers"), answers.to_string()).unwrap();
    Place { at, program: program.to_string_lossy().into_owned() }
}

/// A ticket, approved and ready, whose one check is `program` with `args` and names its own limit.
fn ticket_with_its_own_limit(w: &World, program: &str, args: &[&str], secs: u64) -> String {
    let t = w.store.create("T", "what T delivers", &json!({ "checks": [{ "program": program, "args": args, KEY: secs }], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[t.clone()]).unwrap();
    t
}

/// A builder that writes one file, then a checker in its worktree that runs the check. Returns the checker.
fn checked(w: &World, t: &str, program: &str, args: &[&str]) -> String {
    let (builder, cause) = w.run("builder", Some(t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    let checker = w.start("checker", Some(t), Some(&builder), json!([{ "call": "run", "args": { "program": program, "args": args } }, report(json!({ "outcome": "ran" }))]));
    // Longer than the world's own wait, since the check is let run past the setting.
    let end = Instant::now() + Duration::from_secs(60);
    while !cope_gate::gate::lock(&w.shared).session(&checker).unwrap().closed {
        assert!(Instant::now() < end, "{checker} did not end");
        std::thread::sleep(Duration::from_millis(100));
    }
    checker
}

/// What the record holds as the result of each command a session asked for, in order.
fn results_of_its_runs(w: &World, session: &str) -> Vec<Value> {
    let entries = w.entries();
    let calls: Vec<Value> = entries.iter().filter(|e| e["session"] == session && e["kind"] == kinds::CALL && e["body"]["tool"] == "run").map(|e| e["n"].clone()).collect();
    calls.iter().map(|n| entries.iter().find(|e| e["session"] == session && e["kind"] == kinds::RESULT && e["body"]["of"] == *n).unwrap_or_else(|| panic!("no result of call {n}"))["body"].clone()).collect()
}

/// The grants a session's task was recorded with as it started.
fn grants_of(w: &World, session: &str) -> Vec<Value> {
    w.kept(session, kinds::TASK)[0]["grants"].as_array().cloned().unwrap_or_default()
}

// shows: tool-runner:runs-it
#[test]
fn a_check_naming_a_longer_limit_is_let_run_past_the_setting() {
    // It takes longer than the setting, and less than its own limit, and then ends clean.
    let place = slow("past-the-setting", json!([{ "begin": ["--slow"], "answers": [{ "stdout": "done slowly\n", "code": 0, "wait_ms": (SETTING + 2) * 1000 }] }]));
    let w = world_with("check-longer-limit-past", json!({ "command_limit_secs": SETTING }));
    let t = ticket_with_its_own_limit(&w, &place.program, &["--slow"], ITS_OWN);
    let started = Instant::now();
    let checker = checked(&w, &t, &place.program, &["--slow"]);
    assert!(started.elapsed() >= Duration::from_secs(SETTING + 2), "it ran past the setting");
    let ran = results_of_its_runs(&w, &checker);
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0]["exit_code"], 0, "it was let end of itself, and ended clean: {}", ran[0]);
    assert_ne!(ran[0]["ending"], RAN_PAST_ITS_LIMIT, "{}", ran[0]);
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::FOR_THE_RETRO), "nothing ran past its limit");
}

// shows: dispatcher:assembles-the-task
#[test]
fn the_grant_made_from_the_check_carries_its_own_limit() {
    let place = slow("grant", json!([{ "begin": ["--quick"], "answers": [{ "stdout": "done\n", "code": 0 }] }]));
    let w = world_with("check-longer-limit-grant", json!({ "command_limit_secs": SETTING, "grants": [{ "program": place.program, "args": ["--other"] }] }));
    let t = ticket_with_its_own_limit(&w, &place.program, &["--quick"], ITS_OWN);
    let checker = checked(&w, &t, &place.program, &["--quick"]);
    let grants = grants_of(&w, &checker);
    let from_the_check = grants.iter().find(|g| g["args"] == json!(["--quick"])).unwrap_or_else(|| panic!("{grants:?}"));
    assert_eq!(from_the_check[KEY], ITS_OWN, "{from_the_check}");
    // A grant from the settings names no limit of its own.
    let from_the_settings = grants.iter().find(|g| g["args"] == json!(["--other"])).unwrap_or_else(|| panic!("{grants:?}"));
    assert!(from_the_settings[KEY].is_null(), "{from_the_settings}");
}

// shows: dispatcher:assembles-the-task
#[test]
fn a_check_the_settings_also_grant_still_carries_its_own_limit() {
    // The same command granted by the settings with no limit, and named by the check with one.
    let place = slow("both", json!([{ "begin": ["--slow"], "answers": [{ "stdout": "done slowly\n", "code": 0, "wait_ms": (SETTING + 2) * 1000 }] }]));
    let w = world_with("check-longer-limit-both", json!({ "command_limit_secs": SETTING, "grants": [{ "program": place.program, "args": ["--slow"] }] }));
    let t = ticket_with_its_own_limit(&w, &place.program, &["--slow"], ITS_OWN);
    let checker = checked(&w, &t, &place.program, &["--slow"]);
    let grants: Vec<Value> = grants_of(&w, &checker).into_iter().filter(|g| g["args"] == json!(["--slow"])).collect();
    assert_eq!(grants.len(), 1, "one grant for the one command: {grants:?}");
    assert_eq!(grants[0][KEY], ITS_OWN, "{}", grants[0]);
    assert_eq!(results_of_its_runs(&w, &checker)[0]["exit_code"], 0, "it was let run past the setting");
}

// shows: tool-runner:captures-raw-result
#[test]
fn a_check_naming_a_longer_limit_is_ended_at_its_own_limit_and_not_before() {
    let place = slow("its-own", json!([{ "begin": ["--hang"], "answers": [{ "stdout": "printed before the wait\n", "code": 0, "waits_for_ever": true }] }]));
    let w = world_with("check-longer-limit-its-own", json!({ "command_limit_secs": SETTING }));
    let t = ticket_with_its_own_limit(&w, &place.program, &["--hang"], ITS_OWN);
    let started = Instant::now();
    let checker = checked(&w, &t, &place.program, &["--hang"]);
    let took = started.elapsed();
    assert!(took >= Duration::from_secs(ITS_OWN), "not ended at the setting: {took:?}");
    assert!(took < Duration::from_secs(ITS_OWN + 20), "ended at its own limit: {took:?}");
    let ran = results_of_its_runs(&w, &checker);
    assert_eq!(ran[0]["ending"], RAN_PAST_ITS_LIMIT, "{}", ran[0]);
    assert_eq!(ran[0][KEY], ITS_OWN, "the limit it ran past is its own: {}", ran[0]);
    assert_ne!(ran[0]["exit_code"], 0, "{}", ran[0]);
    let lines: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == kinds::FOR_THE_RETRO).collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0]["body"]["cause"].as_str().unwrap().contains(&format!("{ITS_OWN} seconds")), "{}", lines[0]);
}

// shows: tool-runner:runs-it
#[test]
fn a_check_naming_a_shorter_limit_than_the_setting_still_has_the_setting() {
    let place = slow("shorter", json!([{ "begin": ["--hang"], "answers": [{ "stdout": "", "code": 0, "waits_for_ever": true }] }]));
    let w = world_with("check-longer-limit-shorter", json!({ "command_limit_secs": SETTING + 1 }));
    let t = ticket_with_its_own_limit(&w, &place.program, &["--hang"], 1);
    let started = Instant::now();
    let checker = checked(&w, &t, &place.program, &["--hang"]);
    assert!(started.elapsed() >= Duration::from_secs(SETTING + 1), "it was not ended before the setting");
    let ran = results_of_its_runs(&w, &checker);
    assert_eq!(ran[0]["ending"], RAN_PAST_ITS_LIMIT, "{}", ran[0]);
    assert_eq!(ran[0][KEY], SETTING + 1, "{}", ran[0]);
}

/// The ceiling of a check's own limit, as the ticket gives it: one day, 86,400 seconds.
const ONE_DAY: u64 = 86_400;

/// The words a refusal of a limit past the ceiling must hold, so that it says the ceiling plainly.
fn says_the_ceiling(words: &str) -> bool {
    words.contains("one day") && words.contains("86400")
}

/// A world whose map holds one spec, `/spec.md`.
fn world_with_a_spec(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map" }));
    std::fs::create_dir_all(w.project.join("map")).unwrap();
    std::fs::write(w.project.join("map").join("spec.md"), "---\ntype: Spec\n---\n\n# Problem\n").unwrap();
    w
}

/// A slicer that hands in one ticket, whose one check is the stand-in host naming `secs` as its own limit; then the
/// plan's proposing of it. Gives what the proposing said.
fn proposed_with_its_own_limit(w: &World, slicer: &str, title: &str, secs: u64) -> Value {
    use cope_gate::gate::{lock, Session};
    use cope_gate::guard::Limits;
    let ticket = json!({ "title": title, "delivers": format!("what {title} delivers"), "paths": ["src/**"], "checks": [{ "program": HOST, "args": [], KEY: secs }], "blocked_by": [], "nodes": [] });
    let s = Session { report: Some(json!({ "outcome": "cut", "tickets": [ticket] })), closed: true, ..Session::new(slicer, "slicer", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }) };
    lock(&w.shared).sessions.insert(format!("secret-{slicer}"), s);
    cope_gate::plan::propose(&w.shared, slicer, "/spec.md").unwrap()
}

// shows: task:done-is-runnable-checks
#[test]
fn a_check_whose_own_limit_is_past_one_day_is_refused_at_proposing() {
    let w = world_with_a_spec("check-longer-limit-ceiling-proposing");
    let said = proposed_with_its_own_limit(&w, "slicer-huge", "Huge", u64::MAX);
    assert_eq!(said["proposed"], false, "{said}");
    let problems = said["checks_not_met"].to_string();
    assert!(says_the_ceiling(&problems), "the refusal says the ceiling: {said}");
    assert!(w.store.list().unwrap().is_empty(), "no ticket was written");
    // One second past the ceiling is refused too; the ceiling itself is kept with its check.
    let said = proposed_with_its_own_limit(&w, "slicer-past", "Past", ONE_DAY + 1);
    assert_eq!(said["proposed"], false, "{said}");
    assert!(says_the_ceiling(&said["checks_not_met"].to_string()), "{said}");
    let said = proposed_with_its_own_limit(&w, "slicer-day", "Day", ONE_DAY);
    assert_eq!(said["proposed"], true, "{said}");
    let kept = w.store.list().unwrap();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["checks"][0][KEY], ONE_DAY, "{}", kept[0]);
}

// shows: task:done-is-runnable-checks
#[test]
fn a_check_whose_own_limit_is_past_one_day_is_refused_at_changing_a_tickets_words() {
    let w = world_with_a_spec("check-longer-limit-ceiling-words");
    let said = proposed_with_its_own_limit(&w, "slicer-1", "T", ITS_OWN);
    assert_eq!(said["proposed"], true, "{said}");
    let name = w.store.list().unwrap()[0]["name"].as_str().unwrap().to_string();
    let before = w.store.get(&name).unwrap();
    for secs in [u64::MAX, ONE_DAY + 1] {
        let args = json!({ "ticket": name, "checks": [{ "program": HOST, "args": [], KEY: secs }], "users_words": "yes, change it like that" });
        let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "change_ticket", "arguments": args } })).unwrap();
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        assert!(says_the_ceiling(text), "the refusal says the ceiling: {text}");
        assert_eq!(w.store.get(&name).unwrap(), before, "nothing of the ticket was changed");
    }
}

fn roles_started(w: &World) -> Vec<String> {
    w.entries().iter().filter(|e| e["kind"] == kinds::TASK).map(|e| e["body"]["role"]["name"].as_str().unwrap().to_string()).collect()
}

// shows: landing:raw-results-decide, starting-state:resumed-session
#[test]
fn in_the_build_pattern_a_check_that_ran_past_its_limit_takes_exactly_one_fix_round() {
    // The first run of the check waits for ever; every run after it ends clean at once.
    let place = slow("step", json!([{ "begin": ["all"], "answers": [{ "stdout": "printed before the wait\n", "code": 0, "waits_for_ever": true }, { "stdout": "all is well\n", "code": 0 }] }]));
    let w = world_with("check-longer-limit-step", json!({ "command_limit_secs": SETTING }));
    let t = ticket_with_its_own_limit(&w, &place.program, &["all"], ITS_OWN);
    let script = |steps: Value| format!("<<<standin {steps} standin>>>");
    let done = report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }));
    let notes = json!({
        "builder": script(json!([write("src/made.txt", "right\n"), { "on_resume": [write("src/made.txt", "right\n"), done.clone()] }, done])),
        "checker": script(json!([{ "call": "run", "args": { "program": place.program, "args": ["all"] } }, report(json!({ "outcome": "ran" }))])),
        "reviewer": script(json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))])),
    });
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "landed", "{ended}");
    assert_eq!(roles_started(&w), ["builder", "checker", "ticket-reviewer", "builder", "checker", "ticket-reviewer"], "the builder was resumed once, and its work looked at afresh");
    let tokens: Vec<Value> = w.entries().into_iter().filter(|e| e["session"] == step.as_str() && e["kind"] == kinds::TOKEN).collect();
    let rounds: Vec<&Value> = tokens.iter().filter(|k| k["body"]["taking"] == "fix rounds").collect();
    assert_eq!(rounds.len(), 1, "exactly one fix round: {tokens:?}");
    assert_eq!(rounds[0]["body"]["then"]["resume"], "builder");
    assert_eq!(ended["rounds_left"], json!({ "fix rounds": 0 }), "{ended}");
    assert_ne!(ended["outcome"], cope_gate::names::COULD_NOT_START);
    // The first checker's run was the one ended at the check's own limit.
    let checkers: Vec<String> = w.entries().iter().filter(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == "checker").map(|e| e["session"].as_str().unwrap().to_string()).collect();
    let first = &results_of_its_runs(&w, &checkers[0])[0];
    assert_eq!(first["ending"], RAN_PAST_ITS_LIMIT, "{first}");
    assert_eq!(first[KEY], ITS_OWN, "{first}");
    assert_eq!(results_of_its_runs(&w, &checkers[1])[0]["exit_code"], 0);
    assert_eq!(w.store.get(&t).unwrap()["state"], states::LANDED);
}
