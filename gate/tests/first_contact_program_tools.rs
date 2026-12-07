//! First Contact hands each stage's Runner a question the Gate builds from the project's map, and asks again with
//! what did not hold, which names the project's files. So a stage whose role's card names a tool of the Claude
//! program's own is refused before anything is started (spec 07, B3; the Orc's decision 50).

mod common;
use common::world::*;
use cope_gate::names::{self, kinds};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let at = to.join(e.file_name());
        if e.path().is_dir() { copy(&e.path(), &at) } else { fs::copy(e.path(), at).unwrap(); }
    }
}

/// The test PlayBook, in a folder of its own, with a First Contact whose stage is filled by `role`.
fn playbook(name: &str, role: &str) -> PathBuf {
    let book = std::env::temp_dir().join(format!("cope-fc-program-tools-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&book);
    copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"), &book);
    let procedure = json!({ "stages": [{ "name": "facts" }, { "name": "top level", "role": role, "rounds": 2, "adds": "<<<standin [{\"report\": {\"outcome\": \"done\"}}] standin>>>" }, { "name": "report" }] });
    fs::create_dir_all(book.join("first-contact")).unwrap();
    fs::write(book.join("first-contact").join("first-contact.md"), format!("# First Contact\n\n```json\n{procedure}\n```\n")).unwrap();
    book
}

/// A project that holds code and a map of one card, as First Contact starts from.
fn with_code(w: &World) {
    fs::write(w.project.join("src").join("engine.cpp"), "int main() {}\n").unwrap();
    fs::create_dir_all(w.project.join("map")).unwrap();
    fs::write(w.project.join("map").join("project.md"), "---\ntype: Node\ntitle: \"Game\"\ndescription: \"Not yet said.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nNot yet said.\n\n# Behaviours\n\nNone decided yet.\n").unwrap();
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "code"]).unwrap();
}

fn world_on(name: &str, book: &Path) -> World {
    // The Internet is allowed, so what refuses a stage is First Contact's own rule.
    let w = world_with(name, json!({ "playbook": book, "cards": "map", names::INTERNET: true, "map_checks": [], "after_map_change": [] }));
    with_code(&w);
    w
}

// shows: librarian:first-contact-is-the-playbooks
#[test]
fn a_stage_whose_role_names_a_tool_of_the_program_is_refused_and_nothing_is_started() {
    let book = playbook("refused", "far-reader");
    let w = world_on("fc-program-tools", &book);
    let came_to = cope_gate::firstcontact::run(&w.shared, "yes, map what is there");
    assert_eq!(came_to["ended"], "failed", "{came_to}");
    let why = came_to["why"].as_str().unwrap();
    for named in ["top level", "far-reader", "WebSearch"] {
        assert!(why.contains(named), "the reply names {named}: {why}");
    }
    // Nothing was started: no Runner, and not even the stage that reads the facts.
    assert!(w.entries().iter().all(|e| e["kind"] != kinds::TASK), "no Runner was started");
    assert!(!w.project.join("map").join("taxonomy.md").exists(), "no stage was carried out");
    let _ = fs::remove_dir_all(&book);
}

// shows: librarian:first-contact-is-the-playbooks
#[test]
fn a_stage_whose_role_names_no_tool_of_the_program_is_started_as_before() {
    let book = playbook("started", "reporter");
    let w = world_on("fc-no-program-tools", &book);
    let _ = cope_gate::firstcontact::run(&w.shared, "yes, map what is there");
    assert!(w.entries().iter().any(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == "reporter"), "the stage's Runner was started");
    assert!(w.project.join("map").join("taxonomy.md").exists(), "the facts were read first");
    let _ = fs::remove_dir_all(&book);
}
