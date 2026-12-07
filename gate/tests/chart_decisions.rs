//! The open chart is read whole, with its open decisions, and holds on a Gate started again: spec 05, the rest of
//! the chart's behaviour 7, and the part of behaviours 7 and 10 that must hold on a second Gate.
//!
//! Each test drives a Gate by a script, one call of the Orc's tools at a time, on a made-up project whose map
//! holds one card for the whole project, which the Gate checks itself, and whose tickets are kept in memory.
//! Nothing here reaches inside the Gate: what is read is the reply, the card on the map, the record, the Gate's
//! list of tools, the Orc's instructions and the binding card. No card of the map gives these as behaviours with
//! a name, so no marker says which behaviour a test shows.

mod common;
use common::book::{call, put, tools};
use common::world::{world_with, World};
use cope_gate::gate::{lock, Gate, Shared};
use cope_gate::ledger::Ledger;
use cope_gate::tracker::{InMemory, Tickets};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

// The names this plan fixes, each written once.
const READ_CHART: &str = "read_chart";
const MAKE_CHART: &str = "make_chart";
const WRITE_TICKET: &str = "write_decision_ticket";
const OPEN_TICKETS: &str = "open_decision_tickets";
const TAKE_UP: &str = "take_up_decision_ticket";
const CLOSE_TICKET: &str = "close_decision_ticket";
const WHERE_AM_I: &str = "where_am_i";
const CHART_CARD: &str = "/charts/chart-1.md";

const NAME: &str = "The \"first\" chart: a (try) | one";
/// The destination `gate/tests/chart_made.rs` uses: a line ended `\r\n`, an empty line, a line with spaces before
/// a hash, and a line starting `generated:`.
const DESTINATION: &str = "Ship the editor: \"quoted\" | bar  two spaces é.\r\n\r\nNot the player:\n  # not a heading\ngenerated: by hand";
const WORDS: &str = "yes, that is where it is heading";

const NO_CHART: &str = "no chart is open";
const MADE_TO_FAIL: &str = "the store was made to fail on purpose";
const READ_CHART_DOES: &str = "Read the chart that is open, whole: its destination, the lines under each of its parts, and its open decisions, which are the open decision tickets that belong to it, each with how it stands. Open decisions are not written on the chart. With no chart open it is refused.";
/// The sentence of the Orc's instructions the new one stands straight after, and the new one.
const STANDS_AFTER: &str = "and marks each open decision ticket that belongs to it.";
const SENTENCE: &str = "Call `read_chart` to read the open chart whole: its destination, its lines, and its open decisions, each as one that can be taken now, waiting or taken up.";
const BOUND_FILE: &str = "gate/tests/chart_decisions.rs";
const BOUND_LINE: &str = "- `gate/tests/chart_decisions.rs`: The open chart read whole through the Orc's tools, with exactly its own open decision tickets and how each stands, and the same on a second Gate started over the same project and ticket store.";

const PROJECT_CARD: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n";

/// A made-up project: one card for the whole of it, checked by the Gate itself.
fn project(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    put(&w.project.join("map").join("project.md"), PROJECT_CARD);
    w
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// The bytes of the chart's card, as the file holds them.
fn bytes(w: &World) -> Vec<u8> {
    fs::read(w.project.join("map").join(CHART_CARD.trim_start_matches('/'))).unwrap()
}

fn make(w: &World) {
    let (reply, refused) = call(w, MAKE_CHART, &json!({ "name": NAME, "destination": DESTINATION, "users_words": WORDS }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
}

/// Write a decision ticket, for the chart or for none, waiting on what is given. Returns its id.
fn ticket(w: &World, name: &str, for_chart: bool, waits_on: &[&str]) -> String {
    let mut args = json!({ "name": name, "question": format!("What about {name}?"), "cards": ["/project.md"], "waits_on": waits_on, "users_words": "yes, ask that" });
    if for_chart {
        args["for_chart"] = json!(true);
    }
    let (reply, refused) = call(w, WRITE_TICKET, &args);
    assert!(!refused, "{reply}");
    assert_eq!(reply["written"], true, "{reply}");
    reply["decision_ticket"]["id"].as_str().unwrap().to_string()
}

fn read_chart(w: &World) -> Value {
    let (reply, refused) = call(w, READ_CHART, &json!({}));
    assert!(!refused, "{reply}");
    reply
}

fn open_tickets(w: &World) -> Vec<Value> {
    let (reply, refused) = call(w, OPEN_TICKETS, &json!({}));
    assert!(!refused, "{reply}");
    reply["open"].as_array().cloned().unwrap()
}

fn where_am_i(w: &World) -> Value {
    let (reply, refused) = call(w, WHERE_AM_I, &json!({}));
    assert!(!refused, "{reply}");
    reply
}

/// The ids of the five tickets the first test writes.
struct Five {
    a: String,
    b: String,
    c: String,
    d: String,
    e: String,
}

/// The steps of the first test: the chart is made; for it A is written, B waiting on A, C which is then taken
/// up, and D which is then closed; E is written for no chart.
fn steps(w: &World) -> Five {
    make(w);
    let a = ticket(w, "Which store", true, &[]);
    let b = ticket(w, "Which language", true, &[&a]);
    let c = ticket(w, "How wide", true, &[]);
    let (took, refused) = call(w, TAKE_UP, &json!({ "ticket": c }));
    assert!(!refused, "{took}");
    let d = ticket(w, "Do we need tickets", true, &[]);
    let (closed, refused) = call(w, CLOSE_TICKET, &json!({ "ticket": d, "answer": "yes, we do" }));
    assert!(!refused, "{closed}");
    assert_eq!(closed["chart_line"]["written"], true, "{closed}");
    let e = ticket(w, "Which colour", false, &[]);
    Five { a, b, c, d, e }
}

/// What `read_chart` gives after those steps, whole.
fn expected(ids: &Five) -> Value {
    json!({
        "card": CHART_CARD,
        "name": NAME,
        "destination": DESTINATION,
        "decisions_so_far": ["Do we need tickets: yes, we do"],
        "not_yet_specified": [],
        "out_of_scope": [],
        "finished": false,
        "open_decisions": [
            { "id": ids.a, "name": "Which store", "standing": "can be taken now", "still_waits_on": [] },
            { "id": ids.b, "name": "Which language", "standing": "waiting", "still_waits_on": [{ "id": ids.a, "name": "Which store" }] },
            { "id": ids.c, "name": "How wide", "standing": "taken up", "still_waits_on": [] },
        ],
    })
}

/// The stand-in with one thing changed: asked for a single ticket, it counts the asking and fails. Everything
/// else is the stand-in's.
struct CountsSingleAskings {
    store: Arc<InMemory>,
    asked: AtomicUsize,
}

impl Tickets for CountsSingleAskings {
    fn list(&self) -> Result<Vec<Value>, String> {
        self.store.list()
    }
    fn create(&self, title: &str, delivers: &str, cope: &Value) -> Result<String, String> {
        self.store.create(title, delivers, cope)
    }
    fn blocks(&self, name: &str, on: &str) -> Result<(), String> {
        self.store.blocks(name, on)
    }
    fn set(&self, name: &str, cope: &Value) -> Result<(), String> {
        self.store.set(name, cope)
    }
    fn approve(&self, names: &[String]) -> Result<(), String> {
        self.store.approve(names)
    }
    fn claim(&self, name: &str) -> Result<(), String> {
        self.store.claim(name)
    }
    fn put_down(&self, name: &str) -> Result<(), String> {
        self.store.put_down(name)
    }
    fn close(&self, name: &str, why: &str) -> Result<(), String> {
        self.store.close(name, why)
    }
    fn close_decision(&self, id: &str, answer: &str) -> Result<(), String> {
        self.store.close_decision(id, answer)
    }
    fn write_decision(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String]) -> Result<String, String> {
        self.store.write_decision(name, question, kind, cards, waits_on)
    }
    fn decisions(&self) -> Result<Vec<Value>, String> {
        self.store.decisions()
    }
    fn get(&self, name: &str) -> Result<Value, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        Err(format!("the store was asked for the one ticket {name}"))
    }
}

#[test]
fn the_charts_open_decisions_are_exactly_its_open_tickets_each_with_how_it_stands() {
    let w = project("chart-decisions-open");
    let ids = steps(&w);
    let (card_before, record_before) = (bytes(&w), w.entries().len());
    let reply = read_chart(&w);
    // Exactly A, B and C, in their order, each with how it stands; D, which is settled, and E, of no chart, are
    // not among them. D's one line stands under the decisions so far, and the other two parts hold no line.
    assert_eq!(reply, expected(&ids), "{reply}");
    let among: Vec<&str> = reply["open_decisions"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(among, [ids.a.as_str(), ids.b.as_str(), ids.c.as_str()]);
    assert!(!among.contains(&ids.d.as_str()) && !among.contains(&ids.e.as_str()), "{among:?}");
    // The destination is the one the chart was made with, byte for byte, after D's line was written.
    assert_eq!(reply["destination"].as_str().unwrap().as_bytes(), DESTINATION.as_bytes());

    // Nothing was written by it: the card is as it was, and the record gained only the call and its result.
    assert_eq!(bytes(&w), card_before);
    let record = w.entries();
    assert_eq!(record.len(), record_before + 2, "{:?}", &record[record_before..]);
    assert_eq!((&record[record_before]["kind"], &record[record_before]["body"]["tool"]), (&json!("call"), &json!(READ_CHART)));
    assert_eq!((&record[record_before + 1]["kind"], &record[record_before + 1]["body"]), (&json!("result"), &reply));

    // The list of open decision tickets still holds E, with no chart, and gives the chart's own in the same order.
    let open = open_tickets(&w);
    let e = open.iter().find(|t| t["id"] == ids.e.as_str()).unwrap_or_else(|| panic!("the list holds E: {open:?}"));
    assert!(e.get("chart").is_none(), "{e}");
    let of_chart: Vec<&str> = open.iter().filter(|t| t["chart"] == CHART_CARD).map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(of_chart, among, "in that list's order");
    assert!(open.iter().all(|t| t["id"] != ids.d.as_str()), "{open:?}");

    // The store is asked only through its two readings of many, and never for one ticket.
    let counting = Arc::new(CountsSingleAskings { store: w.store.clone(), asked: AtomicUsize::new(0) });
    lock(&w.shared).tickets = counting.clone();
    assert_eq!(read_chart(&w), expected(&ids));
    assert_eq!(counting.asked.load(Ordering::SeqCst), 0, "the store was asked for no single ticket");
}

#[test]
fn reading_the_chart_when_none_is_open_is_refused() {
    let w = project("chart-decisions-none");
    let (reply, refused) = call(&w, READ_CHART, &json!({}));
    assert!(refused, "{reply}");
    assert_eq!(reply["refused"], true, "{reply}");
    assert_eq!(reply["why"], NO_CHART, "{reply}");
}

#[test]
fn reading_the_chart_when_the_store_cannot_be_asked_is_refused_in_the_stores_words() {
    let w = project("chart-decisions-store-fails");
    make(&w);
    let id = ticket(&w, "Which store", true, &[]);
    *w.store.fail.lock().unwrap() = Some(MADE_TO_FAIL.to_string());
    let (reply, refused) = call(&w, READ_CHART, &json!({}));
    assert!(refused, "{reply}");
    assert_eq!(reply["refused"], true, "{reply}");
    assert!(reply["why"].as_str().unwrap().contains(MADE_TO_FAIL), "{reply}");
    assert!(reply.get("open_decisions").is_none(), "{reply}");

    *w.store.fail.lock().unwrap() = None;
    let reply = read_chart(&w);
    assert_eq!(reply["open_decisions"], json!([{ "id": id, "name": "Which store", "standing": "can be taken now", "still_waits_on": [] }]), "{reply}");
}

/// A second Gate over a world's project folder and its ticket store, which holds nothing of the first in memory:
/// it is made afresh from the folder, with the first's settings, and reads the record the folder holds.
fn second_gate(first: &World) -> World {
    let settings = lock(&first.shared).settings.clone();
    let mut gate = Gate::new(Ledger::open(&first.project.join(".cope").join("gate")).unwrap(), first.project.clone(), settings);
    gate.tickets = first.store.clone();
    cope_gate::wire(&mut gate);
    let shared: Shared = Arc::new((Mutex::new(gate), Condvar::new()));
    World { shared, store: first.store.clone(), project: first.project.clone() }
}

#[test]
fn a_second_gate_over_the_same_project_and_store_gives_the_same_chart_and_the_same_open_decisions() {
    let first = project("chart-decisions-second-gate");
    let ids = steps(&first);
    let (read_on_first, where_on_first) = (read_chart(&first), where_am_i(&first));
    assert_eq!(read_on_first, expected(&ids));

    let second = second_gate(&first);
    assert!(!Arc::ptr_eq(&first.shared, &second.shared), "it is another Gate");
    assert!(lock(&second.shared).sessions.is_empty() && lock(&second.shared).runs.is_empty(), "it holds nothing in memory");

    assert_eq!(read_chart(&second), read_on_first, "the same reply as on the first");
    let where_on_second = where_am_i(&second);
    let chart = json!({ "card": CHART_CARD, "name": NAME, "destination": DESTINATION, "not_yet_specified": 0 });
    assert_eq!(where_on_second["chart"], chart, "{where_on_second}");
    assert_eq!(where_on_second["chart"], where_on_first["chart"]);
    // The same open tickets are marked as belonging to it: A, B and C, and not E.
    let marked = |said: &Value| -> Vec<String> {
        said["open_decision_tickets"].as_array().expect("the open decision tickets are listed").iter().filter(|t| t["chart"] == CHART_CARD).map(|t| t["id"].as_str().unwrap().to_string()).collect()
    };
    assert_eq!(marked(&where_on_second), [ids.a.clone(), ids.b.clone(), ids.c.clone()]);
    assert_eq!(where_on_second["open_decision_tickets"], where_on_first["open_decision_tickets"]);
    let e = where_on_second["open_decision_tickets"].as_array().unwrap().iter().find(|t| t["id"] == ids.e.as_str()).cloned().expect("E is listed");
    assert!(e.get("chart").is_none(), "{e}");
}

#[test]
fn the_tool_that_reads_the_chart_is_listed_and_named_in_the_orcs_instructions() {
    let w = project("chart-decisions-listed");
    let listing = tools(&w).into_iter().find(|t| t["name"] == READ_CHART).expect("the list holds read_chart");
    assert_eq!(listing["description"], READ_CHART_DOES);
    assert_eq!(listing["inputSchema"]["required"], json!([]), "{listing}");
    assert_eq!(listing["inputSchema"]["properties"], json!({}), "it takes no argument: {listing}");

    let instructions = fs::read_to_string(repo().join("plugin").join("commands").join("cope.md")).unwrap();
    let lines: Vec<&str> = instructions.lines().filter(|line| line.starts_with("- **The chart.**")).collect();
    assert_eq!(lines.len(), 1, "exactly one line of the instructions starts with the chart's bullet");
    assert!(lines[0].contains(SENTENCE), "the line of the chart holds: {SENTENCE}");
    assert!(lines[0].contains(&format!("{STANDS_AFTER} {SENTENCE} ")), "it stands straight after the sentence that ends: {STANDS_AFTER}");
    assert_eq!(instructions.matches(SENTENCE).count(), 1, "it is in the instructions once");

    let binding = fs::read_to_string(repo().join("map").join("bindings").join("desk.md")).unwrap();
    let files = binding.lines().find(|l| l.starts_with("files: [")).expect("the binding card lists its files");
    assert!(files.trim_start_matches("files: [").trim_end_matches(']').split(", ").any(|one| one == BOUND_FILE), "{files}");
    assert!(binding.lines().any(|l| l == BOUND_LINE), "{binding}");
}
