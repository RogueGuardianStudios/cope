//! A decision ticket is taken up, put down, and closed with the answer, and the Tracker says which can be taken
//! now: the rest of the acts of spec 03, "Decision tickets, first cut".
//!
//! Each test is on a Gate whose ticket store is the in-memory stand-in. It asks the Tracker's acts, or sends a
//! call as the Orc would, and then reads the store and the record directly. Nothing here reaches inside either.

mod common;
use common::world::{world_with, World};
use cope_gate::decisions::{self, Asked};
use cope_gate::gate::lock;
use cope_gate::names::{kinds, senders, standings, states};
use cope_gate::tracker::{InMemory, Tickets};
use serde_json::{json, Value};
use std::sync::Arc;

/// The user's words agreeing to a ticket's question.
const AGREED: &str = "yes, write that one down";

const A: (&str, &str) = ("The standing word", "What does the user say once that holds until they take it back?");
const B: (&str, &str) = ("Taking a change back", "May a Retro propose taking a change back?");
const C: (&str, &str) = ("What a handoff holds", "Is a handoff written for work that was put down?");
const E: (&str, &str) = ("Code written outside the process", "Are the three pieces kept or taken out?");

/// What the ticket that builds is called.
const T: &str = "The page lists the open decisions";

/// How many tickets the store holds, of both kinds.
fn count(w: &World) -> usize {
    w.store.list().unwrap().len() + w.store.decisions().unwrap().len()
}

/// Ask the Tracker to write one, with the user's words agreeing to it. Returns the id the store gave it.
fn write(w: &World, (name, question): (&str, &str), waits_on: &[String]) -> String {
    let cards = vec!["/records/first.md".to_string()];
    let said = decisions::write(&mut lock(&w.shared), &Asked { name, question, kind: None, cards: &cards, waits_on, users_words: AGREED }).unwrap();
    said["decision_ticket"]["id"].as_str().unwrap_or_else(|| panic!("the reply names no ticket: {said}")).to_string()
}

/// T, a ticket that builds, is ready and has not landed. A waits on nothing; B waits on A; C is taken up; E waits
/// on T.
struct Four {
    w: World,
    t: String,
    a: String,
    b: String,
    c: String,
    e: String,
}

fn four(name: &str) -> Four {
    let w = world_with(name, json!({}));
    let t = w.store.create(T, "what it delivers", &json!({ "checks": [], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[t.clone()]).unwrap();
    let a = write(&w, A, &[]);
    let b = write(&w, B, &[a.clone()]);
    let c = write(&w, C, &[]);
    let e = write(&w, E, &[t.clone()]);
    // C is taken up, as the store keeps one that is.
    w.store.claim(&c).unwrap();
    Four { w, t, a, b, c, e }
}

/// What the Tracker says of which can be taken now.
fn asked(w: &World) -> Value {
    decisions::can_be_taken_now(&lock(&w.shared)).unwrap()
}

/// Those the answer gives as ones that can be taken now, each by its id and its name.
fn to_take(said: &Value) -> Value {
    said["can_be_taken_now"].clone()
}

/// How the answer says one open ticket stands, and what it says the ticket waits on.
fn stands(said: &Value, id: &str) -> (Value, Value) {
    let open = said["open"].as_array().unwrap_or_else(|| panic!("the answer lists no open ones: {said}"));
    let one = open.iter().find(|d| d["id"] == id).unwrap_or_else(|| panic!("{id} is not among the open ones: {said}"));
    (one["standing"].clone(), one["still_waits_on"].clone())
}

// The spec's tracker:says-which-can-be-taken-now, "Saying which can be taken now", in its three steps.
// shows: tracker:decision-tickets
#[test]
fn which_can_be_taken_now_is_exactly_a_then_a_and_e_once_the_ticket_lands_then_b_and_e_once_a_is_closed() {
    let x = four("decision-take-which");

    // The answer is exactly A. B waits on A and E on the ticket that builds, each by name. C is taken up.
    assert_eq!(asked(&x.w), json!({
        "can_be_taken_now": [{ "id": x.a, "name": A.0 }],
        "open": [
            { "id": x.a, "name": A.0, "standing": standings::CAN_BE_TAKEN_NOW, "still_waits_on": [] },
            { "id": x.b, "name": B.0, "standing": standings::WAITING, "still_waits_on": [{ "id": x.a, "name": A.0 }] },
            { "id": x.c, "name": C.0, "standing": standings::TAKEN_UP, "still_waits_on": [] },
            { "id": x.e, "name": E.0, "standing": standings::WAITING, "still_waits_on": [{ "id": x.t, "name": T }] },
        ],
    }));

    // The ticket that builds is closed the way a landing closes it: exactly A and E.
    x.w.store.close(&x.t, "landed at 4f2a9c1").unwrap();
    let said = asked(&x.w);
    assert_eq!(to_take(&said), json!([{ "id": x.a, "name": A.0 }, { "id": x.e, "name": E.0 }]));
    assert_eq!(stands(&said, &x.e), (json!(standings::CAN_BE_TAKEN_NOW), json!([])), "one that can be taken now waits on nothing");
    assert_eq!(stands(&said, &x.b), (json!(standings::WAITING), json!([{ "id": x.a, "name": A.0 }])));
    assert_eq!(stands(&said, &x.c), (json!(standings::TAKEN_UP), json!([])));

    // A is closed with an answer: exactly B and E. A is settled, and is not in the answer at all.
    x.w.store.close(&x.a, "ok so we need Decision Teckets then").unwrap();
    let said = asked(&x.w);
    assert_eq!(to_take(&said), json!([{ "id": x.b, "name": B.0 }, { "id": x.e, "name": E.0 }]));
    let open: Vec<Value> = said["open"].as_array().unwrap().iter().map(|d| d["id"].clone()).collect();
    assert_eq!(open, vec![json!(x.b), json!(x.c), json!(x.e)], "settled ones are not in it");
    assert_eq!(stands(&said, &x.b), (json!(standings::CAN_BE_TAKEN_NOW), json!([])));
    assert_eq!(stands(&said, &x.c), (json!(standings::TAKEN_UP), json!([])));
}

/// The stand-in with one thing changed: asked for a single ticket, it fails. Everything else is the stand-in's.
struct NoSingleTicket(Arc<InMemory>);

impl Tickets for NoSingleTicket {
    fn list(&self) -> Result<Vec<Value>, String> {
        self.0.list()
    }
    fn create(&self, title: &str, delivers: &str, cope: &Value) -> Result<String, String> {
        self.0.create(title, delivers, cope)
    }
    fn blocks(&self, name: &str, on: &str) -> Result<(), String> {
        self.0.blocks(name, on)
    }
    fn set(&self, name: &str, cope: &Value) -> Result<(), String> {
        self.0.set(name, cope)
    }
    fn approve(&self, names: &[String]) -> Result<(), String> {
        self.0.approve(names)
    }
    fn claim(&self, name: &str) -> Result<(), String> {
        self.0.claim(name)
    }
    fn put_down(&self, name: &str) -> Result<(), String> {
        self.0.put_down(name)
    }
    fn close(&self, name: &str, why: &str) -> Result<(), String> {
        self.0.close(name, why)
    }
    fn close_decision(&self, id: &str, answer: &str) -> Result<(), String> {
        self.0.close_decision(id, answer)
    }
    fn write_decision(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String]) -> Result<String, String> {
        self.0.write_decision(name, question, kind, cards, waits_on)
    }
    fn decisions(&self) -> Result<Vec<Value>, String> {
        self.0.decisions()
    }
    fn get(&self, name: &str) -> Result<Value, String> {
        Err(format!("the store was asked for the one ticket {name}"))
    }
}

// The spec's tracker:says-which-can-be-taken-now: it only reads, and reads the store through its two readings of
// many, since asking Beads for one ticket empties what it keeps and "where am I" is read every few seconds.
// shows: tracker:decision-tickets
#[test]
fn saying_which_can_be_taken_now_writes_nothing_asks_for_no_single_ticket_and_fails_where_the_store_does() {
    let x = four("decision-take-which-reads");
    let (tickets, entries, kept) = (count(&x.w), x.w.entries().len(), x.w.store.decisions().unwrap());
    let want = asked(&x.w);
    assert_eq!((count(&x.w), x.w.entries().len(), x.w.store.decisions().unwrap()), (tickets, entries, kept), "nothing was written, to the store or to the record");

    // The names beside the ids are found in what the two readings gave, with no further asking.
    lock(&x.w.shared).tickets = Arc::new(NoSingleTicket(x.w.store.clone()));
    assert_eq!(decisions::can_be_taken_now(&lock(&x.w.shared)), Ok(want));

    // A store that cannot be asked gives an error, and not an answer that reads as no open decisions.
    *x.w.store.fail.lock().unwrap() = Some("Beads could not be run".into());
    assert_eq!(decisions::can_be_taken_now(&lock(&x.w.shared)), Err("Beads could not be run".to_string()));
}

/// Ask the Tracker to take one up.
fn take_up(w: &World, id: &str) -> Result<Value, String> {
    decisions::take_up(&mut lock(&w.shared), id)
}

/// Where the store says a decision ticket stands.
fn standing(w: &World, id: &str) -> Value {
    w.store.get(id).unwrap()["standing"].clone()
}

/// What the refusal to take one up says for each of the five, and says for no other of them: one that is waiting,
/// one already taken up, one that is settled, an id nobody knows, and a ticket that builds.
const FIVE: [&str; 5] = ["is waiting on", "is already taken up", "is settled", "there is no ticket called", "is a ticket that builds, and not a decision ticket"];

/// The refusal says which of the five it was, and only that one.
fn says_only(said: &str, which: usize) {
    for (k, words) in FIVE.iter().enumerate() {
        assert_eq!(said.contains(words), k == which, "the refusal was to say {:?} and none of the other four, and said: {said}", FIVE[which]);
    }
}

// The spec's tracker:takes-one-up, "Taking one up".
// shows: tracker:decision-tickets
#[test]
fn taking_one_up_succeeds_once_so_that_nothing_else_does_and_each_of_the_five_it_refuses_is_said_by_name() {
    let x = four("decision-take-up");
    assert_eq!(to_take(&asked(&x.w)), json!([{ "id": x.a, "name": A.0 }]));

    // The first asking succeeds, and the ticket is no longer among those that can be taken now.
    let said = take_up(&x.w, &x.a).unwrap();
    assert_eq!(said["taken_up"], true, "{said}");
    assert_eq!(said["decision_ticket"], decisions::read(&lock(&x.w.shared), &x.a).unwrap(), "the reply holds the ticket as it is read whole");
    assert_eq!(said["decision_ticket"]["standing"], standings::TAKEN_UP);
    assert_eq!(standing(&x.w, &x.a), standings::TAKEN_UP, "the store holds it as taken up");
    let now = asked(&x.w);
    assert_eq!(to_take(&now), json!([]), "A was the only one, and it is taken");
    assert_eq!(stands(&now, &x.a), (json!(standings::TAKEN_UP), json!([])));

    // A second asking is refused as already taken up.
    says_only(&take_up(&x.w, &x.a).unwrap_err(), 1);
    assert_eq!(standing(&x.w, &x.a), standings::TAKEN_UP);

    // Eight askings for one ticket at the same moment, from eight threads: exactly one succeeds.
    let d = write(&x.w, ("Asked for by eight", "Which of the eight takes it up?"), &[]);
    let start = Arc::new(std::sync::Barrier::new(8));
    let askings: Vec<_> = (0..8).map(|_| {
        let (shared, start, d) = (x.w.shared.clone(), start.clone(), d.clone());
        std::thread::spawn(move || {
            start.wait();
            decisions::take_up(&mut lock(&shared), &d)
        })
    }).collect();
    let came: Vec<Result<Value, String>> = askings.into_iter().map(|a| a.join().unwrap()).collect();
    assert_eq!(came.iter().filter(|r| r.is_ok()).count(), 1, "exactly one of the eight succeeds: {came:?}");
    for refused in came.iter().filter_map(|r| r.as_ref().err()) {
        says_only(refused, 1);
    }
    assert_eq!(standing(&x.w, &d), standings::TAKEN_UP);

    // One asking for each of the other four refusals. Each leaves the store as it was.
    let settled = write(&x.w, ("Settled before it was asked for", "Can a settled one be taken up?"), &[]);
    x.w.store.close(&settled, "no").unwrap();
    let before = (x.w.store.list().unwrap(), x.w.store.decisions().unwrap());
    says_only(&take_up(&x.w, &x.b).unwrap_err(), 0);
    says_only(&take_up(&x.w, &settled).unwrap_err(), 2);
    says_only(&take_up(&x.w, "t-99").unwrap_err(), 3);
    says_only(&take_up(&x.w, &x.t).unwrap_err(), 4);
    assert_eq!((x.w.store.list().unwrap(), x.w.store.decisions().unwrap()), before, "nothing was taken up by a refused asking");
}

/// The user's words for putting one down.
const DOWN: &str = "put that one down, we will not get to it today";

/// Ask the Tracker to put one down.
fn put_down(w: &World, id: &str, users_words: &str) -> Result<Value, String> {
    decisions::put_down(&mut lock(&w.shared), id, users_words)
}

// The spec's tracker:puts-one-down, "Putting one down", in its three steps.
// shows: tracker:decision-tickets
#[test]
fn one_that_is_taken_up_is_put_down_only_with_the_users_words_and_can_then_be_taken_up_afresh() {
    let w = world_with("decision-put-down", json!({}));
    let c = write(&w, C, &[]);
    take_up(&w, &c).unwrap();
    assert_eq!(to_take(&asked(&w)), json!([]));

    // Put down with the user's words, C can be taken now again, and a new asking to take it up succeeds.
    let said = put_down(&w, &c, DOWN).unwrap();
    assert_eq!(said["put_down"], true, "{said}");
    assert_eq!(said["decision_ticket"], decisions::read(&lock(&w.shared), &c).unwrap(), "the reply holds the ticket as it is read whole");
    assert_eq!(standing(&w, &c), standings::CAN_BE_TAKEN_NOW);
    assert_eq!(to_take(&asked(&w)), json!([{ "id": c, "name": C.0 }]));
    take_up(&w, &c).unwrap();
    assert_eq!(standing(&w, &c), standings::TAKEN_UP);

    // With no words of the user's it is refused, and C stays taken up.
    for none in ["", "  \n"] {
        let said = put_down(&w, &c, none).unwrap_err();
        assert!(said.contains("is put down only with the user's words saying so"), "{said}");
        assert_eq!(standing(&w, &c), standings::TAKEN_UP, "it stays taken up");
    }

    // One that is not taken up is refused, whether it can be taken now, is waiting, or is settled.
    let a = write(&w, A, &[]);
    let b = write(&w, B, &[a.clone()]);
    let settled = write(&w, ("Settled before it was asked for", "Can a settled one be put down?"), &[]);
    w.store.close(&settled, "no").unwrap();
    let before = w.store.decisions().unwrap();
    for id in [&a, &b, &settled] {
        let said = put_down(&w, id, DOWN).unwrap_err();
        assert!(said.contains("is not taken up"), "{said}");
    }
    // And an id nobody knows, in the store's words.
    assert!(put_down(&w, "t-99", DOWN).unwrap_err().contains("there is no ticket called t-99"));
    assert_eq!(w.store.decisions().unwrap(), before, "a refused putting down changes nothing");
}

/// The answer, in the user's words, a spelling slip included.
const ANSWER: &str = "ok so we need Decision Teckets then";

/// Ask the Tracker to close one with the answer.
fn close(w: &World, id: &str, answer: &str) -> Result<Value, String> {
    decisions::close(&mut lock(&w.shared), id, answer)
}

/// One decision ticket read whole, as the Tracker gives it.
fn read(w: &World, id: &str) -> Value {
    decisions::read(&lock(&w.shared), id).unwrap()
}

/// Everything the store holds, of both kinds.
fn held(w: &World) -> (Vec<Value>, Vec<Value>) {
    (w.store.list().unwrap(), w.store.decisions().unwrap())
}

// The spec's tracker:closes-with-the-answer, "Closing one with the answer".
// shows: tracker:decision-tickets
#[test]
fn any_open_one_is_closed_with_the_answer_kept_character_for_character_and_what_waited_only_on_it_is_freed() {
    let x = four("decision-close");
    assert_eq!(stands(&asked(&x.w), &x.b), (json!(standings::WAITING), json!([{ "id": x.a, "name": A.0 }])));

    // A, which is neither waiting nor taken up, is closed without being taken up first.
    let said = close(&x.w, &x.a, ANSWER).unwrap();
    assert_eq!(said["closed"], true, "{said}");
    assert_eq!(said["decision_ticket"], read(&x.w, &x.a), "the reply holds the ticket as it is read whole");
    assert_eq!(read(&x.w, &x.a)["answer"].as_str(), Some(ANSWER), "the answer read back, character for character");
    assert_eq!(read(&x.w, &x.a)["standing"], standings::SETTLED);
    assert_eq!(x.w.store.get(&x.a).unwrap()["answer"].as_str(), Some(ANSWER), "it is kept on the ticket in the store");
    // It is settled and gone from the open ones, and B, which waited only on it, can be taken now.
    let now = asked(&x.w);
    let open: Vec<Value> = now["open"].as_array().unwrap().iter().map(|d| d["id"].clone()).collect();
    assert_eq!(open, vec![json!(x.b), json!(x.c), json!(x.e)]);
    assert_eq!(to_take(&now), json!([{ "id": x.b, "name": B.0 }]));

    // One that is waiting closes, and what it waited on is left as it was. Nothing is trimmed from the answer.
    let (t, spaced) = (x.w.store.get(&x.t).unwrap(), "  keep the first, \"take out\" the other two \n");
    assert_eq!(standing(&x.w, &x.e), standings::WAITING);
    close(&x.w, &x.e, spaced).unwrap();
    assert_eq!((read(&x.w, &x.e)["standing"].clone(), read(&x.w, &x.e)["answer"].as_str().map(String::from)), (json!(standings::SETTLED), Some(spaced.to_string())));
    assert_eq!(x.w.store.get(&x.t).unwrap(), t, "the ticket that builds it waited on is still to be built");

    // One that is taken up closes.
    assert_eq!(standing(&x.w, &x.c), standings::TAKEN_UP);
    close(&x.w, &x.c, "yes").unwrap();
    assert_eq!((read(&x.w, &x.c)["standing"].clone(), read(&x.w, &x.c)["answer"].clone()), (json!(standings::SETTLED), json!("yes")));

    // The two refusals, each of which changes nothing: no answer given, and one that is already settled.
    let before = held(&x.w);
    for none in ["", " \n "] {
        let said = close(&x.w, &x.b, none).unwrap_err();
        assert!(said.contains("is closed only with the answer in the user's words"), "{said}");
    }
    assert_eq!(standing(&x.w, &x.b), standings::CAN_BE_TAKEN_NOW, "it is still open");
    let said = close(&x.w, &x.a, "no, we do not").unwrap_err();
    assert!(said.contains("is already settled"), "{said}");
    assert_eq!(read(&x.w, &x.a)["answer"].as_str(), Some(ANSWER), "the answer it was closed with stands");
    assert_eq!(held(&x.w), before);
}

// The last sentence of the spec's tracker:builds-nothing-from-one, "the other way round".
// shows: tracker:decision-tickets
#[test]
fn a_ticket_that_builds_is_not_taken_up_put_down_or_closed_with_an_answer_as_a_decision() {
    let w = world_with("decision-take-builds", json!({}));
    let t = w.ticket("cmd", &["/C", "exit 0"]);
    write(&w, A, &[]);
    let ready = w.store.get(&t).unwrap();
    assert_eq!(ready["state"], states::READY, "it is ready to build");
    let (before, entries) = (held(&w), w.entries().len());

    for said in [take_up(&w, &t), put_down(&w, &t, DOWN), close(&w, &t, ANSWER)] {
        let said = said.unwrap_err();
        assert!(said.contains("is a ticket that builds, and not a decision ticket"), "{said}");
        assert!(said.contains(&format!("\"T\" ({t})")), "it is called by what it is called, beside its id: {said}");
    }
    assert_eq!(w.store.get(&t).unwrap(), ready, "the ticket is as it was");
    assert_eq!((held(&w), w.entries().len()), (before, entries), "and so are the store and the record");

    // One a builder has been started on has the status of a decision ticket that is taken up, and is still no
    // decision ticket: it is not put down, and not closed with an answer.
    w.store.claim(&t).unwrap();
    let building = w.store.get(&t).unwrap();
    assert_eq!(building["state"], states::BUILDING);
    for said in [take_up(&w, &t), put_down(&w, &t, DOWN), close(&w, &t, ANSWER)] {
        assert!(said.unwrap_err().contains("is a ticket that builds, and not a decision ticket"));
    }
    assert_eq!(w.store.get(&t).unwrap(), building);
}

/// The entries the Tracker made in the record that name one ticket, in order: the kind of each, and what it holds.
fn steps(w: &World, id: &str) -> Vec<(String, Value)> {
    w.entries().into_iter().filter(|e| e["session"] == senders::TRACKER && e["body"]["ticket"] == id).map(|e| (e["kind"].as_str().unwrap().to_string(), e["body"].clone())).collect()
}

// The spec's tracker:records-each-step, "Keeping each step in the record", for taking up, putting down and closing.
// shows: tracker:decision-tickets
#[test]
fn each_taking_up_putting_down_and_closing_is_an_entry_from_the_tracker_and_a_refused_one_leaves_none() {
    let w = world_with("decision-take-record", json!({}));
    let c = write(&w, C, &[]);
    let other = write(&w, A, &[]);
    assert_eq!(steps(&w, &c).len(), 1, "the write");
    // Each is a kind of its own.
    let own = [kinds::DECISION_TICKET_WRITTEN, kinds::DECISION_TICKET_TAKEN_UP, kinds::DECISION_TICKET_PUT_DOWN, kinds::DECISION_TICKET_CLOSED];
    assert_eq!(own.iter().collect::<std::collections::HashSet<_>>().len(), 4, "{own:?}");
    // Two spaces together, and space at both ends: all of it is the user's.
    let (down, answer) = ("  put that one down,  we will not get to it today \n", " ok so we need  Decision Teckets then\n");

    take_up(&w, &c).unwrap();
    assert_eq!(steps(&w, &c)[1..], [(kinds::DECISION_TICKET_TAKEN_UP.to_string(), json!({ "ticket": c, "name": C.0, "question": C.1 }))], "it names the ticket and its question");
    put_down(&w, &c, down).unwrap();
    assert_eq!(steps(&w, &c)[2..], [(kinds::DECISION_TICKET_PUT_DOWN.to_string(), json!({ "ticket": c, "name": C.0, "question": C.1, "users_words": down }))], "with the user's words for it, unchanged");

    // A refused act leaves no entry: each of the three, refused on a ticket that is there.
    let before = w.entries().len();
    take_up(&w, &c).unwrap();
    take_up(&w, &c).unwrap_err();
    put_down(&w, &c, "").unwrap_err();
    put_down(&w, &other, down).unwrap_err();
    close(&w, &c, "").unwrap_err();
    assert_eq!(w.entries().len(), before + 1, "the taking up is the one entry more");

    close(&w, &c, answer).unwrap();
    assert_eq!(steps(&w, &c)[4..], [(kinds::DECISION_TICKET_CLOSED.to_string(), json!({ "ticket": c, "name": C.0, "question": C.1, "answer": answer }))], "with the answer, unchanged");
    let before = w.entries().len();
    close(&w, &c, "another answer").unwrap_err();
    take_up(&w, &c).unwrap_err();
    assert_eq!(w.entries().len(), before);
    assert_eq!(steps(&w, &other).len(), 1, "none of it is an entry about another ticket");
}

const WRITE: &str = "write_decision_ticket";
const OPEN: &str = "open_decision_tickets";
const TAKE_UP: &str = "take_up_decision_ticket";
const PUT_DOWN: &str = "put_down_decision_ticket";
const CLOSE: &str = "close_decision_ticket";

/// One message sent as the Orc sends it, and the one reply.
fn sent(w: &World, method: &str, params: Value) -> Value {
    cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })).expect("a message with an id is answered")["result"].clone()
}

/// One call of a tool, sent as the Orc sends it: what the reply holds, and whether it came back marked as refused.
fn call(w: &World, tool: &str, args: &Value) -> (Value, bool) {
    let reply = sent(w, "tools/call", json!({ "name": tool, "arguments": args }));
    let text = reply["content"][0]["text"].as_str().unwrap_or_else(|| panic!("the reply holds no text: {reply}"));
    (serde_json::from_str(text).unwrap(), reply["isError"] == true)
}

/// Who each entry is from and of what kind, from one place in the record on.
fn trail(w: &World, from: usize) -> Vec<(String, String)> {
    w.entries()[from..].iter().map(|e| (e["session"].as_str().unwrap().to_string(), e["kind"].as_str().unwrap().to_string())).collect()
}

fn of(who: &str, kind: &str) -> (String, String) {
    (who.to_string(), kind.to_string())
}

// The spec's desk:offers-the-acts, "The Orc's tools for decision tickets", for the other four acts.
// shows: tracker:decision-tickets
#[test]
fn the_orcs_four_tools_give_what_the_tracker_gives_and_a_refusal_comes_back_marked_with_its_reason() {
    // Two Gates that hold the same: on one the Tracker is asked itself, on the other the same is sent as the Orc
    // sends it.
    let (tracker, orc) = (world_with("decision-take-asked", json!({})), world_with("decision-take-sent", json!({})));
    let listed = sent(&orc, "tools/list", json!({}))["tools"].as_array().cloned().unwrap();
    for tool in [OPEN, TAKE_UP, PUT_DOWN, CLOSE] {
        let one = listed.iter().find(|t| t["name"] == tool).unwrap_or_else(|| panic!("the Orc's list of tools does not hold {tool}"));
        // Nothing the Orc is given for the tool names a PlayBook or a role.
        let all = one.to_string().to_lowercase();
        for named in ["playbook", "charting", "runner", "builder", "checker", "reviewer", "slicer", "spec-writer", "finder", "mapper", "retro"] {
            assert!(!all.contains(named), "the words of {tool} name {named:?}: {all}");
        }
    }
    let ids = |w: &World| {
        let a = write(w, A, &[]);
        (a.clone(), write(w, B, &[a]), write(w, C, &[]))
    };
    let (a, b, c) = ids(&tracker);
    assert_eq!(ids(&orc), (a.clone(), b.clone(), c.clone()));

    // Asking which can be taken now: the Tracker's answer, with those that can be taken now told apart, each by
    // name. It writes nothing.
    let want = asked(&tracker);
    let (from, before) = (orc.entries().len(), held(&orc));
    let (got, refused) = call(&orc, OPEN, &json!({}));
    assert!(!refused, "{got}");
    assert_eq!(got, want, "the reply is what the Tracker gives");
    assert_eq!(to_take(&got), json!([{ "id": a, "name": A.0 }, { "id": c, "name": C.0 }]));
    assert_eq!(stands(&got, &b), (json!(standings::WAITING), json!([{ "id": a, "name": A.0 }])));
    assert_eq!(held(&orc), before);
    assert_eq!(trail(&orc, from), vec![of(senders::ORC, kinds::CALL), of(senders::ORC, kinds::RESULT)]);
    assert_eq!(orc.entries()[from + 1]["body"], got);

    // Each of the three that change a ticket: the reply, the store and the record are what the Tracker's own act
    // leaves.
    let same = |tool: &str, args: Value, want: Value, kind: &str, id: &str| {
        let from = orc.entries().len();
        let (got, refused) = call(&orc, tool, &args);
        assert!(!refused, "{tool}: {got}");
        assert_eq!(got, want, "{tool}: the reply is what the Tracker gives");
        assert_eq!(held(&orc), held(&tracker), "{tool}: the store holds what the Tracker's own act left");
        assert_eq!(trail(&orc, from), vec![of(senders::ORC, kinds::CALL), of(senders::TRACKER, kind), of(senders::ORC, kinds::RESULT)], "{tool}");
        let record = orc.entries();
        assert_eq!(record[from]["body"], json!({ "tool": tool, "args": args }), "{tool}: the call, with what it was given");
        assert_eq!(record[from + 1]["body"], steps(&tracker, id).last().unwrap().1, "{tool}: the Tracker's entry is the one its own act leaves");
        assert_eq!(record[from + 2]["body"], got, "{tool}: the result is the reply");
    };
    same(TAKE_UP, json!({ "ticket": c }), take_up(&tracker, &c).unwrap(), kinds::DECISION_TICKET_TAKEN_UP, &c);
    assert_eq!(standing(&orc, &c), standings::TAKEN_UP);

    // A refusal comes back marked as refused, with the Tracker's reason, and is in the record as a refusal.
    let why = take_up(&tracker, &c).unwrap_err();
    let (from, before) = (orc.entries().len(), held(&orc));
    let (got, refused) = call(&orc, TAKE_UP, &json!({ "ticket": c }));
    assert!(refused, "it comes back marked as refused: {got}");
    assert_eq!(got, json!({ "refused": true, "why": why }), "with the Tracker's reason");
    assert_eq!(held(&orc), before, "nothing was changed");
    assert_eq!(trail(&orc, from), vec![of(senders::ORC, kinds::CALL), of(senders::ORC, kinds::REFUSAL)], "it is in the record as a refusal, and no taking up is");
    assert_eq!(orc.entries()[from + 1]["body"], got);
    // So does a putting down with no words of the user's, and a close with no answer.
    for (tool, args, why) in [(PUT_DOWN, json!({ "ticket": c }), put_down(&tracker, &c, "").unwrap_err()), (CLOSE, json!({ "ticket": a }), close(&tracker, &a, "").unwrap_err())] {
        let (got, refused) = call(&orc, tool, &args);
        assert!(refused, "{tool}: {got}");
        assert_eq!(got, json!({ "refused": true, "why": why }), "{tool}");
        assert_eq!(held(&orc), before, "{tool}");
    }

    same(PUT_DOWN, json!({ "ticket": c, "users_words": DOWN }), put_down(&tracker, &c, DOWN).unwrap(), kinds::DECISION_TICKET_PUT_DOWN, &c);
    assert_eq!(standing(&orc, &c), standings::CAN_BE_TAKEN_NOW);
    same(CLOSE, json!({ "ticket": a, "answer": ANSWER }), close(&tracker, &a, ANSWER).unwrap(), kinds::DECISION_TICKET_CLOSED, &a);
    assert_eq!(orc.store.get(&a).unwrap()["answer"].as_str(), Some(ANSWER));
    assert_eq!(call(&orc, OPEN, &json!({})).0, asked(&tracker));
}

// The spec's own check of tracker:records-each-step: the five, done through the Orc's tools.
// shows: tracker:decision-tickets
#[test]
fn a_write_a_take_up_a_putting_down_a_second_take_up_and_a_close_are_five_entries_in_that_order_that_name_the_ticket() {
    let w = world_with("decision-take-five", json!({}));
    // A spelling slip, two spaces together, and space at both ends: all of it is the user's.
    let (agreed, down, answer) = ("  yes,  write that one down \n", " put that one down,  not today\n", "ok so we need  Decision Teckets then ");
    let done = |tool: &str, args: Value| {
        let (got, refused) = call(&w, tool, &args);
        assert!(!refused, "{tool}: {got}");
        got
    };
    let wrote = done(WRITE, json!({ "name": C.0, "question": C.1, "cards": ["/records/first.md"], "users_words": agreed }));
    let id = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    // Another ticket, with steps of its own between this one's: they are no entries of this one.
    let other = write(&w, A, &[]);
    done(TAKE_UP, json!({ "ticket": id }));
    done(TAKE_UP, json!({ "ticket": other }));
    done(PUT_DOWN, json!({ "ticket": id, "users_words": down }));
    done(TAKE_UP, json!({ "ticket": id }));
    done(CLOSE, json!({ "ticket": id, "answer": answer }));

    let five = steps(&w, &id);
    let in_order: Vec<&str> = five.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(in_order, [kinds::DECISION_TICKET_WRITTEN, kinds::DECISION_TICKET_TAKEN_UP, kinds::DECISION_TICKET_PUT_DOWN, kinds::DECISION_TICKET_TAKEN_UP, kinds::DECISION_TICKET_CLOSED]);
    for (kind, holds) in &five {
        assert_eq!((holds["ticket"].as_str(), holds["name"].as_str(), holds["question"].as_str()), (Some(id.as_str()), Some(C.0), Some(C.1)), "{kind} names the ticket and its question");
    }
    assert_eq!(five[0].1["users_words"].as_str(), Some(agreed), "the words agreeing to it, character for character");
    assert_eq!(five[2].1["users_words"].as_str(), Some(down), "the words putting it down, character for character");
    assert_eq!(five[4].1["answer"].as_str(), Some(answer), "the answer, character for character");
}

/// Wherever a reply holds the id of a ticket in the store, it holds what that ticket is called too.
fn holds_no_bare_id(x: &Four, reply: &Value) {
    let text = reply.to_string();
    for (id, name) in [(&x.t, T), (&x.a, A.0), (&x.b, B.0), (&x.c, C.0), (&x.e, E.0)] {
        assert!(!text.contains(id.as_str()) || text.contains(name), "the reply holds the id {id} and not the name {name:?}: {text}");
    }
}

/// How a refusal calls a ticket: by its name, with its id beside it.
fn by_name(name: &str, id: &str) -> String {
    format!("\"{name}\" ({id})")
}

// The spec's orc:calls-one-by-its-name, "Calling one by its name", for the replies of these four acts.
// shows: tracker:decision-tickets
#[test]
fn every_reply_of_the_four_acts_holds_a_name_beside_each_id_in_it_a_refusal_about_a_ticket_that_exists_included() {
    let x = four("decision-take-names");
    let replies: std::cell::RefCell<Vec<Value>> = Default::default();
    // One call sent as the Orc sends it, which is to come back refused or not. Every reply is kept.
    let reply = |tool: &str, args: Value, refused: bool| {
        let (got, was) = call(&x.w, tool, &args);
        assert_eq!(was, refused, "{tool} {args}: {got}");
        replies.borrow_mut().push(got.clone());
        got
    };
    // A refusal, which is to call each of these tickets by its name beside its id.
    let refusal = |tool: &str, args: Value, about: &[(&str, &str)]| {
        let got = reply(tool, args, true);
        for (name, id) in about {
            assert!(got["why"].as_str().unwrap().contains(&by_name(name, id)), "the refusal does not call {id} by its name {name:?}: {got}");
        }
    };

    // Which can be taken now: each ticket's own name beside its id, and beside the id of what B and E wait on, the
    // name of a decision ticket and the title of a ticket that builds.
    let which = asked(&x.w);
    for said in [which.clone(), call(&x.w, OPEN, &json!({})).0] {
        let named: Vec<(Value, Value)> = said["open"].as_array().unwrap().iter().map(|d| (d["id"].clone(), d["name"].clone())).collect();
        assert_eq!(named, vec![(json!(x.a), json!(A.0)), (json!(x.b), json!(B.0)), (json!(x.c), json!(C.0)), (json!(x.e), json!(E.0))]);
        assert_eq!(to_take(&said), json!([{ "id": x.a, "name": A.0 }]));
        assert_eq!(stands(&said, &x.b).1, json!([{ "id": x.a, "name": A.0 }]));
        assert_eq!(stands(&said, &x.e).1, json!([{ "id": x.t, "name": T }]));
        holds_no_bare_id(&x, &said);
    }

    // Taking one up: the four refusals that are about a ticket that exists, and one that succeeds.
    refusal(TAKE_UP, json!({ "ticket": x.b }), &[(B.0, &x.b), (A.0, &x.a)]);
    refusal(TAKE_UP, json!({ "ticket": x.e }), &[(E.0, &x.e), (T, &x.t)]);
    refusal(TAKE_UP, json!({ "ticket": x.c }), &[(C.0, &x.c)]);
    refusal(TAKE_UP, json!({ "ticket": x.t }), &[(T, &x.t)]);
    let took = reply(TAKE_UP, json!({ "ticket": x.a }), false);
    assert_eq!((took["decision_ticket"]["id"].as_str(), took["decision_ticket"]["name"].as_str()), (Some(x.a.as_str()), Some(A.0)));

    // Putting one down.
    refusal(PUT_DOWN, json!({ "ticket": x.a, "users_words": "" }), &[(A.0, &x.a)]);
    refusal(PUT_DOWN, json!({ "ticket": x.b, "users_words": DOWN }), &[(B.0, &x.b)]);
    refusal(PUT_DOWN, json!({ "ticket": x.t, "users_words": DOWN }), &[(T, &x.t)]);
    let put = reply(PUT_DOWN, json!({ "ticket": x.a, "users_words": DOWN }), false);
    assert_eq!((put["decision_ticket"]["id"].as_str(), put["decision_ticket"]["name"].as_str()), (Some(x.a.as_str()), Some(A.0)));

    // Closing one: the reply holds the name of what the ticket waited on beside that one's id.
    refusal(CLOSE, json!({ "ticket": x.a, "answer": "" }), &[(A.0, &x.a)]);
    refusal(CLOSE, json!({ "ticket": x.t, "answer": ANSWER }), &[(T, &x.t)]);
    let closed = reply(CLOSE, json!({ "ticket": x.e, "answer": ANSWER }), false);
    assert_eq!((closed["decision_ticket"]["name"].as_str(), closed["decision_ticket"]["waits_on"].clone()), (Some(E.0), json!([{ "id": x.t, "name": T }])));
    let closed = reply(CLOSE, json!({ "ticket": x.b, "answer": "yes" }), false);
    assert_eq!((closed["decision_ticket"]["name"].as_str(), closed["decision_ticket"]["waits_on"].clone()), (Some(B.0), json!([{ "id": x.a, "name": A.0 }])));
    refusal(CLOSE, json!({ "ticket": x.b, "answer": "no" }), &[(B.0, &x.b)]);
    refusal(TAKE_UP, json!({ "ticket": x.b }), &[(B.0, &x.b)]);
    reply(OPEN, json!({}), false);

    let replies = replies.into_inner();
    assert_eq!(replies.len(), 16, "every reply made above is looked at");
    for reply in &replies {
        holds_no_bare_id(&x, reply);
    }
}
