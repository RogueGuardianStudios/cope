//! What the user sees after a map is brought in: spec 07, "The first pass of fixes from the walk", C7. 'Where am I'
//! and the page's data say the map was brought in, from which project and on which day. Each carried part shows as
//! 'not yet ported' until it has a tie of its own, never as a fault or as missing code. Bringing in a map writes the
//! source-folder setting (B10) with the original's folder. A port has one original. Made-up projects in temp folders.

mod common;
use common::book::{put, recorded};
use common::machine::listing;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const SAID: &str = "yes, bring the engine's map in";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

const CONNECTIONS: &str = "# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Game | Physics | Bodies to move |\n| C2 | Physics | Render | Where each body is |\n";

/// A made-up original: a physics engine with two parts, each tied to the original's own files, and the project
/// tied too. It is removed when the test ends.
struct Original {
    root: PathBuf,
}

impl Drop for Original {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn original_at(root: PathBuf, title: &str) -> Original {
    let _ = fs::remove_dir_all(&root);
    let cards = root.join("cards");
    let o = |at: &str, t: String| put(&cards.join(at), &t);
    o("engine.md", text("Node", title, "kind: project\n", &format!("# Purpose\n\nA physics engine for small games.\n\n{CONNECTIONS}")));
    o("physics.md", text("Node", "Physics", "part_of: /engine.md\n", "# Purpose\n\nMoves bodies.\n"));
    o("render.md", text("Node", "Render", "part_of: /engine.md\n", "# Purpose\n\nDraws the bodies.\n"));
    o("bindings/physics.md", text("Binding", "Physics, in the code", "node: /physics.md\nfiles: [src/physics.rs]\n", "# Files\n\n- `src/physics.rs`\n"));
    o("bindings/render.md", text("Binding", "Render, in the code", "node: /render.md\nfiles: [src/render.rs]\n", "# Files\n\n- `src/render.rs`\n"));
    o("bindings/engine.md", text("Binding", "Engine, in the code", "node: /engine.md\nfiles: [src/main.rs]\n", "# Files\n\n- `src/main.rs`\n"));
    put(&root.join(".cope").join("settings.json"), "{\"cards\": \"cards\"}");
    for f in ["physics.rs", "render.rs", "main.rs"] {
        put(&root.join("src").join(f), "fn f() {}\n");
    }
    Original { root }
}

fn original(name: &str) -> Original {
    original_at(std::env::temp_dir().join(format!("cope-test-seen-{name}-{}", std::process::id())), "Engine")
}

/// A port just set up: its own top card, a file of its own kept by git, and its settings on disk as a project set
/// up for COPE has them.
fn port(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    put(&w.project.join("map").join("project.md"), &text("Node", "Engine port", "kind: project\n", "# Purpose\n\nThe engine, written again in a new language.\n"));
    put(&w.project.join("src").join("physics.cs"), "class Physics {}\n");
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "the port's files"]).unwrap();
    let held = lock(&w.shared).settings.clone();
    put(&settings_file(&w), &serde_json::to_string_pretty(&held).unwrap());
    w
}

fn settings_file(w: &World) -> PathBuf {
    w.project.join(".cope").join("settings.json")
}

fn on_disk(w: &World) -> Value {
    serde_json::from_str(&fs::read_to_string(settings_file(w)).unwrap()).unwrap()
}

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn folder(at: &Path) -> String {
    at.to_string_lossy().into_owned()
}

fn bring(w: &World, o: &Original) -> (Value, bool) {
    orc(w, "bring_in_map", json!({ "original": folder(&o.root), "users_words": SAID }))
}

fn where_am_i(w: &World) -> Value {
    let (said, refused) = orc(w, "where_am_i", json!({}));
    assert!(!refused, "{said}");
    said
}

fn page(w: &World) -> Value {
    cope_gate::api::state(&lock(&w.shared))
}

/// The parts the page's card views show as not yet ported, by card.
fn cards_not_yet_ported(w: &World) -> Vec<String> {
    let all = cope_gate::api::all_cards(&lock(&w.shared));
    all["cards"].as_array().unwrap().iter().filter(|c| c["not_yet_ported"] == true).map(|c| c["path"].as_str().unwrap().to_string()).collect()
}

/// The day of the record's entry of the bringing-in, which the carried cards are marked with.
fn day_on_a_carried_card(w: &World) -> String {
    let card = fs::read_to_string(w.project.join("map").join("physics.md")).unwrap();
    card.lines().find_map(|l| l.strip_prefix("copied_on: ")).unwrap().trim_matches('"').to_string()
}

// C7: 'where am I' and the page's data say the map was brought in, from which project and on which day; a project
// that has brought nothing in says nothing of it.
#[test]
fn where_am_i_and_the_page_say_the_map_was_brought_in_from_which_project_and_on_which_day() {
    let o = original("said");
    let w = port("seen-said");
    assert!(where_am_i(&w)["brought_in"].is_null(), "{}", where_am_i(&w));
    assert!(page(&w)["situation"]["brought_in"].is_null());
    let (said, refused) = bring(&w, &o);
    assert!(!refused && said["applied"] == true, "{said}");
    let today = cope_gate::clock::iso_now()[..10].to_string();
    assert_eq!(day_on_a_carried_card(&w), today);
    for (whose, seen) in [("where am I", where_am_i(&w)["brought_in"].clone()), ("the page", page(&w)["situation"]["brought_in"].clone())] {
        assert_eq!(seen["original"], "Engine", "{whose}: {seen}");
        assert_eq!(seen["folder"], folder(&o.root), "{whose}: {seen}");
        assert_eq!(seen["on"], today, "{whose}: {seen}");
        // Names, the day and counts: no card's text.
        for words in ["Moves bodies", "Draws the bodies", "A physics engine"] {
            assert!(!seen.to_string().contains(words), "{whose}: {seen}");
        }
    }
}

// C7: each carried part shows as 'not yet ported' until it has a tie of its own; a file tied to one part, and only
// that part stops showing it. It is never shown as a fault or as missing code.
#[test]
fn a_file_tied_to_one_part_and_only_that_part_stops_showing_not_yet_ported() {
    let o = original("ported");
    let w = port("seen-ported");
    let (said, refused) = bring(&w, &o);
    assert!(!refused && said["applied"] == true, "{said}");
    let parts = |v: &Value| v["brought_in"]["not_yet_ported"].as_array().unwrap().iter().map(|p| p["card"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let titles = |v: &Value| v["brought_in"]["not_yet_ported"].as_array().unwrap().iter().map(|p| p["title"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let seen = where_am_i(&w);
    assert_eq!(parts(&seen), ["/physics.md", "/render.md"], "{seen}");
    assert_eq!(titles(&seen), ["Physics", "Render"], "{seen}");
    assert_eq!(parts(&page(&w)["situation"]), ["/physics.md", "/render.md"]);
    assert_eq!(cards_not_yet_ported(&w), ["/physics.md", "/render.md"]);
    // Not a fault: the map's check finds nothing wrong.
    assert!(cope_gate::ontology::check(&w.project.join("map")).problems.is_empty(), "{:?}", cope_gate::ontology::check(&w.project.join("map")).problems);

    let (said, refused) = orc(&w, "tie_files", json!({ "part": "/physics.md", "files": ["src/physics.cs"], "users_words": "physics.cs is Physics" }));
    assert!(!refused, "{said}");
    let seen = where_am_i(&w);
    assert_eq!(parts(&seen), ["/render.md"], "{seen}");
    assert_eq!(parts(&page(&w)["situation"]), ["/render.md"]);
    assert_eq!(cards_not_yet_ported(&w), ["/render.md"]);
    assert!(cope_gate::ontology::check(&w.project.join("map")).problems.is_empty());
}

// C7 with B10: bringing in a map writes the source-folder setting with the original's folder, on the user's words,
// to the settings file and to the settings the running Gate holds.
#[test]
fn bringing_in_writes_the_source_folder_setting_with_the_originals_folder() {
    let o = original("setting");
    let w = port("seen-setting");
    assert!(on_disk(&w)[names::SOURCE_FOLDER].is_null());
    let (said, refused) = bring(&w, &o);
    assert!(!refused && said["applied"] == true, "{said}");
    assert_eq!(on_disk(&w)[names::SOURCE_FOLDER], folder(&o.root));
    assert_eq!(lock(&w.shared).settings[names::SOURCE_FOLDER], folder(&o.root));
    let written = recorded(&w, kinds::SETTING_WRITTEN);
    assert_eq!(written.len(), 1, "{written:?}");
    assert_eq!(written[0]["setting"], names::SOURCE_FOLDER);
    assert_eq!(written[0]["new"], folder(&o.root));
    assert_eq!(written[0]["users_words"], SAID);
}

// C7 with B10: a bringing-in from a folder that would be refused as a source folder (here one inside the port's own
// project) says so plainly, and nothing is written: no card, no setting, nothing on the record of a map brought in.
#[test]
fn a_bringing_in_from_a_folder_refused_as_a_source_folder_says_so_and_writes_nothing() {
    let w = port("seen-inside");
    let o = original_at(w.project.join("old-engine"), "Engine");
    let (map_before, settings_before) = (listing(&w.project.join("map")), fs::read(settings_file(&w)).unwrap());
    let (said, refused) = bring(&w, &o);
    assert!(refused, "{said}");
    let why = said["why"].as_str().unwrap();
    assert!(why.contains("source folder") && why.contains("lies inside the project"), "{why}");
    assert_eq!(listing(&w.project.join("map")), map_before);
    assert_eq!(fs::read(settings_file(&w)).unwrap(), settings_before);
    assert!(lock(&w.shared).settings[names::SOURCE_FOLDER].is_null());
    assert!(recorded(&w, kinds::MAP_BROUGHT_IN).is_empty());
    assert!(recorded(&w, kinds::MAP_CHANGE).is_empty());
    assert!(where_am_i(&w)["brought_in"].is_null());
}

// C7 with C6: where the original's own map fails the checks on the copy, nothing is written in the port, the
// source-folder setting among it: the settings file is unchanged byte for byte, and no setting is on the record.
#[test]
fn an_original_whose_map_fails_the_checks_leaves_the_settings_unchanged() {
    let o = original("fault");
    // A story that jumps from the game to the drawing, with nothing joining them.
    put(&o.root.join("cards").join("stories").join("moving.md"), &text("Story", "Moving a body", "owned_by: /engine.md\n", "# Purpose\n\nWalk a move.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Game | Asks for a body to move |\n| 2 | Render | Draws it |\n"));
    let w = port("seen-fault");
    let settings_before = fs::read(settings_file(&w)).unwrap();
    let (said, refused) = bring(&w, &o);
    assert!(!refused, "{said}");
    assert_eq!(said["applied"], false, "{said}");
    let after = fs::read(settings_file(&w)).unwrap();
    assert!(after == settings_before, "the port's settings file is unchanged byte for byte: {}", String::from_utf8_lossy(&after));
    assert!(lock(&w.shared).settings[names::SOURCE_FOLDER].is_null());
    assert!(recorded(&w, kinds::SETTING_WRITTEN).is_empty());
    assert!(where_am_i(&w)["brought_in"].is_null());
}

// C7: a port has one original. A second bringing-in, from another original, is refused; the source folder stays the
// first original's, and 'where am I' still names the first.
#[test]
fn a_port_has_one_original() {
    let first = original("first");
    let second = original_at(std::env::temp_dir().join(format!("cope-test-seen-second-{}", std::process::id())), "Other engine");
    let w = port("seen-one");
    let (said, refused) = bring(&w, &first);
    assert!(!refused && said["applied"] == true, "{said}");
    let (said, refused) = bring(&w, &second);
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap().contains("one original"), "{said}");
    assert_eq!(on_disk(&w)[names::SOURCE_FOLDER], folder(&first.root));
    assert_eq!(recorded(&w, kinds::SETTING_WRITTEN).len(), 1);
    assert_eq!(recorded(&w, kinds::MAP_BROUGHT_IN).len(), 1);
    assert_eq!(where_am_i(&w)["brought_in"]["original"], "Engine");
}
