//! One way of copying cards into a map: spec 07, "The first pass of fixes from the walk", C6, the copying step.
//! The step takes a set of cards, marks on each where it came from, tries them on a copy of the map, runs the map's
//! checks, and only then writes. It knows nothing of ports.
//!
//! Each test is on a made-up project whose map holds the project's card and two parts, and which the Gate checks
//! itself. What is read is the reply, the files of the map, the Gate's own check of the map and the Gate's record.

mod common;
use common::book::{put, recorded};
use common::world::{world_with, World};
use cope_gate::copying::{copy_in, Source};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const SAID: &str = "yes, bring those cards in";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

/// A made-up project: a game of two parts, the player connected to the input and the input to the inventory.
fn game(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let map = w.project.join("map");
    put(&map.join("project.md"), &text("Node", "Game", "", "# Purpose\n\nA small game.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n"));
    put(&map.join("input.md"), &text("Node", "Input", "part_of: /project.md\n", "# Purpose\n\nTurns key presses into requests.\n\n# Behaviours\n\n- Reads a key within one frame.\n"));
    put(&map.join("inventory.md"), &text("Node", "Inventory", "part_of: /project.md\n", "# Purpose\n\nHolds what the player carries.\n\n# Behaviours\n\n- Holds at most 20 items.\n"));
    w
}

/// Cards as another project holds them: a part, and a story that walks the parts this map has.
fn sound_set() -> Vec<(String, String)> {
    vec![
        ("/sound.md".to_string(), text("Node", "Sound", "part_of: /project.md\n", "# Purpose\n\nPlays the game's sounds.\n\n# Behaviours\n\n- Plays a sound within one frame.\n")),
        (
            "/stories/picking-up.md".to_string(),
            text("Story", "Picking up an item", "owned_by: /project.md\n", "# Purpose\n\nWalk a pick-up.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses a key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Adds the item |\n"),
        ),
    ]
}

fn on_map(w: &World, card: &str) -> PathBuf {
    w.project.join("map").join(card.trim_start_matches('/'))
}

/// Every file under the map, by its path from the map's folder, with its bytes.
fn every_file(w: &World) -> BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() {
                walk(&e.path(), root, out);
            } else {
                out.insert(e.path().strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), fs::read(e.path()).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    let root = w.project.join("map");
    walk(&root, &root, &mut out);
    out
}

fn as_pairs(set: &[(String, String)]) -> Vec<(&str, &str)> {
    set.iter().map(|(card, text)| (card.as_str(), text.as_str())).collect()
}

/// The day, as the Gate's clock gives it, read before and after a step: the day it marks is one of the two.
fn today() -> String {
    cope_gate::clock::iso_now()[..10].to_string()
}

fn said_lines(of: &Value) -> Vec<String> {
    of.as_array().into_iter().flatten().flat_map(|r| r["said"].as_array().cloned().unwrap_or_default()).filter_map(|s| s.as_str().map(String::from)).collect()
}

#[test]
fn a_sound_set_is_written_with_the_mark_on_every_card_and_passes_the_same_checks_after_writing_as_on_the_copy() {
    let w = game("copying-sound");
    let set = sound_set();
    let from = Source { project: "The other game", commit: Some("4f2a9c1e") };
    let before = today();
    let reply = copy_in(&w.shared, &as_pairs(&set), &from, SAID).unwrap();
    let after = today();
    assert_eq!(reply["applied"], true, "{reply}");

    // Every card is on the map, marked with the project, the day and the commit, and otherwise as it was given.
    for (card, given) in &set {
        let written = fs::read_to_string(on_map(&w, card)).unwrap();
        let day = if written.contains(&format!("copied_on: \"{before}\"\n")) { before.clone() } else { after.clone() };
        let mark = format!("copied_from: \"The other game\"\ncopied_on: \"{day}\"\ncopied_at_commit: \"4f2a9c1e\"\n");
        let expected = given.replacen("status: draft\n---\n", &format!("status: draft\n{mark}---\n"), 1);
        assert_eq!(written, expected, "{card}");
    }

    // The checks were met on the copy, and the map, read by the same check after writing, still holds together.
    assert!(reply["checks_met"].as_array().unwrap().iter().any(|c| c["tool"] == "the map holds together"), "{reply}");
    let found = cope_gate::ontology::check(&w.project.join("map"));
    assert!(found.problems.is_empty(), "{:?}", found.problems);
    let verdicts: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == kinds::VERDICT && e["body"]["tool"] == "the map holds together").map(|e| e["body"].clone()).collect();
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0]["exit_code"], 0, "{verdicts:?}");

    // One act of the record holds it, with the user's words, and says it was made.
    let changes = recorded(&w, kinds::MAP_CHANGE);
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(changes[0]["users_words"], SAID);
    assert_eq!(recorded(&w, kinds::MAP_CHANGE_APPLIED).len(), 1);
}

#[test]
fn a_card_from_a_project_with_no_commit_is_marked_with_the_project_and_the_day_alone() {
    let w = game("copying-no-commit");
    let set = sound_set();
    let from = Source { project: "A folder of cards", commit: None };
    let reply = copy_in(&w.shared, &as_pairs(&set[..1]), &from, SAID).unwrap();
    assert_eq!(reply["applied"], true, "{reply}");
    let written = fs::read_to_string(on_map(&w, "/sound.md")).unwrap();
    assert!(written.contains("status: draft\ncopied_from: \"A folder of cards\"\ncopied_on: \""), "{written}");
    assert!(!written.contains("copied_at_commit"), "{written}");
}

#[test]
fn a_set_with_a_fault_the_checks_catch_leaves_the_map_unchanged_byte_for_byte_and_the_fault_is_named() {
    let w = game("copying-fault");
    let before = every_file(&w);
    // A sound part, and a story that jumps from the player to the inventory with nothing between.
    let mut set = sound_set();
    set[1].1 = text("Story", "Picking up an item", "owned_by: /project.md\n", "# Purpose\n\nWalk a pick-up.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses a key |\n| 2 | Inventory | Adds the item |\n");
    let from = Source { project: "The other game", commit: Some("4f2a9c1e") };
    let reply = copy_in(&w.shared, &as_pairs(&set), &from, SAID).unwrap();
    assert_eq!(reply["applied"], false, "{reply}");
    assert!(said_lines(&reply["checks_not_met"]).iter().any(|s| s.contains("nothing connects Player and Inventory")), "{reply}");

    assert_eq!(every_file(&w), before, "no card is new and every file of the map is as it was");
    assert!(recorded(&w, kinds::MAP_CHANGE_APPLIED).is_empty());
    assert_eq!(recorded(&w, kinds::MAP_CHANGE_REFUSED).len(), 1);
}

#[test]
fn a_card_with_no_front_matter_cannot_be_marked_and_nothing_is_written() {
    let w = game("copying-no-front");
    let before = every_file(&w);
    let mut set = sound_set();
    set[1].1 = "# Picking up an item\n\nNo front matter.\n".to_string();
    let from = Source { project: "The other game", commit: None };
    let no = copy_in(&w.shared, &as_pairs(&set), &from, SAID);
    assert_eq!(no, Err("/stories/picking-up.md has no front matter, so where it came from cannot be marked on it".to_string()));
    // A mark that would add lines of its own to the front matter is not made either.
    let sound = sound_set();
    let broken = Source { project: "The other game\nstatus: stable", commit: None };
    assert_eq!(copy_in(&w.shared, &as_pairs(&sound), &broken, SAID), Err("where the cards came from is named by the project, on one line".to_string()));
    assert_eq!(every_file(&w), before);
    assert!(recorded(&w, kinds::MAP_CHANGE).is_empty());
}

// Spec 07, C6 and decision 63: a card that already carries the mark, as a carried set is given marked, is taken as it
// is and not marked twice; and the day the reply gives is the day on the card, not the day of the copy.
#[test]
fn a_card_that_already_carries_the_mark_is_taken_as_it_is_and_the_day_is_the_one_on_it() {
    let w = game("copying-marked");
    let given = text("Node", "Sound", "part_of: /project.md\ncopied_from: \"The other game\"\ncopied_on: \"2020-01-02\"\n", "# Purpose\n\nPlays the game's sounds.\n");
    let from = Source { project: "The other game", commit: None };
    let reply = copy_in(&w.shared, &[("/sound.md", given.as_str())], &from, SAID).unwrap();
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(fs::read_to_string(on_map(&w, "/sound.md")).unwrap(), given, "taken as it is, byte for byte");
    assert_eq!(reply["copied_from"]["on"], "2020-01-02", "{reply}");
}

// Decision 63: the map's own cards go into the same tried act as the copied set, with no mark on them. If the checks
// fail, none of it is written; if they are met, the own card is written as given and the copied cards are marked.
#[test]
fn the_maps_own_cards_go_into_the_same_tried_act_with_no_mark() {
    let w = game("copying-own");
    let own_text = fs::read_to_string(on_map(&w, "/project.md")).unwrap().replace("A small game.\n", "A small game.\n\nWith sound.\n");
    let own = [("/project.md", own_text.as_str())];
    let from = Source { project: "The other game", commit: None };

    // A faulty set beside a sound own card: nothing is written, the own card neither.
    let before = every_file(&w);
    let mut faulty = sound_set();
    faulty[1].1 = text("Story", "Picking up an item", "owned_by: /project.md\n", "# Purpose\n\nWalk a pick-up.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses a key |\n| 2 | Inventory | Adds the item |\n");
    let no = cope_gate::copying::copy_in_with(&w.shared, &as_pairs(&faulty), &own, &from, SAID).unwrap();
    assert_eq!(no["applied"], false, "{no}");
    assert_eq!(every_file(&w), before);

    let set = sound_set();
    let reply = cope_gate::copying::copy_in_with(&w.shared, &as_pairs(&set), &own, &from, SAID).unwrap();
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(fs::read_to_string(on_map(&w, "/project.md")).unwrap(), own_text, "the own card is written as given, with no mark");
    for (card, _) in &set {
        let written = fs::read_to_string(on_map(&w, card)).unwrap();
        assert_eq!(written.matches("copied_from: \"The other game\"\n").count(), 1, "{written}");
    }
    // One act of the record, two tries: the faulty one and this one.
    assert_eq!(recorded(&w, kinds::MAP_CHANGE).len(), 2);
    assert_eq!(recorded(&w, kinds::MAP_CHANGE_APPLIED).len(), 1);
}
