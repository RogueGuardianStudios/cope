//! A builder is handed its part's reference tie: spec 07, "The first pass of fixes from the walk", C4. A builder
//! started on a ticket that concerns a part with a reference tie is handed that tie in its task, so it knows what to
//! read in the source folder; a builder on a part with none is handed none.
//!
//! With the stand-in agent host, a made-up original and a made-up port in temp folders. The original's map is brought
//! in through the Orc's act, so the part is a carried one. Nothing here reads the real home folder, the real PATH or
//! the registry, or starts a program of the machine.

mod common;
use common::book::put;
use common::world::*;
use cope_gate::guard;
use cope_gate::names::{self, kinds};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// What the original's files hold, so that a task holding it shows a file's text was put in, not only its name.
const BODY: &str = "fn body_of_the_original_reftie() {}\n";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

/// A made-up original in a folder of its own: a physics engine whose map holds Physics, tied to two of its files, and
/// Sound, tied to none.
struct Original {
    root: PathBuf,
}

impl Drop for Original {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn original(name: &str) -> Original {
    let root = std::env::temp_dir().join(format!("cope-test-reftie-handed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let cards = root.join("cards");
    let o = |at: &str, t: String| put(&cards.join(at), &t);
    o("engine.md", text("Node", "Engine", "kind: project\n", "# Purpose\n\nA physics engine for small games.\n"));
    o("physics.md", text("Node", "Physics", "part_of: /engine.md\n", "# Purpose\n\nMoves bodies.\n"));
    o("sound.md", text("Node", "Sound", "part_of: /engine.md\n", "# Purpose\n\nPlays sounds.\n"));
    o("bindings/physics.md", text("Binding", "Physics, in the code", "node: /physics.md\nfiles: [src/physics.rs, src/step.rs]\n", "# Files\n\n- `src/physics.rs`\n- `src/step.rs`\n"));
    put(&root.join(".cope").join("settings.json"), "{\"cards\": \"cards\"}");
    for f in ["physics.rs", "step.rs", "sound.rs"] {
        put(&root.join("src").join(f), BODY);
    }
    Original { root }
}

/// A path as the Runner gives it: whole, from the drive, with no long-path prefix.
fn whole(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").to_string()
}

/// A port, its source folder set to the original or to none, with the original's map brought in.
fn port(name: &str, o: &Original, source_folder: bool) -> World {
    let mut settings = json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] });
    if source_folder {
        settings[names::SOURCE_FOLDER] = json!(whole(&fs::canonicalize(&o.root).unwrap()));
    }
    let w = world_with(name, settings);
    put(&w.project.join("map").join("project.md"), &text("Node", "Engine port", "kind: project\n", "# Purpose\n\nThe engine, written again in a new language.\n"));
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "the port's top card"]).unwrap();
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "bring_in_map", "arguments": { "original": o.root.to_string_lossy(), "users_words": "yes, bring the engine's map in" } } })).unwrap()["result"].clone();
    let said: Value = serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(reply["isError"] != true && said["applied"] == true, "{said}");
    w
}

/// A ticket that is approved and ready and concerns the part `part`.
fn ticket(w: &World, part: &str) -> String {
    let name = w.store.create("T", "what T delivers", &json!({ "checks": [{ "program": HOST, "args": ["version"] }], "paths": ["src/**"], "plan": 1, "blocked_by": [], "pointers": [part] })).unwrap();
    w.store.approve(&[name.clone()]).unwrap();
    name
}

/// Start the builder on a ticket concerning `part`, and keep what it was handed. Returns its task as the record keeps
/// it and the words it was handed, on its start line and its input.
fn handed(w: &World, part: &str) -> (Value, String) {
    let t = ticket(w, part);
    let at = w.project.join(".cope").join("kept-start.json");
    let (id, cause) = w.run("builder", Some(&t), None, json!([{ "keep_start_in": at }, report(json!({ "outcome": "done", "files_changed": [] }))]));
    assert_eq!(cause, "the report was accepted");
    let kept: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    let words = format!("{}\n{}", kept["start_line"], kept["input_text"].as_str().unwrap_or(""));
    (w.kept(&id, kinds::TASK)[0].clone(), words)
}

// C4: a builder started on a carried part is handed its reference tie in its task: the files' names, said to be read
// in the source folder, and not their text.
#[test]
fn a_builder_on_a_carried_part_is_handed_its_reference_tie_in_its_task() {
    let o = original("carried");
    let w = port("reftie-handed-carried", &o, true);
    let (task, words) = handed(&w, "/physics.md");
    let folder = whole(&fs::canonicalize(&o.root).unwrap());
    assert_eq!(task[guard::READ_ONLY_KIND], guard::THE_SOURCE_FOLDER, "{task}");
    assert_eq!(task[cope_gate::dispatch::REFERENCE_TIES], json!([{ "part": "/physics.md", "files": ["src/physics.rs", "src/step.rs"] }]), "{task}");
    assert!(words.contains("reference tie"), "{words}");
    for f in ["`src/physics.rs`", "`src/step.rs`"] {
        assert!(words.contains(f), "{f} is named in the task: {words}");
    }
    let said = words.replace("\\\\", "\\");
    assert!(said.contains("in the source folder") && said.contains(&folder), "the task says where they are read: {words}");
    assert!(!words.contains(BODY.trim()), "the files' names are handed, not their text: {words}");
}

// C4: a builder on a part with no reference tie is handed none.
#[test]
fn a_builder_on_a_part_with_no_reference_tie_is_handed_none() {
    let o = original("none");
    let w = port("reftie-handed-none", &o, true);
    let (task, words) = handed(&w, "/sound.md");
    assert!(task.get(cope_gate::dispatch::REFERENCE_TIES).is_none(), "{task}");
    assert!(!words.contains("reference tie"), "{words}");
    assert!(!words.contains("src/physics.rs") && !words.contains("src/sound.rs"), "{words}");
}

// C4: with no source folder set, the tie is still handed, and the task says that no source folder was given to read
// it in.
#[test]
fn with_no_source_folder_the_tie_is_handed_and_the_task_says_none_was_given() {
    let o = original("unset");
    let w = port("reftie-handed-unset", &o, false);
    let (task, words) = handed(&w, "/physics.md");
    assert_eq!(task[cope_gate::dispatch::REFERENCE_TIES], json!([{ "part": "/physics.md", "files": ["src/physics.rs", "src/step.rs"] }]), "{task}");
    assert!(words.contains("`src/physics.rs`"), "{words}");
    assert!(words.contains("no source folder"), "{words}");
    assert!(!words.contains("in the source folder `"), "{words}");
}
