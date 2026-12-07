//! Changing a ticket's words: E2 of the spec "The first pass of fixes from the walk".
//!
//! Every test is on a Gate with the test store of tickets, whose tickets were written by the plan's own proposing,
//! and asks through the Orc's own tool, `change_ticket`, as the Orc does. Nothing here reaches inside the act.

mod common;
use common::world::*;
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::names::{kinds, states};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};

/// The user's words, as the Orc passes them on. They are the approval of the change.
const WORDS: &str = "yes, change it like that";

/// Ask the Gate through the Orc's tool. Gives what it said, and whether it was a refusal.
fn ask(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).unwrap();
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    (serde_json::from_str(text).unwrap(), reply["result"]["isError"] == true)
}

/// A world whose map holds one spec, `/spec.md`.
fn world_with_a_spec(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map" }));
    std::fs::create_dir_all(w.project.join("map")).unwrap();
    std::fs::write(w.project.join("map").join("spec.md"), "---\ntype: Spec\n---\n\n# Problem\n").unwrap();
    w
}

/// A ticket as a slicer cuts it, whose one check is the stand-in host by its whole path.
fn cut(title: &str, waits_on: &[&str]) -> Value {
    json!({ "title": title, "delivers": format!("what {title} delivers"), "paths": ["src/**"], "checks": [{ "program": HOST, "args": [] }], "blocked_by": waits_on, "nodes": ["/gate/desk.md"] })
}

/// The slicer `slicer` hands in these tickets, and the plan's proposing writes them. Gives the plan's number.
fn propose(w: &World, slicer: &str, tickets: Value) -> u64 {
    let s = Session { report: Some(json!({ "outcome": "cut", "tickets": tickets })), closed: true, ..Session::new(slicer, "slicer", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }) };
    lock(&w.shared).sessions.insert(format!("secret-{slicer}"), s);
    let said = cope_gate::plan::propose(&w.shared, slicer, "/spec.md").unwrap();
    assert_eq!(said["proposed"], true, "{said}");
    said["plan"].as_u64().unwrap()
}

/// The ticket of this title, as the store gives it.
fn titled(w: &World, title: &str) -> Value {
    w.store.list().unwrap().into_iter().find(|t| t["title"] == title).unwrap_or_else(|| panic!("no ticket is called {title}"))
}

/// A proposed ticket, a waiting one and a ready one, by their names: "P", of a plan not yet approved; "W", which
/// waits on "R", of a plan approved.
fn three(w: &World) -> (String, String, String) {
    propose(w, "slicer-1", json!([cut("P", &[])]));
    let plan = propose(w, "slicer-2", json!([cut("R", &[]), cut("W", &["R"])]));
    cope_gate::plan::approve(&w.shared, plan).unwrap();
    let name = |t: &str| titled(w, t)["name"].as_str().unwrap().to_string();
    let (p, wt, r) = (name("P"), name("W"), name("R"));
    assert_eq!(w.store.get(&p).unwrap()["state"], states::PROPOSED);
    assert_eq!(w.store.get(&wt).unwrap()["state"], states::BLOCKED);
    assert_eq!(w.store.get(&r).unwrap()["state"], states::READY);
    (p, wt, r)
}

/// What a change may touch, and what it waits on, of a ticket as the store gives it.
fn words_of(t: &Value) -> Value {
    json!({ "title": t["title"], "delivers": t["delivers"], "checks": t["checks"], "paths": t["paths"], "pointers": t["pointers"], "blocked_by": t["blocked_by"] })
}

/// The bodies of the record's entries of one kind.
fn recorded(w: &World, kind: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kind).map(|e| e["body"].clone()).collect()
}

// E2: "a ticket's title, what it delivers, its checks, its file paths and the cards it points at can be changed until
// a Runner has started on it." Each of the five is changed alone, on a proposed, a waiting and a ready ticket, and
// nothing else of the ticket moves, what it waits on least of all.
#[test]
fn each_of_the_five_is_changed_on_a_proposed_a_waiting_and_a_ready_ticket() {
    let w = world_with_a_spec("words-five");
    let (p, wt, r) = three(&w);
    for name in [&p, &wt, &r] {
        let state = w.store.get(name).unwrap()["state"].clone();
        let changes: Vec<(&str, Value, &str, Value)> = vec![
            ("title", json!(format!("{name}, put right")), "title", json!(format!("{name}, put right"))),
            ("delivers", json!("what it delivers, put right"), "delivers", json!("what it delivers, put right")),
            ("checks", json!([{ "program": HOST, "args": ["--put-right"] }]), "checks", json!([{ "program": HOST, "args": ["--put-right"] }])),
            ("paths", json!(["gate/**", "map/**"]), "paths", json!(["gate/**", "map/**"])),
            ("cards", json!(["/gate/tracker.md"]), "pointers", json!(["/spec.md", "/gate/tracker.md"])),
        ];
        for (argument, given, field, then) in changes {
            let before = words_of(&w.store.get(name).unwrap());
            let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": name, argument: given, "users_words": WORDS }));
            assert!(!refused, "{argument} of {name}: {said}");
            assert_eq!(said["changed"], true, "{said}");
            let after = w.store.get(name).unwrap();
            assert_eq!(after[field], then, "{argument} of {name}: {after}");
            let mut want = before.clone();
            want[field] = then.clone();
            assert_eq!(words_of(&after), want, "only {field} of {name} changed");
            assert_eq!(after["state"], state, "{name} is left in its state");
        }
    }
}

/// Try to change the title of `name`, and see it refused with words that hold `why`, and nothing of it changed.
fn refused_and_unchanged(w: &World, name: &str, args: Value, why: &str) {
    let before = w.store.get(name).unwrap();
    let mut args = args;
    args["ticket"] = json!(name);
    let (said, refused) = ask(w, "change_ticket", args);
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap_or("").contains(why), "{said}");
    assert_eq!(w.store.get(name).unwrap(), before, "nothing of {name} was changed");
}

// E2: "can be changed until a Runner has started on it." A ticket being built and a landed one are refused.
#[test]
fn a_ticket_being_built_and_a_landed_one_are_refused() {
    let w = world_with_a_spec("words-started");
    let (_, _, r) = three(&w);
    w.store.claim(&r).unwrap();
    assert_eq!(w.store.get(&r).unwrap()["state"], states::BUILDING);
    refused_and_unchanged(&w, &r, json!({ "title": "R, put right", "users_words": WORDS }), states::BUILDING);
    w.store.close(&r, "landed at abc").unwrap();
    assert_eq!(w.store.get(&r).unwrap()["state"], states::LANDED);
    refused_and_unchanged(&w, &r, json!({ "title": "R, put right", "users_words": WORDS }), states::LANDED);
    assert!(recorded(&w, kinds::TICKET_WORDS_CHANGED).is_empty());
}

// E2: "until a Runner has started on it": a ready ticket with a Runner's session open on it has had one started.
// A withdrawn ticket is never built again, and is refused too.
#[test]
fn a_ready_ticket_with_a_runner_on_it_and_a_withdrawn_one_are_refused() {
    let w = world_with_a_spec("words-runner");
    let (p, _, r) = three(&w);
    let mut builder = Session::new("builder-9", "builder", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] });
    builder.ticket = Some(r.clone());
    lock(&w.shared).sessions.insert("secret-9".into(), builder);
    refused_and_unchanged(&w, &r, json!({ "delivers": "other words", "users_words": WORDS }), "builder-9");
    w.store.withdraw(&p).unwrap();
    refused_and_unchanged(&w, &p, json!({ "delivers": "other words", "users_words": WORDS }), states::WITHDRAWN);
}

// E2: "On the user's word, which is the approval of the change." Without it nothing is changed.
#[test]
fn without_the_users_word_nothing_is_changed() {
    let w = world_with_a_spec("words-no-word");
    let (p, _, _) = three(&w);
    refused_and_unchanged(&w, &p, json!({ "title": "P, put right" }), "user");
    refused_and_unchanged(&w, &p, json!({ "title": "P, put right", "users_words": "  " }), "user");
}

// E2: "The Gate puts the changed ticket to the same tests it ran when the plan was proposed, the one finder among
// them, and refuses the change where one fails." A check naming a program that is not on this machine, by a bare name
// the finder looks for through the made-up machine's folders, or by a whole path where there is no file.
#[test]
fn a_change_whose_check_names_a_program_that_is_not_there_is_refused() {
    let w = world_with_a_spec("words-no-program");
    let (p, wt, r) = three(&w);
    for name in [&p, &wt, &r] {
        refused_and_unchanged(&w, name, json!({ "checks": [{ "program": "no-such-program-anywhere", "args": [] }], "users_words": WORDS }), "is not on this machine");
        let nowhere = w.project.join("nowhere").join("no-such-program.exe").to_string_lossy().to_string();
        refused_and_unchanged(&w, name, json!({ "checks": [{ "program": nowhere, "args": [] }], "users_words": WORDS }), "is not on this machine");
    }
    assert!(recorded(&w, kinds::TICKET_WORDS_CHANGED).is_empty());
}

// E2: "the same tests it ran when the plan was proposed": each of the others the proposing puts a ticket to.
#[test]
fn a_change_that_fails_another_of_the_proposings_tests_is_refused() {
    let w = world_with_a_spec("words-other-tests");
    let (_, wt, r) = three(&w);
    refused_and_unchanged(&w, &wt, json!({ "title": " ", "users_words": WORDS }), "has no title");
    refused_and_unchanged(&w, &wt, json!({ "title": "R", "users_words": WORDS }), "another ticket has the same title");
    refused_and_unchanged(&w, &wt, json!({ "delivers": "", "users_words": WORDS }), "does not say what it delivers");
    refused_and_unchanged(&w, &wt, json!({ "paths": [], "users_words": WORDS }), "gives no paths");
    refused_and_unchanged(&w, &wt, json!({ "checks": [], "users_words": WORDS }), "has no check that can be run");
    refused_and_unchanged(&w, &wt, json!({ "checks": [{ "program": HOST, "args": [], "limit_secs": 0 }], "users_words": WORDS }), "whole number of seconds");
    // A longer limit that is sound is kept with its check, as the proposing keeps it.
    let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": r, "checks": [{ "program": HOST, "args": ["--long"], "limit_secs": 1800 }], "users_words": WORDS }));
    assert!(!refused, "{said}");
    assert_eq!(w.store.get(&r).unwrap()["checks"], json!([{ "program": HOST, "args": ["--long"], "limit_secs": 1800 }]));
}

// E1 and E2: the title of a withdrawn ticket is free to be used again, as it is for a new plan.
#[test]
fn a_withdrawn_tickets_title_may_be_taken() {
    let w = world_with_a_spec("words-withdrawn-title");
    let (_, wt, r) = three(&w);
    w.store.withdraw(&r).unwrap();
    // W waits on R, which is withdrawn; W itself is not, so it can still be changed.
    let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": wt, "title": "R", "users_words": WORDS }));
    assert!(!refused, "{said}");
    assert_eq!(w.store.get(&wt).unwrap()["title"], "R");
}

// E2: "What it waits on cannot be changed."
#[test]
fn a_change_to_what_it_waits_on_is_refused() {
    let w = world_with_a_spec("words-waits-on");
    let (p, wt, r) = three(&w);
    for argument in ["waits_on", "blocked_by"] {
        refused_and_unchanged(&w, &wt, json!({ argument: [], "users_words": WORDS }), "waits on");
        refused_and_unchanged(&w, &r, json!({ argument: [p.clone()], "title": "R, put right", "users_words": WORDS }), "waits on");
    }
    assert!(recorded(&w, kinds::TICKET_WORDS_CHANGED).is_empty());
}

// E2: "The record keeps the old words, the new words and the user's."
#[test]
fn the_record_keeps_the_old_words_the_new_words_and_the_users() {
    let w = world_with_a_spec("words-record");
    let (_, wt, _) = three(&w);
    let before = w.store.get(&wt).unwrap();
    let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": wt, "title": "W, put right", "paths": ["gate/**"], "users_words": WORDS }));
    assert!(!refused, "{said}");
    let kept = recorded(&w, kinds::TICKET_WORDS_CHANGED);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["ticket"], wt.as_str());
    assert_eq!(kept[0]["users_words"], WORDS);
    let words = |title: &str, paths: Value| json!({ "title": title, "delivers": "what W delivers", "checks": [{ "program": HOST, "args": [] }], "paths": paths, "cards": ["/spec.md", "/gate/desk.md"] });
    assert_eq!(kept[0]["old"], words("W", json!(["src/**"])), "{}", kept[0]);
    assert_eq!(kept[0]["new"], words("W, put right", json!(["gate/**"])), "{}", kept[0]);
    assert_eq!(before["blocked_by"], w.store.get(&wt).unwrap()["blocked_by"], "what it waits on is as it was");
}

/// The Gate's start of a Runner on `ticket`, caught in the gap after it has asked for the Runner and read the ticket,
/// and before the session is added and the ticket claimed: the asking is on the record, as the start writes it
/// first, and nothing has followed it yet. Gives the asking's number.
fn being_started(w: &World, ticket: &str) -> u64 {
    lock(&w.shared).ledger.add("gate", kinds::RUNNER_ASKED_FOR, json!({ "role": "builder", "ticket": ticket, "worktree_of": null })).unwrap()
}

// E2: "until a Runner has started on it": a Runner being started on it has started, from the moment the Gate's start
// has asked for it. Its builder would take the old paths and grants, and everything after it the new words.
#[test]
fn a_ticket_a_runner_is_being_started_on_is_refused_and_nothing_is_written() {
    let w = world_with_a_spec("words-being-started");
    let (_, _, r) = three(&w);
    let n = being_started(&w, &r);
    refused_and_unchanged(&w, &r, json!({ "paths": ["gate/**"], "users_words": WORDS }), "being started");
    assert!(recorded(&w, kinds::TICKET_WORDS_CHANGED).is_empty());

    // Once its session is there and has closed, the start is over, and the words may be changed again.
    let mut builder = Session::new(&format!("builder-{n}"), "builder", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] });
    builder.ticket = Some(r.clone());
    lock(&w.shared).sessions.insert("secret-b".into(), builder);
    refused_and_unchanged(&w, &r, json!({ "paths": ["gate/**"], "users_words": WORDS }), &format!("builder-{n}"));
    lock(&w.shared).sessions.get_mut("secret-b").unwrap().closed = true;
    let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": r, "paths": ["gate/**"], "users_words": WORDS }));
    assert!(!refused, "{said}");
    assert_eq!(w.store.get(&r).unwrap()["paths"], json!(["gate/**"]));
}

// E2: once the Runner's start has failed, the words may be changed again. A builder asked for on a proposed ticket is
// refused by the Gate's start after it has asked for it, and nothing of a session follows.
#[test]
fn once_a_runners_start_has_failed_the_words_may_be_changed_again() {
    let w = world_with_a_spec("words-start-failed");
    let (p, _, _) = three(&w);
    let (said, refused) = ask(&w, "start_runner", json!({ "role": "builder", "ticket": p, "question": "build it" }));
    assert!(refused, "the start fails: {said}");
    assert!(w.entries().iter().any(|e| e["kind"] == kinds::RUNNER_ASKED_FOR && e["body"]["ticket"] == p.as_str()), "the start had asked for the Runner");
    let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": p, "title": "P, put right", "users_words": WORDS }));
    assert!(!refused, "{said}");
    assert_eq!(w.store.get(&p).unwrap()["title"], "P, put right");
}

/// The numbers of the record's `runner asked for` entries on `ticket`.
fn askings_on(w: &World, ticket: &str) -> Vec<u64> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::RUNNER_ASKED_FOR && e["body"]["ticket"] == ticket).filter_map(|e| e["n"].as_u64()).collect()
}

/// The asking numbers every `runner not started` entry of the record names, in order.
fn said_not_started(w: &World) -> Vec<u64> {
    recorded(w, kinds::RUNNER_NOT_STARTED).iter().flat_map(|b| b["asked"].as_array().cloned().unwrap_or_default()).filter_map(|n| n.as_u64()).collect()
}

// E2: a Runner refused by `start_runner` leaves the ticket's words changeable, and the Gate's start itself writes down
// that its own asking, and only that one, was not started.
#[test]
fn a_runner_refused_by_start_runner_is_written_down_as_not_started_by_its_own_number() {
    let w = world_with_a_spec("words-refused-own-number");
    let (p, _, _) = three(&w);
    let (said, refused) = ask(&w, "start_runner", json!({ "role": "builder", "ticket": p, "question": "build it" }));
    assert!(refused, "the start fails: {said}");
    let asked = askings_on(&w, &p);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(said_not_started(&w), asked, "one entry, naming the start's own asking");
    let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": p, "title": "P, put right", "users_words": WORDS }));
    assert!(!refused, "{said}");
}

// E2: a step's Runner that cannot start leaves the ticket's words changeable. `start_step` 'build' on a proposed
// ticket: the step is started, its builder is refused by the Gate's start, and the call itself is not refused.
#[test]
fn a_step_whose_runner_cannot_start_leaves_the_tickets_words_changeable() {
    let w = world_with_a_spec("words-step-failed");
    let (p, _, _) = three(&w);
    let (said, refused) = ask(&w, "start_step", json!({ "pattern": "build", "ticket": p }));
    assert!(!refused, "the step is started: {said}");
    let asked = askings_on(&w, &p);
    assert!(!asked.is_empty(), "the step asked for a Runner on {p}");
    assert_eq!(said_not_started(&w), asked, "each of the step's askings is written down as not started");
    assert_eq!(w.store.get(&p).unwrap()["state"], states::PROPOSED);
    let (said, refused) = ask(&w, "change_ticket", json!({ "ticket": p, "title": "P, put right", "users_words": WORDS }));
    assert!(!refused, "{said}");
    assert_eq!(w.store.get(&p).unwrap()["title"], "P, put right");
}

// E2: while one start is being made, a second start on another ticket that fails does not free the first ticket's
// words. The second start, on the proposed P, is held at its reading of the ticket, after it has asked for its
// Runner; in that time a start on the ready R asks for its own; then the second start goes on and fails.
#[test]
fn a_failed_start_does_not_free_a_ticket_another_start_is_being_made_on() {
    let w = world_with_a_spec("words-two-starts");
    let (p, _, r) = three(&w);
    let held = w.store.fail.lock().unwrap();
    let second = {
        let (shared, p) = (w.shared.clone(), p.clone());
        std::thread::spawn(move || {
            let reply = cope_gate::orc::handle(&shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "start_runner", "arguments": { "role": "builder", "ticket": p, "question": "build it" } } })).unwrap();
            reply["result"]["isError"] == true
        })
    };
    let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while askings_on(&w, &p).is_empty() {
        assert!(std::time::Instant::now() < end, "the second start never asked for its Runner");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let first = being_started(&w, &r);
    drop(held);
    assert!(second.join().unwrap(), "the second start fails");
    assert!(!said_not_started(&w).contains(&first), "the first start is not said to have failed");
    assert_eq!(said_not_started(&w), askings_on(&w, &p));
    refused_and_unchanged(&w, &r, json!({ "paths": ["gate/**"], "users_words": WORDS }), "being started");
}
