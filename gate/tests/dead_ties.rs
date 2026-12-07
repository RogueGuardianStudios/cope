//! One act of the Orc's removes every tie to a part that is not there, on the user's word: spec 08, "The second pass
//! of fixes", F2, the act, at the seam "The Orc's tools".
//!
//! Each test is on a made-up project whose map the Gate checks itself. The act is asked through the Orc's tool, as
//! the Orc asks it, and what is read is the reply, every card of the map byte for byte, and the record's entries.
//! The record's count of bytes read is the process's, so the tests here take turns.

mod common;
use common::book::{call, put, recorded, tools};
use common::world::{world_with, World};
use cope_gate::bindings::{self, DEAD_TIES_LISTED, DEAD_TIES_REMOVED};
use cope_gate::ledger;
use cope_gate::names::kinds;
use cope_gate::ontology;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n";
const INPUT: &str = "---\ntype: Node\ntitle: \"Input\"\ndescription: \"Reads keys.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nTurns key presses into requests.\n";
/// The one other fault of the map: a story that says it walks a part that is not there.
const LOST: &str = "---\ntype: Story\ntitle: \"A lost story\"\ndescription: \"Walks nothing.\"\nowned_by: /nowhere.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nWalk nothing.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Player | Waits |\n";
fn tie(title: &str, part: &str, files: &[&str]) -> String {
    format!("---\ntype: Binding\ntitle: \"{title}, in the code\"\ndescription: \"The files that realise {title}.\"\nnode: {part}\nfiles: [{}]\nstate: unverified\nstatus: draft\n---\n\n# Files\n\n{}\n", files.join(", "), files.iter().map(|f| format!("- `{f}`")).collect::<Vec<_>>().join("\n"))
}
const NOTES: &str = "---\ntype: Spec\ntitle: \"Notes\"\ndescription: \"Notes on the ties.\"\nstatus: draft\n---\n\n# Problem\n\nSee [the ghost's files](/bindings/ghost.md).\n";

fn ghost() -> String {
    tie("Ghost", "/ghost.md", &["ghost.py", "shared.py"])
}
fn phantom() -> String {
    tie("Phantom", "/phantom.md", &["phantom.py"])
}
fn live() -> String {
    tie("Input", "/input.md", &["input.py", "shared.py"])
}

/// The game: one live tie, two dead ones (one file on both the live tie and a dead one), and the other fault.
fn game_with(name: &str, change: Value, ties: &[(&str, String)], more: &[(&str, &str)]) -> World {
    let mut settings = json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] });
    for (k, v) in change.as_object().into_iter().flatten() {
        settings[k] = v.clone();
    }
    let w = world_with(name, settings);
    let map = w.project.join("map");
    for (at, text) in [("project.md", PROJECT), ("input.md", INPUT), ("stories/lost.md", LOST)].iter().chain(more) {
        put(&map.join(at), text);
    }
    for (at, text) in ties {
        put(&map.join(at), text);
    }
    for f in ["ghost.py", "phantom.py", "input.py", "shared.py"] {
        fs::write(w.project.join(f), "x").unwrap();
    }
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    w
}

fn game(name: &str) -> World {
    game_with(name, json!({}), &[("bindings/ghost.md", ghost()), ("bindings/phantom.md", phantom()), ("bindings/input.md", live())], &[])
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

fn map_of(w: &World) -> PathBuf {
    w.project.join("map")
}

/// The act asked without the user's words.
fn listed(w: &World) -> Value {
    let (reply, refused) = call(w, "remove_dead_ties", &json!({}));
    assert!(!refused, "the list is answered, and not refused: {reply}");
    reply
}

/// The act asked with the user's words, and the number given as `shown` where there is one.
fn removal(w: &World, shown: Option<u64>) -> (Value, bool) {
    let mut args = json!({ "users_words": "yes, take them all off" });
    if let Some(n) = shown {
        args["shown"] = json!(n);
    }
    call(w, "remove_dead_ties", &args)
}

fn cards_listed(reply: &Value) -> Vec<(String, Vec<String>)> {
    reply["dead_ties"].as_array().unwrap_or_else(|| panic!("the list: {reply}")).iter().map(|t| (t["card"].as_str().unwrap().to_string(), t["files"].as_array().unwrap().iter().map(|f| f.as_str().unwrap().to_string()).collect())).collect()
}

fn the_two() -> Vec<(String, Vec<String>)> {
    vec![("/bindings/ghost.md".into(), vec!["ghost.py".into(), "shared.py".into()]), ("/bindings/phantom.md".into(), vec!["phantom.py".into()])]
}

fn problems(w: &World) -> Vec<String> {
    ontology::check(&map_of(w)).problems
}

fn lost_only(w: &World) -> bool {
    let p = problems(w);
    p.len() == 1 && p[0].contains("/nowhere.md")
}

#[test]
fn the_tool_is_listed_and_takes_the_words_and_the_number_shown() {
    let _t = turn();
    let w = game("dead-ties-listed-tool");
    let listing = tools(&w);
    let tool = listing.iter().find(|t| t["name"] == "remove_dead_ties").expect("the list holds remove_dead_ties");
    for argument in ["users_words", "shown"] {
        assert!(tool["inputSchema"]["properties"][argument].is_object(), "{tool}");
    }
    assert_eq!(tool["inputSchema"]["required"], json!([]), "the user's words are left out for the list: {tool}");
}

// "one file re-tied with tie_files leaves its dead card in place"
#[test]
fn a_file_re_tied_with_tie_files_leaves_its_dead_card_in_place() {
    let _t = turn();
    let w = game("dead-ties-retied");
    assert!(lost_only(&w) == false, "the map starts with the dead ties as faults");
    let (said, refused) = call(&w, "tie_files", &json!({ "part": "/input.md", "files": ["ghost.py"], "users_words": "ghost.py is Input" }));
    assert!(!refused && said["tied"] == true, "{said}");
    let ghost = fs::read_to_string(map_of(&w).join("bindings").join("ghost.md")).expect("the dead card is still there");
    assert!(ghost.contains("node: /ghost.md\nfiles: [shared.py]\n"), "{ghost}");
    assert_eq!(ontology::dead_ties(&map_of(&w)).len(), 2);
}

// "asked without words, both dead cards and their files are listed with a `shown` number and nothing is removed"
#[test]
fn asked_without_words_it_lists_both_dead_cards_with_their_files_and_removes_nothing() {
    let _t = turn();
    let w = game("dead-ties-list");
    let before = every_card(&w);
    let reply = listed(&w);
    assert_eq!(reply["removed"], false, "{reply}");
    assert_eq!(cards_listed(&reply), the_two(), "{reply}");
    assert_eq!(reply["dead_ties"][0]["part"], "/ghost.md", "{reply}");
    assert_eq!(reply["count"], 2);
    assert_eq!(every_card(&w), before, "no card is changed");
    // The list is on the record, under the number that came back with it.
    let n = reply["shown"].as_u64().expect("a number");
    let entry = w.entries().into_iter().find(|e| e["n"].as_u64() == Some(n)).expect("the entry is on the record");
    assert_eq!(entry["kind"], DEAD_TIES_LISTED);
    assert_eq!(entry["body"]["ties"], reply["dead_ties"]);
    // Asked again, it is a list of its own, under its own number.
    assert_ne!(listed(&w)["shown"].as_u64(), Some(n));
}

// "with words and no `shown`, and with words and a `shown` that names an entry that is not such a list, nothing is
// removed and the list comes back under a new number"
#[test]
fn with_words_and_no_shown_or_a_shown_that_is_no_such_list_nothing_is_removed_and_the_list_comes_back() {
    let _t = turn();
    let w = game("dead-ties-no-shown");
    let before = every_card(&w);
    let (reply, refused) = removal(&w, None);
    assert!(!refused, "{reply}");
    assert_eq!(reply["removed"], false, "{reply}");
    assert!(reply["why"].as_str().unwrap().contains("names no list that was shown"), "{reply}");
    assert_eq!(cards_listed(&reply), the_two());
    let first = reply["shown"].as_u64().unwrap();
    assert_eq!(every_card(&w), before);
    // An entry that is not a list of dead ties: the try of removing a part, whose number it came back with.
    let (tried, _) = call(&w, "remove_part", &json!({ "part": "/input.md" }));
    let other = tried["shown"].as_u64().unwrap();
    for wrong in [other, 99_999] {
        let (reply, refused) = removal(&w, Some(wrong));
        assert!(!refused, "{reply}");
        assert_eq!(reply["removed"], false, "{reply}");
        assert!(reply["why"].as_str().unwrap().contains(&format!("{wrong} is not the number of a list of dead ties")), "{reply}");
        assert_eq!(cards_listed(&reply), the_two());
        assert!(reply["shown"].as_u64().unwrap() > first, "under a new number: {reply}");
        assert_eq!(every_card(&w), before, "nothing is removed");
    }
    assert!(recorded(&w, DEAD_TIES_REMOVED).is_empty());
}

// "with words and the `shown` of a list made before a further file was re-tied, so that what would go has changed,
// nothing is removed"
#[test]
fn a_list_made_before_what_would_go_changed_does_not_remove_anything() {
    let _t = turn();
    let w = game("dead-ties-changed");
    let old = listed(&w)["shown"].as_u64().unwrap();
    let (said, _) = call(&w, "tie_files", &json!({ "part": "/input.md", "files": ["ghost.py"], "users_words": "ghost.py is Input" }));
    assert_eq!(said["tied"], true, "{said}");
    let before = every_card(&w);
    let (reply, refused) = removal(&w, Some(old));
    assert!(!refused, "{reply}");
    assert_eq!(reply["removed"], false, "{reply}");
    assert!(reply["why"].as_str().unwrap().contains("what would go has changed"), "{reply}");
    assert_eq!(cards_listed(&reply), vec![("/bindings/ghost.md".to_string(), vec!["shared.py".to_string()]), ("/bindings/phantom.md".to_string(), vec!["phantom.py".to_string()])]);
    assert!(reply["shown"].as_u64().unwrap() > old);
    assert_eq!(every_card(&w), before);
    // The new list is the one that removes.
    let (done, _) = removal(&w, reply["shown"].as_u64());
    assert_eq!(done["removed"], true, "{done}");
}

// "asked with words and the right `shown`, both cards are gone, the remaining files are tied to no part, the other
// fault is still there and there is no new one, and the record holds the words, the `shown` and the cards with their
// files"
#[test]
fn with_words_and_the_right_shown_both_dead_cards_go_and_nothing_else_does() {
    let _t = turn();
    let w = game("dead-ties-removed");
    let before = every_card(&w);
    let shown = listed(&w)["shown"].as_u64().unwrap();
    let (reply, refused) = removal(&w, Some(shown));
    assert!(!refused, "{reply}");
    assert_eq!(reply["removed"], true, "{reply}");
    assert_eq!(reply["applied"], true, "{reply}");
    let map = map_of(&w);
    assert!(!map.join("bindings/ghost.md").exists() && !map.join("bindings/phantom.md").exists());
    // Only those two went: every other card is as it was, byte for byte, and the live tie among them.
    let mut kept = before.clone();
    kept.remove("bindings/ghost.md");
    kept.remove("bindings/phantom.md");
    assert_eq!(every_card(&w), kept);
    let files: Vec<String> = ["ghost.py", "phantom.py", "input.py", "shared.py"].iter().map(|f| f.to_string()).collect();
    assert_eq!(bindings::tied_to_none(&map, &files), ["ghost.py", "phantom.py"]);
    assert!(lost_only(&w), "the other fault is there and no new one: {:?}", problems(&w));
    let record = recorded(&w, DEAD_TIES_REMOVED);
    assert_eq!(record.len(), 1, "{record:?}");
    assert_eq!(record[0]["users_words"], "yes, take them all off");
    assert_eq!(record[0]["shown"], shown);
    assert_eq!(record[0]["ties"], json!([{ "card": "/bindings/ghost.md", "part": "/ghost.md", "files": ["ghost.py", "shared.py"] }, { "card": "/bindings/phantom.md", "part": "/phantom.md", "files": ["phantom.py"] }]));
}

// "on a map where removing a dead tie card would add a fault it did not have (another card that links to that card),
// with words and the right `shown`, nothing is removed and the answer names the fault"
#[test]
fn a_removal_that_would_add_a_fault_removes_nothing_and_names_the_fault() {
    let _t = turn();
    let python = found("python");
    let checks = std::env::temp_dir().join(format!("cope-dead-ties-checks-{}", std::process::id()));
    let _ = fs::remove_dir_all(&checks);
    put(&checks.join("links.py"), "import os, re, sys\nb = sys.argv[1]\nbad = []\nfor d, _, fs in os.walk(b):\n    for f in fs:\n        if f.endswith('.md'):\n            t = open(os.path.join(d, f), encoding='utf-8').read()\n            for m in re.findall(r'\\]\\((/[^)#]*\\.md)\\)', t):\n                if not os.path.exists(os.path.join(b, m.lstrip('/'))):\n                    bad.append(f + ' links to ' + m + ', which is not there')\nfor x in bad:\n    print(x)\nsys.exit(1 if bad else 0)\n");
    let tool = json!([{ "name": "links", "program": python, "args": [checks.join("links.py").to_string_lossy(), "{bundle}"] }]);
    let w = game_with("dead-ties-new-fault", json!({ "map_checks": tool }), &[("bindings/ghost.md", ghost()), ("bindings/phantom.md", phantom()), ("bindings/input.md", live())], &[("specs/notes.md", NOTES)]);
    let before = every_card(&w);
    let shown = listed(&w)["shown"].as_u64().unwrap();
    let (reply, refused) = removal(&w, Some(shown));
    assert!(!refused, "{reply}");
    assert_eq!(reply["removed"], false, "{reply}");
    assert_eq!(reply["applied"], false, "{reply}");
    let adds = reply["would_add"].as_array().unwrap_or_else(|| panic!("the answer names the fault: {reply}"));
    assert_eq!(adds.len(), 1, "{reply}");
    assert_eq!(adds[0]["tool"], "links");
    assert!(adds[0]["said"][0].as_str().unwrap().contains("notes.md links to /bindings/ghost.md"), "{reply}");
    assert_eq!(every_card(&w), before, "nothing is removed");
    assert!(recorded(&w, DEAD_TIES_REMOVED).is_empty());
    let _ = fs::remove_dir_all(&checks);
}

// "with no words, and on a map with no dead tie, nothing is removed"; "a live part's tie is never touched"
#[test]
fn with_no_words_or_no_dead_tie_nothing_is_removed_and_a_live_tie_is_never_touched() {
    let _t = turn();
    let w = game_with("dead-ties-none", json!({}), &[("bindings/input.md", live())], &[]);
    let before = every_card(&w);
    let reply = listed(&w);
    assert_eq!(reply["removed"], false);
    assert_eq!(reply["dead_ties"], json!([]), "{reply}");
    assert_eq!(every_card(&w), before);
    // With the words, and the number of that list: there is nothing to remove, and nothing is.
    let (reply, refused) = removal(&w, reply["shown"].as_u64());
    assert!(!refused, "{reply}");
    assert_eq!(reply["removed"], false, "{reply}");
    assert_eq!(every_card(&w), before, "the live part's tie is untouched");
    assert!(recorded(&w, DEAD_TIES_REMOVED).is_empty());
    // And where there are dead ties as well, without the words the live one and the dead ones stay as they are.
    let w = game("dead-ties-none-words");
    let before = every_card(&w);
    let reply = listed(&w);
    assert!(cards_listed(&reply).iter().all(|(card, _)| card != "/bindings/input.md"), "a live tie is not listed: {reply}");
    assert_eq!(every_card(&w), before);
    let (reply, _) = call(&w, "remove_dead_ties", &json!({ "users_words": "   ", "shown": reply["shown"] }));
    assert_eq!(reply["removed"], false, "words with nothing in them are no words: {reply}");
    assert_eq!(every_card(&w), before);
}

// "The list shown is found on the record through the Ledger's query by number, and the record is not read whole."
#[test]
fn the_list_shown_is_found_by_its_number_and_the_record_is_not_read_whole() {
    let _t = turn();
    let w = game("dead-ties-reads");
    let shown = listed(&w)["shown"].as_u64().unwrap();
    // The record is made large: a whole reading of it would read this.
    cope_gate::gate::lock(&w.shared).ledger.add("padding", kinds::HANDLED, json!({ "event": "x".repeat(400_000) })).unwrap();
    ledger::reset_read_count();
    let (reply, refused) = removal(&w, Some(shown));
    assert!(!refused && reply["removed"] == true, "{reply}");
    assert!(ledger::bytes_read() < 200_000, "the record was read whole: {} bytes", ledger::bytes_read());
}

/// The first program `where.exe` finds by a name that ends cleanly when run.
fn found(name: &str) -> String {
    let out = Command::new("where.exe").arg(name).output().unwrap_or_else(|e| panic!("where.exe could not be run to find {name}: {e}"));
    let all = String::from_utf8_lossy(&out.stdout).to_string();
    all.lines().map(str::trim).filter(|at| !at.is_empty()).find(|at| Command::new(at).arg("--version").output().is_ok_and(|ran| ran.status.success()))
        .map(String::from).unwrap_or_else(|| panic!("no {name} that runs cleanly was found among: {all:?}. This test needs one, and does not pass without it"))
}
