//! Dropping a step that could not start (spec 07, A2, the second word). On 'drop the step', given through the Orc's
//! act for a step that waits on 'could not start': the step's Runners are ended, the builder's worktree is kept as a
//! stopped step keeps it, and the step's ticket is put back to 'ready' with the store's act, so that it can be
//! started again without a new plan. A step with no ticket simply ends. The record keeps the user's word.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, COULD_NOT_START};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::path::PathBuf;

/// One call of the Orc's, as the Orc makes it, and what it is told: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

/// A folder of the test's own under the system's temp folder, empty.
fn folder(name: &str) -> PathBuf {
    let at = std::env::temp_dir().join(format!("cope-cns-drop-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    at
}

/// A world whose host program is a file that is there and is not a program: words, under a name Windows would run.
fn world_that_cannot_start(name: &str) -> (World, PathBuf) {
    let at = folder(name);
    let host = at.join("claude.exe");
    std::fs::write(&host, "these are words and not a program\n").unwrap();
    (world_with(&format!("drop-{name}"), json!({ "host": { "program": host } })), at)
}

/// The real stand-in is put back as the host program.
fn put_the_standin_back(w: &World) {
    lock(&w.shared).settings["host"]["program"] = json!(HOST);
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

fn trail(w: &World, step: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["session"] == step && e["kind"] == kinds::TOKEN).collect()
}

/// The entries that say a Runner was started or resumed, in the order they were written.
fn tasks(w: &World) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::TASK).collect()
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

/// Say 'drop the step' on the user's words, as the Orc does.
fn drop_the_step(w: &World, step: &str, words: &str) -> Value {
    let (said, refused) = orc(w, "answer_step", json!({ "step": step, "word": "drop the step", "users_words": words }));
    assert!(!refused, "{said}");
    said
}

/// The record keeps the user's word: one token of the step carries the word and the user's words, unchanged.
fn the_record_keeps(w: &World, step: &str, words: &str) {
    let kept: Vec<Value> = trail(w, step).into_iter().filter(|k| !k["body"]["answer"].is_null()).collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["body"]["answer"], json!({ "word": "drop the step", "users_words": words }));
}

/// The Runner's one file, by its session's name.
fn file_of(w: &World, session: &str) -> PathBuf {
    w.project.join(".cope").join("seat").join(cope_gate::dispatch::memory_name(session))
}

/// Every session the step had is ended and closed, and its file is gone: none can be taken up again.
fn its_runners_are_ended(w: &World, step: &str) -> Vec<String> {
    let sessions: Vec<String> = lock(&w.shared).runs[step].sessions.values().cloned().collect();
    assert!(!sessions.is_empty());
    for s in &sessions {
        let g = lock(&w.shared);
        let found = g.session(s).unwrap();
        assert!(found.ended && found.closed, "{s} is ended");
        assert!(!file_of(w, s).is_file(), "the file of {s} is removed: it is closed for good");
    }
    sessions
}

/// A check that is a program of the test's own: the stand-in for any program, told to end cleanly.
fn check_program(at: &std::path::Path) -> String {
    let program = at.join(format!("check{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_standin-program"), &program).unwrap();
    std::fs::write(at.join("check.answers"), json!([{ "begin": ["all"], "answers": [{ "stdout": "all is well\n", "stderr": "", "code": 0 }] }]).to_string()).unwrap();
    program.to_string_lossy().replace('\\', "/")
}

/// The ticket's state as 'where am I' gives it to the Orc.
fn state_in_where_am_i(w: &World, ticket: &str) -> Value {
    let (here, refused) = orc(w, "where_am_i", json!({}));
    assert!(!refused, "{here}");
    here["tickets"].as_array().unwrap().iter().find(|t| t["ticket"] == ticket).unwrap_or_else(|| panic!("{here}"))["state"].clone()
}

// shows: starting-state:from-what-landed
#[test]
fn a_build_step_whose_builder_could_not_start_is_dropped_its_worktree_kept_and_its_ticket_ready_to_be_started_again() {
    let (w, at) = world_that_cannot_start("build");
    let program = check_program(&at);
    let t = w.ticket(&program, &["all"]);
    let notes = json!({
        "builder": script(json!([write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))])),
        "checker": script(json!([{ "call": "run", "args": { "program": program, "args": ["all"] } }, report(json!({ "outcome": "ran" }))])),
        "reviewer": script(json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))])),
    });
    let (step, said) = started(&w, "build", Some(&t), notes.clone());
    assert_eq!(said["outcome"], COULD_NOT_START, "{said}");
    assert_eq!(state_in_where_am_i(&w, &t), "building", "the builder was started on it before its host could not be");
    let builder = said["sessions"]["builder"].as_str().unwrap().to_string();
    let worktree = lock(&w.shared).session(&builder).unwrap().limits.root.clone();
    assert!(worktree.is_dir(), "the builder's worktree was made before its host was launched");

    let words = "no, drop it for now";
    drop_the_step(&w, &step, words);
    let ended = waited(&w, &step);
    assert_eq!(ended["outcome"], "dropped", "{ended}");
    // Its Runners are ended.
    assert_eq!(its_runners_are_ended(&w, &step), vec![builder.clone()]);
    // The worktree is kept, as a stopped step keeps it.
    assert!(worktree.is_dir(), "the worktree is still there");
    // The ticket is back to ready, as 'where am I' reads it.
    assert_eq!(state_in_where_am_i(&w, &t), "ready");
    the_record_keeps(&w, &step, words);

    // A new step on that same ticket is let begin, and goes on to land, with no new plan.
    put_the_standin_back(&w);
    let (again, refused) = orc(&w, "start_step", json!({ "pattern": "build", "ticket": t, "notes": notes }));
    assert!(!refused, "{again}");
    let second = again["step"].as_str().unwrap().to_string();
    assert_eq!(state_in_where_am_i(&w, &t), "building");
    let landed = waited(&w, &second);
    assert_eq!(landed["outcome"], "landed", "{landed}");
    assert_ne!(landed["sessions"]["builder"], json!(builder), "a new builder in its own session");
    let _ = std::fs::remove_dir_all(at);
}

// shows: return:one-word-outcome
#[test]
fn a_one_slot_step_with_no_ticket_whose_runner_could_not_start_is_dropped_and_simply_ends() {
    let (w, at) = world_that_cannot_start("one-slot");
    let notes = json!({ "reporter": script(json!([report(json!({ "outcome": "done" }))])) });
    let (step, said) = started(&w, "report", None, notes);
    assert_eq!(said["outcome"], COULD_NOT_START, "{said}");
    let reporter = said["sessions"]["reporter"].as_str().unwrap().to_string();
    assert!(file_of(&w, &reporter).is_file(), "while it waits, its Runner can still be started again");

    // A word that is neither of the two is refused, and the refusal names both, dropping among them.
    let (other, refused) = orc(&w, "answer_step", json!({ "step": step, "word": "forget it", "users_words": "forget it" }));
    assert!(refused, "{other}");
    let why = other["why"].as_str().unwrap();
    assert!(why.contains("\"start it again\"") && why.contains("\"drop the step\""), "{why}");
    assert_eq!(waited(&w, &step)["outcome"], COULD_NOT_START, "it still waits");

    let words = "leave it, drop the step";
    let reply = drop_the_step(&w, &step, words);
    assert_eq!(reply["word"], "drop the step", "{reply}");
    let ended = waited(&w, &step);
    assert_eq!(ended["outcome"], "dropped", "{ended}");
    assert!(ended.get("waits_for_the_user").is_none(), "it no longer waits: {ended}");
    assert!(lock(&w.shared).runs[&step].ended.is_some());
    its_runners_are_ended(&w, &step);
    the_record_keeps(&w, &step, words);
    // It simply ends: nothing is started again, and no ticket is told anything.
    put_the_standin_back(&w);
    assert_eq!(tasks(&w).len(), 1, "nothing was started by the drop");
    assert!(w.store.list().unwrap().is_empty());
    // The last token is the step's end.
    assert_eq!(trail(&w, &step).last().unwrap()["body"]["then"], json!({ "end": "dropped" }));
    // A step that has ended is not waiting, and is given no word again.
    let (again, refused) = orc(&w, "answer_step", json!({ "step": step, "word": "drop the step", "users_words": "again" }));
    assert!(refused && again["why"].as_str().unwrap().contains("is not waiting"), "{again}");
    let _ = std::fs::remove_dir_all(at);
}
