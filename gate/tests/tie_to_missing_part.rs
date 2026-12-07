//! The Gate's check of a map refuses a tie to a part that is not there: spec 07, D5, "The map's checks catch what
//! these acts could leave behind".
//!
//! Each test writes a made-up folder of cards and runs the Gate's own check of a map on it, the one every change
//! of a map is put to. Nothing here reaches inside the check: what is read is what it found.

mod common;
use common::book::{call, put};
use common::world::world_with;
use cope_gate::ontology;
use serde_json::json;
use std::fs;
use std::path::PathBuf;

const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n";
const INPUT: &str = "---\ntype: Node\ntitle: \"Input\"\ndescription: \"Reads keys.\"\npart_of: /project.md\n---\n\n# Purpose\n\nTurns key presses into requests.\n\n# Behaviours\n\n- Reads a key within one frame.\n";
const INVENTORY: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"Holds items.\"\npart_of: /project.md\n---\n\n# Purpose\n\nHolds what the player carries.\n\n# Behaviours\n\n- Holds at most 20 items.\n";
const TIE: &str = "---\ntype: Binding\ntitle: \"Inventory, in the code\"\ndescription: \"The files that realise Inventory.\"\nnode: /inventory.md\nfiles: [inventory.py]\nstate: unverified\nstatus: draft\n---\n\n# Realises\n\n[Inventory](/inventory.md)\n\n# Files\n\n- `inventory.py`\n";

/// A made-up map: the project, the part Input, a tie of one file to the part Inventory, and Inventory's own card
/// only where `with_the_part` says so.
fn map(name: &str, with_the_part: bool) -> PathBuf {
    let bundle = std::env::temp_dir().join(format!("cope-tie-to-missing-part-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&bundle);
    fs::create_dir_all(bundle.join("bindings")).unwrap();
    fs::write(bundle.join("project.md"), PROJECT).unwrap();
    fs::write(bundle.join("input.md"), INPUT).unwrap();
    fs::write(bundle.join("bindings").join("inventory.md"), TIE).unwrap();
    if with_the_part {
        fs::write(bundle.join("inventory.md"), INVENTORY).unwrap();
    }
    bundle
}

#[test]
fn a_tie_to_a_part_that_is_not_on_the_map_fails_the_check_and_the_part_is_named() {
    let bundle = map("missing", false);
    let found = ontology::check(&bundle);
    // The tie is the one thing that cannot be so, and the check names the part and the card that ties to it.
    assert_eq!(found.problems.len(), 1, "{:?}", found.problems);
    assert!(found.problems[0].contains("/inventory.md, and there is no such part"), "{}", found.problems[0]);
    assert!(found.problems[0].contains("/bindings/inventory.md"), "{}", found.problems[0]);
    // What a person running the check is told says so too, and does not say the map holds together.
    let said = ontology::said(&found);
    assert!(said.contains("PROBLEMS (1):") && said.contains("/inventory.md, and there is no such part"), "{said}");
    assert!(!said.contains("The map holds together."), "{said}");
    let _ = fs::remove_dir_all(&bundle);
}

#[test]
fn the_same_map_with_the_part_there_passes_the_check() {
    let bundle = map("there", true);
    let found = ontology::check(&bundle);
    assert!(found.problems.is_empty(), "{:?}", found.problems);
    assert!(ontology::said(&found).starts_with("The map holds together."));
    let _ = fs::remove_dir_all(&bundle);
}

#[test]
fn a_connection_to_something_outside_means_what_it_did() {
    // With the part there, Player is on no card: the connection C1 reaches something outside, and is no problem.
    let bundle = map("outside-there", true);
    assert!(ontology::check(&bundle).problems.is_empty());
    let _ = fs::remove_dir_all(&bundle);
    // With the part gone, the connection C2 names Inventory, which is now outside too. The connection is still no
    // problem: the one problem is the tie, and none speaks of a connection.
    let bundle = map("outside-missing", false);
    let problems = ontology::check(&bundle).problems;
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(!problems.iter().any(|p| p.contains("C1") || p.contains("C2") || p.contains("connection")), "{problems:?}");
    let _ = fs::remove_dir_all(&bundle);
}

const TWO_TIE: &str = "---
type: Binding
title: \"Inventory, in the code\"
description: \"The files that realise Inventory.\"
node: /inventory.md
files: [inventory.py, backpack.py]
state: unverified
status: draft
---

# Realises

[Inventory](/inventory.md)

# Files

- `inventory.py`
- `backpack.py`
";

/// A made-up map whose tie card holds two files and whose part was removed by hand.
fn two_files(name: &str) -> PathBuf {
    let bundle = map(name, false);
    fs::write(bundle.join("bindings").join("inventory.md"), TWO_TIE).unwrap();
    bundle
}

#[test]
fn the_check_names_the_card_the_part_and_both_files_and_keeps_its_words() {
    let bundle = two_files("two-files");
    let problems = ontology::check(&bundle).problems;
    assert_eq!(problems.len(), 1, "{problems:?}");
    let said = &problems[0];
    assert!(said.contains("The card at /bindings/inventory.md ties files to /inventory.md, and there is no such part"), "{said}");
    assert!(said.contains("inventory.py") && said.contains("backpack.py"), "{said}");
    let _ = fs::remove_dir_all(&bundle);
}

#[test]
fn the_function_gives_each_dead_tie_with_its_card_its_part_and_every_file() {
    let bundle = two_files("function");
    let dead = ontology::dead_ties(&bundle);
    assert_eq!(dead.len(), 1, "{dead:?}");
    assert_eq!(dead[0].card, "/bindings/inventory.md");
    assert_eq!(dead[0].part, "/inventory.md");
    assert_eq!(dead[0].files, ["inventory.py", "backpack.py"]);
    let _ = fs::remove_dir_all(&bundle);
    let there = map("function-there", true);
    assert!(ontology::dead_ties(&there).is_empty());
    let _ = fs::remove_dir_all(&there);
}

#[test]
fn a_change_to_the_map_through_the_orcs_change_card_is_refused_with_the_same_words() {
    let w = world_with("tie-to-missing-part-change", json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let at = w.project.join("map");
    put(&at.join("project.md"), PROJECT);
    put(&at.join("input.md"), INPUT);
    put(&at.join("bindings").join("inventory.md"), TWO_TIE);
    let (reply, _) = call(&w, "change_card", &json!({ "card": "/input.md", "steps": [{ "op": "set_front", "key": "description", "new": "Reads the keys." }], "users_words": "yes, change it" }));
    assert_eq!(reply["applied"], false, "{reply}");
    let said = reply["checks_not_met"].to_string();
    assert!(said.contains("ties files to /inventory.md, and there is no such part"), "{said}");
    assert!(said.contains("/bindings/inventory.md") && said.contains("inventory.py") && said.contains("backpack.py"), "{said}");
}
