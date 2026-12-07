//! Removing a part on the user's word: spec 07, "The first pass of fixes from the walk", D1, the removal, at the seam
//! "The Orc's tools: new acts for removing a part, ...".
//!
//! Each test is on a made-up project whose map the Gate checks itself, with the test store of tickets. The Orc's act
//! for removing a part is asked through its tool: first without the user's words, as the Orc asks it first, and then
//! with them. What is read is the replies, every card of the map byte for byte, the store's tickets, the record and
//! the Gate's own check of the map. Nothing here reaches inside the Gate.

mod common;
use common::book::{call, put, recorded};
use common::machine::{answer, machine};
use common::world::{world_with, World};
use cope_gate::names::kinds;
use cope_gate::ontology;
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// What the user said, agreeing to the removal.
const SAID: &str = "yes, take the pouch out, and all of it";

/// The project: Input, Inventory and Pouch, with a connection from the inventory to the pouch, a sibling.
const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n| C4 | Inventory | Pouch | Coins picked up |\n";
/// The project's card as the removal leaves it: the row to the pouch is taken out, and nothing else changes.
const PROJECT_AFTER: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n";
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
/// The journey as the removal leaves it: the second step's link into the pouch's story is taken out, and the step stays.
const CARRYING_AFTER: &str = "---\ntype: Journey\ntitle: \"Carrying\"\ndescription: \"The player carries things.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk carrying things.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Picks up an item | The item in the bag | [Picking up an item](/stories/picking-up.md) |\n| 2 | Opens the pouch | The coins | |\n";
/// A spec that names the pouch: specs are history, and are left as they are.
const SPEC: &str = "---\ntype: Spec\ntitle: \"The pouch\"\ndescription: \"What the pouch is for.\"\nstatus: draft\n---\n\n# Problem\n\nThe [pouch](/pouch.md) and its [clasp](/pouch/clasp.md) hold the player's coins.\n";

const CARDS: [(&str, &str); 14] = [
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
    ("journeys/carrying.md", CARRYING),
    ("specs/pouch.md", SPEC),
];

/// The game, with the settings given, and the cards given in place of those at the same places.
fn game_set(name: &str, settings: Value, instead: &[(&str, &str)]) -> World {
    let w = world_with(name, settings);
    let map = w.project.join("map");
    for (at, text) in CARDS {
        let text = instead.iter().find(|(i, _)| *i == at).map(|(_, t)| *t).unwrap_or(text);
        put(&map.join(at), text);
    }
    w
}

fn plain() -> Value {
    json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] })
}

fn game_with(name: &str, instead: &[(&str, &str)]) -> World {
    game_set(name, plain(), instead)
}

fn game(name: &str) -> World {
    game_with(name, &[])
}

/// Every file of the map by its path from the root of the cards, as text.
fn every_card(w: &World) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.insert(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), fs::read_to_string(&p).unwrap());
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
    assert_eq!(reply["removed"], false, "{reply}");
    reply
}

/// The removal, as the Orc asks it: the try first, shown to the user, then the act with the user's words naming the
/// try that was shown.
fn removed(w: &World, part: &str) -> (Value, bool) {
    let (shown, _) = call(w, "remove_part", &json!({ "part": part }));
    call(w, "remove_part", &json!({ "part": part, "users_words": SAID, "shown": shown["shown"] }))
}

/// The act with the user's words, naming what is given as the try that was shown.
fn removed_naming(w: &World, part: &str, shown: Value) -> (Value, bool) {
    call(w, "remove_part", &json!({ "part": part, "users_words": SAID, "shown": shown }))
}

/// Removing nothing, as when the yes does not name the try for what would go now: nothing is written on any card,
/// nothing is recorded as removed, no change to the map is begun, and the new try is returned with its own number.
fn nothing_removed_and_the_new_try_returned(w: &World, before: &BTreeMap<String, String>, reply: &Value, was: &Value) {
    assert_eq!(reply["removed"], false, "{reply}");
    assert_ne!(reply["applied"], true, "{reply}");
    assert!(reply["why"].as_str().is_some_and(|why| why.contains("Nothing was removed")), "{reply}");
    assert!(reply["shown"].as_u64().is_some(), "the new try has its number: {reply}");
    assert_ne!(&reply["shown"], was, "{reply}");
    assert!(reply["counts"].is_object() && reply["parts"].is_array(), "the new try is returned: {reply}");
    assert_eq!(&every_card(w), before, "every card is unchanged byte for byte");
    assert!(recorded(w, kinds::PART_REMOVED).is_empty(), "nothing is recorded as removed");
    assert!(recorded(w, kinds::MAP_CHANGE).is_empty(), "no change to the map is begun");
}

// Fix round 1, (1): "the removal with the user's words must name that number, and it is refused, with nothing
// written and the new try returned, where no try for that part was shown".
#[test]
fn a_yes_that_names_no_try_or_a_try_of_another_part_removes_nothing_and_returns_the_new_try() {
    let w = game("part-removed-no-try");
    let before = every_card(&w);
    // No try named at all.
    let (reply, _) = call(&w, "remove_part", &json!({ "part": "/pouch.md", "users_words": SAID }));
    nothing_removed_and_the_new_try_returned(&w, &before, &reply, &Value::Null);
    assert_eq!(reply["counts"]["parts"], 3, "{reply}");
    // A number that is no try.
    let (reply, _) = removed_naming(&w, "/pouch.md", json!(99999));
    nothing_removed_and_the_new_try_returned(&w, &before, &reply, &json!(99999));
    // The try of another part: the clasp's, shown, is not the pouch's.
    let of_clasp = tried(&w, "/pouch/clasp.md");
    let (reply, _) = removed_naming(&w, "/pouch.md", of_clasp["shown"].clone());
    nothing_removed_and_the_new_try_returned(&w, &before, &reply, &of_clasp["shown"]);
    // The pouch's own try, named, removes it.
    let (reply, refused) = removed_naming(&w, "/pouch.md", reply["shown"].clone());
    assert!(!refused && reply["applied"] == true && reply["removed"] == true, "{reply}");
    map_holds_together(&w);
}

/// A part put inside the pouch after the user was shown the try.
const STRAP: &str = "---\ntype: Node\ntitle: \"Strap\"\ndescription: \"Carries the pouch.\"\npart_of: /pouch.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nCarries the pouch.\n";

// Fix round 1, (1): "... or what would go now differs from what was shown".
#[test]
fn a_part_added_after_the_try_was_shown_makes_the_yes_remove_nothing_and_return_the_new_try() {
    let w = game("part-removed-changed");
    let shown = tried(&w, "/pouch.md");
    assert!(shown["shown"].as_u64().is_some(), "the try has a number: {shown}");
    assert_eq!(recorded(&w, kinds::PART_REMOVAL_TRIED).len(), 1, "the try is on the record under its number");
    put(&w.project.join("map").join("pouch/strap.md"), STRAP);
    let before = every_card(&w);
    let (reply, _) = removed_naming(&w, "/pouch.md", shown["shown"].clone());
    nothing_removed_and_the_new_try_returned(&w, &before, &reply, &shown["shown"]);
    assert_eq!(texts(&reply["parts"]), vec!["/pouch.md", "/pouch/clasp.md", "/pouch/clasp/spring.md", "/pouch/strap.md"], "the new try holds the new part: {reply}");
    // On a yes to the new try, all of it goes, the new part among it.
    let (went, refused) = removed_naming(&w, "/pouch.md", reply["shown"].clone());
    assert!(!refused && went["applied"] == true, "{went}");
    assert!(!w.project.join("map").join("pouch/strap.md").exists());
    map_holds_together(&w);
}

/// The journey with words of its own around the link into the pouch's story, in the second step's cell.
const CARRYING_WITH_WORDS: &str = "---\ntype: Journey\ntitle: \"Carrying\"\ndescription: \"The player carries things.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk carrying things.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Picks up an item | The item in the bag | [Picking up an item](/stories/picking-up.md) |\n| 2 | Opens the pouch | The coins | First [Picking up an item](/stories/picking-up.md), then [Opening the pouch](/stories/opening.md) (once it is written again) |\n";
const CARRYING_WITH_WORDS_AFTER: &str = "---\ntype: Journey\ntitle: \"Carrying\"\ndescription: \"The player carries things.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk carrying things.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Picks up an item | The item in the bag | [Picking up an item](/stories/picking-up.md) |\n| 2 | Opens the pouch | The coins | First [Picking up an item](/stories/picking-up.md), then (once it is written again) |\n";

// Fix round 1, (3): "Taking a removed link out of a journey step's 'Opens into' cell keeps every other word of that
// cell as it was."
#[test]
fn taking_a_link_out_of_a_journey_step_keeps_every_other_word_of_its_cell() {
    let w = game_with("part-removed-cell-words", &[("journeys/carrying.md", CARRYING_WITH_WORDS)]);
    map_holds_together(&w);
    let (reply, refused) = removed(&w, "/pouch.md");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert_eq!(every_card(&w)["journeys/carrying.md"], CARRYING_WITH_WORDS_AFTER);
    map_holds_together(&w);
}

// Fix round 1, (2): "A ticket neither landed nor withdrawn, or an open decision ticket, that points at any card that
// would go (a part, a story or a tie), not only a part, refuses the removal and is listed; a pointer with a
// '#section' after the card's path counts as pointing at that card."
#[test]
fn with_the_users_words_a_ticket_that_points_at_a_story_a_tie_or_a_section_of_a_card_that_would_go_refuses_it() {
    let w = game("part-removed-story-tie-ticket");
    let ticket = |title: &str, pointers: &[&str]| w.store.create(title, &format!("what {title} delivers"), &json!({ "checks": [], "paths": ["src/**"], "pointers": pointers, "plan": 1, "blocked_by": [] })).unwrap();
    let at_story = ticket("At the story", &["/stories/opening.md"]);
    let at_section = ticket("At a section", &["/pouch/clasp.md#Purpose"]);
    let at_tie = w.store.write_decision("Which file", "Is pouch.py the pouch's file?", "conversation", &["/bindings/pouch.md".to_string()], &[]).unwrap();
    let why = refused_with_words(&w, "/pouch.md", &[&at_story, &at_section, &at_tie, "/stories/opening.md", "/bindings/pouch.md", "/pouch/clasp.md"]);
    assert!(why.contains("neither landed nor withdrawn"), "{why}");
    map_holds_together(&w);
}

fn texts(list: &Value) -> Vec<String> {
    list.as_array().unwrap_or_else(|| panic!("a list: {list}")).iter().map(|v| v.as_str().unwrap_or_else(|| panic!("a string: {v}")).to_string()).collect()
}

/// The cards of the map of one type, by their paths from the root of the cards.
fn of_type(cards: &BTreeMap<String, String>, kind: &str) -> Vec<String> {
    cards.iter().filter(|(_, text)| text.contains(&format!("\ntype: {kind}\n"))).map(|(at, _)| format!("/{at}")).collect()
}

/// The lists of the try that say what the removal takes, as the removal's reply and the record give them back.
const WHAT_GOES: [&str; 9] = ["part", "counts", "parts", "inner_parts", "stories", "ties", "files_untied", "connections", "journey_links"];

// D1: "With the user's words the same act removes the part's card, everything inside it, the stories that belong to
// it or to anything inside it, and the cards that tied their files; those files become 'tied to no part'.
// Connections to a removed part are removed and listed; a journey step that opened into a removed story has that link
// taken out and is listed." The spec's check: "compare the try's counts with what went".
#[test]
fn with_the_users_words_the_part_everything_inside_it_its_stories_and_its_ties_go_as_the_try_counted() {
    let w = game("part-removed");
    map_holds_together(&w);
    let before = every_card(&w);
    let try_said = tried(&w, "/pouch.md");
    assert_eq!(try_said["counts"], json!({ "parts": 3, "inner_parts": 2, "stories": 2, "files_untied": 2 }), "{try_said}");

    let (reply, refused) = removed(&w, "/pouch.md");
    assert!(!refused, "{reply}");
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(reply["removed"], true, "{reply}");
    let after = every_card(&w);

    // What went, counted from the cards themselves, against the try's counts.
    let gone = |kind: &str| -> Vec<String> {
        let now = of_type(&after, kind);
        of_type(&before, kind).into_iter().filter(|c| !now.contains(c)).collect()
    };
    let parts_gone = gone("Node");
    assert_eq!(parts_gone, vec!["/pouch.md", "/pouch/clasp.md", "/pouch/clasp/spring.md"]);
    assert_eq!(parts_gone.len() as u64, try_said["counts"]["parts"].as_u64().unwrap(), "the parts that went are the try's count");
    assert_eq!(parts_gone.iter().filter(|p| *p != "/pouch.md").count() as u64, try_said["counts"]["inner_parts"].as_u64().unwrap());
    assert_eq!(parts_gone, texts(&try_said["parts"]));
    let stories_gone = gone("Story");
    assert_eq!(stories_gone, vec!["/stories/opening.md", "/stories/shutting.md"]);
    assert_eq!(stories_gone.len() as u64, try_said["counts"]["stories"].as_u64().unwrap(), "the stories that went are the try's count");
    let ties_gone = gone("Binding");
    assert_eq!(ties_gone, vec!["/bindings/pouch-clasp.md", "/bindings/pouch.md"]);
    assert_eq!(ties_gone, texts(&try_said["ties"]), "the ties that went are the try's");

    // Their files are tied to no part: no tie left on the map names them, and shared.py is still the inventory's.
    let ties_left: Vec<&String> = after.values().filter(|t| t.contains("\ntype: Binding\n")).collect();
    for file in ["pouch.py", "clasp.py"] {
        assert!(ties_left.iter().all(|t| !t.contains(file)), "{file} is tied to no part");
    }
    assert!(ties_left.iter().any(|t| t.contains("shared.py")), "shared.py is still tied to the inventory");
    assert_eq!(texts(&try_said["files_untied"]), vec!["clasp.py", "pouch.py"]);
    assert_eq!(try_said["counts"]["files_untied"], 2);

    // The connection to the pouch on the project's card is taken out, and the card is otherwise as it was; the one on
    // the pouch's own card went with it.
    assert_eq!(after["project.md"], PROJECT_AFTER);
    // The journey's second step stays, without its link into the pouch's story; its first step is as it was.
    assert_eq!(after["journeys/carrying.md"], CARRYING_AFTER);
    // Every other card is as it was, byte for byte: the inventory and its tie, the input, the project's story.
    for at in ["input.md", "inventory.md", "bindings/inventory.md", "stories/picking-up.md"] {
        assert_eq!(after.get(at), before.get(at), "{at} is as it was");
    }
    assert_eq!(after.len(), before.len() - 7, "seven cards went and none was made: {:?}", after.keys().collect::<Vec<_>>());

    // The reply lists what went: the try's lists, the connections and the journey links among them.
    for key in WHAT_GOES {
        assert_eq!(reply["what_went"][key], try_said[key], "{key}: {reply}");
    }
    assert_eq!(reply["what_went"]["connections"], json!([
        { "card": "/pouch.md", "row": 1, "id": "C1", "from": "Clasp", "to": "Inventory" },
        { "card": "/project.md", "row": 3, "id": "C4", "from": "Inventory", "to": "Pouch" },
    ]), "{reply}");
    assert_eq!(reply["what_went"]["journey_links"], json!([{ "journey": "/journeys/carrying.md", "step": "2", "story": "/stories/opening.md" }]), "{reply}");

    // Asked again, the part is no longer there.
    let (again, refused) = call(&w, "remove_part", &json!({ "part": "/pouch.md" }));
    assert!(refused && again["why"].as_str().unwrap().contains("is not a part of the map"), "{again}");
    map_holds_together(&w);
}

// D1: "The record keeps the user's words and the list of what went."
#[test]
fn the_record_keeps_the_users_words_and_the_list_of_what_went() {
    let w = game("part-removed-record");
    let try_said = tried(&w, "/pouch.md");
    assert!(recorded(&w, kinds::PART_REMOVED).is_empty(), "the try records no removal");
    let (reply, refused) = removed(&w, "/pouch.md");
    assert!(!refused && reply["applied"] == true, "{reply}");
    let kept = recorded(&w, kinds::PART_REMOVED);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["card"], "/pouch.md");
    assert_eq!(kept[0]["users_words"], SAID, "the user's words, unchanged");
    for key in WHAT_GOES {
        assert_eq!(kept[0]["what_went"][key], try_said[key], "the record lists {key}: {kept:?}");
    }
    // The change to the map is one entry of the record, with the user's words.
    let changes = recorded(&w, kinds::MAP_CHANGE);
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(changes[0]["users_words"], SAID);
    assert_eq!(recorded(&w, kinds::MAP_CHANGE_APPLIED).len(), 1);
}

// D1: "All of it is tried together on a copy and written only if the map's checks pass."
#[test]
fn the_removal_is_tried_together_on_a_copy_and_written_only_if_the_maps_checks_pass() {
    // A check of the map named in the settings: a stand-in on a made-up machine, which says no, and then yes.
    let m = machine("part-removed-checks", &["map-check"]);
    let check = m.standin("map-check");
    let w = game_set("part-removed-checks", json!({ "cards": "map", "ontology_check": true, "after_map_change": [], "map_checks": [{ "name": "the map's own check", "program": check, "args": ["{bundle}"] }] }), &[]);
    let map = w.project.join("map");
    let before = every_card(&w);
    m.tell("map-check", &[], answer("the check says no\n", "", 1));
    let (reply, _) = removed(&w, "/pouch.md");
    assert_eq!(reply["applied"], false, "{reply}");
    assert_ne!(reply["removed"], true, "{reply}");
    assert_eq!(every_card(&w), before, "nothing is written on any card");
    assert!(recorded(&w, kinds::PART_REMOVED).is_empty(), "nothing is recorded as removed");
    // The check was run once, on a copy of the cards and not on the map itself, and the copy held the whole removal.
    let calls = m.calls("map-check");
    assert_eq!(calls.len(), 1, "{calls:?}");
    let copy = std::path::PathBuf::from(&calls[0][0]);
    assert_ne!(fs::canonicalize(&copy).ok(), fs::canonicalize(&map).ok(), "{copy:?}");

    m.tell("map-check", &[], answer("", "", 0));
    let (reply, refused) = removed(&w, "/pouch.md");
    assert!(!refused && reply["applied"] == true, "{reply}");
    assert_eq!(m.calls("map-check").len(), 2, "once more, for the whole act together");
    // The whole act, as one set of changes: seven cards taken off, two changed.
    let mut cards: Vec<(String, bool)> = reply["cards"].as_array().unwrap().iter().map(|c| (c["card"].as_str().unwrap().to_string(), c["removed"] == true)).collect();
    cards.sort();
    assert_eq!(cards, vec![
        ("/bindings/pouch-clasp.md".to_string(), true),
        ("/bindings/pouch.md".to_string(), true),
        ("/journeys/carrying.md".to_string(), false),
        ("/pouch.md".to_string(), true),
        ("/pouch/clasp.md".to_string(), true),
        ("/pouch/clasp/spring.md".to_string(), true),
        ("/project.md".to_string(), false),
        ("/stories/opening.md".to_string(), true),
        ("/stories/shutting.md".to_string(), true),
    ]);
    map_holds_together(&w);
}

// D1: "Landed tickets, specs and the record are left as they are."
#[test]
fn landed_tickets_specs_and_the_record_are_left_as_they_are() {
    let w = game("part-removed-history");
    let ticket = |title: &str| w.store.create(title, &format!("what {title} delivers"), &json!({ "checks": [], "paths": ["src/**"], "pointers": ["/specs/pouch.md", "/pouch.md"], "plan": 1, "blocked_by": [] })).unwrap();
    let landed = ticket("Landed");
    w.store.approve(&[landed.clone()]).unwrap();
    w.store.claim(&landed).unwrap();
    w.store.close(&landed, "landed").unwrap();
    let withdrawn = ticket("Withdrawn");
    w.store.withdraw(&withdrawn).unwrap();
    let tickets_before = w.store.list().unwrap();
    let record_before = w.entries();

    let (reply, refused) = removed(&w, "/pouch.md");
    assert!(!refused && reply["applied"] == true, "a landed ticket does not stop the removal: {reply}");
    // The landed ticket still points at the pouch, as it did; so does the spec.
    assert_eq!(w.store.list().unwrap(), tickets_before, "every ticket is as it was");
    assert_eq!(every_card(&w)["specs/pouch.md"], SPEC, "the spec is as it was, byte for byte");
    // The record: what was in it is as it was, and the removal is added after it.
    let record_after = w.entries();
    assert!(record_after.len() > record_before.len());
    assert_eq!(&record_after[..record_before.len()], &record_before[..], "the record's earlier entries are as they were");
    map_holds_together(&w);
}

/// A refusal with the user's words: refused with the list, nothing written on any card, nothing recorded as removed.
fn refused_with_words(w: &World, part: &str, listed: &[&str]) -> String {
    let before = every_card(w);
    let (reply, refused) = removed(w, part);
    assert!(refused, "{reply}");
    assert_ne!(reply["applied"], true, "{reply}");
    let why = reply["why"].as_str().unwrap_or_else(|| panic!("a refusal says why: {reply}")).to_string();
    assert!(why.contains("Nothing was removed"), "{why}");
    // Refused for what stands in its way, and not because the removal is not there to be made.
    assert!(why.contains("is refused") && !why.contains("not yet built"), "{why}");
    for item in listed {
        assert!(why.contains(item), "the refusal lists {item}: {why}");
    }
    assert_eq!(every_card(w), before, "every card is unchanged byte for byte");
    assert!(recorded(w, kinds::PART_REMOVED).is_empty(), "nothing is recorded as removed");
    assert!(recorded(w, kinds::MAP_CHANGE).is_empty(), "no change to the map is begun");
    why
}

/// A story of the project's whose last step the pouch takes: it belongs to a part that stays and passes through the
/// pouch.
const PICK_UP_INTO_POUCH: &str = "---\ntype: Story\ntitle: \"Picking up an item\"\ndescription: \"The player picks an item up.\"\nowned_by: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk a pick-up from the key press.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses the pick-up key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Adds the item |\n| 4 | Pouch | Takes the coins |\n";

// D1: "It is refused where the try said it would be": while a story that belongs elsewhere still passes through a
// removed part.
#[test]
fn with_the_users_words_a_story_that_belongs_elsewhere_and_passes_through_the_part_still_refuses_it_with_the_list() {
    let w = game_with("part-removed-passing-story", &[("stories/picking-up.md", PICK_UP_INTO_POUCH)]);
    map_holds_together(&w);
    let try_said = tried(&w, "/pouch.md");
    assert_eq!(try_said["would_be_refused"][0]["about"], "stories", "{try_said}");
    let why = refused_with_words(&w, "/pouch.md", &["step 4 of /stories/picking-up.md"]);
    assert!(why.contains("changes or removes that story first"), "{why}");
    map_holds_together(&w);
}

// D1: "or while a ticket that is neither landed nor withdrawn points at a removed part", a decision ticket among them.
#[test]
fn with_the_users_words_a_ticket_neither_landed_nor_withdrawn_that_points_at_the_part_still_refuses_it_with_the_list() {
    let w = game("part-removed-open-ticket");
    let open = w.store.create("Proposed", "what it delivers", &json!({ "checks": [], "paths": ["src/**"], "pointers": ["/specs/pouch.md", "/pouch/clasp.md"], "plan": 1, "blocked_by": [] })).unwrap();
    let decision = w.store.write_decision("How big is the pouch", "How many coins does the pouch hold?", "conversation", &["/pouch.md".to_string()], &[]).unwrap();
    let tickets_before = (w.store.list().unwrap(), w.store.decisions().unwrap());
    let why = refused_with_words(&w, "/pouch.md", &[&open, &decision, "/pouch/clasp.md"]);
    assert!(why.contains("neither landed nor withdrawn"), "{why}");
    assert_eq!((w.store.list().unwrap(), w.store.decisions().unwrap()), tickets_before, "every ticket is as it was");
    map_holds_together(&w);
}

// D1: "The project's own card cannot be removed", with the user's words given too.
#[test]
fn with_the_users_words_the_projects_own_card_still_cannot_be_removed() {
    let w = game("part-removed-project");
    let why = refused_with_words(&w, "/project.md", &["/project.md"]);
    assert!(why.contains("project's own card cannot be removed"), "{why}");
    map_holds_together(&w);
}
