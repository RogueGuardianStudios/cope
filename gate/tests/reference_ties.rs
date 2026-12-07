//! Reference ties: spec 07, "The first pass of fixes from the walk", C4. The cards that tie a part to files gain a
//! second kind of tie, the reference tie: where this part lives in the original. Bringing in a map carries each part's
//! tie to the original's files over as a reference tie, and the port's own ties start empty. Every check, count and
//! comparison of map against code counts only the port's own ties, and a file of the port is never set against a
//! reference tie. Two made-up projects in temp folders.

mod common;
use common::book::{put, recorded};
use common::machine::listing;
use common::world::*;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const SAID: &str = "yes, bring the engine's map in";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

const CONNECTIONS: &str = "# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Game | Physics | Bodies to move |\n| C2 | Physics | Render | Where each body is |\n";

/// A made-up original in a folder of its own: a physics engine whose map holds two parts joined by a connection, and
/// the cards that tie each part, and the project, to the original's files.
struct Original {
    root: PathBuf,
}

impl Drop for Original {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn original(name: &str) -> Original {
    let root = std::env::temp_dir().join(format!("cope-test-reftie-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let cards = root.join("cards");
    let o = |at: &str, t: String| put(&cards.join(at), &t);
    o("engine.md", text("Node", "Engine", "kind: project\n", &format!("# Purpose\n\nA physics engine for small games.\n\n{CONNECTIONS}")));
    o("physics.md", text("Node", "Physics", "part_of: /engine.md\n", "# Purpose\n\nMoves bodies.\n"));
    o("render.md", text("Node", "Render", "part_of: /engine.md\n", "# Purpose\n\nDraws the bodies.\n"));
    o("bindings/physics.md", text("Binding", "Physics, in the code", "node: /physics.md\nfiles: [src/physics.rs, src/step.rs]\n", "# Files\n\n- `src/physics.rs`\n- `src/step.rs`\n"));
    o("bindings/render.md", text("Binding", "Render, in the code", "node: /render.md\nfiles: [src/render.rs]\n", "# Files\n\n- `src/render.rs`\n"));
    o("bindings/engine.md", text("Binding", "Engine, in the code", "node: /engine.md\nfiles: [src/main.rs]\n", "# Files\n\n- `src/main.rs`\n"));
    put(&root.join(".cope").join("settings.json"), "{\"cards\": \"cards\"}");
    for f in ["physics.rs", "step.rs", "render.rs", "main.rs"] {
        put(&root.join("src").join(f), "fn f() {}\n");
    }
    Original { root }
}

/// A port just set up: its own top card, and two files of its own, kept by git. One has the same name as a file the
/// original ties to Physics.
fn port(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    put(&w.project.join("map").join("project.md"), &text("Node", "Engine port", "kind: project\n", "# Purpose\n\nThe engine, written again in a new language.\n"));
    put(&w.project.join("src").join("physics.rs"), "fn f() {}\n");
    put(&w.project.join("src").join("physics.cs"), "class Physics {}\n");
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "the port's files"]).unwrap();
    w
}

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn bring(w: &World, o: &Original) {
    let (said, refused) = orc(w, "bring_in_map", json!({ "original": o.root.to_string_lossy(), "users_words": SAID }));
    assert!(!refused && said["applied"] == true, "{said}");
}

/// Every card of the port's map that ties a part to files, by its place, with its front matter.
fn ties(w: &World) -> BTreeMap<String, String> {
    listing(&w.project.join("map"))
        .into_iter()
        .filter_map(|(k, bytes)| Some((k, String::from_utf8(bytes?).ok()?)))
        .filter(|(_, t)| t.contains("\ntype: Binding\n"))
        .collect()
}

fn front<'a>(card: &'a str, key: &str) -> Option<&'a str> {
    card.lines().skip(1).take_while(|l| *l != "---").find_map(|l| l.strip_prefix(&format!("{key}: ")))
}

// C4: each part's tie to the original's files comes over as a reference tie, in the one tried act of bringing in;
// the port's own ties start empty.
#[test]
fn bringing_in_carries_each_parts_tie_as_a_reference_tie_and_the_ports_own_ties_start_empty() {
    let o = original("carried");
    let w = port("reftie-carried");
    bring(&w, &o);
    let tied = ties(&w);
    let mut by_part: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (place, card) in &tied {
        assert_eq!(front(card, "realisation"), Some("reference"), "{place} is a reference tie: {card}");
        assert_eq!(front(card, "copied_from"), Some("\"Engine\""), "{place} is marked as carried from the original: {card}");
        by_part.insert(front(card, "node").unwrap().to_string(), (front(card, "files").unwrap().to_string(), place.clone()));
    }
    let files: BTreeMap<&str, &str> = by_part.iter().map(|(n, (f, _))| (n.as_str(), f.as_str())).collect();
    // The original's top card's tie is the port's top card's, which stands in its place.
    assert_eq!(files, BTreeMap::from([("/physics.md", "[src/physics.rs, src/step.rs]"), ("/project.md", "[src/main.rs]"), ("/render.md", "[src/render.rs]")]), "{tied:?}");
    // The port's own ties start empty.
    assert!(cope_gate::bindings::read(&w.project.join("map")).is_empty(), "{:?}", cope_gate::bindings::read(&w.project.join("map")));
    // It was one tried act, and the map holds together with the reference ties in it.
    assert_eq!(recorded(&w, kinds::MAP_CHANGE).len(), 1);
    assert!(cope_gate::ontology::check(&w.project.join("map")).problems.is_empty(), "{:?}", cope_gate::ontology::check(&w.project.join("map")).problems);
}

// C4: after bringing in, the comparison of map and code reports no carried connection as 'on the map and not in the
// code', and no fault comes from a reference tie: a file of the port with a name the original ties to a part is not
// set against it.
#[test]
fn after_bringing_in_no_carried_connection_is_on_the_map_and_not_in_the_code_and_no_fault_comes_from_a_reference_tie() {
    let o = original("compared");
    let w = port("reftie-compared");
    bring(&w, &o);
    assert!(!ties(&w).is_empty(), "the reference ties are there");
    let (against, refused) = orc(&w, "map_against_code", json!({}));
    assert!(!refused, "{against}");
    assert_eq!(against["on_the_map_and_not_in_the_code"], 0, "{against}");
    assert_eq!(against["confirmed"], 0, "{against}");
    let top = &against["levels"][0];
    let why = top["cannot_be_seen_in_the_code"][0]["why"].as_str().unwrap_or("");
    assert!(top["cannot_be_seen_in_the_code"][0]["connection"].as_str().unwrap_or("").starts_with("C2: Physics to Render") && why.contains("has no files tied to it yet"), "{against}");
    // The code graph: the port's src/physics.rs is tied to no part, and nothing names a file only the original has.
    let graph = cope_gate::page::code_graph(&w.shared);
    let untied: Vec<&Value> = graph["nodes"].as_array().unwrap().iter().filter(|n| n["title"] == "Tied to no part").flat_map(|n| n["files"].as_array().unwrap()).collect();
    assert!(untied.iter().any(|f| f["file"] == "src/physics.rs"), "{graph}");
    assert!(!graph["nodes"].as_array().unwrap().iter().any(|n| n["title"] == "Physics"), "{graph}");
    let all = graph.to_string();
    for theirs in ["src/step.rs", "src/render.rs", "src/main.rs"] {
        assert!(!all.contains(theirs), "{theirs} is the original's, and is not set against the port: {graph}");
    }
}

// C4: one file of the port tied to a part, and only that is counted; the reference tie stays as it was.
#[test]
fn one_file_of_the_port_tied_to_a_part_is_the_only_one_counted() {
    let o = original("one");
    let w = port("reftie-one");
    bring(&w, &o);
    let before = ties(&w);
    assert!(!before.is_empty(), "the reference ties are there");
    let (said, refused) = orc(&w, "tie_files", json!({ "part": "/physics.md", "files": ["src/physics.cs"], "users_words": "physics.cs is Physics" }));
    assert!(!refused, "{said}");
    let own = cope_gate::bindings::read(&w.project.join("map"));
    assert_eq!(own, BTreeMap::from([("/physics.md".to_string(), vec!["src/physics.cs".to_string()])]));
    // The reference ties are as they were.
    let after = ties(&w);
    for (place, card) in &before {
        assert_eq!(after.get(place), Some(card), "{place}");
    }
    // The comparison counts only that file: Render has none of its own, so the connection cannot be seen yet.
    let against = &said["against_the_code"];
    assert_eq!(against["on_the_map_and_not_in_the_code"], 0, "{against}");
    assert!(against["levels"][0]["cannot_be_seen_in_the_code"][0]["why"].as_str().unwrap().contains("Render has no files tied to it yet"), "{against}");
    // The code graph puts only that file under Physics, and the port's src/physics.rs stays tied to no part.
    let graph = cope_gate::page::code_graph(&w.shared);
    let physics: Vec<&Value> = graph["nodes"].as_array().unwrap().iter().filter(|n| n["title"] == "Physics").flat_map(|n| n["files"].as_array().unwrap()).collect();
    assert_eq!(physics.iter().map(|f| f["file"].as_str().unwrap()).collect::<Vec<_>>(), ["src/physics.cs"], "{graph}");
    let untied: Vec<&Value> = graph["nodes"].as_array().unwrap().iter().filter(|n| n["title"] == "Tied to no part").flat_map(|n| n["files"].as_array().unwrap()).collect();
    assert!(untied.iter().any(|f| f["file"] == "src/physics.rs"), "{graph}");
}

// C4: the map's check still refuses a tie to a part that is not there, of either kind.
#[test]
fn the_maps_check_still_refuses_a_tie_to_a_part_that_is_not_there() {
    let o = original("refused");
    let w = port("reftie-refused");
    bring(&w, &o);
    let map = w.project.join("map");
    assert!(cope_gate::ontology::check(&map).problems.is_empty());
    put(&map.join("bindings").join("reference").join("sound.md"), &text("Binding", "Sound, in the original", "node: /sound.md\nrealisation: reference\nfiles: [src/sound.rs]\n", "# Files\n\n- `src/sound.rs`\n"));
    put(&map.join("bindings").join("music.md"), &text("Binding", "Music, in the code", "node: /music.md\nfiles: [src/physics.cs]\n", "# Files\n\n- `src/physics.cs`\n"));
    let problems = cope_gate::ontology::check(&map).problems;
    assert!(problems.iter().any(|p| p.contains("ties files to /sound.md, and there is no such part")), "{problems:?}");
    assert!(problems.iter().any(|p| p.contains("ties files to /music.md, and there is no such part")), "{problems:?}");
}
