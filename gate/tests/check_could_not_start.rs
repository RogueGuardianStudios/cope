//! A check that could not start is recorded with its cause (spec 07, A4, the record). When a Runner asks the Gate
//! to run a check of its ticket and the check cannot be started, because its program is not there or because Windows
//! will not run the file that is, the Gate records the cause against that check, the check counts as failed where
//! checks are counted, landing among them, and a line goes on the work's record naming the check, the cause and the
//! words 'for the Retro'. A Retro started on the work is handed that line. The Gate marks and decides nothing more.
//!
//! Every program here is named by its whole path, so nothing is looked for through the machine's list of folders.

mod common;
use common::world::*;
use cope_gate::names::{kinds, COULD_NOT_START};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::path::PathBuf;

/// A folder of the test's own under the system's temp folder, empty, taken away when dropped.
struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn place(name: &str) -> Place {
    let at = std::env::temp_dir().join(format!("cope-check-cns-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    Place(at)
}

/// The arguments every check here is given.
const ARGS: [&str; 2] = ["--all", "two words"];

/// A ticket whose one check is `program` with `ARGS`, built by a builder that writes one file and then checked by a
/// checker in its worktree that asks for that check. Returns the ticket, the builder and the checker.
fn checked(w: &World, program: &str) -> (String, String, String) {
    let t = w.ticket(program, &ARGS);
    let (builder, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    let (checker, cause) = w.run("checker", Some(&t), Some(&builder), json!([{ "call": "run", "args": { "program": program, "args": ARGS } }, report(json!({ "outcome": "ran" }))]));
    assert_eq!(cause, "the report was accepted");
    (t, builder, checker)
}

/// What the record holds as the result of the one command a session asked for.
fn result_of_its_run(w: &World, session: &str) -> Value {
    let entries = w.entries();
    let call = entries.iter().find(|e| e["session"] == session && e["kind"] == kinds::CALL && e["body"]["tool"] == "run").unwrap()["n"].clone();
    entries.iter().find(|e| e["session"] == session && e["kind"] == kinds::RESULT && e["body"]["of"] == call).unwrap()["body"].clone()
}

// shows: tool-runner:runs-it
#[test]
fn a_check_whose_program_is_not_there_is_recorded_with_its_cause_against_that_check() {
    let at = place("not-there");
    let program = at.0.join("no such checker.exe").to_string_lossy().into_owned();
    let w = world("check-cns-not-there");
    let (_, _, checker) = checked(&w, &program);

    let result = result_of_its_run(&w, &checker);
    assert_eq!(result["ending"], COULD_NOT_START, "{result}");
    assert_eq!(result["check"], json!({ "program": program, "args": ARGS }), "the cause is recorded against the check: {result}");
    assert_eq!(result["could_not_start"]["program"], program.as_str(), "{result}");
    let cause = result["could_not_start"]["windows_said"].as_str().unwrap_or_else(|| panic!("{result}"));
    assert!(cause.contains("not found") && cause.contains(&program), "the cause names the program and says it is not there: {cause}");
    assert!(result["exit_code"].is_null(), "nothing was started, so nothing ended with a code: {result}");
}

// shows: tool-runner:runs-it
#[test]
fn a_check_whose_file_windows_will_not_run_is_recorded_with_what_windows_said() {
    let at = place("not-a-program");
    let file = at.0.join("words.exe");
    std::fs::write(&file, "these are words and not a program\n").unwrap();
    let program = file.to_string_lossy().into_owned();
    let w = world("check-cns-not-a-program");
    let (_, _, checker) = checked(&w, &program);

    let result = result_of_its_run(&w, &checker);
    assert_eq!(result["ending"], COULD_NOT_START, "{result}");
    assert_eq!(result["check"], json!({ "program": program, "args": ARGS }), "{result}");
    assert_eq!(result["could_not_start"]["program"], program.as_str(), "{result}");
    let said = result["could_not_start"]["windows_said"].as_str().unwrap_or_else(|| panic!("{result}"));
    assert!(!said.trim().is_empty() && !said.contains("not found"), "what Windows said when it would not start the file: {said}");
}

/// The lines for the Retro on the record, each with the session it is from.
fn for_the_retro(w: &World) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::FOR_THE_RETRO).collect()
}

// shows: ledger:keeps-every-entry
#[test]
fn a_line_for_the_retro_names_the_check_and_its_cause_and_nothing_more_is_marked_or_decided() {
    let at = place("line");
    let program = at.0.join("no such checker.exe").to_string_lossy().into_owned();
    let w = world("check-cns-line");
    let (t, _, checker) = checked(&w, &program);
    let cause = result_of_its_run(&w, &checker)["could_not_start"]["windows_said"].as_str().unwrap().to_string();

    let lines = for_the_retro(&w);
    assert_eq!(lines.len(), 1, "one line, for the one check that could not start: {lines:?}");
    let body = &lines[0]["body"];
    assert_eq!(lines[0]["session"], checker.as_str(), "it is on the record of the work it happened in");
    assert_eq!(body["ticket"], t.as_str());
    assert_eq!(body["check"], json!({ "program": program, "args": ARGS }));
    assert_eq!(body["cause"], cause.as_str());
    let line = body["line"].as_str().unwrap();
    assert!(line.contains("for the Retro"), "{line}");
    assert!(line.contains(&program) && line.contains("two words"), "the line names the check: {line}");
    assert!(line.contains(&cause), "the line names the cause: {line}");

    // The Gate marks and decides nothing more: no mark, no event for the Orc of it, and the ticket where it was.
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::MARK_FOR_A_RETRO), "nothing is marked");
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::EVENT_FOR_THE_ORC && e["body"].to_string().contains("no such checker")), "nothing is decided for the Orc");
    assert_eq!(w.store.get(&t).unwrap()["state"], cope_gate::names::states::BUILDING);
}

// shows: landing:raw-results-decide
#[test]
fn a_check_that_could_not_start_counts_as_failed_at_landing_and_the_refusal_says_why() {
    let at = place("landing");
    let program = at.0.join("no such checker.exe").to_string_lossy().into_owned();
    let w = world("check-cns-landing");
    let (t, builder, checker) = checked(&w, &program);
    let (reviewer, cause) = w.run("ticket-reviewer", Some(&t), Some(&builder), json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))]));
    assert_eq!(cause, "the report was accepted");

    let refused = cope_gate::land::land(&w.shared, &t, &builder, &checker, &reviewer).unwrap_err();
    assert!(refused.contains(COULD_NOT_START) && refused.contains(&program), "the refusal names the check and that it could not start: {refused}");
    assert!(refused.contains("not found"), "and its cause: {refused}");
    assert_eq!(w.store.get(&t).unwrap()["state"], cope_gate::names::states::BUILDING, "nothing landed");
    assert!(!cope_gate::git::has(&w.project, cope_gate::names::INTEGRATION));
}

/// The PlayBook's own Retro pattern, and a retro role the stand-in can fill, put in a copy of the test PlayBook.
fn with_a_retro(books: &common::book::Books) {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let pattern = std::fs::read_to_string(repo.join("playbooks").join("runner").join("patterns").join("retro.md")).unwrap();
    common::book::put(&books.in_settings.join("patterns").join("retro.md"), &pattern);
    common::book::put(&books.in_settings.join("work").join("retro.md"), "---\ntype: Role\nrole: retro\nwriting: none\nworktree: none\ntools: [past, report]\nsession: fresh\nneeds: [question]\ntier: low\nguidance_in_full: []\nguidance_rules: []\nguidance_listed: []\nreturns: [outcome, proposals, not_understood]\nstatus: draft\n---\n\n# Retro\n\nFor checks only. It reads what its task's script says.\n");
}

// shows: ledger:shows-a-runner-the-record
#[test]
fn a_retro_started_on_the_work_is_handed_the_line() {
    let at = place("retro");
    let program = at.0.join("no such checker.exe").to_string_lossy().into_owned();
    let books = common::book::books("check-cns-retro");
    with_a_retro(&books);
    let w = world_with("check-cns-retro", json!({ "playbook": books.in_settings, "retro_rounds": 1 }));
    checked(&w, &program);
    let line = for_the_retro(&w)[0]["body"]["line"].as_str().unwrap().to_string();

    let notes = json!({ "retro": format!("Look over the record. <<<standin {} standin>>>", json!([{ "call": "past", "args": {} }, report(json!({ "outcome": "nothing to propose", "proposals": [], "not_understood": [] }))])) });
    let step = cope_gate::engine::start(&w.shared, "retro", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = cope_gate::engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "nothing to propose", "{ended}");

    // What the Retro was handed when it read the record: the line, as it is on the record, with where it is.
    let retro = w.entries().iter().find(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == "retro").unwrap()["session"].as_str().unwrap().to_string();
    let handed = &w.kept(&retro, kinds::RESULT)[0];
    let lines = handed["for_the_retro"].as_array().unwrap_or_else(|| panic!("{handed}"));
    assert_eq!(lines.len(), 1, "{handed}");
    assert_eq!(lines[0]["line"], line.as_str());
    assert_eq!(lines[0]["entry"], for_the_retro(&w)[0]["n"], "it is named by its entry, as evidence is");
}
