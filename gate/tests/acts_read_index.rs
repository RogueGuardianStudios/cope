//! The Orc's other acts read the record through the index (spec 08, R6).
//!
//! Each act is done twice on a made-up project: once on a record whose first entry is small, and once on a record
//! whose first entry is a large one that none of the acts asks for. What the act gives is the same, and the bytes of the
//! record it reads are fewer than that entry holds. The count of bytes read is the Gate's own, shared by the whole
//! process, so the tests take turns.

mod common;
use common::book::{call, put};
use common::world::*;
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::ledger;
use cope_gate::names::{self, kinds, senders};
use cope_gate::retro;
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

const WORDS: &str = "yes, do it like that";

/// What one run of an act came to: what it gave, the bytes of the record it read, and the size of the line of the
/// large entry (or of the small one it stands in for).
struct Run {
    gave: Value,
    read: u64,
    pad: u64,
}

/// The record's first entry: a large one, many texts each under the limit for a side file, or a small one.
fn pad(w: &World, big: bool) -> u64 {
    let lines: Vec<String> = if big { (0..1500).map(|i| format!("{i}-{}", "x".repeat(1000))).collect() } else { vec!["x".into()] };
    let mut g = lock(&w.shared);
    let n = g.ledger.add("pad", kinds::RESULT, json!({ "lines": lines })).unwrap();
    assert_eq!(n, 1, "the pad is the first entry");
    ledger::read_index(&g.ledger.dir).iter().find(|e| e.n == 1).unwrap().len
}

/// The act done on both records. It gives the same, and on the large one reads fewer bytes than the large entry holds.
fn same_and_smaller(act: fn(bool) -> Run) {
    let _t = turn();
    let plain = act(false);
    let padded = act(true);
    assert_eq!(padded.gave, plain.gave, "what the act gives does not depend on an entry it does not ask for");
    assert!(padded.pad > 1_000_000, "the entry is large: {}", padded.pad);
    assert!(padded.read < padded.pad, "the act read {} bytes of a record whose large entry holds {}", padded.read, padded.pad);
}

fn spec_on_the_map(w: &World) {
    put(&w.project.join("map").join("spec.md"), "---\ntype: Spec\n---\n\n# Problem\n");
}

fn cut(title: &str) -> Value {
    json!({ "title": title, "delivers": format!("what {title} delivers"), "paths": ["src/**"], "checks": [{ "program": HOST, "args": [] }], "blocked_by": [], "nodes": ["/gate/desk.md"] })
}

fn slicer_reports(w: &World, slicer: &str, tickets: Value) {
    let limits = Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] };
    let s = Session { report: Some(json!({ "outcome": "cut", "tickets": tickets })), closed: true, ..Session::new(slicer, "slicer", limits) };
    lock(&w.shared).sessions.insert(format!("secret-{slicer}"), s);
}

fn ask(w: &World, tool: &str, args: Value) -> Value {
    let (said, refused) = call(w, tool, &args);
    assert!(!refused, "{tool}: {said}");
    said
}

// plan.rs: the task of the session whose spec is kept, the plans proposed (by who cut them, and by number).
#[test]
fn proposing_a_plan() {
    fn act(big: bool) -> Run {
        let w = world_with("acts-plan", json!({ "cards": "map" }));
        let pad = pad(&w, big);
        spec_on_the_map(&w);
        slicer_reports(&w, "slicer-1", json!([cut("A"), cut("B")]));
        ledger::reset_read_count();
        let proposed = cope_gate::plan::propose(&w.shared, "slicer-1", "/spec.md").unwrap();
        let again = cope_gate::plan::propose(&w.shared, "slicer-1", "/spec.md").unwrap_err();
        let approved = cope_gate::plan::approve(&w.shared, proposed["plan"].as_u64().unwrap()).unwrap();
        let none = cope_gate::plan::approve(&w.shared, 999).unwrap_err();
        let read = ledger::bytes_read();
        assert_eq!(proposed["proposed"], true, "{proposed}");
        assert!(again.contains("already written"), "{again}");
        assert!(none.contains("no plan 999"), "{none}");
        Run { gave: json!([proposed, again, approved, none]), read, pad }
    }
    same_and_smaller(act);
}

// plan.rs: keeping a spec reads the task of the session that wrote it.
#[test]
fn keeping_a_spec() {
    fn act(big: bool) -> Run {
        let w = world_with("acts-spec", json!({ "cards": "map" }));
        let pad = pad(&w, big);
        let task = lock(&w.shared).ledger.add("mapper-1", kinds::TASK, json!({ "pointers": ["/gate/desk.md", "/gate/ledger.md"], "role": { "name": "mapper" } })).unwrap();
        assert_eq!(task, 2);
        let limits = Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] };
        let spec = json!({ "problem": "P", "solution": "S", "behaviours": ["B"], "seams": ["S"], "out_of_scope": [], "notes": [] });
        let s = Session { report: Some(json!({ "outcome": "ready", "spec": spec })), closed: true, ..Session::new("mapper-1", "mapper", limits) };
        lock(&w.shared).sessions.insert("secret-mapper-1".into(), s);
        ledger::reset_read_count();
        let said = cope_gate::plan::keep_spec(&w.shared, "mapper-1", "/gate/specs/09-x.md", "A spec", WORDS);
        let read = ledger::bytes_read();
        let card = std::fs::read_to_string(w.project.join("map").join("gate").join("specs").join("09-x.md")).ok();
        let card = card.map(|c| c.lines().filter(|l| !l.starts_with("verified:") && !l.starts_with("generated:")).collect::<Vec<_>>().join("\n"));
        Run { gave: json!({ "said": match said { Ok(v) => v, Err(e) => json!(e.chars().take(300).collect::<String>()) }, "card": card }), read, pad }
    }
    same_and_smaller(act);
}

// retro.rs: keeping a Retro's proposals (evidence by number, what is withheld), and the list of what is kept.
#[test]
fn a_retros_keeping_of_proposals() {
    fn act(big: bool) -> Run {
        let w = world_with("acts-retro", json!({}));
        let pad = pad(&w, big);
        let evidence = lock(&w.shared).ledger.add("s1", kinds::HANDLED, json!({ "event": 1 })).unwrap();
        let proposal = json!({ "name": "one-more-retro-round", "kind": "setting", "about": "retro_rounds", "change": "2", "because": "A Retro was asked again and had no round left.", "true_of": "this project", "evidence": [evidence, 999_999] });
        let ok = json!({ "name": "round-again", "kind": "setting", "about": "retro_rounds", "change": "3", "because": "Again.", "true_of": "this project", "evidence": [evidence] });
        let limits = Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] };
        let s = Session { report: Some(json!({ "outcome": "proposed", "proposals": [proposal, ok], "not_understood": [] })), closed: true, ..Session::new("retro-1", "retro", limits) };
        lock(&w.shared).sessions.insert("secret-retro-1".into(), s);
        ledger::reset_read_count();
        let kept = retro::keep(&w.shared, "retro-1", "step-1");
        let mut list = retro::list(&w.shared);
        let read = ledger::bytes_read();
        for p in list["proposals"].as_array_mut().unwrap() {
            p.as_object_mut().unwrap().remove("seen");
        }
        let (kept, refused) = match kept {
            Ok(v) => (v, false),
            Err(v) => (v, true),
        };
        assert!(refused, "the proposal whose evidence is not in the record is not kept: {kept}");
        assert_eq!(kept["kept"], json!(["round-again"]), "{kept}");
        assert_eq!(list["proposals"].as_array().unwrap().len(), 1, "{list}");
        assert!(list["proposals"][0]["evidence_said"][0]["said"].as_str().unwrap().contains("event"), "{list}");
        Run { gave: json!({ "kept": kept, "list": list }), read, pad }
    }
    same_and_smaller(act);
}

// reword.rs: the ticket's words are changed only if no Runner is being started on it, which the record says.
#[test]
fn changing_a_tickets_words() {
    fn act(big: bool) -> Run {
        let w = world_with("acts-words", json!({ "cards": "map" }));
        let pad = pad(&w, big);
        spec_on_the_map(&w);
        slicer_reports(&w, "slicer-1", json!([cut("A")]));
        cope_gate::plan::propose(&w.shared, "slicer-1", "/spec.md").unwrap();
        let name = w.store.list().unwrap()[0]["name"].as_str().unwrap().to_string();
        // A Runner being asked for on it, in the record: the words are not changed.
        let asked = lock(&w.shared).ledger.add(senders::GATE, kinds::RUNNER_ASKED_FOR, json!({ "ticket": name, "role": "builder" })).unwrap();
        ledger::reset_read_count();
        let (held, was_refused) = call(&w, "change_ticket", &json!({ "ticket": name, "title": "A, again", "users_words": WORDS }));
        let mut read = ledger::bytes_read();
        assert!(was_refused && held["why"].as_str().unwrap().contains(&format!("being started on {name}, asked for in the record's entry {asked}")), "{held}");
        // The start failed: the words are changed.
        lock(&w.shared).ledger.add(senders::GATE, kinds::RUNNER_NOT_STARTED, json!({ "asked": [asked], "why": "made up" })).unwrap();
        ledger::reset_read_count();
        let changed = ask(&w, "change_ticket", json!({ "ticket": name, "title": "A, again", "users_words": WORDS }));
        read += ledger::bytes_read();
        assert_eq!(w.store.get(&name).unwrap()["title"], "A, again");
        Run { gave: json!({ "held": held, "changed": changed }), read, pad }
    }
    same_and_smaller(act);
}

// work.rs: the work is named by how many have been started.
#[test]
fn starting_work() {
    fn act(big: bool) -> Run {
        let books = common::book::books("acts-work");
        let w = common::book::world_beside(&books, "acts-work", json!({}));
        let pad = pad(&w, big);
        common::book::card(&w, "/parts/a.md", "A", "The first part.", "# Purpose\n\nTo be first.");
        let args = json!({ "playbook": common::book::NAME, "about": "a subject", "must_be_settled": "what", "cards": ["/parts/a.md"] });
        ledger::reset_read_count();
        let first = ask(&w, "start_work", args.clone());
        let second = ask(&w, "start_work", args);
        let read = ledger::bytes_read();
        assert_eq!((first["work"].as_str(), second["work"].as_str()), (Some("work-1"), Some("work-2")), "{first} {second}");
        Run { gave: json!([first, second]), read, pad }
    }
    same_and_smaller(act);
}

// settings.rs: turning the Internet off stops the open sessions that were given the program's own tools.
#[test]
fn writing_the_internet_setting_off() {
    fn act(big: bool) -> Run {
        let w = world_with("acts-internet", json!({ names::INTERNET: true }));
        let held = lock(&w.shared).settings.clone();
        std::fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
        let pad = pad(&w, big);
        // A session still at work that was given a tool of the program's own, as the record holds its task.
        let limits = Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] };
        lock(&w.shared).sessions.insert("secret-web-1".into(), Session::new("web-1", "researcher", limits));
        lock(&w.shared).ledger.add("web-1", kinds::TASK, json!({ "role": { "name": "researcher" }, "program_tools": ["WebSearch"] })).unwrap();
        ledger::reset_read_count();
        let said = ask(&w, "write_setting", json!({ "setting": names::INTERNET, "value": false, "users_words": WORDS }));
        let read = ledger::bytes_read();
        assert_eq!(said["stopped"], json!(["web-1"]), "{said}");
        Run { gave: said, read, pad }
    }
    same_and_smaller(act);
}

// withdraw.rs: a withdrawal goes only on the list the user was shown, which is read by its number.
#[test]
fn a_withdrawal_with_its_shown_list() {
    fn act(big: bool) -> Run {
        let w = world_with("acts-withdraw", json!({ "cards": "map" }));
        let pad = pad(&w, big);
        spec_on_the_map(&w);
        slicer_reports(&w, "slicer-1", json!([cut("A"), cut("B")]));
        let plan = cope_gate::plan::propose(&w.shared, "slicer-1", "/spec.md").unwrap()["plan"].as_u64().unwrap();
        let shown = ask(&w, "withdraw", json!({ "plan": plan }));
        assert_eq!(shown["withdrawn"], false, "{shown}");
        ledger::reset_read_count();
        let said = ask(&w, "withdraw", json!({ "plan": plan, "users_words": WORDS, "shown": shown["shown"] }));
        let read = ledger::bytes_read();
        assert_eq!(said["withdrawn"], true, "{said}");
        Run { gave: json!([shown, said]), read, pad }
    }
    same_and_smaller(act);
}

const PROJECT: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n";
const POUCH: &str = "---\ntype: Node\ntitle: \"Pouch\"\ndescription: \"Holds coins.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds the player's coins.\n";
const INVENTORY: &str = "---\ntype: Node\ntitle: \"Inventory\"\ndescription: \"Holds items.\"\npart_of: /project.md\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nHolds what the player carries.\n";

// parts.rs: a part goes only on the try the user was shown, which is read by its number.
#[test]
fn removing_a_part_with_its_shown_try() {
    fn act(big: bool) -> Run {
        let w = world_with("acts-part", json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
        let pad = pad(&w, big);
        for (at, text) in [("project.md", PROJECT), ("pouch.md", POUCH), ("inventory.md", INVENTORY)] {
            put(&w.project.join("map").join(at), text);
        }
        let shown = ask(&w, "remove_part", json!({ "part": "/pouch.md" }));
        assert_eq!(shown["removed"], false, "{shown}");
        ledger::reset_read_count();
        let said = ask(&w, "remove_part", json!({ "part": "/pouch.md", "users_words": WORDS, "shown": shown["shown"] }));
        let read = ledger::bytes_read();
        assert_eq!(said["removed"], true, "{said}");
        assert!(!w.project.join("map").join("pouch.md").exists());
        Run { gave: json!([shown, said]), read, pad }
    }
    same_and_smaller(act);
}
