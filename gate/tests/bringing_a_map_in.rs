//! Bringing a map in: spec 07, "The first pass of fixes from the walk", C1, C2, C3 and C6, the writing, and C5's last
//! part. An act of the Orc's, called from the port's project with the original's folder and the user's words, brings
//! the original's whole map in through the one copying step: the links to cards left out are turned into plain words
//! before the try, the map's checks are run on a copy, and only then is anything written. Nothing at all is written in
//! the original's project. Two made-up projects in temp folders.

mod common;
use common::book::{put, recorded};
use common::machine::listing;
use common::world::*;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// The act's name.
const BRING: &str = "bring_in_map";
const LOOK: &str = "look_at_map";
const SAID: &str = "yes, bring the engine's map in";

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

const CONNECTIONS: &str = "# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Game | Physics | Bodies to move |\n| C2 | Physics | Render | Where each body is |\n";
const STORY: &str = "# Purpose\n\nWalk a move, as [the chart](/charts/engine.md) settled it.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Game | Asks for a body to move |\n| 2 | Physics | Moves it |\n| 3 | Render | Draws it where it is |\n";

/// A made-up original in a folder of its own: a physics engine whose map, in the folder its settings name, holds two
/// parts under its top card, two connections, a story, a journey, a spec, a chart and a facts card. A part links to
/// the spec and to the other part, and the story links to the chart.
struct Original {
    root: PathBuf,
}

impl Drop for Original {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn original_with(name: &str, title: &str, story: &str) -> Original {
    let root = std::env::temp_dir().join(format!("cope-test-bring-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let cards = root.join("cards");
    let o = |at: &str, t: String| put(&cards.join(at), &t);
    o("engine.md", text("Node", title, "kind: project\n", &format!("# Purpose\n\nA physics engine for small games.\n\n# Behaviours\n\n- Steps the world 60 times a second.\n\n{CONNECTIONS}")));
    o("physics.md", text("Node", "Physics", "part_of: /engine.md\n", "# Purpose\n\nMoves bodies. It follows [the stepping spec](/specs/stepping.md) and hands its results to [Render](/render.md).\n\n# Behaviours\n\n- Moves a body within one step.\n"));
    o("render.md", text("Node", "Render", "part_of: /engine.md\n", "# Purpose\n\nDraws the bodies.\n\n# Behaviours\n\n- Draws every body each frame.\n"));
    o("stories/moving.md", text("Story", "Moving a body", "owned_by: /engine.md\n", story));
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

fn original(name: &str) -> Original {
    original_with(name, "Engine", STORY)
}

/// A port just set up: its map, in `map`, holds its own top card and nothing else, and its settings ask for the map's
/// own checks.
fn port(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    put(&w.project.join("map").join("project.md"), &text("Node", "Engine port", "kind: project\n", "# Purpose\n\nThe engine, written again in a new language.\n\n# Behaviours\n\nNone decided yet.\n"));
    w
}

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn folder(o: &Original) -> String {
    o.root.to_string_lossy().into_owned()
}

/// Every file of the port's project but the Gate's own folder, with its bytes.
fn port_files(w: &World) -> BTreeMap<String, Option<Vec<u8>>> {
    listing(&w.project).into_iter().filter(|(k, _)| !k.starts_with(".cope/") && !k.starts_with(".git/")).collect()
}

fn map_text(w: &World, card: &str) -> String {
    fs::read_to_string(w.project.join("map").join(card)).unwrap_or_else(|e| panic!("{card}: {e}"))
}

fn bring(w: &World, o: &Original) -> (Value, bool) {
    orc(w, BRING, json!({ "original": folder(o), "users_words": SAID }))
}

#[test]
fn the_act_is_one_of_the_orcs_and_takes_the_originals_folder_and_the_users_words() {
    let w = port("bring-listed");
    let listed = common::book::tools(&w);
    let tool = listed.iter().find(|t| t["name"] == BRING).unwrap_or_else(|| panic!("no {BRING} among the Orc's tools"));
    assert_eq!(tool["inputSchema"]["required"], json!(["original", "users_words"]), "{tool}");
}

// C2: nothing is written without the user's words, and the call is refused.
#[test]
fn bringing_in_without_the_users_words_is_refused_and_nothing_is_written() {
    let o = original("no-words");
    let w = port("bring-no-words");
    let (before, theirs) = (port_files(&w), listing(&o.root));
    for args in [json!({ "original": folder(&o) }), json!({ "original": folder(&o), "users_words": "" }), json!({ "original": folder(&o), "users_words": "   " })] {
        let (said, refused) = orc(&w, BRING, args);
        assert!(refused, "{said}");
        assert!(said["why"].as_str().unwrap().contains("the user's own words"), "{said}");
    }
    assert_eq!(port_files(&w), before);
    assert_eq!(listing(&o.root), theirs);
    assert!(recorded(&w, kinds::MAP_CHANGE).is_empty());
    assert!(recorded(&w, kinds::MAP_BROUGHT_IN).is_empty());
}

// C6: a sound original whose carried cards link to a spec and a chart is brought in, and passes the same checks after
// writing as on the copy. The record keeps the user's words.
#[test]
fn a_sound_original_is_brought_in_and_passes_the_same_checks_after_writing_as_on_the_copy() {
    let o = original("sound");
    let w = port("bring-sound");
    let (said, refused) = bring(&w, &o);
    assert!(!refused, "{said}");
    assert_eq!(said["applied"], true, "{said}");
    assert_eq!(said["original"], "Engine", "{said}");
    // On the copy: the map's own check was run once, and met.
    let verdicts: Vec<Value> = recorded(&w, kinds::VERDICT).into_iter().filter(|v| v["tool"] == "the map holds together").collect();
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0]["exit_code"], 0, "{verdicts:?}");
    // After writing: the same check on the port's own cards finds nothing wrong.
    let found = cope_gate::ontology::check(&w.project.join("map"));
    assert!(found.problems.is_empty(), "{:?}", found.problems);
    // The user's words are on the record: with the call, and with the change to the map.
    let calls: Vec<Value> = recorded(&w, kinds::CALL).into_iter().filter(|c| c["tool"] == BRING).collect();
    assert_eq!(calls[0]["args"]["users_words"], SAID);
    let changes = recorded(&w, kinds::MAP_CHANGE);
    assert_eq!(changes.len(), 1, "one tried act");
    assert_eq!(changes[0]["users_words"], SAID);
}

// C3: the port's cards are listed against what is carried; the top card is the port's own, unmarked, with the
// original's goal as one line beside its own; links to cards not carried are plain words, a link between carried
// cards is kept. C5: every carried card is marked once.
#[test]
fn the_ports_cards_are_listed_against_what_is_carried() {
    let o = original("listed");
    let w = port("bring-listed-cards");
    let (said, refused) = bring(&w, &o);
    assert!(!refused && said["applied"] == true, "{said}");
    let cards: Vec<String> = listing(&w.project.join("map")).into_keys().filter(|k| k.ends_with(".md") && !k.ends_with("index.md")).collect();
    assert_eq!(cards, ["journeys/playing.md", "physics.md", "project.md", "render.md", "stories/moving.md"], "the parts, the story and the journey, and the port's own card; no spec, chart or facts card");

    let top = map_text(&w, "project.md");
    assert!(top.contains("title: \"Engine port\"") && top.contains("The engine, written again in a new language."), "{top}");
    assert!(top.contains("The original's goal (Engine): A physics engine for small games."), "{top}");
    assert!(top.contains("| C1 | Game | Physics | Bodies to move |"), "{top}");
    assert!(!top.contains("copied_from"), "the port's own card is not marked: {top}");
    for card in ["journeys/playing.md", "physics.md", "render.md", "stories/moving.md"] {
        let t = map_text(&w, card);
        assert_eq!(t.matches("copied_from: \"Engine\"\n").count(), 1, "{card} is marked once: {t}");
        assert_eq!(t.matches("copied_on: ").count(), 1, "{card}: {t}");
    }
    let physics = map_text(&w, "physics.md");
    assert!(physics.contains("It follows Stepping the world and hands its results to [Render](/render.md)."), "{physics}");
    let story = map_text(&w, "stories/moving.md");
    assert!(story.contains("Walk a move, as Charting the engine settled it.") && story.contains("owned_by: /project.md"), "{story}");
}

// C3: the record lists every link turned into plain words, with the card it was on, and holds no card's text.
#[test]
fn the_records_list_of_turned_links_is_read() {
    let o = original("record");
    let w = port("bring-record");
    let (said, refused) = bring(&w, &o);
    assert!(!refused && said["applied"] == true, "{said}");
    let kept = recorded(&w, kinds::MAP_BROUGHT_IN);
    assert_eq!(kept.len(), 1, "{kept:?}");
    let expected = json!([
        { "card": "/physics.md", "link": "/specs/stepping.md", "words": "Stepping the world" },
        { "card": "/stories/moving.md", "link": "/charts/engine.md", "words": "Charting the engine" },
    ]);
    assert_eq!(kept[0]["links_turned"], expected, "{kept:?}");
    assert_eq!(said["links_turned"], expected, "{said}");
    let all = kept[0].to_string();
    for words in ["Moves bodies", "Draws every body", "Pushes a crate"] {
        assert!(!all.contains(words), "{words} is on the entry: {all}");
    }
}

// C1: a map goes only into a project with no parts yet, and only whole: a second bringing-in, and one into a project
// that has a part, are refused, and nothing is written.
#[test]
fn a_second_bringing_in_and_one_into_a_project_that_has_a_part_are_refused() {
    let o = original("twice");
    let w = port("bring-twice");
    let (said, refused) = bring(&w, &o);
    assert!(!refused && said["applied"] == true, "{said}");
    let before = port_files(&w);
    let (said, refused) = bring(&w, &o);
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap().contains("already"), "{said}");
    assert_eq!(port_files(&w), before);
    assert_eq!(recorded(&w, kinds::MAP_BROUGHT_IN).len(), 1);

    let p = port("bring-has-a-part");
    put(&p.project.join("map").join("sound.md"), &text("Node", "Sound", "part_of: /project.md\n", "# Purpose\n\nPlays sounds.\n"));
    let before = port_files(&p);
    let (said, refused) = bring(&p, &o);
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap().contains("has parts"), "{said}");
    assert_eq!(port_files(&p), before);
    assert!(recorded(&p, kinds::MAP_CHANGE).is_empty());
}

// C6: where the original's own map has a fault the checks catch, nothing is written in the port, the fault is named,
// and the user is told it is put right in the original's own project.
#[test]
fn an_original_with_a_fault_the_checks_catch_leaves_the_port_unchanged_with_the_fault_named() {
    // A story that jumps from the game to the drawing, with nothing joining them.
    let o = original_with("fault", "Engine", "# Purpose\n\nWalk a move.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Game | Asks for a body to move |\n| 2 | Render | Draws it |\n");
    let w = port("bring-fault");
    let before = port_files(&w);
    let (said, refused) = bring(&w, &o);
    assert!(!refused, "{said}");
    assert_eq!(said["applied"], false, "{said}");
    let why = said["why"].as_str().unwrap();
    assert!(why.contains("original's own project") && why.contains(&folder(&o)), "{why}");
    let failed = said["checks_not_met"].to_string();
    assert!(failed.contains("nothing connects Game and Render"), "{said}");
    assert_eq!(port_files(&w), before, "the port's folder is unchanged byte for byte");
    assert!(recorded(&w, kinds::MAP_BROUGHT_IN).is_empty());
}

// C1 and C5: every file of the original is the same byte for byte after a look, a bringing-in, a refused second one,
// and a change to a carried card in the port. From then on the copy is the port's own.
#[test]
fn nothing_is_written_in_the_original_and_a_carried_card_changed_in_the_port_leaves_it_as_it_was() {
    let o = original("untouched");
    let w = port("bring-untouched");
    let theirs = listing(&o.root);
    let (said, refused) = orc(&w, LOOK, json!({ "original": folder(&o) }));
    assert!(!refused, "{said}");
    let (said, refused) = bring(&w, &o);
    assert!(!refused && said["applied"] == true, "{said}");
    let (said, refused) = bring(&w, &o);
    assert!(refused, "{said}");
    assert_eq!(listing(&o.root), theirs);

    let (said, refused) = orc(&w, "change_card", json!({ "card": "/physics.md", "steps": [{ "op": "add_line", "section": "Behaviours", "new": "Moves two bodies at once." }], "users_words": "add that" }));
    assert!(!refused && said["applied"] == true, "{said}");
    assert!(map_text(&w, "physics.md").contains("- Moves two bodies at once."));
    assert_eq!(listing(&o.root), theirs, "the original is as it was");
}

// C1: where the original has no map, nothing is written, and the user is told to run COPE in the original first.
#[test]
fn an_original_with_no_map_is_refused_and_nothing_is_written() {
    let o = original("no-map");
    fs::remove_dir_all(o.root.join(".cope")).unwrap();
    let w = port("bring-no-map");
    let (before, theirs) = (port_files(&w), listing(&o.root));
    let (said, refused) = bring(&w, &o);
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap().contains("run COPE in"), "{said}");
    assert_eq!(port_files(&w), before);
    assert_eq!(listing(&o.root), theirs);
}

// The original's name is the mark on every carried card, so it must be one line, as the copying step asks of a
// project's name (from ticket 42's review).
#[test]
fn an_original_whose_name_is_not_one_line_cannot_be_carried() {
    let o = original_with("two-lines", "Engine\\nstatus: stable", STORY);
    let w = port("bring-two-lines");
    let no = cope_gate::bringin::bring(&o.root, &o.root.join("cards"), &w.project.join("map"));
    assert!(no.as_ref().is_err_and(|why| why.contains("one line")), "{no:?}");
}
