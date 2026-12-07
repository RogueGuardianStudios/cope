//! A journey is a card on the project's map, and the Gate's check of a map reads it: spec 05, "A journey is a
//! card on the project's map", and the journeys of item 8 of "The Orc's instructions follow the walk".
//!
//! Each test drives a Gate by a script, one call of the Orc's tools at a time, on a made-up project whose map
//! holds the project's card, two parts and two stories, and which the Gate checks itself. Nothing here reaches
//! inside the Gate: what is read is the reply, the card on the map, the map's standing, the Gate's list of tools,
//! the Orc's instructions and the binding card. No card of the map gives these as behaviours with a name, so no
//! marker says which behaviour a test shows.

mod common;
use common::book::{call, put, tools};
use common::world::{world_with, World};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

const SAID: &str = "yes, that is the journey";
const CONNECTIONS: &str = "# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n";
const WALK: &str = "# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Presses a key |\n| 2 | Input | Turns it into a request |\n| 3 | Inventory | Answers it |\n";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

/// A made-up project: a game of two parts, with two stories that walk it, and nothing open.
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

/// A journey of three steps, each opening into stories that are on the map; the third opens into two.
fn playing() -> Value {
    json!({
        "card": "/journeys/playing-a-round.md", "type": "Journey", "title": "Playing a round", "description": "The player plays one round, from opening the game to a full bag.",
        "purpose": "What the player does in one round, from her side.",
        "steps": [
            { "does": "Opens the game", "sees": "The title screen, with her last score", "opens_into": ["/stories/starting.md"] },
            { "does": "Walks onto an item and presses the pick-up key", "sees": "The item in her bag", "opens_into": ["/stories/picking-up.md"] },
            { "does": "Fills the bag and goes on playing", "sees": "The bag shown as full", "opens_into": ["/stories/starting.md", "/stories/picking-up.md"] },
        ],
        "users_words": SAID,
    })
}

/// A journey whose second step names, at `place`, something that is not a story on the map.
fn saving(place: &str) -> Value {
    json!({
        "card": "/journeys/saving.md", "type": "Journey", "title": "Saving and coming back", "description": "The player saves and comes back the next day.",
        "purpose": "What the player does to keep her game.",
        "steps": [
            { "does": "Opens the game", "sees": "The title screen", "opens_into": ["/stories/starting.md"] },
            { "does": "Presses save", "sees": "A note that the game is saved", "opens_into": [place] },
        ],
        "users_words": SAID,
    })
}

/// A journey whose second step opens into nothing: its story is not written yet.
fn trading() -> Value {
    json!({
        "card": "/journeys/trading.md", "type": "Journey", "title": "Trading with a friend", "description": "The player gives an item to a friend.",
        "purpose": "What the player does to trade.",
        "steps": [
            { "does": "Opens the game", "sees": "The title screen", "opens_into": ["/stories/starting.md"] },
            { "does": "Offers an item to a friend", "sees": "The offer waiting for an answer" },
        ],
        "users_words": SAID,
    })
}

const TRADING_ROW_1: &str = "| 1 | Opens the game | The title screen | [Starting a game](/stories/starting.md) |";
const TRADING_OPEN: &str = "The journey Trading with a friend, step 2 opens into no story yet.";

fn made(w: &World, args: &Value) -> Value {
    let (reply, refused) = call(w, "create_card", args);
    assert!(!refused, "{reply}");
    reply
}

fn standing(w: &World) -> Value {
    let (reply, refused) = call(w, "map_standing", &json!({}));
    assert!(!refused, "{reply}");
    reply
}

fn on_map(w: &World, card: &str) -> PathBuf {
    w.project.join("map").join(card.trim_start_matches('/'))
}

fn list(of: &Value) -> Vec<String> {
    of.as_array().into_iter().flatten().filter_map(|one| one.as_str().map(String::from)).collect()
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn instructions() -> String {
    fs::read_to_string(repo().join("plugin").join("commands").join("cope.md")).unwrap()
}

fn listing(w: &World, tool: &str) -> Value {
    tools(w).into_iter().find(|t| t["name"] == tool).unwrap_or_else(|| panic!("the list holds {tool}"))
}

#[test]
fn a_journey_of_three_steps_is_kept_and_the_maps_checks_pass() {
    let w = game("journeys-three-steps");
    let reply = made(&w, &playing());
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(reply["new_card"], true, "{reply}");
    assert!(list(&reply["still_open"]).is_empty(), "every step opens into a story, so nothing is open: {reply}");

    let card = fs::read_to_string(on_map(&w, "/journeys/playing-a-round.md")).unwrap();
    assert!(card.starts_with("---\ntype: Journey\ntitle: \"Playing a round\"\n"), "{card}");
    // The form COPE's own journeys have: what the user does, what they see, and the stories as links to their cards.
    let steps = "# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n\
        | 1 | Opens the game | The title screen, with her last score | [Starting a game](/stories/starting.md) |\n\
        | 2 | Walks onto an item and presses the pick-up key | The item in her bag | [Picking up an item](/stories/picking-up.md) |\n\
        | 3 | Fills the bag and goes on playing | The bag shown as full | [Starting a game](/stories/starting.md), [Picking up an item](/stories/picking-up.md) |\n";
    assert!(card.contains(steps), "{card}");

    let stands = standing(&w);
    assert_eq!(stands["holds_together"], true, "{stands}");
    assert!(list(&stands["problems"]).is_empty(), "{stands}");

    // The file these tests are in is tied to the Librarian on its binding card: among its files, and on a line of its own.
    let binding = fs::read_to_string(repo().join("map").join("bindings").join("librarian.md")).unwrap();
    let files = binding.lines().find(|l| l.starts_with("files: [")).expect("the binding card lists its files");
    assert!(files.contains("gate/tests/journeys.rs"), "{files}");
    assert!(binding.lines().any(|l| l.starts_with("- `gate/tests/journeys.rs`: ")), "{binding}");
}

#[test]
fn a_journey_whose_step_names_a_story_not_on_the_map_is_not_kept_and_the_reply_names_the_step() {
    let w = game("journeys-story-not-on-map");
    // No card at all is at the place the step names.
    let reply = made(&w, &saving("/stories/saving-the-game.md"));
    assert_eq!(reply["applied"], false, "{reply}");
    let said = list(&reply["checks_not_met"][0]["said"]);
    assert_eq!(said, ["The journey Saving and coming back, step 2: it opens into /stories/saving-the-game.md, and no story is at that place on the map."], "{reply}");
    assert!(!on_map(&w, "/journeys/saving.md").exists());

    // A card is at the place, and it is not a story: the same.
    let reply = made(&w, &saving("/inventory.md"));
    assert_eq!(reply["applied"], false, "{reply}");
    let said = list(&reply["checks_not_met"][0]["said"]);
    assert_eq!(said, ["The journey Saving and coming back, step 2: it opens into /inventory.md, and no story is at that place on the map."], "{reply}");
    assert!(!on_map(&w, "/journeys/saving.md").exists());
    assert!(!on_map(&w, "/journeys").exists() || fs::read_dir(on_map(&w, "/journeys")).unwrap().count() == 0, "no journey is on the map");
}

#[test]
fn a_journey_with_a_step_that_opens_into_nothing_is_kept_and_the_step_is_listed_as_a_finding() {
    let w = game("journeys-opens-into-nothing");
    let reply = made(&w, &trading());
    assert_eq!(reply["applied"], true, "{reply}");
    let card = fs::read_to_string(on_map(&w, "/journeys/trading.md")).unwrap();
    assert!(card.contains(&format!("{TRADING_ROW_1}\n| 2 | Offers an item to a friend | The offer waiting for an answer |  |\n")), "{card}");

    // The step is a finding, in the reply and in the map's standing, and only that step: step 1 opens into a story.
    assert_eq!(list(&reply["still_open"]), [TRADING_OPEN], "{reply}");
    let stands = standing(&w);
    assert_eq!(list(&stands["still_open"]), [TRADING_OPEN], "{stands}");
    assert_eq!(stands["holds_together"], true, "{stands}");
    assert!(list(&stands["problems"]).is_empty(), "{stands}");
}

#[test]
fn the_maps_standing_counts_the_journeys() {
    let w = game("journeys-counted");
    assert_eq!(standing(&w)["journeys"], 0);
    assert_eq!(made(&w, &playing())["applied"], true);
    assert_eq!(standing(&w)["journeys"], 1);
    assert_eq!(made(&w, &saving("/stories/saving-the-game.md"))["applied"], false);
    assert_eq!(made(&w, &trading())["applied"], true);
    assert_eq!(standing(&w)["journeys"], 2, "two are kept and one was refused");
}

#[test]
fn the_maps_standing_says_no_journey_is_written_yet_until_one_is() {
    let w = game("journeys-none-yet");
    let stands = standing(&w);
    assert_eq!(list(&stands["still_open"]), ["No journey is written yet."], "{stands}");
    assert_eq!(stands["holds_together"], true, "{stands}");
    assert_eq!(made(&w, &playing())["applied"], true);
    let stands = standing(&w);
    assert!(list(&stands["still_open"]).is_empty(), "{stands}");
}

#[test]
fn the_tool_that_makes_a_card_says_how_a_journey_is_given() {
    let w = game("journeys-listing");
    let tool = listing(&w, "create_card");
    let named = tool["inputSchema"]["properties"].as_object().unwrap();
    let of_a_step = &tool["inputSchema"]["properties"]["steps"]["items"];
    let in_a_step = of_a_step["properties"].as_object().unwrap();
    let (mut arguments, mut of_steps) = (0, 0);
    for journey in [playing(), saving("/stories/saving-the-game.md"), trading()] {
        for (argument, _) in journey.as_object().unwrap() {
            assert!(named.contains_key(argument), "create_card's listing names {argument}: {tool}");
            arguments += 1;
        }
        for step in journey["steps"].as_array().unwrap() {
            for (argument, _) in step.as_object().unwrap() {
                assert!(in_a_step.contains_key(argument), "create_card's listing names {argument} of a step: {tool}");
                of_steps += 1;
            }
            // What the listing says every step must have, a journey's step has.
            for must in list(&of_a_step["required"]) {
                assert!(!step[&must].is_null(), "the listing says a step must have {must}, and a journey's step has none: {step}");
            }
        }
    }
    assert!(arguments == 21 && of_steps == 20, "the three calls were read: {arguments} {of_steps}");
    // The listing says which of a step's arguments are a journey's, and that a journey is made with this tool.
    assert!(tool["description"].as_str().unwrap().contains("A journey is a Journey"), "{tool}");
    for (argument, says) in [("does", "For a journey: what the user does"), ("sees", "For a journey: what the user sees"), ("opens_into", "For a journey: the cards of the stories the step opens into")] {
        assert!(in_a_step[argument]["description"].as_str().unwrap_or("").contains(says), "{argument}: {tool}");
    }

    // The Orc's instructions say the same, sentence by sentence, at the journeys.
    let instructions = instructions();
    for sentence in [
        "- **First, the journeys.** A journey is what the user does from start to end, told from their side: what they do, what they see, and which stories each step opens into. Each journey is a card of its own, written with `create_card`, type Journey, with the user's words: what the user does, what they see, and which stories the step opens into. ",
        " Give its `steps` in order, each with what the user does in `does`, what they see in `sees` and, in `opens_into`, the cards of the stories it opens into. ",
        " Journeys are written before their stories, so a step that opens into no story is a finding and is kept: `map_standing` lists it as still open. ",
        " One that names a story not on the map is not kept: show the user what the Gate said. ",
    ] {
        assert!(instructions.contains(sentence), "the Orc's instructions hold: {sentence}");
    }
    assert!(!instructions.contains("The Gate cannot yet keep a journey as a card") && !instructions.contains("agree each journey with the user in the conversation"));
}

#[test]
fn a_step_that_opened_into_nothing_is_changed_to_open_into_its_story_once_written_and_the_finding_is_gone() {
    let w = game("journeys-step-changed");
    assert_eq!(list(&made(&w, &trading())["still_open"]), [TRADING_OPEN]);
    // The story is then written.
    let story = json!({
        "card": "/stories/trading.md", "type": "Story", "title": "Trading an item", "description": "An item goes to a friend.", "owned_by": "/project.md", "purpose": "Walk a trade.",
        "steps": [{ "who": "Player", "does": "Offers an item" }, { "who": "Input", "does": "Turns it into a request" }, { "who": "Inventory", "does": "Hands the item over" }],
        "users_words": "yes, that is the story",
    });
    let reply = made(&w, &story);
    assert_eq!(reply["applied"], true, "{reply}");
    assert_eq!(list(&reply["still_open"]), [TRADING_OPEN], "writing the story does not make the step open into it");

    let change = json!({ "card": "/journeys/trading.md", "steps": [{ "op": "open_into", "step": 2, "stories": ["/stories/trading.md"] }], "users_words": "yes, step 2 opens into the trade" });
    let (reply, refused) = call(&w, "change_card", &change);
    assert!(!refused, "{reply}");
    assert_eq!(reply["applied"], true, "{reply}");
    let card = fs::read_to_string(on_map(&w, "/journeys/trading.md")).unwrap();
    // That row only: what the user does and what they see are word for word as before, and the row above is as it was.
    assert!(card.contains(&format!("| # | The user | And sees | Opens into |\n|---|---|---|---|\n{TRADING_ROW_1}\n| 2 | Offers an item to a friend | The offer waiting for an answer | [Trading an item](/stories/trading.md) |\n")), "{card}");
    assert!(card.contains("# Purpose\n\nWhat the player does to trade.\n"), "{card}");

    assert!(list(&reply["still_open"]).is_empty(), "{reply}");
    let stands = standing(&w);
    assert!(list(&stands["still_open"]).is_empty(), "{stands}");
    assert_eq!(stands["holds_together"], true, "{stands}");

    // The step word and every argument the call used are named in change_card's listing.
    let tool = listing(&w, "change_card");
    let (named, in_a_step) = (tool["inputSchema"]["properties"].as_object().unwrap(), tool["inputSchema"]["properties"]["steps"]["items"]["properties"].as_object().unwrap());
    for (argument, _) in change.as_object().unwrap() {
        assert!(named.contains_key(argument), "change_card's listing names {argument}: {tool}");
    }
    for (argument, _) in change["steps"][0].as_object().unwrap() {
        assert!(in_a_step.contains_key(argument), "change_card's listing names {argument} of a step: {tool}");
    }
    let words = in_a_step["op"]["description"].as_str().unwrap();
    assert!(words.split(|c: char| c == ',' || c.is_whitespace()).any(|word| word == "open_into"), "{words}");
    assert!(tool["description"].as_str().unwrap().contains("open_into changes which stories one step of a journey opens into"), "{tool}");
    assert!(in_a_step["step"]["description"].as_str().unwrap().contains("For open_into: the number of the journey's step in its table"), "{tool}");
    assert!(in_a_step["stories"]["description"].as_str().unwrap().contains("For open_into: the cards of the stories the step opens into"), "{tool}");

    // It is among the steps the Gate names for a step it does not know.
    let (reply, refused) = call(&w, "change_card", &json!({ "card": "/journeys/trading.md", "steps": [{ "op": "open_onto", "step": 1, "stories": ["/stories/trading.md"] }], "users_words": "yes" }));
    assert!(refused, "{reply}");
    assert!(reply["why"].as_str().unwrap().contains("remove_connection, reviewed and open_into"), "{reply}");

    // A step that is not in the journey's table, and a change that names no story, are refused and say why.
    let (reply, refused) = call(&w, "change_card", &json!({ "card": "/journeys/trading.md", "steps": [{ "op": "open_into", "step": 3, "stories": ["/stories/trading.md"] }], "users_words": "yes" }));
    assert!(refused && reply["why"].as_str().unwrap().contains("the journey has no step 3"), "{reply}");
    let (reply, refused) = call(&w, "change_card", &json!({ "card": "/journeys/trading.md", "steps": [{ "op": "open_into", "step": 1 }], "users_words": "yes" }));
    assert!(refused && reply["why"].as_str().unwrap().contains("open_into needs stories"), "{reply}");
    assert_eq!(fs::read_to_string(on_map(&w, "/journeys/trading.md")).unwrap(), card);

    // The Orc's instructions say how, at the journeys.
    let instructions = instructions();
    for sentence in [
        " When the story a step opens into has been written, change that step to open into it: call `change_card` on the journey's card with the step `open_into`, giving in `step` the step's number in the journey's table and in `stories` the cards of the stories. ",
        " A journey, new or changed, that names a story not on the map is not kept.\n",
    ] {
        assert!(instructions.contains(sentence), "the Orc's instructions hold: {sentence}");
    }
}

#[test]
fn a_change_that_makes_a_step_open_into_a_story_not_on_the_map_is_refused_and_the_journey_is_unchanged() {
    let w = game("journeys-change-refused");
    assert_eq!(made(&w, &trading())["applied"], true);
    let before = fs::read(on_map(&w, "/journeys/trading.md")).unwrap();
    let change = json!({ "card": "/journeys/trading.md", "steps": [{ "op": "open_into", "step": 2, "stories": ["/stories/not-written.md"] }], "users_words": "yes, step 2 opens into the trade" });
    let (reply, refused) = call(&w, "change_card", &change);
    assert!(!refused, "{reply}");
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(list(&reply["checks_not_met"][0]["said"]), ["The journey Trading with a friend, step 2: it opens into /stories/not-written.md, and no story is at that place on the map."], "{reply}");
    assert_eq!(fs::read(on_map(&w, "/journeys/trading.md")).unwrap(), before, "the journey's card is byte for byte as it was");
    assert_eq!(list(&standing(&w)["still_open"]), [TRADING_OPEN]);
}
