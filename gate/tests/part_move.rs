//! Moving a part: spec 07, "The first pass of fixes from the walk", D3, at the seam "The Orc's tools: new acts for
//! removing a part, moving a part, ...", and the one check renaming and moving share, that no name on the map comes
//! to mean another part (decision 47 of the plan's reviews).
//!
//! Each test is on a made-up project whose map the Gate checks itself. A part is moved through the Orc's tool for
//! it, and what is read is the reply, the cards on the map, the record, the map's standing and the Gate's own check
//! of the made-up map. Nothing here reaches inside the Gate.

mod common;
use common::book::{call, put, recorded, tools};
use common::machine::{answer, machine};
use common::world::{world_with, World};
use cope_gate::names::kinds;
use cope_gate::ontology;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const SAID: &str = "yes, put the pouch inside the inventory";

/// The project: Input, Inventory, Shop and Pouch. Nothing on the project's card names Pouch.
const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n| C3 | Inventory | Shop | Items to sell |\n";
const INPUT: &str = "---\ntype: Node\ntitle: \"Input\"\ndescription: \"Reads keys.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nTurns key presses into requests.\n";
const INVENTORY: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"Holds items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds what the player carries.\n";
/// The shop has a part of its own called Inventory: its stock.
const SHOP: &str = "---\ntype: Node\ntitle: \"Shop\"\ndescription: \"Sells items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nBuys and sells items.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Counter | Inventory | What is sold |\n";
const COUNTER: &str = "---\ntype: Node\ntitle: \"Counter\"\ndescription: \"Takes payment.\"\npart_of: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nTakes the coins.\n";
const STOCK: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"What the shop has.\"\npart_of: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWhat there is to sell.\n";
/// The part that is moved. Its connection names the project's Inventory, a part beside it, from its inner part Clasp.
const POUCH: &str = "---\ntype: Node\ntitle: \"Pouch\"\ndescription: \"Holds coins.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds the player's coins.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Clasp | Inventory | Coins |\n";
const CLASP: &str = "---\ntype: Node\ntitle: \"Clasp\"\ndescription: \"Keeps it shut.\"\npart_of: /pouch.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nKeeps the pouch shut.\n";
/// A story of the pouch.
const OPENING: &str = "---\ntype: Story\ntitle: \"Opening the pouch\"\ndescription: \"The pouch is opened.\"\nowned_by: /pouch.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk an opening.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Clasp | Opens |\n";
/// The pouch's tie to its files.
const TIE: &str = "---\ntype: Binding\ntitle: \"Pouch, in the code\"\ndescription: \"The files that realise Pouch.\"\nnode: /pouch.md\nfiles: [pouch.py]\nstate: unverified\nstatus: draft\n---\n\n# Realises\n\n[Pouch](/pouch.md)\n\n# Files\n\n- `pouch.py`\n";
const PICK_UP: &str = "---\ntype: Story\ntitle: \"Picking up an item\"\ndescription: \"The player picks an item up.\"\nowned_by: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a pick-up from the key press.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses the pick-up key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Adds the item |\n";

const CARDS: [(&str, &str); 10] = [
    ("project.md", PROJECT),
    ("input.md", INPUT),
    ("inventory.md", INVENTORY),
    ("shop.md", SHOP),
    ("shop/counter.md", COUNTER),
    ("shop/stock.md", STOCK),
    ("pouch.md", POUCH),
    ("pouch/clasp.md", CLASP),
    ("stories/opening.md", OPENING),
    ("bindings/pouch.md", TIE),
];

fn settings() -> Value {
    json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] })
}

/// The game, with the cards given in place of those at the same places, or beside them.
fn game_with(name: &str, instead: &[(&str, &str)]) -> World {
    let w = world_with(name, settings());
    let map = w.project.join("map");
    for (at, text) in CARDS.iter().chain([("stories/picking-up.md", PICK_UP)].iter()) {
        let text = instead.iter().find(|(i, _)| i == at).map(|(_, t)| *t).unwrap_or(text);
        put(&map.join(at), text);
    }
    for (at, text) in instead {
        if !map.join(at).exists() {
            put(&map.join(at), text);
        }
    }
    w
}

fn game(name: &str) -> World {
    game_with(name, &[])
}

fn read(w: &World, at: &str) -> String {
    fs::read_to_string(w.project.join("map").join(at)).unwrap().replace("\r\n", "\n")
}

/// Every card of the map by its path, with the line that says when it last changed left out.
fn all_cards(w: &World) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let text = fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
                let kept: Vec<&str> = text.lines().filter(|l| !l.starts_with("generated:")).collect();
                out.insert(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), kept.join("\n"));
            }
        }
    }
    let mut out = BTreeMap::new();
    let root = w.project.join("map");
    walk(&root, &root, &mut out);
    out
}

/// The map's checks, run on the made-up map: the Gate's standing of it, and the Gate's own check of its folder.
fn map_holds_together(w: &World) {
    let (stands, refused) = call(w, "map_standing", &json!({}));
    assert!(!refused, "{stands}");
    assert_eq!(stands["holds_together"], true, "{stands}");
    let found = ontology::check(&w.project.join("map"));
    assert!(found.problems.is_empty(), "{:?}", found.problems);
}

fn move_part(w: &World, part: &str, into: &str) -> (Value, bool) {
    call(w, "move_part", &json!({ "part": part, "into": into, "users_words": SAID }))
}

#[test]
fn a_part_with_an_inner_part_a_story_and_a_tie_is_moved_and_only_what_it_says_it_is_part_of_changes() {
    let w = game("part-move");
    map_holds_together(&w);
    let before = all_cards(&w);
    let (reply, refused) = move_part(&w, "/pouch.md", "/inventory.md");
    assert!(!refused, "{reply}");
    assert_eq!(reply["applied"], true, "{reply}");

    // Its card stays in its old folder, and says it is part of the inventory: nothing else on it changes.
    assert_eq!(read(&w, "pouch.md"), POUCH.replace("part_of: /project.md\n", "part_of: /inventory.md\n"));
    assert!(!w.project.join("map").join("inventory").exists(), "no folder is made for it under the inventory");
    // Its inner part, its story and its tie go with it unchanged; so does every other card.
    let after = all_cards(&w);
    assert_eq!(after.len(), before.len(), "no card is made or taken away");
    for (at, text) in &before {
        if at != "pouch.md" {
            assert_eq!(after.get(at), Some(text), "{at} is as it was");
        }
    }
    assert_eq!(read(&w, "pouch/clasp.md"), CLASP);
    assert_eq!(read(&w, "stories/opening.md"), OPENING);
    assert_eq!(read(&w, "bindings/pouch.md"), TIE);

    // The map reads the pouch as a part of the inventory.
    let map = ontology::read(&w.project.join("map"));
    let pouch = map.iter().find(|c| c.path == "/pouch.md").unwrap();
    assert_eq!(pouch.part_of.as_deref(), Some("/inventory.md"));

    // The record keeps the user's words.
    let kept = recorded(&w, kinds::PART_MOVED);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["card"], "/pouch.md");
    assert_eq!(kept[0]["was_part_of"], "/project.md");
    assert_eq!(kept[0]["now_part_of"], "/inventory.md");
    assert_eq!(kept[0]["users_words"], SAID);

    map_holds_together(&w);
}

#[test]
fn the_tool_for_moving_a_part_is_listed_with_what_it_takes() {
    let w = game("part-move-listed");
    let listing = tools(&w);
    let tool = listing.iter().find(|t| t["name"] == "move_part").expect("the list holds move_part");
    for argument in ["part", "into", "users_words"] {
        assert!(tool["inputSchema"]["properties"][argument].is_object(), "move_part takes {argument}: {tool}");
    }
    let said = tool["description"].as_str().unwrap();
    assert!(said.contains("card's file stays where it is"), "{said}");
}

/// A refusal: nothing is written on any card, and nothing is recorded as moved.
fn refused_and_nothing_written(w: &World, before: &BTreeMap<String, String>, reply: &Value, refused: bool) {
    assert!(refused, "{reply}");
    assert_ne!(reply["applied"], true, "{reply}");
    assert_eq!(&all_cards(w), before, "every card is unchanged");
    assert!(recorded(w, kinds::PART_MOVED).is_empty(), "nothing is recorded as moved");
}

/// The project's card with a connection that names the pouch, and a story of the project with a step it takes.
const PROJECT_NAMING_POUCH: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n| C3 | Inventory | Shop | Items to sell |\n| C4 | Inventory | Pouch | Coins picked up |\n";
const PICK_UP_INTO_POUCH: &str = "---\ntype: Story\ntitle: \"Picking up an item\"\ndescription: \"The player picks an item up.\"\nowned_by: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a pick-up from the key press.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses the pick-up key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Adds the item |\n| 4 | Pouch | Takes the coins |\n";

#[test]
fn a_part_that_a_connection_or_a_story_step_still_names_where_it_is_is_refused_with_the_list() {
    let w = game_with("part-move-still-named", &[("project.md", PROJECT_NAMING_POUCH), ("stories/picking-up.md", PICK_UP_INTO_POUCH)]);
    map_holds_together(&w);
    let before = all_cards(&w);
    let (reply, refused) = move_part(&w, "/pouch.md", "/inventory.md");
    refused_and_nothing_written(&w, &before, &reply, refused);
    // The list: the connection by its card and its name, and the story's step by its card and its number.
    let said = reply["why"].as_str().unwrap();
    assert!(said.contains("C4 on /project.md"), "{said}");
    assert!(said.contains("step 4 of /stories/picking-up.md"), "{said}");
    assert!(!said.contains("C2 on") && !said.contains("step 3 of"), "only what names the pouch is listed: {said}");
    map_holds_together(&w);
}

#[test]
fn a_part_cannot_be_moved_into_itself_or_into_a_part_inside_it() {
    let w = game("part-move-into-itself");
    let before = all_cards(&w);
    for into in ["/pouch.md", "/pouch/clasp.md"] {
        let (reply, refused) = move_part(&w, "/pouch.md", into);
        refused_and_nothing_written(&w, &before, &reply, refused);
        assert!(reply["why"].as_str().unwrap().contains("into itself or into a part inside it"), "{into}: {reply}");
    }
    map_holds_together(&w);
}

#[test]
fn the_projects_own_card_cannot_be_moved() {
    let w = game("part-move-project");
    let before = all_cards(&w);
    let (reply, refused) = move_part(&w, "/project.md", "/inventory.md");
    refused_and_nothing_written(&w, &before, &reply, refused);
    assert!(reply["why"].as_str().unwrap().contains("project's own card cannot be moved"), "{reply}");
    map_holds_together(&w);
}

/// A part of the inventory's own, titled as the pouch is, in other letters.
const INNER_POUCH: &str = "---\ntype: Node\ntitle: \"POUCH\"\ndescription: \"A pocket of the inventory.\"\npart_of: /inventory.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA pocket.\n";

#[test]
fn a_move_that_would_put_a_part_beside_one_with_the_same_title_is_refused() {
    let w = game_with("part-move-sibling", &[("inventory/pocket.md", INNER_POUCH)]);
    map_holds_together(&w);
    let before = all_cards(&w);
    let (reply, refused) = move_part(&w, "/pouch.md", "/inventory.md");
    refused_and_nothing_written(&w, &before, &reply, refused);
    let said = reply["why"].as_str().unwrap();
    assert!(said.contains("beside a part with the same title") &&said.contains("/inventory/pocket.md"), "{said}");
    map_holds_together(&w);
}

#[test]
fn a_move_into_what_is_not_a_part_or_without_the_users_words_is_refused() {
    let w = game("part-move-not-a-part");
    let before = all_cards(&w);
    for into in ["/stories/opening.md", "/nowhere.md"] {
        let (reply, refused) = move_part(&w, "/pouch.md", into);
        refused_and_nothing_written(&w, &before, &reply, refused);
    }
    let (reply, refused) = move_part(&w, "/stories/opening.md", "/inventory.md");
    refused_and_nothing_written(&w, &before, &reply, refused);
    let (reply, refused) = call(&w, "move_part", &json!({ "part": "/pouch.md", "into": "/inventory.md", "users_words": "" }));
    refused_and_nothing_written(&w, &before, &reply, refused);
    // Into the part it is already in leaves the map as it is.
    let (reply, refused) = move_part(&w, "/pouch.md", "/project.md");
    refused_and_nothing_written(&w, &before, &reply, refused);
    map_holds_together(&w);
}

#[test]
fn a_move_that_would_make_a_name_on_the_map_come_to_mean_another_part_is_refused_naming_the_card_and_the_part() {
    // The pouch's connection Clasp -> Inventory names the project's Inventory. Moved into the shop, which has a part
    // of its own called Inventory, that cell would come to name the shop's stock instead.
    let w = game("part-move-meaning");
    let before = all_cards(&w);
    let (reply, refused) = move_part(&w, "/pouch.md", "/shop.md");
    refused_and_nothing_written(&w, &before, &reply, refused);
    let said = reply["why"].as_str().unwrap();
    assert!(said.contains("/pouch.md") && said.contains("/shop/stock.md"), "the refusal names the card and the part: {said}");
    map_holds_together(&w);
}

#[test]
fn the_move_is_tried_on_a_copy_and_written_only_if_the_maps_checks_pass() {
    // A check of the map named in the settings: a stand-in on a made-up machine, which says no, and then yes.
    let m = machine("part-move-checks", &["map-check"]);
    let check = m.standin("map-check");
    let w = world_with("part-move-checks", json!({ "cards": "map", "ontology_check": true, "after_map_change": [], "map_checks": [{ "name": "the map's own check", "program": check, "args": ["{bundle}"] }] }));
    let map = w.project.join("map");
    for (at, text) in CARDS.iter().chain([("stories/picking-up.md", PICK_UP)].iter()) {
        put(&map.join(at), text);
    }
    let before = all_cards(&w);
    m.tell("map-check", &[], answer("the check says no\n", "", 1));
    let (reply, _) = move_part(&w, "/pouch.md", "/inventory.md");
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(all_cards(&w), before, "nothing is written on any card");
    assert!(recorded(&w, kinds::PART_MOVED).is_empty());
    let calls = m.calls("map-check");
    assert_eq!(calls.len(), 1, "{calls:?}");
    let tried = std::path::PathBuf::from(&calls[0][0]);
    assert_ne!(fs::canonicalize(&tried).ok(), fs::canonicalize(&map).ok(), "the check ran on a copy: {tried:?}");

    m.tell("map-check", &[], answer("", "", 0));
    let (reply, refused) = move_part(&w, "/pouch.md", "/inventory.md");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert_eq!(m.calls("map-check").len(), 2);
    assert!(read(&w, "pouch.md").contains("\npart_of: /inventory.md\n"));
    map_holds_together(&w);
}

/// The inventory with a part of its own, Bag, and a connection on its card that names the pouch. Read from the
/// inventory's card, Pouch names the project's pouch now, and would name the same pouch once it sits inside the
/// inventory: only the rule that nothing still names a part where it is refuses the move.
const INVENTORY_NAMING_POUCH: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"Holds items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds what the player carries.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Bag | Pouch | Coins put away |\n";
const BAG: &str = "---\ntype: Node\ntitle: \"Bag\"\ndescription: \"Holds items.\"\npart_of: /inventory.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds the items.\n";

#[test]
fn a_part_that_a_connection_on_the_part_it_is_moved_into_still_names_is_refused_with_the_list() {
    let w = game_with("part-move-named-by-target", &[("inventory.md", INVENTORY_NAMING_POUCH), ("inventory/bag.md", BAG)]);
    map_holds_together(&w);
    let before = all_cards(&w);
    let (reply, refused) = move_part(&w, "/pouch.md", "/inventory.md");
    refused_and_nothing_written(&w, &before, &reply, refused);
    let said = reply["why"].as_str().unwrap();
    assert!(said.contains("still named where it is"), "{said}");
    assert!(said.contains("C1 on /inventory.md"), "the list holds the connection's place: {said}");
    map_holds_together(&w);
}

/// The pouch, with a line in its body that starts as the front matter's line for what it is part of does.
const POUCH_WITH_BODY_LINE: &str = "---\ntype: Node\ntitle: \"Pouch\"\ndescription: \"Holds coins.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds the player's coins.\n\npart_of: /project.md is what this card said when it was first written.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Clasp | Inventory | Coins |\n";

#[test]
fn the_move_changes_only_the_front_matters_line_and_leaves_a_body_line_that_starts_the_same_way() {
    let w = game_with("part-move-body-line", &[("pouch.md", POUCH_WITH_BODY_LINE)]);
    map_holds_together(&w);
    let (reply, refused) = move_part(&w, "/pouch.md", "/inventory.md");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert_eq!(read(&w, "pouch.md"), POUCH_WITH_BODY_LINE.replacen("part_of: /project.md\n", "part_of: /inventory.md\n", 1));
    assert!(read(&w, "pouch.md").contains("\npart_of: /project.md is what this card said when it was first written.\n"));
    map_holds_together(&w);
}
