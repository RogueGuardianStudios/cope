//! Looking at another project's map: spec 07, "The first pass of fixes from the walk", C1 and C2, the look. An act of
//! the Orc's, called from the port's project with the original's folder: the Gate itself reads the original's settings
//! and its folder of cards, read only, with no Runner started, and returns the original's name, how many parts,
//! connections, behaviours, stories and journeys it found, and how many links to cards that are not carried will be
//! turned into plain words. Nothing is written, in the original or in the port. Where the original has no map the
//! reply says so and tells the user to run COPE in the original's folder first. Two made-up projects in temp folders.

mod common;
use common::book::{put, sent};
use common::machine::listing;
use common::world::*;
use cope_gate::gate::lock;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

/// The act's name.
const LOOK: &str = "look_at_map";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

const CONNECTIONS: &str = "# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Game | Physics | Bodies to move |\n| C2 | Physics | Render | Where each body is |\n";

/// A made-up original in a folder of its own: a physics engine whose map, in the folder its settings name, holds two
/// parts under its top card, two connections, three behaviours (one on the top card, one on each part), one story,
/// one journey, and links from a part to a spec and from the story to a chart, which are not carried, and from the
/// part to the other part, which is. Its record and settings are beside the map. The folder of cards is named
/// `cards` and not `map`, so the look is seen to read the original's own settings.
struct Original {
    root: PathBuf,
}

impl Drop for Original {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn original(name: &str) -> Original {
    let root = std::env::temp_dir().join(format!("cope-test-look-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let cards = root.join("cards");
    let o = |at: &str, t: String| put(&cards.join(at), &t);
    o("engine.md", text("Node", "Engine", "kind: project\n", &format!("# Purpose\n\nA physics engine for small games.\n\n# Behaviours\n\n- Steps the world 60 times a second.\n\n{CONNECTIONS}")));
    o("physics.md", text("Node", "Physics", "part_of: /engine.md\n", "# Purpose\n\nMoves bodies. It follows [the stepping spec](/specs/stepping.md) and hands its results to [Render](/render.md).\n\n# Behaviours\n\n- Moves a body within one step.\n"));
    o("render.md", text("Node", "Render", "part_of: /engine.md\n", "# Purpose\n\nDraws the bodies.\n\n# Behaviours\n\n- Draws every body each frame.\n"));
    o("stories/moving.md", text("Story", "Moving a body", "owned_by: /engine.md\n", "# Purpose\n\nWalk a move, as [the chart](/charts/engine.md) settled it.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Game | Asks for a body to move |\n| 2 | Physics | Moves it |\n| 3 | Render | Draws it where it is |\n"));
    o("journeys/playing.md", text("Journey", "Playing a level", "owned_by: /engine.md\n", "# Purpose\n\nWhat a player does in one level.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Pushes a crate | The crate move | [Moving a body](/stories/moving.md) |\n"));
    o("specs/stepping.md", text("Spec", "Stepping the world", "", "# Problem\n\nThe world is stepped.\n"));
    o("charts/engine.md", text("Chart", "Charting the engine", "", "# Destination\n\nAn engine.\n"));
    o("facts/code-graph.md", text("Note", "The code graph", "", "# Purpose\n\nWhat uses what.\n"));
    o("index.md", "# Index\n\n- [Engine](/engine.md)\n".to_string());
    put(&root.join(".cope").join("settings.json"), "{\"cards\": \"cards\"}");
    put(&root.join(".cope").join("gate").join("ledger.jsonl"), "{\"n\": 1}\n");
    put(&root.join("src").join("physics.rs"), "fn step() {}\n");
    Original { root }
}

/// A port just set up: its map, in `map`, holds its own top card and nothing else.
fn port(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map" }));
    put(&w.project.join("map").join("project.md"), &text("Node", "Engine port", "kind: project\n", "# Purpose\n\nThe engine, written again in a new language.\n\n# Behaviours\n\nNone decided yet.\n"));
    w
}

/// One call of the Orc's, as the Orc makes it, and what it is told: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn folder(o: &Original) -> String {
    o.root.to_string_lossy().into_owned()
}

#[test]
fn the_look_is_an_act_of_the_orcs_that_takes_the_originals_folder() {
    let w = port("look-listed");
    let listed = sent(&w, "tools/list", json!({}));
    let tool = listed["tools"].as_array().unwrap().iter().find(|t| t["name"] == LOOK).unwrap_or_else(|| panic!("no {LOOK} among the Orc's tools"));
    assert_eq!(tool["inputSchema"]["required"], json!(["original"]), "{tool}");
    assert!(!tool["description"].as_str().unwrap().is_empty());
}

// C2: the look returns the original's name and the six counts, the count of links matching the list the carried set
// gives. C1: the Gate itself reads, with no Runner started, and nothing is written in the original or in the port's
// folder of cards.
#[test]
fn the_look_returns_the_name_and_the_six_counts_and_writes_nothing() {
    let o = original("counts");
    let w = port("look-counts");
    let (original_before, cards_before) = (listing(&o.root), listing(&w.project.join("map")));
    let (said, refused) = orc(&w, LOOK, json!({ "original": folder(&o) }));
    assert!(!refused, "{said}");
    assert_eq!(said["original"], "Engine", "{said}");
    assert_eq!(said["parts"], 2, "{said}");
    assert_eq!(said["connections"], 2, "{said}");
    assert_eq!(said["behaviours"], 3, "{said}");
    assert_eq!(said["stories"], 1, "{said}");
    assert_eq!(said["journeys"], 1, "{said}");
    assert_eq!(said["links_turned_into_words"], 2, "{said}");
    // The count of links is the length of the list the carried set gives.
    let carried = cope_gate::bringin::bring(&o.root, &o.root.join("cards"), &w.project.join("map")).unwrap();
    assert_eq!(said["links_turned_into_words"], carried.turned.len(), "{said}");
    // Every file of the original is the same byte for byte, and so is the port's folder of cards.
    assert_eq!(listing(&o.root), original_before, "the original is unchanged");
    assert_eq!(listing(&w.project.join("map")), cards_before, "the port's folder of cards is unchanged");
    // No Runner was started for it.
    assert!(lock(&w.shared).sessions.is_empty(), "no Runner is started for a look");
}

// The reply is the name and the counts: no card's text is in it, and nothing the look read is put on the record
// beyond the act's own call and reply.
#[test]
fn the_reply_and_the_record_hold_no_cards_text() {
    let o = original("record");
    let w = port("look-record");
    let before = w.entries().len();
    let (said, refused) = orc(&w, LOOK, json!({ "original": folder(&o) }));
    assert!(!refused, "{said}");
    let added: Vec<Value> = w.entries().into_iter().skip(before).collect();
    assert_eq!(added.len(), 2, "the call and its reply, and nothing else: {added:?}");
    let all = serde_json::to_string(&added).unwrap();
    for words in ["Moves bodies", "Draws every body", "Pushes a crate", "Stepping the world", "Bodies to move"] {
        assert!(!all.contains(words), "{words} is on the record: {all}");
    }
}

// C1: where the original has no map, nothing is written, and the reply says so and tells the user to run COPE in the
// original's folder first.
#[test]
fn an_original_with_no_map_gives_the_words_and_writes_nothing() {
    let w = port("look-no-map");
    let cards_before = listing(&w.project.join("map"));
    // A folder of code that was never set up for COPE; one set up whose folder of cards is not there; and one set up
    // whose folder of cards holds no card for the project.
    let none = original("no-settings");
    fs::remove_dir_all(none.root.join(".cope")).unwrap();
    let no_cards = original("no-cards");
    fs::remove_dir_all(no_cards.root.join("cards")).unwrap();
    let no_top = original("no-top");
    fs::remove_file(no_top.root.join("cards").join("engine.md")).unwrap();
    for o in [&none, &no_cards, &no_top] {
        let before = listing(&o.root);
        let (said, refused) = orc(&w, LOOK, json!({ "original": folder(o) }));
        assert!(!refused, "{said}");
        assert_eq!(said["has_a_map"], false, "{said}");
        let why = said["why"].as_str().unwrap();
        assert!(why.contains("no map") && why.contains("run COPE in") && why.contains(&folder(o)), "{why}");
        assert!(said.get("parts").is_none(), "{said}");
        assert_eq!(listing(&o.root), before, "nothing is written in the original");
    }
    assert_eq!(listing(&w.project.join("map")), cards_before, "nothing is written in the port's folder of cards");
    assert!(lock(&w.shared).sessions.is_empty());
}

// The act judges the path it is given, as the source folder is judged: a whole path on this machine, to a folder
// that is there.
#[test]
fn a_folder_that_is_not_a_whole_path_on_this_machine_is_refused() {
    let w = port("look-path");
    let missing = std::env::temp_dir().join(format!("cope-test-look-missing-{}", std::process::id())).to_string_lossy().into_owned();
    let cards_before = listing(&w.project.join("map"));
    let itself = w.project.to_string_lossy().into_owned();
    for (wrong, why) in [("not/a/whole/path", "whole path"), (r"\\server\share\original", "whole path"), ("//server/share/original", "whole path"), ("", "whole path"), (missing.as_str(), "no folder"), (itself.as_str(), "this project itself")] {
        let (said, refused) = orc(&w, LOOK, json!({ "original": wrong }));
        assert!(refused, "{wrong}: {said}");
        assert!(said["why"].as_str().unwrap().contains(why), "{wrong}: {said}");
    }
    let (said, refused) = orc(&w, LOOK, json!({}));
    assert!(refused && said["why"].as_str().unwrap().contains("whole path"), "{said}");
    assert_eq!(listing(&w.project.join("map")), cards_before);
}
