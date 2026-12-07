//! The page's read carries each open decision ticket's question, type and cards (spec 09, G7), beside the list it
//! already reads and never inside it, and never by asking the store for one ticket.
//!
//! The count of bytes read is the whole process's, so the tests here take turns.

mod common;
use common::world::{world, World};
use cope_gate::decisions::{self, Asked};
use cope_gate::gate::lock;
use cope_gate::tracker::{InMemory, Tickets};
use serde_json::{json, Value};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

const AGREED: &str = "yes, write that one down";

const A: (&str, &str) = ("The standing word", "What does the user say once that holds until they take it back?");
const B: (&str, &str) = ("Taking a change back", "May a Retro propose taking a change back?");
const C: (&str, &str) = ("What a handoff holds", "Is a handoff written for work that was put down?");
const D: (&str, &str) = ("Whether decision tickets are needed", "Are decision tickets built now, or after charting?");
const T: &str = "The page lists the open decisions";

/// Where the page's read holds the questions, by each open decision ticket's id.
const QUESTIONS: &str = "decision_questions";

/// Ask the Tracker to write one, with the cards it came from, in the order given.
fn write(w: &World, (name, question): (&str, &str), cards: &[&str], waits_on: &[String]) -> String {
    let cards: Vec<String> = cards.iter().map(|c| c.to_string()).collect();
    let said = decisions::write(&mut lock(&w.shared), &Asked { name, question, kind: None, cards: &cards, waits_on, users_words: AGREED }).unwrap();
    said["decision_ticket"]["id"].as_str().unwrap_or_else(|| panic!("the reply names no ticket: {said}")).to_string()
}

fn call(w: &World, tool: &str, args: Value) -> Value {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("answered")["result"].clone();
    let text = reply["content"][0]["text"].as_str().unwrap_or_else(|| panic!("no text: {reply}"));
    serde_json::from_str(text).unwrap()
}

struct Four {
    w: World,
    a: String,
    b: String,
    c: String,
    d: String,
}

/// A can be taken now, B waiting on A, C taken up, D settled, and T a ticket that builds.
fn four(name: &str) -> Four {
    let w = world(name);
    let t = w.store.create(T, "what it delivers", &json!({ "checks": [], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[t]).unwrap();
    let a = write(&w, A, &["/records/first.md", "/records/second.md"], &[]);
    let b = write(&w, B, &["/records/third.md"], &[a.clone()]);
    let c = write(&w, C, &["/records/second.md", "/records/first.md", "/records/third.md"], &[]);
    let d = write(&w, D, &["/records/fourth.md"], &[]);
    decisions::take_up(&mut lock(&w.shared), &c).unwrap();
    decisions::close(&mut lock(&w.shared), &d, "ok so we need Decision Teckets then").unwrap();
    Four { w, a, b, c, d }
}

fn page_reads(w: &World) -> Value {
    cope_gate::api::state(&lock(&w.shared))
}

fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

/// What each open ticket holds in the read: its question, its type and its cards in their order.
fn expected(x: &Four) -> Value {
    json!({
        x.a.as_str(): { "question": A.1, "type": "Conversation", "cards": ["/records/first.md", "/records/second.md"] },
        x.b.as_str(): { "question": B.1, "type": "Conversation", "cards": ["/records/third.md"] },
        x.c.as_str(): { "question": C.1, "type": "Conversation", "cards": ["/records/second.md", "/records/first.md", "/records/third.md"] },
    })
}

// shows: G7. Each open ticket's question, type and cards, in the page's read, by direct call and over the listener.
#[test]
fn each_open_ticket_has_its_question_type_and_cards_in_order_in_the_pages_read_and_the_settled_one_has_none() {
    let _t = turn();
    let x = four("decision-questions-read");
    assert_eq!(page_reads(&x.w)[QUESTIONS], expected(&x));
    let (code, read) = get(&x.w, "/api/state");
    assert_eq!(code, 200, "{read}");
    let read: Value = serde_json::from_str(&read).unwrap();
    assert_eq!(read[QUESTIONS], expected(&x));
    assert!(read[QUESTIONS].get(&x.d).is_none(), "D is settled and is not in it");
    assert!(!read[QUESTIONS].to_string().contains(D.1), "nor is its question");
}

/// The stand-in with one thing changed: asked for a single ticket, it counts the asking and fails.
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

// shows: G7. The read is made from the store's reading of many, with 0 single askings.
#[test]
fn the_questions_are_made_with_no_asking_of_the_store_for_a_single_ticket() {
    let _t = turn();
    let x = four("decision-questions-no-single");
    let counting = Arc::new(CountsSingleAskings { store: x.w.store.clone(), asked: AtomicUsize::new(0) });
    lock(&x.w.shared).tickets = counting.clone();
    assert_eq!(page_reads(&x.w)[QUESTIONS], expected(&x));
    let (code, read) = get(&x.w, "/api/state");
    assert_eq!(code, 200, "{read}");
    assert_eq!(serde_json::from_str::<Value>(&read).unwrap()[QUESTIONS], expected(&x));
    assert_eq!(counting.asked.load(Ordering::SeqCst), 0, "the store was asked for no single ticket");
}

// shows: G7. The list the Orc is given stays exactly as decision_listed.rs pins it, and the new part is not in it.
#[test]
fn where_am_i_lists_exactly_what_decision_listed_pins_and_holds_no_question_type_or_cards() {
    let _t = turn();
    let x = four("decision-questions-where");
    let said = call(&x.w, "where_am_i", json!({}));
    assert_eq!(said["open_decision_tickets"], json!([
        { "id": x.a, "name": A.0, "standing": "can be taken now", "still_waits_on": [] },
        { "id": x.b, "name": B.0, "standing": "waiting", "still_waits_on": [{ "id": x.a, "name": A.0 }] },
        { "id": x.c, "name": C.0, "standing": "taken up", "still_waits_on": [] },
    ]), "{said}");
    assert!(!said.to_string().contains(QUESTIONS), "{said}");
    // The page's situation holds the same list, with nothing added inside it.
    assert_eq!(page_reads(&x.w)["situation"]["open_decision_tickets"], said["open_decision_tickets"]);
}

// shows: G7. can_be_taken_now's answer stays as it was: its open entries hold no question, type or cards.
#[test]
fn can_be_taken_now_holds_no_question_type_or_cards_in_its_open_entries() {
    let _t = turn();
    let x = four("decision-questions-taken-now");
    let listed = decisions::can_be_taken_now(&lock(&x.w.shared)).unwrap();
    assert_eq!(listed["can_be_taken_now"], json!([{ "id": x.a, "name": A.0 }]));
    let open = listed["open"].as_array().unwrap();
    assert_eq!(open.len(), 3);
    for entry in open {
        let mut keys: Vec<&str> = entry.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(keys, vec!["id", "name", "standing", "still_waits_on"], "{entry}");
    }
}

// shows: G7. Over ten reads of the state, no byte of the record is read.
#[test]
fn ten_reads_of_the_state_read_no_byte_of_the_record() {
    let _t = turn();
    let x = four("decision-questions-bytes");
    let before = cope_gate::ledger::bytes_read();
    for _ in 0..10 {
        assert_eq!(page_reads(&x.w)[QUESTIONS], expected(&x));
    }
    assert_eq!(cope_gate::ledger::bytes_read(), before, "ten reads read no byte of the record");
    assert_eq!(cope_gate::ledger::bytes_read(), 0);
}
