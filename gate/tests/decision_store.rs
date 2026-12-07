//! The ticket store keeps a decision ticket beside the tickets that build: the store's half of spec 03,
//! "Decision tickets, first cut".
//!
//! Each test asks the store through the one opening the rest of the Gate uses, on the in-memory stand-in, and
//! the last on a Gate whose store is the stand-in. Nothing here reaches inside the store.

mod common;
use common::world::world;
use cope_gate::gate::lock;
use cope_gate::names::{standings, states};
use cope_gate::tracker::{is_decision, InMemory, Tickets};
use serde_json::{json, Value};

/// A, waiting on nothing; B, waiting on A; T, a ticket that builds; E, waiting on T.
struct Written {
    store: InMemory,
    a: String,
    b: String,
    t: String,
    e: String,
}

fn cards(of: &[&str]) -> Vec<String> {
    of.iter().map(|c| c.to_string()).collect()
}

fn written() -> Written {
    let store = InMemory::default();
    let a = store.write_decision("The standing word", "What does the user say once that holds until they take it back?", "Conversation", &cards(&["/sittings/first.md", "/orc.md"]), &[]).unwrap();
    let b = store.write_decision("Taking a change back", "May a Retro propose taking a change back?", "Conversation", &cards(&["/journeys/cope-learns.md"]), &[a.clone()]).unwrap();
    let t = store.create("T", "what T delivers", &json!({ "checks": [], "paths": ["src/**"], "pointers": ["/spec.md"], "spec": "/spec.md", "plan": 7, "blocked_by": [] })).unwrap();
    let e = store.write_decision("Code written outside the process", "Are the three pieces kept or taken out?", "Conversation", &cards(&["/gate.md"]), &[t.clone()]).unwrap();
    Written { store, a, b, t, e }
}

fn decision(store: &InMemory, id: &str) -> Value {
    store.decisions().unwrap().into_iter().find(|d| d["id"] == id).unwrap_or_else(|| panic!("{id} is not among the decision tickets"))
}

// The store's half of the spec's tracker:writes-a-decision-ticket, and of reading one back whole.
// shows: tracker:decision-tickets
#[test]
fn a_decision_ticket_is_read_back_with_everything_it_was_given() {
    let w = written();
    let a = decision(&w.store, &w.a);
    assert_eq!(a["name"], "The standing word");
    assert_eq!(a["question"], "What does the user say once that holds until they take it back?");
    assert_eq!(a["type"], "Conversation");
    assert_eq!(a["cards"], json!(["/sittings/first.md", "/orc.md"]), "its cards, in the order given");
    assert_eq!(a["waits_on"], json!([]));

    let b = decision(&w.store, &w.b);
    assert_eq!(b["name"], "Taking a change back");
    assert_eq!(b["question"], "May a Retro propose taking a change back?");
    assert_eq!(b["type"], "Conversation");
    assert_eq!(b["cards"], json!(["/journeys/cope-learns.md"]));
    assert_eq!(b["waits_on"], json!([w.a]));

    let e = decision(&w.store, &w.e);
    assert_eq!(e["name"], "Code written outside the process");
    assert_eq!(e["question"], "Are the three pieces kept or taken out?");
    assert_eq!(e["type"], "Conversation");
    assert_eq!(e["cards"], json!(["/gate.md"]));
    assert_eq!(e["waits_on"], json!([w.t]), "it may wait on a ticket that builds");

    let ids: Vec<&str> = [&w.a, &w.b, &w.t, &w.e].iter().map(|s| s.as_str()).collect();
    assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), 4, "each write was given an id of its own: {ids:?}");
}

fn ids(of: &[Value], key: &str) -> Vec<String> {
    let mut ids: Vec<String> = of.iter().map(|t| t[key].as_str().unwrap().to_string()).collect();
    ids.sort();
    ids
}

fn sorted(of: &[&String]) -> Vec<String> {
    let mut ids: Vec<String> = of.iter().map(|s| s.to_string()).collect();
    ids.sort();
    ids
}

// shows: tracker:decision-tickets
#[test]
fn the_tickets_that_build_and_the_decision_tickets_are_told_apart() {
    let w = written();
    // `list` is what the plan, the page, a plan's approval and the start of a builder read: it holds T alone,
    // with the fields it has always given, and `create` still writes a ticket that builds as proposed.
    assert_eq!(w.store.list().unwrap(), vec![json!({
        "name": w.t, "title": "T", "delivers": "what T delivers", "state": "proposed",
        "checks": [], "paths": ["src/**"], "pointers": ["/spec.md"], "blocked_by": [], "spec": "/spec.md", "plan": 7,
    })]);
    assert_eq!(ids(&w.store.decisions().unwrap(), "id"), sorted(&[&w.a, &w.b, &w.e]), "the reading of its own holds the three decision tickets and not T");

    // `get` finds a ticket of either kind by the id the store gave it, and says which kind it is.
    let a = w.store.get(&w.a).unwrap();
    assert!(is_decision(&a), "{a}");
    assert_eq!(a, decision(&w.store, &w.a), "one decision ticket is read as the reading of them all gives it");
    let t = w.store.get(&w.t).unwrap();
    assert!(!is_decision(&t), "{t}");
    assert_eq!(t, w.store.list().unwrap()[0], "a ticket that builds is read as it always was");
    assert!(w.store.get("t-99").unwrap_err().contains("there is no ticket called t-99"));
}

// The spec's tracker:builds-nothing-from-one, as far as the store carries it: a decision ticket is never in the plan.
// shows: tracker:decision-tickets
#[test]
fn the_plan_in_where_am_i_and_in_what_the_page_reads_holds_only_the_ticket_that_builds() {
    let w = world("decision-store-plan");
    let d = w.store.write_decision("The standing word", "What does the user say once that holds?", "Conversation", &cards(&["/orc.md"]), &[]).unwrap();
    let t = w.ticket("cmd", &["/C", "exit 0"]);
    let asked = w.store.get(&d).unwrap();
    assert!(is_decision(&asked) && asked["standing"] == standings::CAN_BE_TAKEN_NOW, "the decision ticket is in the store, and can be taken now: {asked}");

    let g = lock(&w.shared);
    let plan = json!([{ "ticket": t, "title": "T", "state": "ready", "waits_on": [] }]);
    assert_eq!(cope_gate::orc::situation(&g)["tickets"], plan, "where am I");
    let page = cope_gate::api::state(&g);
    assert_eq!(page["situation"]["tickets"], plan, "where things stand, inside the page's one read");
    assert_eq!(page["tickets"], json!([{
        "name": t, "title": "T", "delivers": "what T delivers", "state": "ready",
        "checks": [{ "program": "cmd", "args": ["/C", "exit 0"] }], "paths": ["src/**"], "pointers": [], "blocked_by": [], "spec": null, "plan": 1,
    }]), "the tickets the page reads");
    assert_eq!(page["tickets_could_not_be_read"], Value::Null);
}

const FOUR: [&str; 4] = [standings::CAN_BE_TAKEN_NOW, standings::WAITING, standings::TAKEN_UP, standings::SETTLED];
const FIVE: [&str; 5] = [states::PROPOSED, states::BLOCKED, states::READY, states::BUILDING, states::LANDED];

/// Where a decision ticket stands, and the ids of what it still waits on.
fn stands(store: &InMemory, id: &str) -> (String, Value) {
    let d = decision(store, id);
    (d["standing"].as_str().unwrap_or_else(|| panic!("{id} is given no standing: {d}")).to_string(), d["still_waits_on"].clone())
}

/// No decision ticket is among the tickets that build, and none is in a state of one: each stands in one of the
/// four ways, however it is read.
fn none_is_a_ticket_that_builds(w: &Written) {
    let plan = ids(&w.store.list().unwrap(), "name");
    assert_eq!(plan, vec![w.t.clone()], "the tickets that build are T alone");
    for id in [&w.a, &w.b, &w.e] {
        for d in [decision(&w.store, id), w.store.get(id).unwrap()] {
            assert!(FOUR.contains(&d["standing"].as_str().unwrap_or("")), "{id} stands in one of the four ways: {d}");
            assert!(!FIVE.iter().any(|s| d["state"] == *s || d["standing"] == *s), "{id} is in no state of a ticket that builds: {d}");
        }
    }
}

// The spec's tracker:says-which-can-be-taken-now and tracker:builds-nothing-from-one, as the store works them out.
// shows: tracker:decision-tickets
#[test]
fn a_decision_ticket_stands_in_one_of_four_ways_and_never_in_a_state_of_a_ticket_that_builds() {
    assert!(!FOUR.iter().any(|s| FIVE.contains(s)), "no standing of a decision ticket is the name of a state of a ticket that builds");
    let w = written();
    // Open from the moment it is written: nothing was approved.
    assert_eq!(stands(&w.store, &w.a), (standings::CAN_BE_TAKEN_NOW.to_string(), json!([])));
    assert_eq!(stands(&w.store, &w.b), (standings::WAITING.to_string(), json!([w.a])));
    assert_eq!(stands(&w.store, &w.e), (standings::WAITING.to_string(), json!([w.t])));
    none_is_a_ticket_that_builds(&w);

    w.store.approve(&[w.t.clone()]).unwrap();
    w.store.claim(&w.a).unwrap();
    assert_eq!(stands(&w.store, &w.a), (standings::TAKEN_UP.to_string(), json!([])));
    assert_eq!(w.store.get(&w.t).unwrap()["state"], states::READY, "T is where it would be with no decision ticket in the store");
    assert_eq!(stands(&w.store, &w.b), (standings::WAITING.to_string(), json!([w.a])), "one that is taken up is not settled, and still holds what waits on it");
    assert_eq!(stands(&w.store, &w.e), (standings::WAITING.to_string(), json!([w.t])), "a ticket that builds holds it until it has landed, not until it is approved");
    none_is_a_ticket_that_builds(&w);

    // An approval names tickets, and one that named a decision ticket would change nothing about it.
    w.store.approve(&[w.b.clone()]).unwrap();
    assert_eq!(stands(&w.store, &w.b), (standings::WAITING.to_string(), json!([w.a])));
    none_is_a_ticket_that_builds(&w);

    // What a landing does to a ticket that builds, in a landing's words.
    w.store.close(&w.t, "landed at 4f2a9c1").unwrap();
    assert_eq!(w.store.get(&w.t).unwrap()["state"], states::LANDED);
    assert_eq!(stands(&w.store, &w.e), (standings::CAN_BE_TAKEN_NOW.to_string(), json!([])));
    none_is_a_ticket_that_builds(&w);

    w.store.close(&w.a, "ok so we need Decision Teckets then").unwrap();
    assert_eq!(stands(&w.store, &w.a), (standings::SETTLED.to_string(), json!([])));
    assert_eq!(stands(&w.store, &w.b), (standings::CAN_BE_TAKEN_NOW.to_string(), json!([])), "settling A frees what waited only on it");
    assert_eq!(ids(&w.store.decisions().unwrap(), "id"), sorted(&[&w.a, &w.b, &w.e]), "a settled one is still a decision ticket in the store");
    none_is_a_ticket_that_builds(&w);
}

// The store's half of the spec's tracker:gives-one-whole: the answer a ticket is closed with is kept.
// shows: tracker:decision-tickets
#[test]
fn a_settled_decision_ticket_gives_back_the_answer_it_was_closed_with_character_for_character() {
    let w = written();
    assert_eq!(decision(&w.store, &w.a)["answer"], Value::Null, "it has no answer until it is settled");

    w.store.close(&w.a, "ok so we need Decision Teckets then").unwrap();
    for a in [decision(&w.store, &w.a), w.store.get(&w.a).unwrap()] {
        assert_eq!(a["standing"], standings::SETTLED);
        assert_eq!(a["answer"], "ok so we need Decision Teckets then", "the spelling slip included");
        assert_eq!(a["name"], "The standing word");
        assert_eq!(a["cards"], json!(["/sittings/first.md", "/orc.md"]), "settled, it still gives its cards in the order given");
    }
    assert_eq!(decision(&w.store, &w.b)["answer"], Value::Null, "the answer is on the ticket it settled and on no other");

    // Nothing is trimmed from it, as Beads trims nothing from the reason an issue is closed with.
    w.store.close(&w.b, "  yes: a Retro may propose it \n").unwrap();
    assert_eq!(decision(&w.store, &w.b)["answer"], "  yes: a Retro may propose it \n");
}

// shows: tracker:decision-tickets
#[test]
fn a_store_that_cannot_be_asked_answers_the_reading_of_decision_tickets_with_an_error_and_not_an_empty_list() {
    let w = written();
    *w.store.fail.lock().unwrap() = Some("Beads could not be run".into());
    assert_eq!(w.store.decisions(), Err("Beads could not be run".to_string()));
    assert_eq!(w.store.get(&w.a), Err("Beads could not be run".to_string()), "not: there is no ticket called it");
    assert_eq!(w.store.write_decision("Another", "Is it written?", "Conversation", &cards(&["/gate.md"]), &[]), Err("Beads could not be run".to_string()));

    *w.store.fail.lock().unwrap() = None;
    assert_eq!(ids(&w.store.decisions().unwrap(), "id"), sorted(&[&w.a, &w.b, &w.e]), "nothing was written while it could not be asked");
}

// shows: tracker:decision-tickets
#[test]
fn a_waiting_decision_ticket_names_only_what_still_holds_it() {
    let w = written();
    let f = w.store.write_decision("Waits on both kinds", "Is it held by each in turn?", "Conversation", &cards(&["/gate/tracker.md"]), &[w.a.clone(), w.t.clone()]).unwrap();
    assert_eq!(stands(&w.store, &f), (standings::WAITING.to_string(), json!([w.a, w.t])));

    w.store.close(&w.t, "landed at 4f2a9c1").unwrap();
    assert_eq!(stands(&w.store, &f), (standings::WAITING.to_string(), json!([w.a])), "T has landed and holds it no longer");
    assert_eq!(decision(&w.store, &f)["waits_on"], json!([w.a, w.t]), "what it was written as waiting on is unchanged");

    w.store.close(&w.a, "yes").unwrap();
    assert_eq!(stands(&w.store, &f), (standings::CAN_BE_TAKEN_NOW.to_string(), json!([])));
}

// shows: tracker:decision-tickets
#[test]
fn a_decision_ticket_that_waits_on_an_id_nobody_knows_stays_waiting() {
    let store = InMemory::default();
    let d = store.write_decision("Waits on nothing there is", "Does it stay waiting?", "Conversation", &cards(&["/gate/tracker.md"]), &["gone".to_string()]).unwrap();
    assert_eq!(stands(&store, &d), (standings::WAITING.to_string(), json!(["gone"])));
}
