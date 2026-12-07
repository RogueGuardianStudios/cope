//! A step whose check could not start stops for the user (spec 07, A4, the step). Where a check of the step's ticket
//! could not start, the step stops for the user with the cause, and no fix round is spent: the number of fix rounds
//! left is what it was. The user has the two choices of A2 through the same act of the Orc's: 'run the checks again'
//! has the checks run afresh on the same work, in the same worktree, once the program is there, with no fix round
//! spent, and the step goes on from their results; 'drop' is as in A2.
//!
//! Every program here is named by its whole path, so nothing is looked for through the machine's list of folders.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, COULD_NOT_START};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// One call of the Orc's, as the Orc makes it, and what it is told: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

/// A folder of the test's own under the system's temp folder, empty, taken away when dropped.
struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn place(name: &str) -> Place {
    let at = std::env::temp_dir().join(format!("cope-check-cns-step-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    Place(at)
}

/// Where the check's program goes, by its whole path. It is not there until `put_the_program_in_place`.
fn program_at(at: &Path) -> String {
    at.join(format!("check{}", std::env::consts::EXE_SUFFIX)).to_string_lossy().replace('\\', "/")
}

/// The check's program is put in place: the stand-in for any program, told to end cleanly.
fn put_the_program_in_place(at: &Path) {
    std::fs::copy(env!("CARGO_BIN_EXE_standin-program"), at.join(format!("check{}", std::env::consts::EXE_SUFFIX))).unwrap();
    std::fs::write(at.join("check.answers"), json!([{ "begin": ["all"], "answers": [{ "stdout": "all is well\n", "stderr": "", "code": 0 }] }]).to_string()).unwrap();
}

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// The build pattern's three Runners: a builder that writes one file, a checker that runs the ticket's one check,
/// and a reviewer that finds it delivered.
fn notes(program: &str) -> Value {
    json!({
        "builder": script(json!([write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))])),
        "checker": script(json!([{ "call": "run", "args": { "program": program, "args": ["all"] } }, report(json!({ "outcome": "ran" }))])),
        "reviewer": script(json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))])),
    })
}

fn waited(w: &World, step: &str) -> Value {
    let (said, refused) = orc(w, "wait_for_step", json!({ "step": step }));
    assert!(!refused, "{said}");
    said
}

/// Start the build pattern on the ticket and wait for it as the Orc does. Returns the step and what the wait said.
fn started(w: &World, ticket: &str, program: &str) -> (String, Value) {
    let (said, refused) = orc(w, "start_step", json!({ "pattern": "build", "ticket": ticket, "notes": notes(program) }));
    assert!(!refused, "{said}");
    let step = said["step"].as_str().unwrap().to_string();
    (step.clone(), waited(w, &step))
}

fn trail(w: &World, step: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["session"] == step && e["kind"] == kinds::TOKEN).collect()
}

/// The entries that say a Runner was started or resumed, in the order they were written.
fn tasks(w: &World) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::TASK).collect()
}

fn roles(w: &World) -> Vec<String> {
    tasks(w).iter().map(|t| t["body"]["role"]["name"].as_str().unwrap().to_string()).collect()
}

/// The count of fix rounds the step started with, as its first token gives it.
fn rounds_at_the_start(w: &World, step: &str) -> Value {
    trail(w, step)[0]["body"]["rounds_left"].clone()
}

/// What the record holds as the result of each command a session asked for, in order.
fn results_of_its_runs(w: &World, session: &str) -> Vec<Value> {
    let entries = w.entries();
    let calls: Vec<Value> = entries.iter().filter(|e| e["session"] == session && e["kind"] == kinds::CALL && e["body"]["tool"] == "run").map(|e| e["n"].clone()).collect();
    calls.iter().map(|n| entries.iter().find(|e| e["session"] == session && e["kind"] == kinds::RESULT && e["body"]["of"] == *n).unwrap()["body"].clone()).collect()
}

fn answer(w: &World, step: &str, word: &str, words: &str) -> (Value, bool) {
    orc(w, "answer_step", json!({ "step": step, "word": word, "users_words": words }))
}

/// The step stands on the words 'could not start' with the check and its cause, and waits: it has not ended, no
/// fix round was spent, and the two words the user can give back are the step's own.
fn stops_for_the_user(w: &World, step: &str, said: &Value, program: &str) {
    assert_eq!(said["outcome"], COULD_NOT_START, "{said}");
    let why = said["why"].as_str().unwrap_or_else(|| panic!("the cause is given: {said}"));
    assert!(why.contains("the check") && why.contains(program) && why.contains("not found"), "the cause names the check and what was said of it: {why}");
    assert_eq!(said["waits_for_the_user"], true, "{said}");
    assert_eq!(said["words"], json!(["run the checks again", "drop the step"]), "{said}");
    assert!(lock(&w.shared).runs[step].ended.is_none(), "the step waits, and has not ended");
    // No fix round was spent: the count is what it was, nothing took from it, and the builder was not resumed.
    assert_eq!(said["rounds_left"], rounds_at_the_start(w, step), "{said}");
    assert_eq!(said["rounds_left"], json!({ "fix rounds": 1 }), "{said}");
    assert!(trail(w, step).iter().all(|k| k["body"]["taking"].is_null()), "no move took from a count");
    assert_eq!(roles(w), ["builder", "checker", "ticket-reviewer"], "the builder was not resumed and nothing was landed");
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::LANDING_STARTED), "no landing was tried");
    // The Orc is told, with the cause and the words.
    let (here, _) = orc(w, "where_am_i", json!({}));
    let event = here["inbox"].as_array().unwrap().iter().find(|e| e["session"] == step && e["why"] == cope_gate::names::STEP_WAITS).cloned().unwrap_or_else(|| panic!("{here}"));
    assert_eq!(event["more"]["words"], json!(["run the checks again", "drop the step"]), "{event}");
    assert!(event["more"]["why"].as_str().unwrap().contains(program), "{event}");
}

// shows: landing:raw-results-decide
#[test]
fn a_build_step_whose_check_could_not_start_stops_for_the_user_and_run_again_on_the_same_worktree_lands_with_no_fix_round_spent() {
    let at = place("again");
    let program = program_at(&at.0);
    let w = world("check-cns-step-again");
    let t = w.ticket(&program, &["all"]);
    let (step, said) = started(&w, &t, &program);
    stops_for_the_user(&w, &step, &said, &program);
    let builder = said["sessions"]["builder"].as_str().unwrap().to_string();
    let first_checker = said["sessions"]["checker"].as_str().unwrap().to_string();
    let worktree = lock(&w.shared).session(&builder).unwrap().limits.root.clone();

    // 'Start it again' is the word for a Runner that could not start, and is not this step's.
    let (other, refused) = answer(&w, &step, "start it again", "start it");
    assert!(refused, "{other}");
    let why = other["why"].as_str().unwrap();
    assert!(why.contains("\"run the checks again\"") && why.contains("\"drop the step\""), "{why}");
    assert_eq!(roles(&w).len(), 3, "nothing was started by it");

    put_the_program_in_place(&at.0);
    let words = "the checker program is there now, run the checks again";
    let (reply, refused) = answer(&w, &step, "run the checks again", words);
    assert!(!refused, "{reply}");
    let ended = waited(&w, &step);
    assert_eq!(ended["outcome"], "landed", "the step went on from the checks' results to land: {ended}");
    assert_eq!(ended["rounds_left"], json!({ "fix rounds": 1 }), "the count of fix rounds is unchanged: {ended}");
    assert!(trail(&w, &step).iter().all(|k| k["body"]["taking"].is_null()), "no move took from a count");

    // The checks were run afresh, by a fresh checker, on the same work in the same worktree.
    assert_eq!(roles(&w), ["builder", "checker", "ticket-reviewer", "checker"], "{:?}", roles(&w));
    assert!(tasks(&w).iter().all(|t| t["body"]["session"] == "fresh"), "nothing was resumed");
    assert_eq!(ended["sessions"]["builder"], json!(builder), "the same builder's work");
    let second_checker = ended["sessions"]["checker"].as_str().unwrap().to_string();
    assert_ne!(second_checker, first_checker);
    assert_eq!(lock(&w.shared).session(&second_checker).unwrap().limits.root, worktree, "in the same worktree");
    let ran = results_of_its_runs(&w, &second_checker);
    assert_eq!(ran.len(), 1, "{ran:?}");
    assert_eq!(ran[0]["exit_code"], 0, "the check ran: {}", ran[0]);

    // The record keeps the user's word.
    let kept: Vec<Value> = trail(&w, &step).into_iter().filter(|k| !k["body"]["answer"].is_null()).collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["body"]["answer"], json!({ "word": "run the checks again", "users_words": words }));
    assert_eq!(w.store.get(&t).map(|f| f["state"].clone()).unwrap(), cope_gate::names::states::LANDED);
}

/// The round a builder's session is on, as the Gate holds it.
fn round_of(w: &World, session: &str) -> u32 {
    lock(&w.shared).session(session).unwrap().round
}

// shows: starting-state:resumed-session
#[test]
fn the_orcs_fix_round_is_refused_on_a_step_that_waits_and_on_a_check_that_could_not_start() {
    let at = place("fix-round");
    let program = program_at(&at.0);
    let w = world("check-cns-step-fix-round");
    let t = w.ticket(&program, &["all"]);
    let (step, said) = started(&w, &t, &program);
    stops_for_the_user(&w, &step, &said, &program);
    let builder = said["sessions"]["builder"].as_str().unwrap().to_string();
    let checker = said["sessions"]["checker"].as_str().unwrap().to_string();
    let reviewer = said["sessions"]["reviewer"].as_str().unwrap().to_string();
    let round = round_of(&w, &builder);
    let tasks_before = tasks(&w).len();

    // While the step waits for the user's word, the Orc cannot spend a fix round on it.
    let (refusal, refused) = orc(&w, "fix_round", json!({ "builder": builder, "checker": checker, "reviewer": reviewer }));
    assert!(refused, "{refusal}");
    let why = refusal["why"].as_str().unwrap_or_else(|| panic!("{refusal}"));
    assert!(why.contains(&step) && why.contains("waits for the user's word"), "{why}");
    assert_eq!(round_of(&w, &builder), round, "the builder's round is unchanged");
    assert_eq!(waited(&w, &step)["rounds_left"], json!({ "fix rounds": 1 }), "the step's count is unchanged");
    assert_eq!(tasks(&w).len(), tasks_before, "nothing was resumed");

    // Once the step no longer waits, a check that could not start is still no ground for a fix round.
    let (reply, refused) = answer(&w, &step, "drop the step", "drop it");
    assert!(!refused, "{reply}");
    let (refusal, refused) = orc(&w, "fix_round", json!({ "builder": builder, "checker": checker }));
    assert!(refused, "{refusal}");
    let why = refusal["why"].as_str().unwrap_or_else(|| panic!("{refusal}"));
    assert!(why.contains(COULD_NOT_START) && why.contains(&program) && why.contains("not found"), "the refusal names the check and its cause: {why}");
    assert_eq!(round_of(&w, &builder), round, "the builder's round is unchanged");
    assert_eq!(tasks(&w).len(), tasks_before, "nothing was resumed");
}

// shows: starting-state:from-what-landed
#[test]
fn a_build_step_whose_check_could_not_start_is_dropped_its_worktree_kept_and_its_ticket_ready() {
    let at = place("drop");
    let program = program_at(&at.0);
    let w = world("check-cns-step-drop");
    let t = w.ticket(&program, &["all"]);
    let (step, said) = started(&w, &t, &program);
    stops_for_the_user(&w, &step, &said, &program);
    let builder = said["sessions"]["builder"].as_str().unwrap().to_string();
    let worktree = lock(&w.shared).session(&builder).unwrap().limits.root.clone();

    let words = "drop it, I will put the program on later";
    let (reply, refused) = answer(&w, &step, "drop the step", words);
    assert!(!refused, "{reply}");
    let ended = waited(&w, &step);
    assert_eq!(ended["outcome"], "dropped", "{ended}");
    assert!(worktree.is_dir(), "the builder's worktree is kept");
    let (here, _) = orc(&w, "where_am_i", json!({}));
    let state = here["tickets"].as_array().unwrap().iter().find(|x| x["ticket"] == t.as_str()).unwrap_or_else(|| panic!("{here}"))["state"].clone();
    assert_eq!(state, "ready", "{here}");
    let sessions: Vec<String> = lock(&w.shared).runs[&step].sessions.values().cloned().collect();
    for s in &sessions {
        let g = lock(&w.shared);
        let found = g.session(s).unwrap();
        assert!(found.ended && found.closed, "{s} is ended");
    }
    let kept: Vec<Value> = trail(&w, &step).into_iter().filter(|k| !k["body"]["answer"].is_null()).collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["body"]["answer"], json!({ "word": "drop the step", "users_words": words }));
}
