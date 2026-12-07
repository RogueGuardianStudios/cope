//! A line makes its section: spec 07, "The first pass of fixes from the walk", D4, at the seam "The Orc's tools:
//! the step that changes one card".
//!
//! Each test is on a made-up project whose map the Gate checks itself. A line is added through the Orc's tool that
//! changes a card, and what is read is the reply, the card on the map, the map's standing and the Gate's own check
//! of the made-up map. Nothing here reaches inside the Gate.

mod common;
use common::book::{call, put, tools};
use common::world::{world_with, World};
use cope_gate::ontology;
use serde_json::{json, Value};
use std::fs;

const SAID: &str = "yes, add that line";

/// The project's card: a purpose and behaviours, and no section called Scenes.
const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n";

fn game(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    put(&w.project.join("map").join("project.md"), PROJECT);
    w
}

fn add(w: &World, section: &str, line: &str) -> (Value, bool) {
    call(w, "change_card", &json!({ "card": "/project.md", "steps": [{ "op": "add_line", "section": section, "new": line }], "users_words": SAID }))
}

fn project_card(w: &World) -> String {
    fs::read_to_string(w.project.join("map").join("project.md")).unwrap().replace("\r\n", "\n")
}

/// The map's checks, run on the made-up map: the Gate's standing of it, and the Gate's own check of its folder.
fn map_holds_together(w: &World) {
    let (stands, refused) = call(w, "map_standing", &json!({}));
    assert!(!refused, "{stands}");
    assert_eq!(stands["holds_together"], true, "{stands}");
    let found = ontology::check(&w.project.join("map"));
    assert!(found.problems.is_empty(), "{:?}", found.problems);
}

#[test]
fn a_line_added_to_a_section_the_card_has_not_got_makes_it_at_the_end_of_the_card() {
    let w = game("line-makes-scenes");
    assert!(!project_card(&w).contains("Scenes"));
    let (reply, refused) = add(&w, "Scenes", "The title screen.");
    assert!(!refused, "{reply}");
    assert_eq!(reply["applied"], true, "{reply}");

    // The card is read: what was there is as it was, and the section with its one line is at its end.
    let card = project_card(&w);
    assert_eq!(card.trim_end(), format!("{}\n\n# Scenes\n\n- The title screen.", PROJECT.trim_end()), "{card}");
    map_holds_together(&w);

    // A second line goes into the section now there, under the first, and no second section is made.
    let (reply, refused) = add(&w, "Scenes", "The first level.");
    assert!(!refused && reply["applied"] == true, "{reply}");
    let card = project_card(&w);
    assert_eq!(card.matches("# Scenes").count(), 1, "{card}");
    assert!(card.trim_end().ends_with("# Scenes\n\n- The title screen.\n- The first level."), "{card}");
    map_holds_together(&w);
}

#[test]
fn any_name_makes_its_section_and_the_last_one_made_is_at_the_end() {
    let w = game("line-makes-any");
    for (section, line) in [("Scenes", "The title screen."), ("Sounds to make", "A chime when an item is picked up."), ("Out of scope", "Playing online.")] {
        let (reply, refused) = add(&w, section, line);
        assert!(!refused && reply["applied"] == true, "{section}: {reply}");
        let card = project_card(&w);
        assert!(card.trim_end().ends_with(&format!("# {section}\n\n- {line}")), "{section} is made at the end of the card: {card}");
    }
    let card = project_card(&w);
    assert!(card.contains("# Behaviours\n\n- Runs at 60 frames a second.\n\n# Scenes\n\n- The title screen.\n\n# Sounds to make\n\n- A chime when an item is picked up.\n\n# Out of scope\n\n- Playing online."), "{card}");
    map_holds_together(&w);
}

#[test]
fn a_section_name_on_more_than_one_line_is_refused_and_nothing_is_written() {
    let w = game("line-makes-two-lines");
    let before = project_card(&w);
    let (reply, _) = add(&w, "Scenes\n# Purpose", "The title screen.");
    assert_ne!(reply["applied"], true, "{reply}");
    assert_eq!(project_card(&w), before);
}

#[test]
fn the_description_of_the_tool_that_changes_a_card_says_a_line_makes_its_section() {
    let w = game("line-makes-said");
    let listing = tools(&w);
    let change = listing.iter().find(|t| t["name"] == "change_card").expect("the list holds change_card");
    let said = change["description"].as_str().unwrap();
    assert!(said.contains("add_line makes the section it names, whatever its name, at the end of the card when the card has none, and adds the line to it"), "{said}");
}
