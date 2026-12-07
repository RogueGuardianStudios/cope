//! The four things a review of the whole asked for, of what was built for spec 03, "Decision tickets, first cut":
//! an act that has taken its step never comes back as a refusal; a call of the wrong shape is refused and not
//! quietly changed; the ticket store's own record is told what a decision ticket waits on; and what a ticket was
//! written as waiting on and what still holds it have a name each.
//!
//! Each test is on a Gate whose ticket store is the in-memory stand-in. It asks the Tracker's acts, or sends a
//! call as the Orc would, one message in and one reply out, and then reads the store and the record directly.
//! Nothing here reaches inside either.

mod common;
use common::world::{world, World};
use cope_gate::decisions::{self, Asked};
use cope_gate::gate::lock;
use cope_gate::names::{kinds, senders, standings};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::io::Write;

/// The user's words agreeing to a ticket's question.
const AGREED: &str = "yes, write that one down";

const A: (&str, &str) = ("The standing word", "What does the user say once that holds until they take it back?");
const F: (&str, &str) = ("Waits on both kinds", "Is it held by each in turn?");

/// What the ticket that builds is called.
const T: &str = "The page lists the open decisions";

const OPEN: &str = "open_decision_tickets";

/// Where the answer to "where am I" holds the open decision tickets.
const LISTED: &str = "open_decision_tickets";

/// A ticket that builds, approved and not landed. Returns the name the store gave it.
fn builds(w: &World) -> String {
    let t = w.store.create(T, "what it delivers", &json!({ "checks": [], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[t.clone()]).unwrap();
    t
}

/// Ask the Tracker to write one, with the user's words agreeing to it. Returns the id the store gave it.
fn write(w: &World, (name, question): (&str, &str), waits_on: &[String]) -> String {
    let cards = vec!["/gate/tracker.md".to_string()];
    let said = decisions::write(&mut lock(&w.shared), &Asked { name, question, kind: None, cards: &cards, waits_on, users_words: AGREED }).unwrap();
    said["decision_ticket"]["id"].as_str().unwrap_or_else(|| panic!("the reply names no ticket: {said}")).to_string()
}

/// One call of a tool, sent as the Orc sends it: what the reply holds, and whether it came back marked as refused.
fn call(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    let text = reply["content"][0]["text"].as_str().unwrap_or_else(|| panic!("the reply holds no text: {reply}"));
    (serde_json::from_str(text).unwrap(), reply["isError"] == true)
}

/// One call that is to come back not marked as refused: what the reply holds.
fn done(w: &World, tool: &str, args: Value) -> Value {
    let (got, refused) = call(w, tool, args);
    assert!(!refused, "{tool}: {got}");
    got
}

/// GET `route` on the Gate's listener, as a browser asks: the status and what came back.
fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

const WRITE: &str = "write_decision_ticket";
const READ: &str = "read_decision_ticket";
const TAKE_UP: &str = "take_up_decision_ticket";
const PUT_DOWN: &str = "put_down_decision_ticket";
const CLOSE: &str = "close_decision_ticket";

/// The words the stand-in is made to fail with.
const DOWN: &str = "Beads could not be run";

/// Everything the store holds, of both kinds.
fn held(w: &World) -> (Vec<Value>, Vec<Value>) {
    (w.store.list().unwrap(), w.store.decisions().unwrap())
}

/// Who each entry is from and of what kind, from one place in the record on.
fn trail(w: &World, from: usize) -> Vec<(String, String)> {
    w.entries()[from..].iter().map(|e| (e["session"].as_str().unwrap().to_string(), e["kind"].as_str().unwrap().to_string())).collect()
}

fn of(who: &str, kind: &str) -> (String, String) {
    (who.to_string(), kind.to_string())
}

// ------------------------------------------------------------- an act that has taken its step is no refusal

const C: (&str, &str) = ("What a handoff holds", "Is a handoff written for work that was put down?");

/// The user's words for putting one down, and the answer one is closed with, a spelling slip included.
const PUT: &str = "put that one down, we will not get to it today";
const ANSWER: &str = "ok so we need Decision Teckets then";

// The stand-in's third way to be made to fail on purpose, which the test after this one rests on.
// shows: tracker:decision-tickets
#[test]
fn the_stand_in_can_be_made_to_let_changes_through_and_fail_every_reading_that_comes_after_the_next_change() {
    let w = world("decision-fixes-stand-in-readings");
    let t = builds(&w);
    let cards = vec!["/gate/tracker.md".to_string()];
    let a = w.store.write_decision(A.0, A.1, "Conversation", &cards, &[]).unwrap();
    let before = held(&w);

    // Set, it changes nothing until a change comes: each of the three readings answers as it did.
    w.store.fail_readings_after_the_next_change(Some(DOWN));
    assert_eq!(held(&w), before);
    assert_eq!(w.store.get(&a).unwrap()["name"], A.0);
    // The next change is let through, and every reading after it fails with the words given.
    w.store.claim(&a).unwrap();
    assert_eq!(w.store.list(), Err(DOWN.to_string()));
    assert_eq!(w.store.decisions(), Err(DOWN.to_string()));
    assert_eq!(w.store.get(&a), Err(DOWN.to_string()));
    assert_eq!(w.store.get(&t), Err(DOWN.to_string()));
    // Changes go on being let through, of every kind there is.
    w.store.put_down(&a).unwrap();
    w.store.claim(&a).unwrap();
    w.store.blocks(&a, &t).unwrap();
    w.store.set(&t, &json!({ "checks": [], "paths": ["src/**"], "plan": 2, "blocked_by": [] })).unwrap();
    let c = w.store.write_decision(C.0, C.1, "Conversation", &cards, &[]).unwrap();
    let u = w.store.create("Another that builds", "what it delivers", &json!({ "checks": [], "paths": [], "plan": 2, "blocked_by": [] })).unwrap();
    w.store.approve(&[u.clone()]).unwrap();
    w.store.close(&t, "landed at 4f2a9c1").unwrap();
    w.store.close_decision(&c, ANSWER).unwrap();
    assert_eq!(w.store.decisions(), Err(DOWN.to_string()), "and readings go on failing");

    // Unset again, readings answer, and the store holds every change that was let through.
    w.store.fail_readings_after_the_next_change(None);
    assert_eq!(w.store.get(&a).unwrap()["standing"], standings::TAKEN_UP);
    assert_eq!((w.store.get(&c).unwrap()["standing"].clone(), w.store.get(&c).unwrap()["answer"].clone()), (json!(standings::SETTLED), json!(ANSWER)));
    assert_eq!((w.store.get(&t).unwrap()["state"].clone(), w.store.get(&t).unwrap()["plan"].clone()), (json!("landed"), json!(2)));
    assert_eq!(w.store.get(&u).unwrap()["state"], "ready");
    w.store.put_down(&a).unwrap();
    assert_eq!(w.store.get(&a).unwrap()["standing"], standings::CAN_BE_TAKEN_NOW, "a change that comes once it is unset is followed by readings that answer");

    // A change that is refused is no change: readings set to fail after the next one still answer.
    w.store.fail_readings_after_the_next_change(Some(DOWN));
    w.store.claim("t-99").unwrap_err();
    assert_eq!(w.store.get(&a).unwrap()["standing"], standings::CAN_BE_TAKEN_NOW);
}

/// The one entry of `decision_ticket` in the reply of an act whose ticket could not be read back.
fn not_read_back(id: &str, name: &str) -> Value {
    json!({ "id": id, "name": name, "could_not_be_read_back": DOWN })
}

// Part 1: once the store holds an act's step and the record its entry, the act comes back as done, whatever
// happens to the reading its reply is made from.
// shows: tracker:decision-tickets
#[test]
fn each_of_the_four_acts_comes_back_as_done_where_its_step_was_taken_and_the_ticket_cannot_be_read_back_for_the_reply() {
    let w = world("decision-fixes-read-back");
    // One call sent as the Orc sends it, with the store made to fail every reading after its next change. It is
    // to come back not marked as refused, and the record is to hold the Tracker's entry for the step, then a
    // result, and no refusal. Readings answer again before this returns.
    let taken = |tool: &str, args: Value, kind: &str| {
        let from = w.entries().len();
        w.store.fail_readings_after_the_next_change(Some(DOWN));
        let (got, refused) = call(&w, tool, args);
        w.store.fail_readings_after_the_next_change(None);
        assert!(!refused, "{tool}: its step was taken, so it is no refusal: {got}");
        assert_eq!(got.get("refused"), None, "{tool}: {got}");
        assert_eq!(trail(&w, from), vec![of(senders::ORC, kinds::CALL), of(senders::TRACKER, kind), of(senders::ORC, kinds::RESULT)], "{tool}: the Tracker's entry for the step, then a result, and no refusal");
        assert_eq!(w.entries()[from + 2]["body"], got, "{tool}: the result in the record is the reply");
        got
    };

    // Writing one. The id is what the store gave it, which the store says once it can be read again.
    let got = taken(WRITE, json!({ "name": C.0, "question": C.1, "cards": ["/gate/tracker.md"], "users_words": AGREED }), kinds::DECISION_TICKET_WRITTEN);
    let kept = w.store.decisions().unwrap();
    assert_eq!(kept.len(), 1, "the ticket is there: {kept:?}");
    let c = kept[0]["id"].as_str().unwrap().to_string();
    assert_eq!((&kept[0]["name"], &kept[0]["question"], &kept[0]["standing"]), (&json!(C.0), &json!(C.1), &json!(standings::CAN_BE_TAKEN_NOW)));
    assert_eq!(got, json!({ "written": true, "decision_ticket": not_read_back(&c, C.0) }), "its flag, and exactly the id, the name and the store's words");
    // Sent again, it is refused as still open under that name: the first was written, and said so.
    let (again, refused) = call(&w, WRITE, json!({ "name": C.0, "question": C.1, "cards": ["/gate/tracker.md"], "users_words": AGREED }));
    assert!(refused && again["why"].as_str().unwrap().contains("is still open"), "{again}");

    // Taking it up.
    let got = taken(TAKE_UP, json!({ "ticket": c }), kinds::DECISION_TICKET_TAKEN_UP);
    assert_eq!(got, json!({ "taken_up": true, "decision_ticket": not_read_back(&c, C.0) }));
    assert_eq!(w.store.get(&c).unwrap()["standing"], standings::TAKEN_UP, "it is taken up");

    // Putting it down.
    let got = taken(PUT_DOWN, json!({ "ticket": c, "users_words": PUT }), kinds::DECISION_TICKET_PUT_DOWN);
    assert_eq!(got, json!({ "put_down": true, "decision_ticket": not_read_back(&c, C.0) }));
    assert_eq!(w.store.get(&c).unwrap()["standing"], standings::CAN_BE_TAKEN_NOW, "it can be taken now again");

    // Closing it with the answer.
    let got = taken(CLOSE, json!({ "ticket": c, "answer": ANSWER }), kinds::DECISION_TICKET_CLOSED);
    assert_eq!(got, json!({ "closed": true, "decision_ticket": not_read_back(&c, C.0) }));
    let settled = w.store.get(&c).unwrap();
    assert_eq!((&settled["standing"], settled["answer"].as_str()), (&json!(standings::SETTLED), Some(ANSWER)), "it is settled, with its answer");

    // The Tracker's own acts, as the Gate's own code calls them, give the same: done, and never an error.
    let d = write(&w, A, &[]);
    w.store.fail_readings_after_the_next_change(Some(DOWN));
    let got = decisions::take_up(&mut lock(&w.shared), &d);
    w.store.fail_readings_after_the_next_change(None);
    assert_eq!(got, Ok(json!({ "taken_up": true, "decision_ticket": not_read_back(&d, A.0) })));
}

// Part 1, the other side: in the usual reply `decision_ticket` has no key `could_not_be_read_back`, which is how
// a caller tells the two apart.
// shows: tracker:decision-tickets
#[test]
fn the_usual_reply_of_each_of_the_four_acts_holds_the_ticket_as_read_whole_and_no_key_could_not_be_read_back() {
    let w = world("decision-fixes-usual-reply");
    let wrote = done(&w, WRITE, json!({ "name": C.0, "question": C.1, "cards": ["/gate/tracker.md"], "users_words": AGREED }));
    let c = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    let replies = [
        ("written", wrote.clone()),
        ("taken_up", done(&w, TAKE_UP, json!({ "ticket": c }))),
        ("put_down", done(&w, PUT_DOWN, json!({ "ticket": c, "users_words": PUT }))),
        ("closed", done(&w, CLOSE, json!({ "ticket": c, "answer": ANSWER }))),
    ];
    for (flag, got) in replies {
        assert_eq!(got[flag], true, "{got}");
        let about = &got["decision_ticket"];
        assert_eq!(about.get("could_not_be_read_back"), None, "{flag}: {got}");
        assert_eq!((&about["id"], &about["name"]), (&json!(c), &json!(C.0)), "{flag}: the id and the name sit where they sit in the other reply");
        assert!(about["standing"].is_string() && about["question"] == C.1, "{flag}: it holds the ticket as it is read whole: {got}");
    }
}

// Part 1, the edge before it: an act whose first reading fails has taken no step. It is refused as it was, and
// changes nothing.
// shows: tracker:decision-tickets
#[test]
fn an_act_whose_first_reading_fails_before_any_step_is_refused_in_the_stores_words_and_changes_nothing() {
    let w = world("decision-fixes-first-reading");
    let c = write(&w, C, &[]);
    let d = write(&w, A, &[]);
    done(&w, TAKE_UP, json!({ "ticket": d }));
    let before = held(&w);

    let four = [
        (WRITE, json!({ "name": F.0, "question": F.1, "cards": ["/gate/tracker.md"], "users_words": AGREED })),
        (TAKE_UP, json!({ "ticket": c })),
        (PUT_DOWN, json!({ "ticket": d, "users_words": PUT })),
        (CLOSE, json!({ "ticket": c, "answer": ANSWER })),
    ];
    for (tool, args) in four {
        let from = w.entries().len();
        *w.store.fail.lock().unwrap() = Some(DOWN.into());
        let (got, refused) = call(&w, tool, args);
        *w.store.fail.lock().unwrap() = None;
        assert!(refused, "{tool}: {got}");
        assert_eq!(got, json!({ "refused": true, "why": DOWN }), "{tool}: refused in the store's words");
        assert_eq!(trail(&w, from), vec![of(senders::ORC, kinds::CALL), of(senders::ORC, kinds::REFUSAL)], "{tool}: a refusal, and no entry from the Tracker");
        assert_eq!(held(&w), before, "{tool}: nothing was changed");
    }
}

// ------------------------------------------------------- the store is told what a decision ticket waits on

const B: (&str, &str) = ("Taking a change back", "May a change that was adopted be taken back?");

/// The words `blocks` is made to fail with.
const NOT_TOLD: &str = "Beads said: Error: the dependency could not be added";

/// What the stand-in was told through `blocks`: each a ticket, and one it waits on.
fn told(w: &World) -> Vec<(String, String)> {
    w.store.told_through_blocks()
}

fn edge(waits: &str, on: &str) -> (String, String) {
    (waits.to_string(), on.to_string())
}

// Part 3, the stand-in's half, so that both keepers go on behaving alike: it remembers what `blocks` tells it,
// and refuses a plain close of one that still waits, as Beads does.
// shows: tracker:decision-tickets
#[test]
fn the_stand_in_remembers_what_blocks_tells_it_and_refuses_a_plain_close_of_one_that_still_waits_while_a_forced_close_closes_it() {
    let w = world("decision-fixes-stand-in-blocks");
    let t = builds(&w);
    let cards = vec!["/gate/tracker.md".to_string()];
    let a = w.store.write_decision(A.0, A.1, "Conversation", &cards, &[]).unwrap();
    let b = w.store.write_decision(B.0, B.1, "Conversation", &cards, &[a.clone(), t.clone()]).unwrap();

    // A wait that was never told through `blocks` is kept in COPE's block alone. The stand-in holds no edge for
    // it, and it does not stop a plain close, as it would not in Beads.
    let never = w.store.write_decision("Never told through blocks", "Is a plain close of it stopped?", "Conversation", &cards, &[a.clone()]).unwrap();
    assert_eq!(told(&w), vec![]);
    assert_eq!(w.store.get(&never).unwrap()["standing"], standings::WAITING);
    w.store.close(&never, "no").unwrap();
    assert_eq!(w.store.get(&never).unwrap()["standing"], standings::SETTLED);

    // What it is told, it remembers. Told the same twice, it holds the one edge.
    w.store.blocks(&b, &a).unwrap();
    w.store.blocks(&b, &t).unwrap();
    w.store.blocks(&b, &a).unwrap();
    assert_eq!(told(&w), vec![edge(&b, &a), edge(&b, &t)]);
    // An id nobody knows, on either side, is refused, and nothing of it is remembered.
    assert!(w.store.blocks(&b, "t-99").unwrap_err().contains("there is no ticket called t-99"));
    assert!(w.store.blocks("t-99", &a).unwrap_err().contains("there is no ticket called t-99"));
    assert_eq!(told(&w), vec![edge(&b, &a), edge(&b, &t)]);

    // A plain close of B, which still waits on two that are not closed, is refused in words like Beads's, and
    // nothing is changed.
    let before = held(&w);
    let said = w.store.close(&b, ANSWER).unwrap_err();
    assert!(said.contains("cannot close blocked issue"), "{said}");
    assert_eq!(held(&w), before, "B stays open, and so does everything else");
    // With one of the two closed it still waits on the other, and is still refused.
    w.store.close(&t, "landed at 4f2a9c1").unwrap();
    assert!(w.store.close(&b, ANSWER).unwrap_err().contains("cannot close blocked issue"));
    assert_eq!(w.store.get(&b).unwrap()["standing"], standings::WAITING);

    // `close_decision` closes it all the same, keeps the answer, and leaves what it waited on as it was.
    let a_was = w.store.get(&a).unwrap();
    w.store.close_decision(&b, ANSWER).unwrap();
    let settled = w.store.get(&b).unwrap();
    assert_eq!((&settled["standing"], settled["answer"].as_str()), (&json!(standings::SETTLED), Some(ANSWER)));
    assert_eq!(w.store.get(&a).unwrap(), a_was, "A is still open");
    assert_eq!(told(&w), vec![edge(&b, &a), edge(&b, &t)], "and what it was told stands");

    // A plain close of one whose waits are all closed is accepted. It may be told of a wait on one already closed.
    let later = w.store.write_decision("Waits on what is closed", "Is a plain close of it accepted?", "Conversation", &cards, &[a.clone(), t.clone()]).unwrap();
    w.store.blocks(&later, &a).unwrap();
    w.store.blocks(&later, &t).unwrap();
    assert!(w.store.close(&later, "yes").unwrap_err().contains("cannot close blocked issue"), "A is not closed yet");
    w.store.close(&a, "yes").unwrap();
    w.store.close(&later, "yes").unwrap();
    assert_eq!(w.store.get(&later).unwrap()["answer"], "yes");

    // Only `blocks` is made to fail: it fails with the words given and remembers nothing, and everything else
    // answers as it did.
    let c = w.store.write_decision(C.0, C.1, "Conversation", &cards, &[]).unwrap();
    let edges = told(&w);
    *w.store.fail_blocks.lock().unwrap() = Some(NOT_TOLD.into());
    assert_eq!(w.store.blocks(&c, &b), Err(NOT_TOLD.to_string()));
    assert_eq!(told(&w), edges);
    w.store.claim(&c).unwrap();
    w.store.put_down(&c).unwrap();
    assert_eq!(w.store.get(&c).unwrap()["standing"], standings::CAN_BE_TAKEN_NOW);
    assert_eq!(w.store.decisions().unwrap().len(), 5);
    *w.store.fail_blocks.lock().unwrap() = None;
    w.store.blocks(&c, &b).unwrap();
    assert_eq!(told(&w).last(), Some(&edge(&c, &b)));
}

/// What a write is sent with, as the Orc sends it.
fn asked(name: &str, question: &str, waits_on: &[&String]) -> Value {
    json!({ "name": name, "question": question, "cards": ["/gate/tracker.md"], "waits_on": waits_on, "users_words": AGREED })
}

/// The Tracker's entry in the record for the write of one ticket: what it holds.
fn write_recorded(w: &World, id: &str) -> Value {
    let all: Vec<Value> = w.entries().into_iter().filter(|e| e["session"] == senders::TRACKER && e["kind"] == kinds::DECISION_TICKET_WRITTEN && e["body"]["ticket"] == id).collect();
    assert_eq!(all.len(), 1, "one write of {id}, one entry: {all:?}");
    all[0]["body"].clone()
}

// Part 3: the act that writes one tells the store, through `blocks`, each ticket it waits on, as is done for a
// ticket that builds. So the store refuses a plain close of one that still waits, and the act closes it all the
// same.
// shows: tracker:decision-tickets
#[test]
fn the_act_that_writes_one_tells_the_store_what_it_waits_on_so_a_plain_close_is_refused_and_the_act_closes_it_all_the_same() {
    let w = world("decision-fixes-told");
    let t = builds(&w);
    let a = write(&w, A, &[]);
    assert_eq!(told(&w), vec![], "A waits on nothing, so the store was told nothing");

    // B waits on A and on T, a ticket that builds. The store was told exactly that, and nothing else.
    let wrote = done(&w, WRITE, asked(B.0, B.1, &[&a, &t]));
    let b = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    assert_eq!(told(&w), vec![edge(&b, &a), edge(&b, &t)]);
    // Nothing failed, so neither the reply nor the Tracker's entry in the record has the key at all, and each is
    // what it was before the store was told.
    assert_eq!(wrote.get("store_not_told_of"), None, "{wrote}");
    assert_eq!(wrote, json!({ "written": true, "decision_ticket": decisions::read(&lock(&w.shared), &b).unwrap() }));
    assert_eq!(write_recorded(&w, &b), json!({ "ticket": b, "name": B.0, "question": B.1, "cards": ["/gate/tracker.md"], "waits_on": [a, t], "users_words": AGREED }));

    // A plain close of B through the store is refused, and B stays open.
    let (a_was, t_was, b_was) = (w.store.get(&a).unwrap(), w.store.get(&t).unwrap(), w.store.get(&b).unwrap());
    let said = w.store.close(&b, ANSWER).unwrap_err();
    assert!(said.contains("cannot close blocked issue"), "{said}");
    assert_eq!(w.store.get(&b).unwrap(), b_was, "B is as it was: open, and waiting");
    assert_eq!(b_was["standing"], standings::WAITING);

    // The act closes it with its answer, kept character for character, and A and T are as they were.
    let spaced = "  ok so we need  Decision Teckets then \n";
    let closed = done(&w, CLOSE, json!({ "ticket": b, "answer": spaced }));
    assert_eq!((&closed["closed"], &closed["decision_ticket"]["standing"], closed["decision_ticket"]["answer"].as_str()), (&json!(true), &json!(standings::SETTLED), Some(spaced)), "{closed}");
    assert_eq!(w.store.get(&b).unwrap()["answer"].as_str(), Some(spaced), "it is kept on the ticket in the store");
    assert_eq!((w.store.get(&a).unwrap(), w.store.get(&t).unwrap()), (a_was, t_was), "A is still open and T is still to be built");
}

// Part 3, where telling the store fails after the ticket is written: the ticket stands and still waits, the act
// is no refusal, and its reply and its entry in the record say which wait the store could not be told of.
// shows: tracker:decision-tickets
#[test]
fn where_the_store_cannot_be_told_of_a_wait_the_ticket_stands_and_waits_and_the_reply_and_the_record_say_which() {
    let w = world("decision-fixes-not-told");
    let t = builds(&w);
    let a = write(&w, A, &[]);
    *w.store.fail_blocks.lock().unwrap() = Some(NOT_TOLD.into());

    // C waits on A. It comes back as written and not refused.
    let (from, tickets) = (w.entries().len(), held(&w).1.len());
    let wrote = done(&w, WRITE, asked(C.0, C.1, &[&a]));
    let c = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    assert_eq!(wrote["written"], true, "{wrote}");
    assert_eq!(held(&w).1.len(), tickets + 1, "it was written once, and nothing was undone");
    // It stands as waiting on A, as COPE works it out, in the store and wherever it is read.
    let kept = w.store.get(&c).unwrap();
    assert_eq!((&kept["standing"], &kept["waits_on"], &kept["still_waits_on"]), (&json!(standings::WAITING), &json!([a]), &json!([a])), "{kept}");
    let whole = decisions::read(&lock(&w.shared), &c).unwrap();
    assert_eq!((&whole["standing"], &whole["waits_on"]), (&json!(standings::WAITING), &json!([{ "id": a, "name": A.0 }])));
    let listed = decisions::can_be_taken_now(&lock(&w.shared)).unwrap();
    assert_eq!(listed["can_be_taken_now"], json!([{ "id": a, "name": A.0 }]), "C is not one that can be taken now");
    // The reply says which wait the store could not be told of: A's id, A's name, and the store's words.
    let not_told = json!([{ "id": a, "name": A.0, "why": NOT_TOLD }]);
    assert_eq!(wrote, json!({ "written": true, "decision_ticket": whole, "store_not_told_of": not_told }));
    // And so does the Tracker's entry in the record, which is followed by a result and no refusal.
    assert_eq!(trail(&w, from), vec![of(senders::ORC, kinds::CALL), of(senders::TRACKER, kinds::DECISION_TICKET_WRITTEN), of(senders::ORC, kinds::RESULT)]);
    assert_eq!(write_recorded(&w, &c), json!({ "ticket": c, "name": C.0, "question": C.1, "cards": ["/gate/tracker.md"], "waits_on": [a], "users_words": AGREED, "store_not_told_of": not_told }));
    // The stand-in holds no edge for C.
    assert_eq!(told(&w), vec![]);

    // One that waits on two: the act goes on to the second after the store could not be told of the first, and
    // each is said, in the order given, A by its name and T by what the ticket that builds is called.
    let wrote = done(&w, WRITE, asked(F.0, F.1, &[&a, &t]));
    let f = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    let both = json!([{ "id": a, "name": A.0, "why": NOT_TOLD }, { "id": t, "name": T, "why": NOT_TOLD }]);
    assert_eq!((&wrote["written"], &wrote["store_not_told_of"], &write_recorded(&w, &f)["store_not_told_of"]), (&json!(true), &both, &both), "{wrote}");
    // One that waits on nothing has nothing the store could not be told of, and says nothing of it.
    let wrote = done(&w, WRITE, asked("Waits on nothing", "Is anything said of the store?", &[]));
    let id = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    assert_eq!((wrote.get("store_not_told_of"), write_recorded(&w, &id).get("store_not_told_of")), (None, None), "{wrote}");

    // Where the ticket cannot be read back either, the reply holds both: it was written, which wait the store
    // could not be told of, and that it could not be read back.
    w.store.fail_readings_after_the_next_change(Some(DOWN));
    let (wrote, refused) = call(&w, WRITE, asked(B.0, B.1, &[&a]));
    w.store.fail_readings_after_the_next_change(None);
    assert!(!refused, "{wrote}");
    let b = w.store.decisions().unwrap().into_iter().find(|d| d["name"] == B.0).expect("B is in the store")["id"].as_str().unwrap().to_string();
    assert_eq!(wrote, json!({ "written": true, "decision_ticket": not_read_back(&b, B.0), "store_not_told_of": not_told }));

    // With `blocks` answering again the store is told as before. Nothing that was written while it failed is
    // tried again: the stand-in holds the one new edge and no other.
    *w.store.fail_blocks.lock().unwrap() = None;
    let wrote = done(&w, WRITE, asked("Written once it answers", "Is the store told again?", &[&c]));
    let id = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    assert_eq!(wrote.get("store_not_told_of"), None, "{wrote}");
    assert_eq!(told(&w), vec![edge(&id, &c)]);
    // C, whose wait the store was never told of, is closed by the act as any open one is.
    assert_eq!(done(&w, CLOSE, json!({ "ticket": c, "answer": ANSWER }))["decision_ticket"]["standing"], standings::SETTLED);
}

// ------------------------------------------------------------------------------- a call of the wrong shape

/// A call the Desk is to refuse itself, before the Tracker is asked anything. It comes back marked as refused,
/// the store holds what it held, and the record holds the call and its refusal with no entry from the Tracker.
/// The Tracker's first step in every act is to read the store, so the same call is sent again with the store made
/// to fail: it is refused in the same words, and not in the store's. Returns those words.
fn refused_at_the_desk(w: &World, tool: &str, args: Value) -> String {
    let (from, before) = (w.entries().len(), held(w));
    let (got, refused) = call(w, tool, args.clone());
    assert!(refused, "{tool} {args}: it comes back marked as refused: {got}");
    assert_eq!(got["refused"], true, "{tool} {args}: {got}");
    assert_eq!(held(w), before, "{tool} {args}: nothing was written and nothing was changed");
    assert_eq!(trail(w, from), vec![of(senders::ORC, kinds::CALL), of(senders::ORC, kinds::REFUSAL)], "{tool} {args}: the record holds a refusal, and no entry from the Tracker");
    assert_eq!(w.entries()[from + 1]["body"], got, "{tool} {args}");

    *w.store.fail.lock().unwrap() = Some(DOWN.into());
    let again = call(w, tool, args.clone());
    *w.store.fail.lock().unwrap() = None;
    assert_eq!(again, (got.clone(), true), "{tool} {args}: the Tracker was not asked, so a store that cannot be asked changes nothing about the refusal");
    got["why"].as_str().unwrap_or_else(|| panic!("{tool} {args}: the refusal gives no reason: {got}")).to_string()
}

/// What a refusal says of an argument that must be a list of strings, and of one that must be a string.
fn a_list(argument: &str) -> String {
    format!("`{argument}` must be a list in which every entry is a string")
}

fn a_string(argument: &str) -> String {
    format!("`{argument}` must be a string")
}

// Part 2, for the tool that writes one: what it is given is read strictly.
// shows: tracker:decision-tickets
#[test]
fn a_write_given_an_argument_in_a_shape_the_tool_does_not_take_is_refused_naming_it_and_nothing_is_written() {
    let w = world("decision-fixes-shape-write");
    let a = write(&w, A, &[]);
    // A call that is written as it stands: each of those below is this one with one argument given wrongly.
    let sound = |name: &str| json!({ "name": name, "question": F.1, "cards": ["/gate/tracker.md"], "users_words": AGREED });
    let with = |argument: &str, given: Value| {
        let mut args = sound(F.0);
        args[argument] = given;
        args
    };

    // What it waits on, and the cards it came from: each a list in which every entry is a string.
    let lists = [
        ("waits_on", json!(a)),
        ("waits_on", json!([{ "id": a }])),
        ("waits_on", json!([a, 7])),
        ("cards", json!("/gate/tracker.md")),
        ("cards", json!(["/gate/tracker.md", 7])),
        ("cards", json!({ "card": "/gate/tracker.md" })),
    ];
    for (argument, given) in lists {
        let why = refused_at_the_desk(&w, WRITE, with(argument, given.clone()));
        assert!(why.contains(&a_list(argument)), "{argument} given as {given}: the refusal names the argument and the shape it must have: {why}");
    }
    // Its type, its name, its question and the user's words: each a string.
    for (argument, given) in [("type", json!(7)), ("name", json!(7)), ("question", json!([F.1])), ("users_words", json!(true)), ("users_words", json!({ "said": AGREED }))] {
        let why = refused_at_the_desk(&w, WRITE, with(argument, given.clone()));
        assert!(why.contains(&a_string(argument)), "{argument} given as {given}: the refusal names the argument and the shape it must have: {why}");
    }
    // Two given wrongly are both named.
    let mut two = with("waits_on", json!(a));
    two["type"] = json!(7);
    let why = refused_at_the_desk(&w, WRITE, two);
    assert!(why.contains(&a_list("waits_on")) && why.contains(&a_string("type")), "{why}");

    // An argument that is left out, or given as null, is left out. No `waits_on` is a ticket that waits on nothing.
    let before = held(&w).1.len();
    for (name, args) in [(F.0, sound(F.0)), ("Given as null", with("waits_on", Value::Null))] {
        let mut args = args;
        args["name"] = json!(name);
        let wrote = done(&w, WRITE, args);
        assert_eq!((&wrote["written"], &wrote["decision_ticket"]["name"]), (&json!(true), &json!(name)), "{wrote}");
        assert_eq!((&wrote["decision_ticket"]["waits_on"], &wrote["decision_ticket"]["standing"]), (&json!([]), &json!(standings::CAN_BE_TAKEN_NOW)), "{wrote}");
    }
    // No type is the one type there is.
    let mut untyped = with("type", Value::Null);
    untyped["name"] = json!("Its type given as null");
    assert_eq!(done(&w, WRITE, untyped)["decision_ticket"]["type"], "Conversation");
    assert_eq!(held(&w).1.len(), before + 3, "each of the three was written, so each refusal above was for its one argument");

    // No `cards` is still refused by the Tracker, as given no cards, and not by the Desk for its shape.
    for none in [Value::Null, json!([])] {
        let mut args = with("cards", none);
        args["name"] = json!("Given no cards");
        let (got, refused) = call(&w, WRITE, args);
        assert!(refused, "{got}");
        let why = got["why"].as_str().unwrap();
        assert!(why.contains("it is given no cards") && !why.contains("must be a list"), "{why}");
    }
    let mut left_out = sound("Given no cards");
    left_out.as_object_mut().unwrap().remove("cards");
    let (got, refused) = call(&w, WRITE, left_out);
    assert!(refused && got["why"].as_str().unwrap().contains("it is given no cards"), "{got}");
    assert_eq!(held(&w).1.len(), before + 3);
}

// Part 2, for the four tools that take a ticket: read as strictly, and with none named they say so in the words
// every other tool uses.
// shows: tracker:decision-tickets
#[test]
fn the_four_tools_that_take_a_ticket_refuse_one_given_in_the_wrong_shape_and_say_no_ticket_was_named_where_none_is() {
    let w = world("decision-fixes-shape-ticket");
    let a = write(&w, A, &[]);
    let c = write(&w, F, &[]);
    done(&w, TAKE_UP, json!({ "ticket": c }));

    for tool in [READ, TAKE_UP, PUT_DOWN, CLOSE] {
        // What else the tool is given is sound, so the ticket is all that is wrong with the call.
        let rest = |ticket: Value| {
            let mut args = json!({ "users_words": "put that one down", "answer": "yes" });
            if !ticket.is_null() {
                args["ticket"] = ticket;
            }
            args
        };
        for none in [Value::Null, json!("")] {
            assert_eq!(refused_at_the_desk(&w, tool, rest(none.clone())), "no ticket was named", "{tool}, given {none} as its ticket");
        }
        assert_eq!(refused_at_the_desk(&w, tool, json!({ "ticket": null, "users_words": "put that one down", "answer": "yes" })), "no ticket was named", "{tool}, given null as its ticket");
        for wrong in [json!(7), json!([c]), json!({ "id": c })] {
            let why = refused_at_the_desk(&w, tool, rest(wrong.clone()));
            assert!(why.contains(&a_string("ticket")), "{tool}, given {wrong} as its ticket: {why}");
        }
    }

    // The user's words for putting one down, and the answer one is closed with: each a string.
    let why = refused_at_the_desk(&w, PUT_DOWN, json!({ "ticket": c, "users_words": ["put that one down"] }));
    assert!(why.contains(&a_string("users_words")), "{why}");
    let why = refused_at_the_desk(&w, CLOSE, json!({ "ticket": a, "answer": 7 }));
    assert!(why.contains(&a_string("answer")), "{why}");

    // Left out, each is left out, and the Tracker refuses as it did: C stays taken up and A stays open.
    for (tool, args, says) in [(PUT_DOWN, json!({ "ticket": c }), "is put down only with the user's words saying so"), (CLOSE, json!({ "ticket": a, "answer": null }), "is closed only with the answer in the user's words")] {
        let (got, refused) = call(&w, tool, args);
        assert!(refused && got["why"].as_str().unwrap().contains(says), "{tool}: {got}");
    }
    // Given rightly, each of the four is carried out.
    assert_eq!(done(&w, READ, json!({ "ticket": c }))["standing"], standings::TAKEN_UP);
    assert_eq!(done(&w, PUT_DOWN, json!({ "ticket": c, "users_words": "put that one down" }))["put_down"], true);
    assert_eq!(done(&w, TAKE_UP, json!({ "ticket": c }))["taken_up"], true);
    assert_eq!(done(&w, CLOSE, json!({ "ticket": a, "answer": "yes" }))["closed"], true);
}

// ---------------------------------------------------------------------------------- two names for two things

// Part 4: everything a ticket was written as waiting on is `waits_on`, where one is read whole and in an act's
// reply. What still holds it is `still_waits_on`, in every listing of the open ones.
// shows: tracker:decision-tickets, desk:lists-open-decision-tickets
#[test]
fn one_read_whole_gives_all_it_was_written_as_waiting_on_and_every_listing_gives_what_still_holds_it_under_a_name_of_its_own() {
    let w = world("decision-fixes-two-names");
    let t = builds(&w);
    let a = write(&w, A, &[]);
    let wrote = done(&w, "write_decision_ticket", json!({ "name": F.0, "question": F.1, "cards": ["/gate/tracker.md"], "waits_on": [a, t], "users_words": AGREED }));
    let f = wrote["decision_ticket"]["id"].as_str().unwrap().to_string();
    // T is closed the way a landing closes it, so it holds F no longer. A still does.
    w.store.close(&t, "landed at 4f2a9c1").unwrap();

    // Read whole, and in the reply of the act that wrote it: both, each by id and name, under `waits_on`.
    let both = json!([{ "id": a, "name": A.0 }, { "id": t, "name": T }]);
    assert_eq!(wrote["decision_ticket"]["waits_on"], both, "{wrote}");
    assert_eq!(decisions::read(&lock(&w.shared), &f).unwrap()["waits_on"], both);
    assert_eq!(done(&w, "read_decision_ticket", json!({ "ticket": f }))["waits_on"], both);

    // In a listing: A alone, by id and name, under `still_waits_on`, and no key `waits_on` at all.
    let entry = json!({ "id": f, "name": F.0, "standing": standings::WAITING, "still_waits_on": [{ "id": a, "name": A.0 }] });
    // Each is asked for in a statement of its own, so that the Gate is let go of before the next asks for it.
    let tracker = decisions::can_be_taken_now(&lock(&w.shared)).unwrap()["open"].clone();
    let tool = done(&w, OPEN, json!({}))["open"].clone();
    let where_am_i = done(&w, "where_am_i", json!({}))[LISTED].clone();
    let page = cope_gate::api::state(&lock(&w.shared))["situation"][LISTED].clone();
    for (which, listed) in [("the Tracker's own answer", tracker), ("the Orc's tool", tool), ("where am I", where_am_i), ("what the page reads", page)] {
        let open = listed.as_array().unwrap_or_else(|| panic!("{which} lists no open ones: {listed}"));
        assert_eq!(open.len(), 2, "{which}: A and F are the open ones: {listed}");
        let one = open.iter().find(|d| d["id"] == f.as_str()).unwrap_or_else(|| panic!("{which} does not list F: {listed}"));
        assert_eq!(*one, entry, "{which}");
        for d in open {
            assert!(d.get("waits_on").is_none(), "{which}: an entry of the listing has the key `waits_on`: {d}");
            assert!(d["still_waits_on"].is_array(), "{which}: an entry of the listing has no `still_waits_on`: {d}");
        }
    }
}

// Part 4, the page itself: it reads the listing's key by its new name. Reading the old one, it would silently
// stop showing what a waiting ticket waits on, with every other check passing.
// shows: tracker:decision-tickets, desk:lists-open-decision-tickets
#[test]
fn the_page_the_gate_serves_reads_still_waits_on_and_reads_waits_on_nowhere() {
    let w = world("decision-fixes-page");
    let (code, page) = get(&w, "/");
    assert_eq!(code, 200);
    assert!(page.contains("still_waits_on"), "the page does not read `still_waits_on`");
    assert!(!page.contains(".waits_on"), "the page still reads `.waits_on`");
}
