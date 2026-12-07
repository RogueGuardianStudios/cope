//! F4 of the spec "The second pass of fixes": a withdrawn ticket frees the decision tickets that wait on it,
//! whenever it was withdrawn. The withdrawal's try lists them apart from what would go.
//!
//! Every test is on a Gate with the test store of tickets, and asks through the Orc's own tool, `withdraw`, and
//! through the Tracker's reading of the open decision tickets.

mod common;
use common::world::*;
use cope_gate::decisions;
use cope_gate::gate::lock;
use cope_gate::names::{standings, states};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};

const WORDS: &str = "withdraw it, that was a mistake";

fn ask(w: &World, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "withdraw", "arguments": args } })).unwrap();
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    (serde_json::from_str(text).unwrap(), reply["result"]["isError"] == true)
}

fn approved(w: &World, title: &str) -> String {
    let name = w.store.create(title, &format!("what {title} delivers"), &json!({ "checks": [{ "program": HOST, "args": [] }], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[name.clone()]).unwrap();
    name
}

fn decision(w: &World, name: &str, on: &[&String]) -> String {
    let waits: Vec<String> = on.iter().map(|s| s.to_string()).collect();
    let id = w.store.write_decision(name, "Which way?", "Conversation", &["/gate/tracker.md".to_string()], &waits).unwrap();
    for b in &waits {
        w.store.blocks(&id, b).unwrap();
    }
    id
}

fn standing(w: &World, id: &str) -> Value {
    w.store.get(id).unwrap()["standing"].clone()
}

// F4: "The withdrawal's try lists, apart from what would go, every decision ticket that waits on a ticket that
// would go." "After the withdrawal the first decision ticket is among the open ones that can be taken and can be
// taken up, the second still waits, and the ticket that builds is withdrawn."
#[test]
fn the_try_lists_the_decision_tickets_apart_and_the_withdrawal_frees_them() {
    let w = world("withdraw-frees-decisions");
    let t = approved(&w, "T");
    let open = approved(&w, "O");
    let d1 = decision(&w, "First question", &[&t]);
    let d2 = decision(&w, "Second question", &[&t, &open]);
    let unrelated = decision(&w, "Unrelated", &[&open]);

    let (listed, refused) = ask(&w, json!({ "ticket": t }));
    assert!(!refused, "{listed}");
    assert_eq!(listed["withdrawn"], false, "decision tickets waiting on it are shown first: {listed}");
    let names: Vec<&str> = listed["list"]["tickets"].as_array().unwrap().iter().map(|x| x["ticket"].as_str().unwrap()).collect();
    assert_eq!(names, vec![t.as_str()], "the decision tickets are not among what would go: {listed}");
    let freed = listed["list"]["decision_tickets"].as_array().unwrap();
    let mut got: Vec<(String, String)> = freed.iter().map(|x| (x["id"].as_str().unwrap().to_string(), x["name"].as_str().unwrap().to_string())).collect();
    got.sort();
    let mut want = vec![(d1.clone(), "First question".to_string()), (d2.clone(), "Second question".to_string())];
    want.sort();
    assert_eq!(got, want, "both, and not the one that waits on nothing that goes: {listed}");
    assert_eq!(standing(&w, &d1), standings::WAITING);

    let shown = listed["shown"].as_u64().unwrap();
    let (went, refused) = ask(&w, json!({ "ticket": t, "users_words": WORDS, "shown": shown }));
    assert!(!refused, "{went}");
    assert_eq!(went["withdrawn"], true, "{went}");
    assert_eq!(w.store.get(&t).unwrap()["state"], states::WITHDRAWN);

    // The first is open and can be taken up; the second still waits on the open ticket; neither was withdrawn.
    let now = decisions::can_be_taken_now(&lock(&w.shared)).unwrap();
    let can: Vec<&Value> = now["can_be_taken_now"].as_array().unwrap().iter().map(|x| &x["id"]).collect();
    assert!(can.contains(&&json!(d1)), "{now}");
    assert!(!can.contains(&&json!(d2)), "{now}");
    let second = now["open"].as_array().unwrap().iter().find(|x| x["id"] == d2).unwrap();
    assert_eq!(second["standing"], standings::WAITING, "{now}");
    assert_eq!(second["still_waits_on"].as_array().unwrap().iter().map(|x| x["id"].clone()).collect::<Vec<_>>(), vec![json!(open)], "it waits on the open ticket only: {now}");
    assert_eq!(standing(&w, &unrelated), standings::WAITING);
    let taken = decisions::take_up(&mut lock(&w.shared), &d1).unwrap();
    assert_eq!(taken["taken_up"], true, "{taken}");
}

// F4: "a store holding a decision ticket that waits on a ticket withdrawn before the change reads it as open".
#[test]
fn a_decision_ticket_already_stuck_on_a_ticket_withdrawn_earlier_reads_as_open() {
    let w = world("withdraw-frees-decisions-earlier");
    let t = approved(&w, "T");
    let d = decision(&w, "Stuck", &[&t]);
    // Withdrawn straight in the store, as it was before this change: nothing here goes through the act.
    w.store.withdraw(&t).unwrap();
    let read = w.store.get(&d).unwrap();
    assert_eq!(read["standing"], standings::CAN_BE_TAKEN_NOW, "{read}");
    assert_eq!(read["still_waits_on"], json!([]), "{read}");
    // It is freed and not withdrawn: the ticket that builds is still the only withdrawn thing.
    assert_eq!(read["kind"], "decision");
}

// F4: "the comment on withdraw no longer says it frees nothing that waited on it, and says that it frees the
// decision tickets that wait on it."
#[test]
fn the_comment_on_withdraw_says_it_frees_the_decision_tickets() {
    let source = include_str!("../src/tracker.rs");
    assert!(!source.contains("it frees nothing that waited on it"), "the comment still says it frees nothing");
    assert!(source.contains("it frees the decision tickets that wait on it"), "the comment does not say it frees the decision tickets");
}
