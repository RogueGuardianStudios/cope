//! Removing a part is tried first: spec 07, "The first pass of fixes from the walk", D1, the try, at the seam "The
//! Orc's tools: new acts for removing a part, ...".
//!
//! Each test is on a made-up project whose map the Gate checks itself, with the test store of tickets. The Orc's act
//! for removing a part is asked through its tool without the user's words, as the Orc asks it first, and what is
//! read is the reply, every card of the map byte for byte, the store's tickets and the Gate's own check of the map.
//! Nothing here reaches inside the Gate.

mod common;
use common::book::{call, put, tools};
use common::world::{world_with, World};
use cope_gate::ontology;
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The project: Input, Inventory and Pouch, with a connection from the inventory to the pouch, a sibling.
const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n| C4 | Inventory | Pouch | Coins picked up |\n";
const INPUT: &str = "---\ntype: Node\ntitle: \"Input\"\ndescription: \"Reads keys.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nTurns key presses into requests.\n";
const INVENTORY: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"Holds items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds what the player carries.\n";
/// The part that is removed, with an inner part, which has an inner part of its own. Its own card holds a connection
/// from its inner part to the inventory, a part that stays.
const POUCH: &str = "---\ntype: Node\ntitle: \"Pouch\"\ndescription: \"Holds coins.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds the player's coins.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Clasp | Inventory | Coins put away |\n";
const CLASP: &str = "---\ntype: Node\ntitle: \"Clasp\"\ndescription: \"Keeps it shut.\"\npart_of: /pouch.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nKeeps the pouch shut.\n";
const SPRING: &str = "---\ntype: Node\ntitle: \"Spring\"\ndescription: \"Snaps the clasp.\"\npart_of: /pouch/clasp.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nSnaps the clasp shut.\n";
/// A story of the pouch, and one of the clasp inside it.
const OPENING: &str = "---\ntype: Story\ntitle: \"Opening the pouch\"\ndescription: \"The pouch is opened.\"\nowned_by: /pouch.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk an opening.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Clasp | Opens |\n";
const SHUTTING: &str = "---\ntype: Story\ntitle: \"Shutting the clasp\"\ndescription: \"The clasp is shut.\"\nowned_by: /pouch/clasp.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a shutting.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Spring | Snaps shut |\n";
/// A story of the project's that does not pass through the pouch.
const PICK_UP: &str = "---\ntype: Story\ntitle: \"Picking up an item\"\ndescription: \"The player picks an item up.\"\nowned_by: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a pick-up from the key press.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses the pick-up key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Adds the item |\n";
/// The ties: the pouch's file, the clasp's two, one of which the inventory is tied to as well.
const TIE_POUCH: &str = "---\ntype: Binding\ntitle: \"Pouch, in the code\"\ndescription: \"The files that realise Pouch.\"\nnode: /pouch.md\nfiles: [pouch.py]\nstate: unverified\nstatus: draft\n---\n\n# Realises\n\n[Pouch](/pouch.md)\n\n# Files\n\n- `pouch.py`\n";
const TIE_CLASP: &str = "---\ntype: Binding\ntitle: \"Clasp, in the code\"\ndescription: \"The files that realise Clasp.\"\nnode: /pouch/clasp.md\nfiles: [clasp.py, shared.py]\nstate: unverified\nstatus: draft\n---\n\n# Realises\n\n[Clasp](/pouch/clasp.md)\n\n# Files\n\n- `clasp.py`\n- `shared.py`\n";
const TIE_INVENTORY: &str = "---\ntype: Binding\ntitle: \"Inventory, in the code\"\ndescription: \"The files that realise Inventory.\"\nnode: /inventory.md\nfiles: [inventory.py, shared.py]\nstate: unverified\nstatus: draft\n---\n\n# Realises\n\n[Inventory](/inventory.md)\n\n# Files\n\n- `inventory.py`\n- `shared.py`\n";
/// A journey: its first step opens into a story that stays, its second into the pouch's story.
const CARRYING: &str = "---\ntype: Journey\ntitle: \"Carrying\"\ndescription: \"The player carries things.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk carrying things.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Picks up an item | The item in the bag | [Picking up an item](/stories/picking-up.md) |\n| 2 | Opens the pouch | The coins | [Opening the pouch](/stories/opening.md) |\n";

const CARDS: [(&str, &str); 12] = [
    ("project.md", PROJECT),
    ("input.md", INPUT),
    ("inventory.md", INVENTORY),
    ("pouch.md", POUCH),
    ("pouch/clasp.md", CLASP),
    ("pouch/clasp/spring.md", SPRING),
    ("stories/opening.md", OPENING),
    ("stories/shutting.md", SHUTTING),
    ("stories/picking-up.md", PICK_UP),
    ("bindings/pouch.md", TIE_POUCH),
    ("bindings/pouch-clasp.md", TIE_CLASP),
    ("bindings/inventory.md", TIE_INVENTORY),
];

/// The game, with the cards given in place of those at the same places, or beside them, and the journey.
fn game_with(name: &str, instead: &[(&str, &str)]) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    let map = w.project.join("map");
    for (at, text) in CARDS.iter().chain([("journeys/carrying.md", CARRYING)].iter()) {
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

/// Every file of the map by its path, byte for byte.
fn every_card(w: &World) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.insert(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), fs::read(&p).unwrap());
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

/// The try: the act asked without the user's words.
fn tried(w: &World, part: &str) -> Value {
    let (reply, refused) = call(w, "remove_part", &json!({ "part": part }));
    assert!(!refused, "the try is answered, and not refused: {reply}");
    reply
}

fn texts(list: &Value) -> Vec<String> {
    list.as_array().unwrap_or_else(|| panic!("a list: {list}")).iter().map(|v| v.as_str().unwrap_or_else(|| panic!("a string: {v}")).to_string()).collect()
}

/// The refusals the try says the removal would meet, by what each is about.
fn refusals(reply: &Value) -> Vec<Value> {
    reply["would_be_refused"].as_array().unwrap_or_else(|| panic!("the try says where it would be refused: {reply}")).clone()
}

fn refusal<'a>(all: &'a [Value], about: &str) -> &'a Value {
    all.iter().find(|r| r["about"] == about).unwrap_or_else(|| panic!("a refusal about {about}: {all:?}"))
}

#[test]
fn the_tool_for_removing_a_part_is_listed_with_what_it_takes() {
    let w = game("part-remove-listed");
    let listing = tools(&w);
    let tool = listing.iter().find(|t| t["name"] == "remove_part").expect("the list holds remove_part");
    for argument in ["part", "users_words"] {
        assert!(tool["inputSchema"]["properties"][argument].is_object(), "remove_part takes {argument}: {tool}");
    }
    assert_eq!(tool["inputSchema"]["required"], json!(["part"]), "the user's words are left out for the try: {tool}");
    let said = tool["description"].as_str().unwrap();
    assert!(said.contains("without the user's words it removes nothing"), "{said}");
}

// D1: "It is tried first: the Gate returns the counts (parts, inner parts, stories, files that would be untied) and
// the lists below, and writes nothing until the user's word." Ticket 23: "the connections to the part that would
// go, and each journey step whose link into a removed story would be taken out".
#[test]
fn the_try_returns_the_counts_and_the_lists_and_every_card_is_unchanged_byte_for_byte() {
    let w = game("part-remove-try");
    map_holds_together(&w);
    let before = every_card(&w);
    let tickets_before = w.store.list().unwrap();

    let reply = tried(&w, "/pouch.md");
    assert_eq!(reply["removed"], false, "{reply}");
    assert_eq!(reply["part"], "/pouch.md", "{reply}");
    // The counts: the pouch and its two inner parts, the pouch's story and the clasp's, and two files tied to no part
    // once their ties go. shared.py is still tied to the inventory, so it is not counted.
    assert_eq!(reply["counts"], json!({ "parts": 3, "inner_parts": 2, "stories": 2, "files_untied": 2 }), "{reply}");
    // The lists that go with the counts.
    assert_eq!(texts(&reply["parts"]), vec!["/pouch.md", "/pouch/clasp.md", "/pouch/clasp/spring.md"], "{reply}");
    assert_eq!(texts(&reply["inner_parts"]), vec!["/pouch/clasp.md", "/pouch/clasp/spring.md"], "{reply}");
    assert_eq!(texts(&reply["stories"]), vec!["/stories/opening.md", "/stories/shutting.md"], "{reply}");
    assert_eq!(texts(&reply["ties"]), vec!["/bindings/pouch-clasp.md", "/bindings/pouch.md"], "{reply}");
    assert_eq!(texts(&reply["files_untied"]), vec!["clasp.py", "pouch.py"], "{reply}");
    // Every connection the removal would take: the one to the pouch from its sibling, on the project's card, which
    // stays; and the one on the pouch's own card, which goes, from its clasp to the inventory, which stays. Each by its
    // card, its row, its id and its two ends.
    assert_eq!(reply["connections"], json!([
        { "card": "/pouch.md", "row": 1, "id": "C1", "from": "Clasp", "to": "Inventory" },
        { "card": "/project.md", "row": 3, "id": "C4", "from": "Inventory", "to": "Pouch" },
    ]), "{reply}");
    // The journey's second step, whose link into the pouch's story would be taken out; its first step stays.
    assert_eq!(reply["journey_links"], json!([{ "journey": "/journeys/carrying.md", "step": "2", "story": "/stories/opening.md" }]), "{reply}");
    // Nothing stands in the way.
    assert!(refusals(&reply).is_empty(), "{reply}");

    // Nothing is written: every card is as it was, byte for byte, and so is every ticket.
    assert_eq!(every_card(&w), before, "every card is unchanged byte for byte");
    assert_eq!(w.store.list().unwrap(), tickets_before);
    map_holds_together(&w);
}

#[test]
fn the_try_of_an_inner_part_counts_only_what_is_inside_it() {
    let w = game("part-remove-inner");
    let before = every_card(&w);
    let reply = tried(&w, "/pouch/clasp.md");
    assert_eq!(reply["counts"], json!({ "parts": 2, "inner_parts": 1, "stories": 1, "files_untied": 1 }), "{reply}");
    assert_eq!(texts(&reply["stories"]), vec!["/stories/shutting.md"], "{reply}");
    assert_eq!(texts(&reply["files_untied"]), vec!["clasp.py"], "{reply}");
    // The pouch stays, and the connection on its card from the clasp goes with the clasp.
    assert_eq!(reply["connections"], json!([{ "card": "/pouch.md", "row": 1, "id": "C1", "from": "Clasp", "to": "Inventory" }]), "{reply}");
    // The pouch's story walks the clasp, and belongs to the pouch, which stays: the removal would be refused.
    let all = refusals(&reply);
    assert_eq!(texts(&refusal(&all, "stories")["list"]), vec!["step 1 of /stories/opening.md"], "{reply}");
    assert_eq!(every_card(&w), before);
}

#[test]
fn what_is_not_a_part_of_the_map_is_refused_and_nothing_is_written() {
    let w = game("part-remove-not-a-part");
    let before = every_card(&w);
    for part in ["/stories/opening.md", "/nowhere.md"] {
        let (reply, refused) = call(&w, "remove_part", &json!({ "part": part }));
        assert!(refused, "{part}: {reply}");
        assert!(reply["why"].as_str().unwrap().contains("is not a part of the map"), "{reply}");
    }
    assert_eq!(every_card(&w), before);
}

/// A story of the project's whose last step the pouch takes: it belongs to a part that stays and passes through the
/// pouch.
const PICK_UP_INTO_POUCH: &str = "---\ntype: Story\ntitle: \"Picking up an item\"\ndescription: \"The player picks an item up.\"\nowned_by: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a pick-up from the key press.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses the pick-up key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Adds the item |\n| 4 | Pouch | Takes the coins |\n";

// D1: "It is refused, with the list, while a story that belongs elsewhere still passes through a removed part (the
// user changes or removes that story first)".
#[test]
fn the_try_says_a_story_that_belongs_elsewhere_and_passes_through_the_part_would_refuse_it_with_the_list() {
    let w = game_with("part-remove-passing-story", &[("stories/picking-up.md", PICK_UP_INTO_POUCH)]);
    map_holds_together(&w);
    let before = every_card(&w);
    let reply = tried(&w, "/pouch.md");
    let all = refusals(&reply);
    assert_eq!(all.len(), 1, "{reply}");
    let r = refusal(&all, "stories");
    assert_eq!(texts(&r["list"]), vec!["step 4 of /stories/picking-up.md"], "only the step that passes through the pouch is listed: {reply}");
    assert!(r["why"].as_str().unwrap().contains("changes or removes that story first"), "{reply}");
    // The pouch's own stories walk its parts, and are not among those that refuse it.
    assert_eq!(texts(&reply["stories"]), vec!["/stories/opening.md", "/stories/shutting.md"], "{reply}");
    assert_eq!(every_card(&w), before, "every card is unchanged byte for byte");
}

// D1: "or while a ticket that is neither landed nor withdrawn points at a removed part". The spec's reading (6): "a
// ticket that stops the removal of a part is any ticket neither landed nor withdrawn, a decision ticket among them".
#[test]
fn the_try_says_a_ticket_neither_landed_nor_withdrawn_that_points_at_the_part_would_refuse_it_with_the_list() {
    let w = game("part-remove-open-ticket");
    let ticket = |title: &str, pointers: &[&str]| w.store.create(title, &format!("what {title} delivers"), &json!({ "checks": [], "paths": ["src/**"], "pointers": pointers, "plan": 1, "blocked_by": [] })).unwrap();
    // Open: one proposed that points at the clasp, inside the pouch; one ready that points at the pouch; one being
    // built that points at the spring.
    let proposed = ticket("Proposed", &["/spec.md", "/pouch/clasp.md"]);
    let ready = ticket("Ready", &["/spec.md", "/pouch.md"]);
    w.store.approve(&[ready.clone()]).unwrap();
    let building = ticket("Building", &["/pouch/clasp/spring.md"]);
    w.store.approve(&[building.clone()]).unwrap();
    w.store.claim(&building).unwrap();
    // Not open: one landed and one withdrawn that point at the pouch; one open that points at a part that stays.
    let landed = ticket("Landed", &["/pouch.md"]);
    w.store.approve(&[landed.clone()]).unwrap();
    w.store.claim(&landed).unwrap();
    w.store.close(&landed, "landed").unwrap();
    let withdrawn = ticket("Withdrawn", &["/pouch.md"]);
    w.store.withdraw(&withdrawn).unwrap();
    let elsewhere = ticket("Elsewhere", &["/inventory.md"]);
    // Decision tickets: one open that came from the pouch's card, and one settled that did.
    let open_decision = w.store.write_decision("How big is the pouch", "How many coins does the pouch hold?", "conversation", &["/pouch.md".to_string()], &[]).unwrap();
    let settled = w.store.write_decision("What the pouch is made of", "Leather or cloth?", "conversation", &["/pouch.md".to_string()], &[]).unwrap();
    w.store.close_decision(&settled, "leather").unwrap();
    let before = every_card(&w);
    let tickets_before = (w.store.list().unwrap(), w.store.decisions().unwrap());

    let reply = tried(&w, "/pouch.md");
    let all = refusals(&reply);
    assert_eq!(all.len(), 1, "{reply}");
    let r = refusal(&all, "tickets");
    let listed: Vec<String> = r["list"].as_array().unwrap().iter().map(|t| t["ticket"].as_str().unwrap().to_string()).collect();
    let mut open = vec![proposed.clone(), ready.clone(), building.clone(), open_decision.clone()];
    open.sort();
    assert_eq!(listed, open, "{reply}");
    for not in [&landed, &withdrawn, &elsewhere, &settled] {
        assert!(!listed.contains(not), "{not} is not listed: {reply}");
    }
    // Each with the part of the removal it points at.
    let of = |name: &str| r["list"].as_array().unwrap().iter().find(|t| t["ticket"] == name).unwrap().clone();
    assert_eq!(of(&proposed)["points_at"], json!(["/pouch/clasp.md"]), "{reply}");
    assert_eq!(of(&building)["points_at"], json!(["/pouch/clasp/spring.md"]), "{reply}");
    assert_eq!(of(&open_decision)["points_at"], json!(["/pouch.md"]), "{reply}");
    assert!(r["why"].as_str().unwrap().contains("neither landed nor withdrawn"), "{reply}");

    // Nothing is written, on the map or in the store.
    assert_eq!(every_card(&w), before, "every card is unchanged byte for byte");
    assert_eq!((w.store.list().unwrap(), w.store.decisions().unwrap()), tickets_before);
}

// Ticket 24, fix round 1, (2): "A ticket neither landed nor withdrawn, or an open decision ticket, that points at any
// card that would go (a part, a story or a tie), not only a part, refuses the removal and is listed; a pointer with a
// '#section' after the card's path counts as pointing at that card."
#[test]
fn the_try_says_a_ticket_that_points_at_a_story_a_tie_or_a_section_of_a_card_that_would_go_would_refuse_it() {
    let w = game("part-remove-story-tie-ticket");
    let ticket = |title: &str, pointers: &[&str]| w.store.create(title, &format!("what {title} delivers"), &json!({ "checks": [], "paths": ["src/**"], "pointers": pointers, "plan": 1, "blocked_by": [] })).unwrap();
    let at_story = ticket("At the story", &["/spec.md", "/stories/shutting.md"]);
    let at_section = ticket("At a section", &["/pouch/clasp.md#Purpose"]);
    let at_tie = w.store.write_decision("Which file", "Is pouch.py the pouch's file?", "conversation", &["/bindings/pouch.md".to_string()], &[]).unwrap();
    // At a card that stays: not listed.
    let at_story_that_stays = ticket("At a story that stays", &["/stories/picking-up.md#Steps"]);
    let before = every_card(&w);
    let reply = tried(&w, "/pouch.md");
    let all = refusals(&reply);
    let r = refusal(&all, "tickets");
    let of = |name: &str| r["list"].as_array().unwrap().iter().find(|t| t["ticket"] == name).unwrap_or_else(|| panic!("{name} is listed: {reply}")).clone();
    assert_eq!(of(&at_story)["points_at"], json!(["/stories/shutting.md"]), "{reply}");
    assert_eq!(of(&at_section)["points_at"], json!(["/pouch/clasp.md"]), "{reply}");
    assert_eq!(of(&at_tie)["points_at"], json!(["/bindings/pouch.md"]), "{reply}");
    assert!(r["list"].as_array().unwrap().iter().all(|t| t["ticket"] != at_story_that_stays.as_str()), "{reply}");
    assert_eq!(every_card(&w), before, "every card is unchanged byte for byte");
}

// D1: "The project's own card cannot be removed."
#[test]
fn the_try_says_the_projects_own_card_cannot_be_removed_with_the_list() {
    let w = game("part-remove-project");
    let before = every_card(&w);
    let reply = tried(&w, "/project.md");
    let all = refusals(&reply);
    let r = refusal(&all, "project");
    assert_eq!(texts(&r["list"]), vec!["/project.md"], "{reply}");
    assert!(r["why"].as_str().unwrap().contains("project's own card cannot be removed"), "{reply}");
    assert_eq!(every_card(&w), before, "every card is unchanged byte for byte");
    map_holds_together(&w);
}

/// The project's card with two rows that have no id, both reaching the pouch.
const PROJECT_WITH_UNNAMED_ROWS: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n|  | Inventory | Pouch | Coins picked up |\n|  | Input | Pouch | A request to open |\n";

// Fix round 1: each connection is named by its card, its row's id where it has one and its two ends, "so that two
// rows on one card are never counted as one"; "a row with no id is still listed once each".
#[test]
fn two_rows_with_no_id_on_one_card_are_each_listed_once() {
    let w = game_with("part-remove-unnamed-rows", &[("project.md", PROJECT_WITH_UNNAMED_ROWS)]);
    let before = every_card(&w);
    let reply = tried(&w, "/pouch.md");
    assert_eq!(reply["connections"], json!([
        { "card": "/pouch.md", "row": 1, "id": "C1", "from": "Clasp", "to": "Inventory" },
        { "card": "/project.md", "row": 2, "id": "", "from": "Inventory", "to": "Pouch" },
        { "card": "/project.md", "row": 3, "id": "", "from": "Input", "to": "Pouch" },
    ]), "{reply}");
    assert_eq!(every_card(&w), before, "every card is unchanged byte for byte");
}
