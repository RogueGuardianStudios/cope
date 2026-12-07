//! Several cards are changed in one tried act: spec 07, "The first pass of fixes from the walk", the seam "The
//! trying of a change on a copy of the cards before it is written", and the second half of D5, "an act that would
//! leave it failing is not written".
//!
//! Each test is on a made-up project whose map holds the project's card, two parts and two stories, and which the
//! Gate checks itself. Nothing here reaches inside the Gate: what is read is the reply, the cards on the map, the
//! map's standing and the Gate's record.

mod common;
use common::book::{call, put, recorded};
use common::world::{world_with, World};
use cope_gate::mapchange::{change_set, What};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const SAID: &str = "yes, add the shop";
const CONNECTIONS: &str = "# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n";
const WALK: &str = "# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses a key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Answers it |\n";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

/// A made-up project: a game of two parts, with two stories that walk it.
fn game(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let map = w.project.join("map");
    put(&map.join("project.md"), &text("Node", "Game", "", &format!("# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n{CONNECTIONS}")));
    put(&map.join("input.md"), &text("Node", "Input", "part_of: /project.md\n", "# Purpose\n\nTurns key presses into requests.\n\n# Behaviours\n\n- Reads a key within one frame.\n"));
    put(&map.join("inventory.md"), &text("Node", "Inventory", "part_of: /project.md\n", "# Purpose\n\nHolds what the player carries.\n\n# Behaviours\n\n- Holds at most 20 items.\n"));
    put(&map.join("stories").join("starting.md"), &text("Story", "Starting a game", "owned_by: /project.md\n", &format!("# Purpose\n\nWalk a start.\n\n{WALK}")));
    put(&map.join("stories").join("picking-up.md"), &text("Story", "Picking up an item", "owned_by: /project.md\n", &format!("# Purpose\n\nWalk a pick-up.\n\n{WALK}")));
    w
}

/// A new part of the game: a shop.
fn shop() -> Value {
    json!({ "type": "Node", "title": "Shop", "description": "Sells items.", "part_of": "/project.md", "purpose": "Sells items to the player." })
}

/// A story that walks from the player to the shop, by the steps given.
fn buying(steps: Value) -> Value {
    json!({ "type": "Story", "title": "Buying an item", "description": "The player buys an item.", "owned_by": "/project.md", "purpose": "Walk a purchase.", "steps": steps })
}

/// The walk that holds once the shop is a part and the inventory is connected to it.
fn through_the_inventory() -> Value {
    json!([{ "who": "Player", "does": "Presses the buy key" }, { "who": "Input", "does": "Turns it into a request" }, { "who": "Inventory", "does": "Asks the shop" }, { "who": "Shop", "does": "Sells the item" }])
}

fn to_the_shop() -> Value {
    json!([{ "op": "add_connection", "from": "Inventory", "to": "Shop", "carries": "A request to buy" }])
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

fn list(of: &Value) -> Vec<String> {
    of.as_array().into_iter().flatten().filter_map(|one| one.as_str().map(String::from)).collect()
}

/// The cards an entry of the record, or a reply, names under `cards`.
fn cards_named(of: &Value) -> Vec<String> {
    of["cards"].as_array().into_iter().flatten().filter_map(|one| one["card"].as_str().map(String::from)).collect()
}

fn standing(w: &World) -> Value {
    let (reply, refused) = call(w, "map_standing", &json!({}));
    assert!(!refused, "{reply}");
    reply
}

#[test]
fn a_set_that_passes_is_written_whole_under_one_entry_of_the_record() {
    // The story alone is not kept: the shop is no part yet, and nothing connects the inventory to it.
    let alone = game("together-story-alone");
    let story = buying(through_the_inventory());
    let no = change_set(&alone.shared, &[("/stories/buying.md", What::NewCard(&story))], SAID).unwrap();
    assert_eq!(no["applied"], false, "{no}");
    assert!(!on_map(&alone, "/stories/buying.md").exists());

    // With the part it walks to and the connection it walks over, in the one act, it is: the cards are made on
    // one copy and the map's checks read them together, whatever order they were given in.
    let w = game("together-written-whole");
    let (part, steps) = (shop(), to_the_shop());
    let set = [("/stories/buying.md", What::NewCard(&story)), ("/shop.md", What::NewCard(&part)), ("/project.md", What::Steps(&steps))];
    let reply = change_set(&w.shared, &set, SAID).unwrap();
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(cards_named(&reply), ["/stories/buying.md", "/shop.md", "/project.md"], "{reply}");

    // All three are on the map: two written, one replaced.
    let card = fs::read_to_string(on_map(&w, "/stories/buying.md")).unwrap();
    assert!(card.starts_with("---\ntype: Story\ntitle: \"Buying an item\"\n") && card.contains("| 4 | Shop | Sells the item |\n"), "{card}");
    let card = fs::read_to_string(on_map(&w, "/shop.md")).unwrap();
    assert!(card.starts_with("---\ntype: Node\ntitle: \"Shop\"\n") && card.contains("part_of: /project.md\n") && card.contains("# Purpose\n\nSells items to the player.\n"), "{card}");
    let card = fs::read_to_string(on_map(&w, "/project.md")).unwrap();
    assert!(card.contains("| C2 | Input | Inventory | A request to pick up or drop |\n| C3 | Inventory | Shop | A request to buy |"), "{card}");
    let stands = standing(&w);
    assert_eq!(stands["holds_together"], true, "{stands}");
    assert!(list(&stands["problems"]).is_empty(), "{stands}");

    // One entry of the record holds the act, with the user's words and the three cards; one says it was made.
    let changes = recorded(&w, kinds::MAP_CHANGE);
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(changes[0]["users_words"], SAID, "{changes:?}");
    assert_eq!(cards_named(&changes[0]), ["/stories/buying.md", "/shop.md", "/project.md"], "{changes:?}");
    let applied = recorded(&w, kinds::MAP_CHANGE_APPLIED);
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert_eq!(cards_named(&applied[0]), ["/stories/buying.md", "/shop.md", "/project.md"], "{applied:?}");
    assert!(recorded(&w, kinds::MAP_CHANGE_REFUSED).is_empty());
}

#[test]
fn a_set_one_of_whose_cards_breaks_the_map_writes_none_of_them() {
    let w = game("together-none-written");
    let before = every_file(&w);
    // Two cards that would each be kept, and a story that jumps from the player to the shop with nothing between.
    let (part, steps) = (shop(), json!([{ "op": "add_line", "section": "Behaviours", "new": "Sells at a fixed price." }]));
    let jump = buying(json!([{ "who": "Player", "does": "Presses the buy key" }, { "who": "Shop", "does": "Sells the item" }]));
    let set = [("/shop.md", What::NewCard(&part)), ("/project.md", What::Steps(&steps)), ("/stories/buying.md", What::NewCard(&jump))];
    let reply = change_set(&w.shared, &set, SAID).unwrap();
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(cards_named(&reply), ["/shop.md", "/project.md", "/stories/buying.md"], "{reply}");
    assert!(list(&reply["checks_not_met"][0]["said"]).iter().any(|said| said.contains("nothing connects Player and Shop")), "{reply}");

    // Nothing was written: no card is new, and every file of the map is byte for byte as it was.
    assert_eq!(every_file(&w), before);
    assert!(!on_map(&w, "/shop.md").exists() && !on_map(&w, "/stories/buying.md").exists());

    // The record holds the one act and that it was refused, and nothing says it was made.
    assert_eq!(recorded(&w, kinds::MAP_CHANGE).len(), 1);
    let refused = recorded(&w, kinds::MAP_CHANGE_REFUSED);
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert_eq!(cards_named(&refused[0]), ["/shop.md", "/project.md", "/stories/buying.md"], "{refused:?}");
    assert!(recorded(&w, kinds::MAP_CHANGE_APPLIED).is_empty());
}

#[test]
fn a_change_to_one_card_is_the_one_card_case_and_is_answered_and_recorded_as_it_was() {
    let w = game("together-one-card");
    let part = shop();
    let reply = change_set(&w.shared, &[("/shop.md", What::NewCard(&part))], SAID).unwrap();
    // The reply names the one card, as the reply to a change of one card does.
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(reply["card"], "/shop.md", "{reply}");
    assert_eq!(reply["new_card"], true, "{reply}");
    assert!(reply["cards"].is_null(), "{reply}");
    assert_eq!(reply["note"], "The card is still a draft. A change agreed in conversation is not the user reviewing the whole card.", "{reply}");
    assert!(on_map(&w, "/shop.md").exists());
    // So does the record: the card, its steps, the new card and the user's words, and no list of cards.
    let changes = recorded(&w, kinds::MAP_CHANGE);
    assert_eq!(changes, [json!({ "card": "/shop.md", "steps": null, "new_card": part, "users_words": SAID })]);
    let applied = recorded(&w, kinds::MAP_CHANGE_APPLIED);
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert_eq!(applied[0]["card"], "/shop.md", "{applied:?}");
    assert!(applied[0]["cards"].is_null() && applied[0]["is"].is_string() && applied[0]["was"].is_null(), "{applied:?}");

    // The same call through the Orc's tool for one card gives the same reply, but for what the checks kept.
    let other = game("together-one-card-by-the-tool");
    let mut args = shop();
    args["card"] = json!("/shop.md");
    args["users_words"] = json!(SAID);
    let (by_tool, refused) = call(&other, "create_card", &args);
    assert!(!refused, "{by_tool}");
    for key in ["applied", "card", "new_card", "afterwards", "still_open", "note"] {
        assert_eq!(by_tool[key], reply[key], "{key}: {by_tool} against {reply}");
    }
    assert_eq!(fs::read_to_string(on_map(&other, "/shop.md")).unwrap().lines().filter(|l| !l.starts_with("generated:")).collect::<Vec<_>>(), fs::read_to_string(on_map(&w, "/shop.md")).unwrap().lines().filter(|l| !l.starts_with("generated:")).collect::<Vec<_>>());

    // One card that breaks the map is refused as it was, and the card is named as one.
    let jump = buying(json!([{ "who": "Player", "does": "Presses the buy key" }, { "who": "Shop", "does": "Sells the item" }]));
    let no = change_set(&w.shared, &[("/stories/buying.md", What::NewCard(&jump))], SAID).unwrap();
    assert_eq!(no["applied"], false, "{no}");
    assert_eq!(no["card"], "/stories/buying.md", "{no}");
    assert_eq!(no["why"], "the map's checks were not met with this change made. Nothing was changed.", "{no}");
    assert_eq!(recorded(&w, kinds::MAP_CHANGE_REFUSED).last().unwrap()["card"], "/stories/buying.md");
}

/// The game with a journey whose one step opens into the story of starting.
fn game_with_a_journey(name: &str) -> World {
    let w = game(name);
    put(&on_map(&w, "/journeys/playing.md"), &text("Journey", "Playing a round", "", "# Purpose\n\nWhat the player does in one round.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Opens the game | The title screen | [Starting a game](/stories/starting.md) |\n"));
    w
}

#[test]
fn a_removal_is_part_of_a_set() {
    let w = game_with_a_journey("together-removal");
    // A card that is not on the map cannot be removed from it.
    let no = change_set(&w.shared, &[("/shop.md", What::Remove)], SAID);
    assert_eq!(no, Err("there is no card at /shop.md".to_string()));

    // A removal that would leave the map failing writes nothing, and nor does the card given with it: the journey
    // still opens into the story.
    let before = every_file(&w);
    let part = shop();
    let reply = change_set(&w.shared, &[("/stories/starting.md", What::Remove), ("/shop.md", What::NewCard(&part))], SAID).unwrap();
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(list(&reply["checks_not_met"][0]["said"]), ["The journey Playing a round, step 1: it opens into /stories/starting.md, and no story is at that place on the map."], "{reply}");
    assert_eq!(every_file(&w), before, "the story is where it was, byte for byte, and no card is new");
    assert!(recorded(&w, kinds::MAP_CHANGE_APPLIED).is_empty());

    // The inventory is taken off the map with what named it, in the one act: its card and the story of picking up
    // are removed, the project's card and the story of starting are replaced, and the shop's card is written.
    let shorter = text("Story", "Starting a game", "owned_by: /project.md\n", "# Purpose\n\nWalk a start.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses a key |\n| 2 | Input | Turns it into a request |\n");
    let steps = json!([{ "op": "remove_connection", "id": "C2" }]);
    let set = [
        ("/inventory.md", What::Remove),
        ("/stories/picking-up.md", What::Remove),
        ("/project.md", What::Steps(&steps)),
        ("/stories/starting.md", What::WholeText(&shorter)),
        ("/shop.md", What::NewCard(&part)),
    ];
    let reply = change_set(&w.shared, &set, "yes, take the inventory out").unwrap();
    assert_eq!(reply["applied"], true, "{reply}");
    let removed: Vec<bool> = reply["cards"].as_array().unwrap().iter().map(|c| c["removed"] == true).collect();
    assert_eq!(removed, [true, true, false, false, false], "{reply}");

    let after = every_file(&w);
    let mut expected: Vec<&str> = before.keys().map(String::as_str).filter(|k| !["inventory.md", "stories/picking-up.md"].contains(k)).collect();
    expected.push("shop.md");
    expected.sort();
    assert_eq!(after.keys().map(String::as_str).collect::<Vec<_>>(), expected, "the two cards are gone, one is new, and the rest are there");
    assert_eq!(after["stories/starting.md"], shorter.as_bytes());
    assert!(!String::from_utf8_lossy(&after["project.md"]).contains("| C2 |") && String::from_utf8_lossy(&after["project.md"]).contains("| C1 | Player | Input | Key presses |"));
    assert_eq!(after["journeys/playing.md"], before["journeys/playing.md"]);
    let stands = standing(&w);
    assert_eq!(stands["holds_together"], true, "{stands}");
    assert!(list(&stands["problems"]).is_empty(), "{stands}");

    // One entry of the record holds this act, and says which of its cards were removed; one says it was made.
    let changes: Vec<Value> = recorded(&w, kinds::MAP_CHANGE).into_iter().filter(|c| c["users_words"] == "yes, take the inventory out").collect();
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(cards_named(&changes[0]), ["/inventory.md", "/stories/picking-up.md", "/project.md", "/stories/starting.md", "/shop.md"], "{changes:?}");
    let removed: Vec<bool> = changes[0]["cards"].as_array().unwrap().iter().map(|c| c["removed"] == true).collect();
    assert_eq!(removed, [true, true, false, false, false], "{changes:?}");
    let applied = recorded(&w, kinds::MAP_CHANGE_APPLIED);
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert_eq!(cards_named(&applied[0]), ["/inventory.md", "/stories/picking-up.md", "/project.md", "/stories/starting.md", "/shop.md"], "{applied:?}");
    assert!(applied[0]["cards"][0]["was"].is_string() && applied[0]["cards"][0]["is"].is_null(), "{applied:?}");

    // One card removed alone is the one-card case: the reply names the card and says it is removed.
    let reply = change_set(&w.shared, &[("/shop.md", What::Remove)], SAID).unwrap();
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(reply["card"], "/shop.md", "{reply}");
    assert_eq!(reply["removed"], true, "{reply}");
    assert!(!on_map(&w, "/shop.md").exists());
}

#[test]
fn a_set_that_names_no_card_or_one_card_twice_is_refused_and_nothing_is_written_or_recorded() {
    let w = game("together-twice");
    let before = every_file(&w);
    assert_eq!(change_set(&w.shared, &[], SAID), Err("a change to the map names at least one card".to_string()));
    let (first, second) = (json!([{ "op": "add_line", "section": "Behaviours", "new": "Keeps the score." }]), json!([{ "op": "add_line", "section": "Behaviours", "new": "Keeps the time." }]));
    let twice = change_set(&w.shared, &[("/project.md", What::Steps(&first)), ("project.md", What::Steps(&second))], SAID);
    assert_eq!(twice, Err("/project.md is named twice in the one change".to_string()));
    assert_eq!(every_file(&w), before);
    assert!(recorded(&w, kinds::MAP_CHANGE).is_empty());
}
