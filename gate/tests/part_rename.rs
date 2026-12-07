//! Renaming a part: spec 07, "The first pass of fixes from the walk", D2, at the seam "The Orc's tools: the step
//! that changes one card".
//!
//! Each test is on a made-up project whose map the Gate checks itself. A part is renamed through the Orc's tool that
//! changes a card, and what is read is the reply, the cards on the map, the record, the map's standing and the
//! Gate's own check of the made-up map. Nothing here reaches inside the Gate.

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

const SAID: &str = "yes, call it the Backpack";

/// The project: three parts, Input, Inventory and Shop. Inventory is named in two connections, C2 and C3.
const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n| C3 | Inventory | Shop | Items to sell |\n";
const INPUT: &str = "---\ntype: Node\ntitle: \"Input\"\ndescription: \"Reads keys.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nTurns key presses into requests.\n";
const INVENTORY: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"Holds items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds what the player carries.\n";
/// Shop has a part of its own with the same title as the project's Inventory: its stock. A title names a part only
/// among the parts beside it, so this one is not the part that is renamed, and nothing that names it changes.
const SHOP: &str = "---\ntype: Node\ntitle: \"Shop\"\ndescription: \"Sells items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nBuys and sells items.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Counter | Inventory | What is sold |\n";
const COUNTER: &str = "---\ntype: Node\ntitle: \"Counter\"\ndescription: \"Takes payment.\"\npart_of: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nTakes the coins.\n";
const STOCK: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"What the shop has.\"\npart_of: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWhat there is to sell.\n";
/// Two stories of the project: three steps between them are taken by Inventory.
const PICK_UP: &str = "---\ntype: Story\ntitle: \"Picking up an item\"\ndescription: \"The player picks an item up.\"\nowned_by: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a pick-up from the key press.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses the pick-up key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Adds the item |\n";
const SELL: &str = "---\ntype: Story\ntitle: \"Selling an item\"\ndescription: \"The player sells an item.\"\nowned_by: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a sale.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Inventory | Gives up the item |\n| 2 | Shop | Pays for it |\n| 3 | Inventory | Takes the coins |\n";
/// A story of the shop: its step is taken by the shop's own stock, which is not renamed.
const RESTOCK: &str = "---\ntype: Story\ntitle: \"Restocking\"\ndescription: \"The shop restocks.\"\nowned_by: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a restock.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Counter | Asks for more |\n| 2 | Inventory | Is filled up |\n";

fn game(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let map = w.project.join("map");
    for (at, text) in [("project.md", PROJECT), ("input.md", INPUT), ("inventory.md", INVENTORY), ("shop.md", SHOP), ("shop/counter.md", COUNTER), ("shop/stock.md", STOCK), ("stories/picking-up.md", PICK_UP), ("stories/selling.md", SELL), ("stories/restocking.md", RESTOCK)] {
        put(&map.join(at), text);
    }
    w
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

fn rename(w: &World, card: &str, to: &str) -> (Value, bool) {
    call(w, "change_card", &json!({ "card": card, "steps": [{ "op": "rename", "new": to }], "users_words": SAID }))
}

fn by_the_older_step(w: &World, card: &str, to: &str) -> (Value, bool) {
    call(w, "change_card", &json!({ "card": card, "steps": [{ "op": "set_front", "key": "title", "new": to }], "users_words": SAID }))
}

#[test]
fn a_part_named_in_two_connections_and_three_story_steps_is_renamed_everywhere_and_its_file_keeps_its_name() {
    let w = game("part-rename");
    map_holds_together(&w);
    let (reply, refused) = rename(&w, "/inventory.md", "Backpack");
    assert!(!refused, "{reply}");
    assert_eq!(reply["applied"], true, "{reply}");

    // On its card.
    let card = read(&w, "inventory.md");
    assert!(card.contains("\ntitle: \"Backpack\"\n"), "{card}");
    // In the rows of the Connections table that name it, and nothing else in those rows.
    let project = read(&w, "project.md");
    assert!(project.contains("| C1 | Player | Input | Key presses |\n| C2 | Input | Backpack | A request to pick up or drop |\n| C3 | Backpack | Shop | Items to sell |"), "{project}");
    // In the Who of every story step that names it.
    assert!(read(&w, "stories/picking-up.md").contains("| 3 | Backpack | Adds the item |"));
    let sell = read(&w, "stories/selling.md");
    assert!(sell.contains("| 1 | Backpack | Gives up the item |\n| 2 | Shop | Pays for it |\n| 3 | Backpack | Takes the coins |"), "{sell}");

    // The cards are searched for the old title: it is on none of them but the shop's, whose own part of that
    // title, and the connection and step that name that part, are as they were.
    for (at, text) in all_cards(&w) {
        if at.starts_with("shop") || at == "stories/restocking.md" {
            continue;
        }
        assert!(!text.contains("Inventory"), "{at} still holds the old title: {text}");
    }
    assert_eq!(read(&w, "shop.md"), SHOP);
    assert_eq!(read(&w, "shop/stock.md"), STOCK);
    assert_eq!(read(&w, "stories/restocking.md"), RESTOCK);

    // The card's file keeps its old name, and no other file is made.
    assert!(w.project.join("map").join("inventory.md").exists());
    assert!(!w.project.join("map").join("backpack.md").exists());
    assert_eq!(all_cards(&w).len(), 9);

    // The record keeps the old title, the new one and the user's words.
    let kept = recorded(&w, kinds::PART_RENAMED);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["card"], "/inventory.md");
    assert_eq!(kept[0]["old_title"], "Inventory");
    assert_eq!(kept[0]["new_title"], "Backpack");
    assert_eq!(kept[0]["users_words"], SAID);

    map_holds_together(&w);
}

#[test]
fn changing_a_parts_title_by_the_older_step_is_the_same_act() {
    let (new, old) = (game("part-rename-new-step"), game("part-rename-older-step"));
    let (by_new, _) = rename(&new, "/inventory.md", "Backpack");
    let (by_old, refused) = by_the_older_step(&old, "/inventory.md", "Backpack");
    assert!(!refused && by_old["applied"] == true, "{by_old}");
    assert_eq!(by_new["applied"], true, "{by_new}");
    // The same cards, word for word.
    assert_eq!(all_cards(&new), all_cards(&old));
    assert!(read(&old, "project.md").contains("| C3 | Backpack | Shop | Items to sell |"));
    // The same record of it.
    let kept = recorded(&old, kinds::PART_RENAMED);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!((kept[0]["old_title"].as_str(), kept[0]["new_title"].as_str(), kept[0]["users_words"].as_str()), (Some("Inventory"), Some("Backpack"), Some(SAID)));
    map_holds_together(&old);
}

#[test]
fn a_title_a_part_beside_it_already_has_is_refused_and_nothing_is_written() {
    let w = game("part-rename-sibling");
    let before = all_cards(&w);
    for to in ["Shop", "input"] {
        for (reply, _) in [rename(&w, "/inventory.md", to), by_the_older_step(&w, "/inventory.md", to)] {
            assert_ne!(reply["applied"], true, "{to}: {reply}");
            assert!(reply.to_string().contains("beside it"), "{to}: the refusal says why: {reply}");
        }
    }
    assert_eq!(all_cards(&w), before);
    assert!(recorded(&w, kinds::PART_RENAMED).is_empty());
    // The shop's own part may take the title of a part that is not beside it.
    let (reply, refused) = rename(&w, "/shop/stock.md", "Input");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert!(read(&w, "shop.md").contains("| C1 | Counter | Input | What is sold |"));
    assert!(read(&w, "stories/restocking.md").contains("| 2 | Input | Is filled up |"));
    assert_eq!(read(&w, "project.md"), PROJECT, "the project's Input is not touched");
    map_holds_together(&w);
}

#[test]
fn a_title_on_more_than_one_line_or_with_an_upright_bar_is_refused_and_nothing_is_written() {
    let w = game("part-rename-bad-title");
    let before = all_cards(&w);
    for to in ["Back\npack", "Back\rpack", "Back | pack", "Inventory"] {
        for (reply, _) in [rename(&w, "/inventory.md", to), by_the_older_step(&w, "/inventory.md", to)] {
            assert_ne!(reply["applied"], true, "{to:?}: {reply}");
        }
    }
    assert_eq!(all_cards(&w), before);
    assert!(recorded(&w, kinds::PART_RENAMED).is_empty());
    map_holds_together(&w);
}

#[test]
fn the_rename_is_tried_together_on_a_copy_and_written_only_if_the_maps_checks_pass() {
    // A check of the map named in the settings: a stand-in on a made-up machine, which says no, and then yes.
    let m = machine("part-rename-checks", &["map-check"]);
    let check = m.standin("map-check");
    let w = world_with("part-rename-checks", json!({ "cards": "map", "ontology_check": true, "after_map_change": [], "map_checks": [{ "name": "the map's own check", "program": check, "args": ["{bundle}"] }] }));
    let map = w.project.join("map");
    for (at, text) in [("project.md", PROJECT), ("input.md", INPUT), ("inventory.md", INVENTORY), ("shop.md", SHOP), ("shop/counter.md", COUNTER), ("shop/stock.md", STOCK), ("stories/picking-up.md", PICK_UP), ("stories/selling.md", SELL), ("stories/restocking.md", RESTOCK)] {
        put(&map.join(at), text);
    }
    let before = all_cards(&w);
    m.tell("map-check", &[], answer("the check says no\n", "", 1));
    let (reply, _) = rename(&w, "/inventory.md", "Backpack");
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(all_cards(&w), before, "nothing is written on any card");
    assert!(recorded(&w, kinds::PART_RENAMED).is_empty());
    // The check was run once, on a copy of the cards and not on the map itself.
    let calls = m.calls("map-check");
    assert_eq!(calls.len(), 1, "{calls:?}");
    let tried = std::path::PathBuf::from(&calls[0][0]);
    assert_ne!(fs::canonicalize(&tried).ok(), fs::canonicalize(&map).ok(), "{tried:?}");

    m.tell("map-check", &[], answer("", "", 0));
    let (reply, refused) = rename(&w, "/inventory.md", "Backpack");
    assert!(!refused && reply["applied"] == true, "{reply}");
    // Once more, for the whole act: the part's card, the project's connections and both stories, together.
    assert_eq!(m.calls("map-check").len(), 2);
    let changed: Vec<&str> = reply["renamed"]["cards"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(changed, ["/inventory.md", "/project.md", "/stories/picking-up.md", "/stories/selling.md"]);
    assert!(read(&w, "project.md").contains("| C3 | Backpack | Shop | Items to sell |"));
    map_holds_together(&w);
}

/// The shop without a stock of its own: its connection names the project's Inventory as something outside it, and
/// it has two parts of its own, Till and Counter.
const SHOP_NAMING_OUTSIDE: &str = "---\ntype: Node\ntitle: \"Shop\"\ndescription: \"Sells items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nBuys and sells items.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Till | Inventory | What is sold |\n";
const TILL: &str = "---\ntype: Node\ntitle: \"Till\"\ndescription: \"Keeps the coins.\"\npart_of: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nKeeps the coins.\n";
/// A story of the shop whose step is taken by the project's Inventory, something outside the shop.
const BUY_BACK: &str = "---\ntype: Story\ntitle: \"Buying back\"\ndescription: \"The shop buys an item back.\"\nowned_by: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a buy-back.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Till | Offers coins |\n| 2 | Inventory | Gives up the item |\n";

/// The game, with the shop swapped for one whose connection names the project's Inventory, and a story of the
/// shop's where one is given.
fn game_with(name: &str, shop_story: Option<(&str, &str)>) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let map = w.project.join("map");
    for (at, text) in [("project.md", PROJECT), ("input.md", INPUT), ("inventory.md", INVENTORY), ("shop.md", SHOP_NAMING_OUTSIDE), ("shop/till.md", TILL), ("shop/counter.md", COUNTER), ("stories/picking-up.md", PICK_UP), ("stories/selling.md", SELL)] {
        put(&map.join(at), text);
    }
    if let Some((at, text)) = shop_story {
        put(&map.join(at), text);
    }
    w
}

#[test]
fn a_title_that_a_card_naming_the_part_holds_for_a_part_of_its_own_is_refused_and_nothing_is_written() {
    // The case of the review: the shop's connection Till -> Inventory names the project's Inventory, and the shop
    // has a part of its own called Counter. Renamed to Counter, the cell would name the shop's Counter instead.
    let w = game_with("part-rename-own-part", None);
    map_holds_together(&w);
    let before = all_cards(&w);
    for to in ["Counter", "counter"] {
        for (reply, _) in [rename(&w, "/inventory.md", to), by_the_older_step(&w, "/inventory.md", to)] {
            assert_ne!(reply["applied"], true, "{to}: {reply}");
            let said = reply.to_string();
            assert!(said.contains("/shop.md") && said.contains("/shop/counter.md"), "{to}: the refusal names the card and its part: {reply}");
        }
    }
    assert_eq!(all_cards(&w), before, "every card is unchanged");
    assert!(recorded(&w, kinds::PART_RENAMED).is_empty(), "nothing is recorded");

    // A title no such card holds still goes through, and the shop's cell follows it.
    let (reply, refused) = rename(&w, "/inventory.md", "Backpack");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert!(read(&w, "shop.md").contains("| C1 | Till | Backpack | What is sold |"));
    map_holds_together(&w);
}

#[test]
fn a_title_that_the_owner_of_a_story_naming_the_part_holds_for_a_part_of_its_own_is_refused() {
    // A story's step may name something outside its owner only where the owner's connections reach it, so the
    // shop's card is refused as well; the refusal names the story too.
    let w = game_with("part-rename-owner-part", Some(("stories/buying-back.md", BUY_BACK)));
    map_holds_together(&w);
    let before = all_cards(&w);
    for (reply, _) in [rename(&w, "/inventory.md", "COUNTER"), by_the_older_step(&w, "/inventory.md", "Counter")] {
        assert_ne!(reply["applied"], true, "{reply}");
        let said = reply.to_string();
        assert!(said.contains("/stories/buying-back.md") && said.contains("/shop/counter.md"), "the refusal names the card and the part: {reply}");
    }
    assert_eq!(all_cards(&w), before, "every card is unchanged");
    assert!(recorded(&w, kinds::PART_RENAMED).is_empty(), "nothing is recorded");
    map_holds_together(&w);
}

/// The shop, with no connections, and two parts: Till and Counter.
const SHOP_PLAIN: &str = "---\ntype: Node\ntitle: \"Shop\"\ndescription: \"Sells items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nBuys and sells items.\n";
/// The till, a part of the shop, with a part of its own, Drawer; its connection names the project's Inventory,
/// which is two levels up from the till's own parts.
const TILL_NAMING_OUTSIDE: &str = "---\ntype: Node\ntitle: \"Till\"\ndescription: \"Keeps the coins.\"\npart_of: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nKeeps the coins.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Drawer | Inventory | Coins for an item |\n";
const DRAWER: &str = "---\ntype: Node\ntitle: \"Drawer\"\ndescription: \"Holds the coins.\"\npart_of: /shop/till.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds the coins.\n";

#[test]
fn a_title_that_a_part_on_a_nearer_level_holds_is_refused_and_nothing_is_written() {
    // The till names the project's Inventory from two levels down. The till's sibling Counter is nearer to it, so a
    // cell renamed to Counter would name the shop's Counter instead.
    let w = world_with("part-rename-nearer-part", json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let map = w.project.join("map");
    for (at, text) in [("project.md", PROJECT), ("input.md", INPUT), ("inventory.md", INVENTORY), ("shop.md", SHOP_PLAIN), ("shop/till.md", TILL_NAMING_OUTSIDE), ("shop/till/drawer.md", DRAWER), ("shop/counter.md", COUNTER), ("stories/picking-up.md", PICK_UP), ("stories/selling.md", SELL)] {
        put(&map.join(at), text);
    }
    map_holds_together(&w);
    let before = all_cards(&w);
    for (reply, _) in [rename(&w, "/inventory.md", "counter"), by_the_older_step(&w, "/inventory.md", "Counter")] {
        assert_ne!(reply["applied"], true, "{reply}");
        let said = reply.to_string();
        assert!(said.contains("/shop/till.md") && said.contains("/shop/counter.md"), "the refusal names the card and the part the cell would name: {reply}");
    }
    assert_eq!(all_cards(&w), before, "every card is unchanged");
    assert!(recorded(&w, kinds::PART_RENAMED).is_empty(), "nothing is recorded");

    // A title no part nearer to the till holds still goes through, and the till's cell follows it.
    let (reply, refused) = rename(&w, "/inventory.md", "Backpack");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert!(read(&w, "shop/till.md").contains("| C1 | Drawer | Backpack | Coins for an item |"));
    map_holds_together(&w);
}

#[test]
fn a_title_held_by_a_part_of_a_card_whose_cells_the_rename_does_not_change_still_goes_through() {
    // In the first game the shop has a Counter of its own, but its connection and story name its own stock, so no
    // cell of the shop's is changed by renaming the project's Inventory, and the rename to Counter goes through.
    let w = game("part-rename-to-counter");
    let (reply, refused) = rename(&w, "/inventory.md", "Counter");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert!(read(&w, "project.md").contains("| C3 | Counter | Shop | Items to sell |"));
    assert_eq!(read(&w, "shop.md"), SHOP);
    assert_eq!(read(&w, "stories/restocking.md"), RESTOCK);
    map_holds_together(&w);
}

#[test]
fn the_description_of_the_tool_that_changes_a_card_says_what_rename_does() {
    let w = game("part-rename-said");
    let listing = tools(&w);
    let change = listing.iter().find(|t| t["name"] == "change_card").expect("the list holds change_card");
    let said = change["description"].as_str().unwrap();
    assert!(said.contains("rename changes a part's title everywhere it is used"), "{said}");
    let op = change["inputSchema"]["properties"]["steps"]["items"]["properties"]["op"]["description"].as_str().unwrap();
    assert!(op.contains("rename"), "{op}");
}

/// The shop, whose connection names the project's Input, something outside it, from its own Till; its parts are Till
/// and Counter.
const SHOP_NAMING_INPUT: &str = "---\ntype: Node\ntitle: \"Shop\"\ndescription: \"Sells items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nBuys and sells items.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Till | Input | What the player asks for |\n";
/// A story of the shop whose step is taken by the project's Input.
const ASKING: &str = "---\ntype: Story\ntitle: \"Asking the price\"\ndescription: \"The player asks a price.\"\nowned_by: /shop.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a question.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Input | Asks the price |\n| 2 | Till | Says it |\n";

#[test]
fn a_rename_that_would_make_a_name_it_does_not_change_come_to_mean_the_renamed_part_is_refused() {
    // The reverse of the cases above (decision 47): the shop's connection and its story name the project's Input,
    // farther up. The shop's own Counter, nearer to them, renamed to Input, would come to be what those cells name,
    // though the rename does not change them.
    let w = world_with("part-rename-reverse", json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let map = w.project.join("map");
    for (at, text) in [("project.md", PROJECT), ("input.md", INPUT), ("inventory.md", INVENTORY), ("shop.md", SHOP_NAMING_INPUT), ("shop/till.md", TILL), ("shop/counter.md", COUNTER), ("stories/picking-up.md", PICK_UP), ("stories/selling.md", SELL), ("stories/asking.md", ASKING)] {
        put(&map.join(at), text);
    }
    map_holds_together(&w);
    let before = all_cards(&w);
    for (reply, _) in [rename(&w, "/shop/counter.md", "Input"), by_the_older_step(&w, "/shop/counter.md", "input")] {
        assert_ne!(reply["applied"], true, "{reply}");
        let said = reply.to_string();
        assert!(said.contains("/shop.md") && said.contains("/shop/counter.md"), "the refusal names the card and the part: {reply}");
        assert!(said.contains("/stories/asking.md"), "the story's step is named too: {reply}");
    }
    assert_eq!(all_cards(&w), before, "every card is unchanged");
    assert!(recorded(&w, kinds::PART_RENAMED).is_empty(), "nothing is recorded");

    // A title nothing farther up holds still goes through.
    let (reply, refused) = rename(&w, "/shop/counter.md", "Desk");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert_eq!(read(&w, "shop.md"), SHOP_NAMING_INPUT);
    map_holds_together(&w);
}
