//! Three acts of the store of tickets, for the spec "The first pass of fixes from the walk": a ticket that builds
//! is put back to ready, a ticket is withdrawn, and a ticket's title and what it delivers are changed.
//!
//! Each is asked through the one opening the rest of the Gate uses, and each is run twice: on the in-memory store,
//! and on Beads itself, the real `bd` program, in a made-up folder. The tests on Beads fail where `bd` is not on
//! the machine. Nothing here reaches inside a store.

use cope_gate::names::states;
use cope_gate::tracker::{Beads, InMemory, Tickets};
use serde_json::{json, Value};
use std::path::PathBuf;

/// What COPE keeps on a ticket beyond its title and what it delivers.
fn cope(blocked_by: &[&str]) -> Value {
    json!({ "checks": [{ "program": "cargo", "args": ["test"] }], "paths": ["src/**"], "pointers": ["/gate/tracker.md"], "spec": "/spec.md", "plan": 7, "blocked_by": blocked_by })
}

fn state(store: &dyn Tickets, name: &str) -> String {
    store.get(name).unwrap()["state"].as_str().unwrap().to_string()
}

/// A store that was written before the three acts were: it writes none of them itself, and hands everything it
/// always had on to the in-memory store.
struct Older(InMemory);

impl Tickets for Older {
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
        self.0.get(name)
    }
}

#[test]
fn a_store_that_writes_none_of_the_three_acts_refuses_each_and_changes_nothing() {
    let store = Older(InMemory::default());
    let a = store.create("A", "what A delivers", &cope(&[])).unwrap();
    store.approve(&[a.clone()]).unwrap();
    store.claim(&a).unwrap();
    let before = store.get(&a).unwrap();
    assert_eq!(before["state"], "building");

    assert!(store.back_to_ready(&a).is_err(), "putting a ticket back to ready is refused by a store that has no such act");
    assert!(store.withdraw(&a).is_err(), "withdrawing is refused by a store that has no such act");
    assert!(store.reword(&a, "A, put right", "what A delivers, put right").is_err(), "new words are refused by a store that has no such act");
    assert_eq!(store.get(&a).unwrap(), before, "a refused act changes nothing");
}

/// Beads itself, the real `bd` program, in a made-up folder of its own that is taken away afterwards. Where `bd`
/// is not on the machine the first thing written to it fails, and the test with it.
struct MadeUp {
    folder: PathBuf,
    store: Beads,
}

impl Drop for MadeUp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn beads(name: &str) -> MadeUp {
    let folder = std::env::temp_dir().join(format!("cope-tracker-acts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let store = Beads::new(&folder, &json!({}));
    MadeUp { folder, store }
}

/// A, waiting on nothing; B, waiting on A, with the store's own record told so. Both approved.
fn a_and_b(store: &dyn Tickets) -> (String, String) {
    let a = store.create("A", "what A delivers", &cope(&[])).expect("the store could not be written to; on Beads, is the bd program on this machine?");
    let b = store.create("B", "what B delivers", &cope(&[&a])).unwrap();
    store.blocks(&b, &a).unwrap();
    store.approve(&[a.clone(), b.clone()]).unwrap();
    (a, b)
}

// ------------------------------------------------------------------------------------------ back to ready

fn a_ticket_that_builds_is_put_back_to_ready(store: &dyn Tickets) {
    let (a, b) = a_and_b(store);
    store.claim(&a).unwrap();
    assert_eq!(state(store, &a), "building");
    let b_before = store.get(&b).unwrap();

    store.back_to_ready(&a).unwrap();
    assert_eq!(state(store, &a), "ready", "it reads as ready again");
    assert_eq!(store.get(&a).unwrap()["blocked_by"], json!([]), "what it waits on is as it was");
    assert_eq!(store.get(&b).unwrap(), b_before, "the ticket that waits on it is as it was, still blocked");
    assert_eq!(b_before["state"], "blocked");

    store.claim(&a).unwrap();
    assert_eq!(state(store, &a), "building", "a builder can be started on it afresh");
}

#[test]
fn a_ticket_that_builds_is_put_back_to_ready_in_memory() {
    a_ticket_that_builds_is_put_back_to_ready(&InMemory::default());
}

#[test]
fn a_ticket_that_builds_is_put_back_to_ready_in_beads() {
    a_ticket_that_builds_is_put_back_to_ready(&beads("back").store);
}

fn only_a_ticket_that_builds_is_put_back_to_ready(store: &dyn Tickets) {
    let (a, b) = a_and_b(store);
    let p = store.create("P", "not yet approved", &cope(&[])).unwrap();
    for (name, was) in [(&a, "ready"), (&b, "blocked"), (&p, "proposed")] {
        assert!(store.back_to_ready(name).is_err(), "a ticket that is {was} is not one that builds");
        assert_eq!(state(store, name), was, "and it is left {was}");
    }
    store.claim(&a).unwrap();
    store.close(&a, "landed").unwrap();
    assert!(store.back_to_ready(&a).is_err(), "a ticket that has landed is not one that builds");
    assert_eq!(state(store, &a), "landed");
    assert!(store.back_to_ready("no-such-ticket").is_err());
}

#[test]
fn only_a_ticket_that_builds_is_put_back_to_ready_in_memory() {
    only_a_ticket_that_builds_is_put_back_to_ready(&InMemory::default());
}

#[test]
fn only_a_ticket_that_builds_is_put_back_to_ready_in_beads() {
    only_a_ticket_that_builds_is_put_back_to_ready(&beads("back-only").store);
}

// ---------------------------------------------------------------------------------------------- withdrawn

#[test]
fn withdrawn_is_a_state_of_its_own_beside_the_five() {
    assert_eq!(states::WITHDRAWN, "withdrawn");
    for other in [states::PROPOSED, states::BLOCKED, states::READY, states::BUILDING, states::LANDED] {
        assert_ne!(states::WITHDRAWN, other);
    }
}

/// Everything a ticket reads as, but its state.
fn but_its_state(mut ticket: Value) -> Value {
    ticket.as_object_mut().unwrap().remove("state");
    ticket
}

fn a_withdrawn_ticket_is_kept_and_reads_as_withdrawn(store: &dyn Tickets) {
    // One ticket in each state a ticket can be withdrawn from.
    let (ready, blocked) = a_and_b(store);
    let proposed = store.create("P", "not yet approved", &cope(&[])).unwrap();
    let building = store.create("C", "being built", &cope(&[])).unwrap();
    store.approve(&[building.clone()]).unwrap();
    store.claim(&building).unwrap();

    for (name, was) in [(&proposed, "proposed"), (&blocked, "blocked"), (&building, "building"), (&ready, "ready")] {
        let before = store.get(name).unwrap();
        assert_eq!(before["state"], was);
        store.withdraw(name).unwrap();
        let after = store.get(name).unwrap();
        assert_eq!(after["state"], "withdrawn", "a ticket that was {was} reads as withdrawn");
        assert_eq!(but_its_state(after), but_its_state(before), "it is kept, with everything it held and what it waits on");
    }
    let list = store.list().unwrap();
    assert_eq!(list.len(), 4, "every withdrawn ticket is still among the tickets");
    assert!(list.iter().all(|t| t["state"] == "withdrawn"), "and reads as withdrawn there too: {list:?}");
}

#[test]
fn a_withdrawn_ticket_is_kept_and_reads_as_withdrawn_in_memory() {
    a_withdrawn_ticket_is_kept_and_reads_as_withdrawn(&InMemory::default());
}

#[test]
fn a_withdrawn_ticket_is_kept_and_reads_as_withdrawn_in_beads() {
    a_withdrawn_ticket_is_kept_and_reads_as_withdrawn(&beads("withdrawn-kept").store);
}

fn a_withdrawn_ticket_frees_the_decision_tickets_that_waited_on_it(store: &dyn Tickets) {
    let (a, b) = a_and_b(store);
    let d = store.write_decision("A decision", "Which way?", "Conversation", &[], &[a.clone()]).unwrap();
    store.blocks(&d, &a).unwrap();

    store.withdraw(&a).unwrap();
    let waiting = store.get(&b).unwrap();
    assert_eq!(waiting["state"], "blocked", "the ticket that waited on it is not made ready");
    assert_eq!(waiting["blocked_by"], json!([a]), "and still waits on it");
    let decision = store.get(&d).unwrap();
    assert_eq!(decision["standing"], "can be taken now", "a decision ticket that waited on it reads as open");
    assert_eq!(decision["still_waits_on"], json!([]), "and waits on nothing");
    assert!(store.close(&b, "landed").is_err(), "the store's own record still holds the wait, so a plain close of the waiter is refused");
}

#[test]
fn a_withdrawn_ticket_frees_the_decision_tickets_that_waited_on_it_in_memory() {
    a_withdrawn_ticket_frees_the_decision_tickets_that_waited_on_it(&InMemory::default());
}

#[test]
fn a_withdrawn_ticket_frees_the_decision_tickets_that_waited_on_it_in_beads() {
    a_withdrawn_ticket_frees_the_decision_tickets_that_waited_on_it(&beads("withdrawn-frees").store);
}

fn a_withdrawn_ticket_cannot_be_claimed(store: &dyn Tickets) {
    let (a, _b) = a_and_b(store);
    store.withdraw(&a).unwrap();
    let before = store.get(&a).unwrap();

    let refused = store.claim(&a).unwrap_err();
    assert!(refused.contains("withdrawn"), "the refusal says why: {refused}");
    assert_eq!(store.get(&a).unwrap(), before, "and nothing is changed");
    assert!(store.back_to_ready(&a).is_err(), "it was not made a ticket that builds");
}

#[test]
fn a_withdrawn_ticket_cannot_be_claimed_in_memory() {
    a_withdrawn_ticket_cannot_be_claimed(&InMemory::default());
}

#[test]
fn a_withdrawn_ticket_cannot_be_claimed_in_beads() {
    a_withdrawn_ticket_cannot_be_claimed(&beads("withdrawn-claim").store);
}

fn a_withdrawn_ticket_cannot_be_closed_as_landed(store: &dyn Tickets) {
    let (a, b) = a_and_b(store);
    // Withdrawn while it is being built, which is where a landing would come from.
    store.claim(&a).unwrap();
    store.withdraw(&a).unwrap();

    let refused = store.close(&a, "landed").unwrap_err();
    assert!(refused.contains("withdrawn"), "the refusal says why: {refused}");
    assert_eq!(state(store, &a), "withdrawn", "it does not read as landed");
    assert_eq!(state(store, &b), "blocked", "and what waited on it is not freed");

    // Even closed by the store's forced close, which is not meant for it, it is not a ticket that landed.
    let _ = store.close_decision(&a, "closed by force");
    assert_eq!(state(store, &a), "withdrawn", "it still does not read as landed");
    assert_eq!(state(store, &b), "blocked", "and still frees nothing");
}

#[test]
fn a_withdrawn_ticket_cannot_be_closed_as_landed_in_memory() {
    a_withdrawn_ticket_cannot_be_closed_as_landed(&InMemory::default());
}

#[test]
fn a_withdrawn_ticket_cannot_be_closed_as_landed_in_beads() {
    a_withdrawn_ticket_cannot_be_closed_as_landed(&beads("withdrawn-close").store);
}

fn a_ticket_that_has_landed_is_not_withdrawn(store: &dyn Tickets) {
    let (a, b) = a_and_b(store);
    store.claim(&a).unwrap();
    store.close(&a, "landed").unwrap();

    assert!(store.withdraw(&a).is_err(), "a landed ticket is not withdrawn");
    assert_eq!(state(store, &a), "landed");
    assert_eq!(state(store, &b), "ready", "and what it freed stays freed");
    assert!(store.withdraw("no-such-ticket").is_err());
}

#[test]
fn a_ticket_that_has_landed_is_not_withdrawn_in_memory() {
    a_ticket_that_has_landed_is_not_withdrawn(&InMemory::default());
}

#[test]
fn a_ticket_that_has_landed_is_not_withdrawn_in_beads() {
    a_ticket_that_has_landed_is_not_withdrawn(&beads("withdrawn-landed").store);
}

// -------------------------------------------------------------------------------------------- new words

fn a_tickets_title_and_what_it_delivers_are_changed(store: &dyn Tickets) {
    let (ready, blocked) = a_and_b(store);
    let proposed = store.create("P", "not yet approved", &cope(&[])).unwrap();

    for (name, was) in [(&proposed, "proposed"), (&blocked, "blocked"), (&ready, "ready")] {
        let before = store.get(name).unwrap();
        assert_eq!(before["state"], was);
        store.reword(name, "A title put right", "What it delivers, put right.
On two lines.").unwrap();

        let after = store.get(name).unwrap();
        assert_eq!(after["title"], "A title put right");
        assert_eq!(after["delivers"], "What it delivers, put right.
On two lines.");
        let mut expected = before.clone();
        expected["title"] = json!("A title put right");
        expected["delivers"] = json!("What it delivers, put right.
On two lines.");
        assert_eq!(after, expected, "nothing but the two is changed: its state, checks, paths, cards and what it waits on are as they were");
    }
    assert!(store.reword("no-such-ticket", "a title", "what it delivers").is_err());
}

#[test]
fn a_tickets_title_and_what_it_delivers_are_changed_in_memory() {
    a_tickets_title_and_what_it_delivers_are_changed(&InMemory::default());
}

#[test]
fn a_tickets_title_and_what_it_delivers_are_changed_in_beads() {
    a_tickets_title_and_what_it_delivers_are_changed(&beads("reword").store);
}

// ------------------------------------------------------------------------------------- what it waits on

/// B and C both wait on A, which is open. Each act is carried out on a ticket that waits, and what it waits on
/// is read back: from COPE's own fields, and from the store's own record, which is what refuses a plain close.
fn none_of_the_three_acts_changes_what_a_ticket_waits_on(store: &dyn Tickets) -> (String, String, String) {
    let (a, b) = a_and_b(store);
    let c = store.create("C", "what C delivers", &cope(&[&a])).unwrap();
    store.blocks(&c, &a).unwrap();
    store.approve(&[c.clone()]).unwrap();
    let still_waits_on_a = |name: &str, after: &str| {
        let ticket = store.get(name).unwrap();
        assert_eq!(ticket["blocked_by"], json!([a]), "after {after}, what it waits on is as it was");
        assert_eq!(ticket["state"], "blocked", "after {after}, it still waits");
        let refused = store.close(name, "landed").unwrap_err();
        assert!(refused.contains("blocked"), "after {after}, the store's own record still holds the wait: {refused}");
    };

    // The store itself lets a ticket that waits be claimed, which is how one that waits comes to be building.
    store.claim(&b).unwrap();
    assert_eq!(state(store, &b), "building");
    store.back_to_ready(&b).unwrap();
    still_waits_on_a(&b, "it is put back");

    store.reword(&b, "B, put right", "what B delivers, put right").unwrap();
    still_waits_on_a(&b, "its words are changed");

    store.withdraw(&c).unwrap();
    let withdrawn = store.get(&c).unwrap();
    assert_eq!(withdrawn["blocked_by"], json!([a]), "after it is withdrawn, what it waits on is as it was");
    still_waits_on_a(&b, "another ticket is withdrawn");
    (a, b, c)
}

#[test]
fn none_of_the_three_acts_changes_what_a_ticket_waits_on_in_memory() {
    let store = InMemory::default();
    let (a, b, c) = none_of_the_three_acts_changes_what_a_ticket_waits_on(&store);
    assert_eq!(store.told_through_blocks(), vec![(b, a.clone()), (c, a)], "the store's own record of what waits on what is as it was told");
}

#[test]
fn none_of_the_three_acts_changes_what_a_ticket_waits_on_in_beads() {
    none_of_the_three_acts_changes_what_a_ticket_waits_on(&beads("waits").store);
}

// -------------------------------------------------------------------------------------- decision tickets

fn the_three_acts_are_for_tickets_that_build(store: &dyn Tickets) {
    let (a, _b) = a_and_b(store);
    let d = store.write_decision("A decision", "Which way?", "Conversation", &["/gate.md".to_string()], &[a]).unwrap();
    let before = store.get(&d).unwrap();
    store.claim(&d).unwrap();
    let taken_up = store.get(&d).unwrap();

    assert!(store.back_to_ready(&d).is_err(), "a decision ticket that is taken up is put down, not put back to ready");
    assert!(store.withdraw(&d).is_err(), "a decision ticket is not withdrawn");
    assert!(store.reword(&d, "Another name", "Another question?").is_err(), "a decision ticket's words are not changed");
    assert_eq!(store.get(&d).unwrap(), taken_up, "and it is left as it was");
    assert_eq!(before["standing"], "waiting");
}

#[test]
fn the_three_acts_are_for_tickets_that_build_in_memory() {
    the_three_acts_are_for_tickets_that_build(&InMemory::default());
}

#[test]
fn the_three_acts_are_for_tickets_that_build_in_beads() {
    the_three_acts_are_for_tickets_that_build(&beads("decision").store);
}

// ------------------------------------------------------------------------------- where bd is not there

/// What the tests on Beads rest on to fail where `bd` is not on the machine: a store whose program cannot be
/// run does not answer as an empty one, and nothing can be written to it.
#[test]
fn where_the_beads_program_is_not_there_nothing_is_written_and_the_store_says_so() {
    let folder = std::env::temp_dir().join(format!("cope-tracker-acts-no-program-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let store = Beads::new(&folder, &json!({ "beads": { "program": "a-program-that-is-not-on-this-machine" } }));
    let refused = store.create("A", "what A delivers", &cope(&[])).unwrap_err();
    assert!(refused.contains("Beads could not be run"), "{refused}");
    let _ = std::fs::remove_dir_all(&folder);
}
