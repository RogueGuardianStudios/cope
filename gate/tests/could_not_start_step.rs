//! A step whose Runner could not start waits and can be started again (spec 07, A2, the pattern engine's part).
//!
//! Handled once by the engine for every pattern, with no pattern card naming it: a step one of whose Runners could
//! not start ends on the words 'could not start' with the cause, and waits for the user. The Orc gives the step the
//! user's word; 'start it again' starts that same slot afresh, and the step goes on from there to its usual end with
//! no fix round spent. The record keeps the user's word.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, COULD_NOT_START};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// One call of the Orc's, as the Orc makes it, and what it is told: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

/// A folder of the test's own under the system's temp folder, empty.
fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("cope-cns-step-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    at
}

/// A file that is there and is not a program: words, under a name Windows would run.
fn not_a_program(at: &Path) -> PathBuf {
    let host = at.join("claude.exe");
    std::fs::write(&host, "these are words and not a program\n").unwrap();
    host
}

/// A world whose host program is a file that is not a program.
fn world_that_cannot_start(name: &str) -> (World, PathBuf, PathBuf) {
    let at = folder(name);
    let host = not_a_program(&at);
    (world_with(name, json!({ "host": { "program": host } })), host, at)
}

/// The real stand-in is put back as the host program.
fn put_the_standin_back(w: &World) {
    lock(&w.shared).settings["host"]["program"] = json!(HOST);
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// The entries that say a Runner was started or resumed, in the order they were written.
fn tasks(w: &World) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::TASK).collect()
}

fn trail(w: &World, step: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["session"] == step && e["kind"] == kinds::TOKEN).collect()
}

/// Start a step and wait for it as the Orc does. Returns the step and what the wait said.
fn started(w: &World, pattern: &str, ticket: Option<&str>, notes: Value) -> (String, Value) {
    let mut args = json!({ "pattern": pattern, "notes": notes });
    if let Some(t) = ticket {
        args["ticket"] = json!(t);
    }
    let (said, refused) = orc(w, "start_step", args);
    assert!(!refused, "{said}");
    let step = said["step"].as_str().unwrap().to_string();
    (step.clone(), waited(w, &step))
}

fn waited(w: &World, step: &str) -> Value {
    let (said, refused) = orc(w, "wait_for_step", json!({ "step": step }));
    assert!(!refused, "{said}");
    said
}

/// What a step that waits on 'could not start' must show: the words, and the cause with the program that could not
/// be started. It has not ended, so nothing of it is closed for good.
fn waits_on_could_not_start(w: &World, step: &str, said: &Value, host: &Path) {
    assert_eq!(said["outcome"], COULD_NOT_START, "{said}");
    let why = said["why"].as_str().unwrap_or_else(|| panic!("the cause is given: {said}"));
    assert!(why.contains("could not start: the agent host"), "{why}");
    assert!(why.contains(&host.to_string_lossy().to_string()), "the cause names the program: {why}");
    assert!(why.contains("(os error 216)") || why.contains("(os error 193)"), "the cause holds what Windows said: {why}");
    assert!(lock(&w.shared).runs[step].ended.is_none(), "the step waits, and has not ended");
}

/// Say 'start it again' to a step on the user's words, as the Orc does.
fn start_it_again(w: &World, step: &str, words: &str) -> Value {
    let (said, refused) = orc(w, "answer_step", json!({ "step": step, "word": "start it again", "users_words": words }));
    assert!(!refused, "{said}");
    said
}

/// The record keeps the user's word: the token that started the slot again carries the word and the user's words.
fn the_record_keeps(w: &World, step: &str, words: &str) {
    let kept: Vec<Value> = trail(w, step).into_iter().filter(|k| !k["body"]["answer"].is_null()).collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["body"]["answer"], json!({ "word": "start it again", "users_words": words }));
}

// shows: return:one-word-outcome
#[test]
fn a_step_of_the_one_slot_pattern_whose_runner_could_not_start_waits_and_started_again_ends_as_its_slot_returned() {
    let (w, host, at) = world_that_cannot_start("one-slot");
    let notes = json!({ "reporter": script(json!([report(json!({ "outcome": "done" }))])) });
    let (step, said) = started(&w, "report", None, notes);
    waits_on_could_not_start(&w, &step, &said, &host);

    put_the_standin_back(&w);
    let words = "the program is there now, start it again";
    start_it_again(&w, &step, words);
    let ended = waited(&w, &step);
    assert_eq!(ended["outcome"], "done", "{ended}");
    the_record_keeps(&w, &step, words);
    let reporters: Vec<Value> = tasks(&w).into_iter().filter(|t| t["body"]["role"]["name"] == "reporter").collect();
    assert_eq!(reporters.len(), 2, "the slot was started afresh once");
    assert_ne!(reporters[0]["session"], reporters[1]["session"], "with a new session name");
    assert_eq!(reporters[1]["body"]["session"], "fresh");
    let _ = std::fs::remove_dir_all(at);
}

/// A check that is a program of the test's own: the stand-in for any program, told to end cleanly.
fn check_program(at: &Path) -> String {
    let program = at.join(format!("check{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_standin-program"), &program).unwrap();
    std::fs::write(at.join("check.answers"), json!([{ "begin": ["all"], "answers": [{ "stdout": "all is well\n", "stderr": "", "code": 0 }] }]).to_string()).unwrap();
    program.to_string_lossy().replace('\\', "/")
}

/// The Runner's one file, by its session's name.
fn file_of(w: &World, session: &str) -> PathBuf {
    w.project.join(".cope").join("seat").join(cope_gate::dispatch::memory_name(session))
}

// shows: starting-state:from-what-landed
#[test]
fn a_step_of_the_build_pattern_whose_builder_could_not_start_waits_and_started_again_lands_with_no_fix_round_spent() {
    let (w, host, at) = world_that_cannot_start("build");
    let program = check_program(&at);
    let t = w.ticket(&program, &["all"]);
    let notes = json!({
        "builder": script(json!([write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))])),
        "checker": script(json!([{ "call": "run", "args": { "program": program, "args": ["all"] } }, report(json!({ "outcome": "ran" }))])),
        "reviewer": script(json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))])),
    });
    let (step, said) = started(&w, "build", Some(&t), notes);
    waits_on_could_not_start(&w, &step, &said, &host);
    assert_eq!(said["rounds_left"], json!({ "fix rounds": 1 }), "{said}");
    // The builder that could not start keeps its file while the step can still be started again.
    let first = said["sessions"]["builder"].as_str().unwrap().to_string();
    assert!(file_of(&w, &first).is_file(), "the file of {first} is kept while the step waits");

    put_the_standin_back(&w);
    let words = "I have put the program back, start it again";
    start_it_again(&w, &step, words);
    let ended = waited(&w, &step);
    assert_eq!(ended["outcome"], "landed", "{ended}");
    assert_eq!(ended["rounds_left"], json!({ "fix rounds": 1 }), "no fix round was spent: {ended}");
    the_record_keeps(&w, &step, words);
    let roles: Vec<String> = tasks(&w).iter().map(|t| t["body"]["role"]["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(roles, ["builder", "builder", "checker", "ticket-reviewer"], "the builder's slot was started afresh, and the step went on from there");
    assert!(tasks(&w).iter().all(|t| t["body"]["session"] == "fresh"), "nothing was resumed");
    assert_ne!(ended["sessions"]["builder"], json!(first), "a new session in the builder's slot");
    assert!(trail(&w, &step).iter().all(|k| k["body"]["taking"].is_null()), "no move took from a count");
    // Once the step has ended, the file of the one that could not start is closed for good with the rest.
    assert!(!file_of(&w, &first).is_file());
    let _ = std::fs::remove_dir_all(at);
}

// shows: return:one-word-outcome
#[test]
fn a_step_of_the_plan_pattern_whose_planner_could_not_start_waits_and_started_again_is_agreed() {
    let (w, host, at) = world_that_cannot_start("plan");
    let notes = json!({
        "planner": script(json!([report(json!({ "outcome": "sliced", "plan": "a sound plan" }))])),
        "critic": script(json!([report(json!({ "outcome": "no objections", "objections": [] }))])),
    });
    let (step, said) = started(&w, "plan", None, notes);
    waits_on_could_not_start(&w, &step, &said, &host);

    put_the_standin_back(&w);
    let words = "start it again";
    start_it_again(&w, &step, words);
    let ended = waited(&w, &step);
    assert_eq!(ended["outcome"], "agreed", "{ended}");
    the_record_keeps(&w, &step, words);
    let roles: Vec<String> = tasks(&w).iter().map(|t| t["body"]["role"]["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(roles, ["slicer", "slicer", "plan-critic"]);
    let _ = std::fs::remove_dir_all(at);
}

/// The test PlayBook's pattern cards, as they are in the repository.
fn pattern_cards() -> Vec<(String, String)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test").join("patterns");
    std::fs::read_dir(dir).unwrap().flatten().map(|e| (e.file_name().to_string_lossy().to_string(), std::fs::read_to_string(e.path()).unwrap())).collect()
}

#[test]
fn no_pattern_card_names_could_not_start() {
    let cards = pattern_cards();
    assert!(cards.len() >= 3, "{cards:?}");
    for (name, text) in cards {
        assert!(!text.contains(COULD_NOT_START), "{name} names it, and no card has to");
    }
}

#[test]
fn a_pattern_that_lists_could_not_start_among_its_outcomes_is_read_as_a_net_on_the_footing_failed_has() {
    let def = json!({
        "slots": { "reporter": { "role": "reporter" } },
        "start": ["reporter"],
        "moves": [{ "after": ["reporter"], "if": { "reporter": "done" }, "end": "done" }, { "after": ["reporter"], "end": "not done" }],
        "outcomes": ["done", "not done", "failed", COULD_NOT_START],
    });
    let reading = cope_gate::net::read(&def);
    assert_eq!(reading.problems, Vec::<String>::new(), "nothing has to lead to it, as nothing has to lead to failed");
    // Any other outcome that nothing leads to is still found.
    let mut other = def.clone();
    other["outcomes"] = json!(["done", "not done", "failed", "abandoned"]);
    assert!(cope_gate::net::read(&other).problems.join(" | ").contains(r#"it lists the outcome "abandoned", and nothing leads to it"#));
}

#[test]
fn the_page_is_told_a_step_that_waits_stands_on_the_words_with_the_cause_and_then_how_it_ended() {
    let (w, host, at) = world_that_cannot_start("page");
    let notes = json!({ "reporter": script(json!([report(json!({ "outcome": "done" }))])) });
    let (step, _) = started(&w, "report", None, notes);
    let drawn = |w: &World| {
        let all = cope_gate::api::playbooks(&lock(&w.shared));
        let p = all["patterns"].as_array().unwrap().iter().find(|p| p["name"] == "report").cloned().unwrap();
        p["steps"].as_array().unwrap().iter().find(|s| s["step"] == step.as_str()).cloned().unwrap()
    };
    let s = drawn(&w);
    assert_eq!(s["outcome"], COULD_NOT_START, "{s}");
    assert!(s["why"].as_str().unwrap().contains(&host.to_string_lossy().to_string()), "{s}");
    assert_eq!(s["working"], json!([]), "{s}");
    assert_eq!(s["not_held"], false);
    // Where the Gate no longer holds the step, the tokens alone say it waits.
    let run = lock(&w.shared).runs.remove(&step).unwrap();
    let s = drawn(&w);
    assert_eq!(s["outcome"], COULD_NOT_START, "{s}");
    lock(&w.shared).runs.insert(step.clone(), run);

    put_the_standin_back(&w);
    start_it_again(&w, &step, "go on");
    waited(&w, &step);
    assert_eq!(drawn(&w)["outcome"], "done");
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn where_am_i_tells_the_orc_the_step_waits_with_the_words_it_can_give_back() {
    let (w, host, at) = world_that_cannot_start("where");
    let notes = json!({ "reporter": script(json!([report(json!({ "outcome": "done" }))])) });
    let (step, _) = started(&w, "report", None, notes);
    let (here, _) = orc(&w, "where_am_i", json!({}));
    let s = here["steps"].as_array().unwrap().iter().find(|s| s["step"] == step.as_str()).cloned().unwrap();
    assert_eq!((&s["outcome"], &s["waits_for_the_user"]), (&json!(COULD_NOT_START), &json!(true)), "{s}");
    assert_eq!(s["words"], json!(["start it again", "drop the step"]));
    assert_eq!(s["could_not_start"][0]["slot"], "reporter", "{s}");
    let event = here["inbox"].as_array().unwrap().iter().find(|e| e["session"] == step.as_str() && e["why"] == cope_gate::names::STEP_WAITS).cloned().unwrap_or_else(|| panic!("{here}"));
    assert_eq!(event["more"]["outcome"], COULD_NOT_START);
    assert!(event["more"]["why"].as_str().unwrap().contains(&host.to_string_lossy().to_string()));
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn a_word_is_refused_without_the_users_words_for_a_step_that_does_not_wait_and_where_it_is_not_one_of_the_two() {
    let (w, _, at) = world_that_cannot_start("refused");
    let notes = json!({ "reporter": script(json!([report(json!({ "outcome": "done" }))])) });
    let (step, _) = started(&w, "report", None, notes);
    let refused = |args: Value| {
        let (said, refused) = orc(&w, "answer_step", args);
        assert!(refused, "{said}");
        said["why"].as_str().unwrap().to_string()
    };
    assert!(refused(json!({ "step": step, "word": "start it again", "users_words": " " })).contains("user's own words"));
    assert!(refused(json!({ "step": step, "word": "try harder", "users_words": "go" })).contains("is not a word"));
    assert!(refused(json!({ "step": "step-0", "word": "start it again", "users_words": "go" })).contains("no step called"));
    // Nothing was started by any of them, and the step still waits.
    assert_eq!(tasks(&w).len(), 1);
    assert_eq!(waited(&w, &step)["outcome"], COULD_NOT_START);
    // A step that has ended does not wait.
    put_the_standin_back(&w);
    start_it_again(&w, &step, "go on");
    assert_eq!(waited(&w, &step)["outcome"], "done");
    assert!(refused(json!({ "step": step, "word": "start it again", "users_words": "again" })).contains("is not waiting"));
    let _ = std::fs::remove_dir_all(at);
}
