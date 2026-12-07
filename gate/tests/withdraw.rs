//! Withdrawing a ticket that is not being built, or a whole plan: E1 and E3 of the spec "The first pass of fixes
//! from the walk", with the shape the plan's decision 3 gives the act.
//!
//! Every test is on a Gate with the test store of tickets, and asks through the Orc's own tool, `withdraw`, as the
//! Orc does. Nothing here reaches inside the act.

mod common;
use common::world::*;
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::names::{kinds, standings, states};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};

/// The user's words, as the Orc passes them on.
const WORDS: &str = "withdraw it, that was a mistake";

/// Ask the Gate through the Orc's tool. Gives what it said, and whether it was a refusal.
fn ask(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).unwrap();
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    (serde_json::from_str(text).unwrap(), reply["result"]["isError"] == true)
}

/// A ticket of `plan` that waits on `on`, written as the plan's proposing writes one: proposed.
fn proposed(w: &World, title: &str, plan: u64, on: &[&str]) -> String {
    let name = w.store.create(title, &format!("what {title} delivers"), &json!({ "checks": [{ "program": HOST, "args": [] }], "paths": ["src/**"], "plan": plan, "blocked_by": on })).unwrap();
    for b in on {
        w.store.blocks(&name, b).unwrap();
    }
    name
}

/// The same, approved.
fn approved(w: &World, title: &str, plan: u64, on: &[&str]) -> String {
    let name = proposed(w, title, plan, on);
    w.store.approve(&[name.clone()]).unwrap();
    name
}

fn state(w: &World, name: &str) -> String {
    w.store.get(name).unwrap()["state"].as_str().unwrap().to_string()
}

/// The bodies of the record's entries of one kind.
fn recorded(w: &World, kind: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kind).map(|e| e["body"].clone()).collect()
}

/// The names a list the act returned holds, in its order.
fn names_in(list: &Value) -> Vec<String> {
    list["tickets"].as_array().unwrap().iter().map(|t| t["ticket"].as_str().unwrap().to_string()).collect()
}

// E1: "Proposed, waiting or ready, it is withdrawn at once." Decision 3: "a ticket with nothing waiting on it and no
// Runner on it is withdrawn at once on the user's words". E1: "The record keeps the user's words and the list."
#[test]
fn a_ticket_proposed_waiting_or_ready_with_nothing_waiting_on_it_is_withdrawn_at_once_on_the_users_words() {
    let w = world("withdraw-at-once");
    let p = proposed(&w, "P", 1, &[]);
    let r = approved(&w, "R", 2, &[]);
    let a = approved(&w, "A", 3, &[]);
    let waiting = approved(&w, "W", 3, &[&a]);
    assert_eq!((state(&w, &p), state(&w, &r), state(&w, &waiting)), (states::PROPOSED.into(), states::READY.into(), states::BLOCKED.into()));

    for t in [&p, &waiting, &r] {
        // Only on the user's words: without them, nothing goes, even of a ticket with nothing waiting on it.
        let (listed, _) = ask(&w, "withdraw", json!({ "ticket": t }));
        assert_eq!(listed["withdrawn"], false, "{listed}");
        assert_ne!(state(&w, t), states::WITHDRAWN);
        let (said, refused) = ask(&w, "withdraw", json!({ "ticket": t, "users_words": WORDS }));
        assert!(!refused, "{said}");
        assert_eq!(said["withdrawn"], true, "{said}");
        assert_eq!(names_in(&said["list"]), vec![t.to_string()], "{said}");
        assert_eq!(state(&w, t), states::WITHDRAWN, "{t} is kept, and reads as withdrawn");
    }
    assert_eq!(state(&w, &a), states::READY, "what W waited on is left as it was");

    let kept = recorded(&w, kinds::TICKETS_WITHDRAWN);
    assert_eq!(kept.len(), 3, "{kept:?}");
    for (body, t) in kept.iter().zip([&p, &waiting, &r]) {
        assert_eq!(body["users_words"], WORDS);
        assert_eq!(names_in(&body["list"]), vec![t.to_string()]);
    }
}

// E1: "A ticket can be withdrawn in any state but landed."
#[test]
fn a_landed_ticket_is_refused_and_nothing_is_changed() {
    let w = world("withdraw-landed");
    let l = approved(&w, "L", 1, &[]);
    w.store.claim(&l).unwrap();
    w.store.close(&l, "landed at abc").unwrap();
    let (said, refused) = ask(&w, "withdraw", json!({ "ticket": l, "users_words": WORDS }));
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap().contains(states::LANDED), "{said}");
    assert_eq!(state(&w, &l), states::LANDED);
    assert!(recorded(&w, kinds::TICKETS_WITHDRAWN).is_empty());
}

// E1: "Tickets that wait on it are shown to the user and withdrawn with it, and so on down." Decision 3: "asked
// without the user's words, the act withdraws nothing and returns the list"; "any other only by a call carrying
// the user's words given after that list". F4: it frees the decision tickets that waited on it; "The record keeps the user's
// words and the list."
#[test]
fn a_ticket_with_two_waiting_on_it_and_a_third_on_one_of_those_goes_whole_only_after_the_list() {
    let w = world("withdraw-chain");
    let a = approved(&w, "A", 1, &[]);
    let b = approved(&w, "B", 1, &[&a]);
    let c = approved(&w, "C", 1, &[&a]);
    let d = approved(&w, "D", 1, &[&c]);
    let other = approved(&w, "O", 1, &[]);
    // A decision ticket that waits on A, which a withdrawn A frees.
    let q = w.store.write_decision("After A", "What follows A?", "Conversation", &["/gate/tracker.md".to_string()], &[a.clone()]).unwrap();
    w.store.blocks(&q, &a).unwrap();
    let before: Vec<String> = [&a, &b, &c, &d].iter().map(|t| state(&w, t)).collect();

    // Without the user's words: the list, and nothing withdrawn.
    let (listed, refused) = ask(&w, "withdraw", json!({ "ticket": a }));
    assert!(!refused, "{listed}");
    assert_eq!(listed["withdrawn"], false, "{listed}");
    assert_eq!(names_in(&listed["list"]), vec![a.clone(), b.clone(), c.clone(), d.clone()], "the ticket, then what waits on it, and so on down: {listed}");
    assert_eq!(listed["list"]["being_built"], json!([]), "{listed}");
    let shown = listed["shown"].as_u64().unwrap();
    assert_eq!([&a, &b, &c, &d].iter().map(|t| state(&w, t)).collect::<Vec<_>>(), before, "nothing was withdrawn");

    // The user's words with no list named: still only the list, for a ticket that has others waiting on it.
    let (again, _) = ask(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS }));
    assert_eq!(again["withdrawn"], false, "{again}");
    assert_eq!([&a, &b, &c, &d].iter().map(|t| state(&w, t)).collect::<Vec<_>>(), before, "nothing was withdrawn");

    // A list shown for something else is not this list.
    let (of_other, _) = ask(&w, "withdraw", json!({ "ticket": other }));
    let (wrong, _) = ask(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS, "shown": of_other["shown"] }));
    assert_eq!(wrong["withdrawn"], false, "{wrong}");
    assert_eq!(state(&w, &a), before[0]);

    // The user's words, given after the list, with the list named: all four go.
    let (went, refused) = ask(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS, "shown": shown }));
    assert!(!refused, "{went}");
    assert_eq!(went["withdrawn"], true, "{went}");
    for t in [&a, &b, &c, &d] {
        assert_eq!(state(&w, t), states::WITHDRAWN, "{t}");
    }
    assert_eq!(state(&w, &other), states::READY, "a ticket that waits on none of them is left as it was");
    let waits = w.store.get(&q).unwrap();
    assert_eq!(waits["standing"], standings::CAN_BE_TAKEN_NOW, "a withdrawn ticket frees the decision ticket that waited on it: {waits}");

    let kept = recorded(&w, kinds::TICKETS_WITHDRAWN);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["users_words"], WORDS);
    assert_eq!(names_in(&kept[0]["list"]), vec![a.clone(), b.clone(), c.clone(), d.clone()]);
    assert!(recorded(&w, kinds::WITHDRAWAL_LISTED).iter().any(|l| names_in(&l["list"]) == names_in(&kept[0]["list"])), "the list the user was shown is on the record");
}

// Decision 3: a list that no longer holds what would go is not leave to withdraw.
#[test]
fn a_list_that_has_changed_since_it_was_shown_withdraws_nothing_and_the_new_list_is_returned() {
    let w = world("withdraw-changed");
    let a = approved(&w, "A", 1, &[]);
    let b = approved(&w, "B", 1, &[&a]);
    let (listed, _) = ask(&w, "withdraw", json!({ "ticket": a }));
    // Something new waits on A since the user saw the list.
    let c = approved(&w, "C", 1, &[&a]);
    let (said, _) = ask(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS, "shown": listed["shown"] }));
    assert_eq!(said["withdrawn"], false, "{said}");
    assert_eq!(names_in(&said["list"]), vec![a.clone(), b.clone(), c.clone()], "{said}");
    assert_eq!((state(&w, &a), state(&w, &b), state(&w, &c)), (states::READY.into(), states::BLOCKED.into(), states::BLOCKED.into()));
}

// Decision 3: the list says "whether any is being built and by which Runners". What then happens to the Runners and
// their work is tested in withdraw_building.rs.
#[test]
fn a_ticket_being_built_is_listed_with_its_runners_and_goes_only_after_the_list() {
    let w = world("withdraw-building");
    let a = approved(&w, "A", 1, &[]);
    let b = approved(&w, "B", 1, &[&a]);
    w.store.claim(&a).unwrap();
    let mut builder = Session::new("builder-9", "builder", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] });
    builder.ticket = Some(a.clone());
    lock(&w.shared).sessions.insert("secret-9".into(), builder);

    let (listed, _) = ask(&w, "withdraw", json!({ "ticket": a }));
    assert_eq!(listed["list"]["being_built"], json!([{ "ticket": a, "runners": ["builder-9"] }]), "{listed}");
    let (not_yet, _) = ask(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS }));
    assert_eq!(not_yet["withdrawn"], false, "{not_yet}");
    assert_eq!((state(&w, &a), state(&w, &b)), (states::BUILDING.into(), states::BLOCKED.into()), "nothing was withdrawn");
    assert!(recorded(&w, kinds::TICKETS_WITHDRAWN).is_empty());
    let (said, refused) = ask(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS, "shown": listed["shown"] }));
    assert!(!refused, "{said}");
    assert_eq!(said["runners_stopped"], json!(["builder-9"]), "{said}");
    assert_eq!((state(&w, &a), state(&w, &b)), (states::WITHDRAWN.into(), states::WITHDRAWN.into()));
    assert!(lock(&w.shared).session("builder-9").unwrap().ended);
}

// E1: "A whole plan can be withdrawn in one act." A landed ticket of it stays landed.
#[test]
fn a_whole_plan_is_withdrawn_in_one_act_and_what_of_it_landed_stays_landed() {
    let w = world("withdraw-plan");
    let x = approved(&w, "X", 4, &[]);
    w.store.claim(&x).unwrap();
    w.store.close(&x, "landed at abc").unwrap();
    let y = approved(&w, "Y", 4, &[&x]);
    let z = approved(&w, "Z", 4, &[&y]);
    let p = proposed(&w, "P", 4, &[]);
    let elsewhere = approved(&w, "E", 5, &[]);

    let (listed, _) = ask(&w, "withdraw", json!({ "plan": 4 }));
    assert_eq!(listed["withdrawn"], false, "{listed}");
    let mut going = names_in(&listed["list"]);
    going.sort();
    let mut want = vec![y.clone(), z.clone(), p.clone()];
    want.sort();
    assert_eq!(going, want, "{listed}");
    assert_eq!(listed["list"]["left_as_they_are"][0]["ticket"], x.as_str(), "{listed}");

    let (went, refused) = ask(&w, "withdraw", json!({ "plan": 4, "users_words": WORDS, "shown": listed["shown"] }));
    assert!(!refused && went["withdrawn"] == true, "{went}");
    for t in [&y, &z, &p] {
        assert_eq!(state(&w, t), states::WITHDRAWN, "{t}");
    }
    assert_eq!(state(&w, &x), states::LANDED);
    assert_eq!(state(&w, &elsewhere), states::READY, "another plan's ticket is left as it was");
    assert_eq!(recorded(&w, kinds::TICKETS_WITHDRAWN)[0]["asked"], json!({ "plan": 4 }));
}

// E1 and E3: "shows as withdrawn" in 'where am I' and in the page's data, "and nothing more"; "is left off the list
// of open work".
#[test]
fn where_am_i_and_the_pages_data_show_withdrawn_and_nothing_more_and_it_is_off_the_open_work() {
    let w = world("withdraw-seen");
    let gone = approved(&w, "Gone", 1, &[]);
    let kept = approved(&w, "Kept", 1, &[]);
    let (went, _) = ask(&w, "withdraw", json!({ "ticket": gone, "users_words": WORDS }));
    assert_eq!(went["withdrawn"], true, "{went}");

    let (here, refused) = ask(&w, "where_am_i", json!({}));
    assert!(!refused, "{here}");
    let tickets = here["tickets"].as_array().unwrap();
    let of = |name: &str| tickets.iter().find(|t| t["ticket"] == name).unwrap().clone();
    assert_eq!(of(&gone)["state"], states::WITHDRAWN, "{here}");
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(keys(&of(&gone)), keys(&of(&kept)), "a withdrawn ticket is shown as any other is, with its state and nothing more");
    let open: Vec<&str> = here["open_work"].as_array().unwrap_or_else(|| panic!("{here}")).iter().map(|t| t["ticket"].as_str().unwrap()).collect();
    assert_eq!(open, vec![kept.as_str()], "the withdrawn ticket is left off the open work: {here}");

    let page = cope_gate::api::state(&lock(&w.shared));
    let on_page = page["tickets"].as_array().unwrap().iter().find(|t| t["name"] == gone.as_str()).unwrap().clone();
    assert_eq!(on_page["state"], states::WITHDRAWN, "{page}");
    let page_open: Vec<&str> = page["situation"]["open_work"].as_array().unwrap().iter().map(|t| t["ticket"].as_str().unwrap()).collect();
    assert_eq!(page_open, vec![kept.as_str()]);
}

// E1: "New tickets may carry the same titles as withdrawn ones."
#[test]
fn a_plan_reusing_a_withdrawn_title_is_proposed() {
    let w = world_with("withdraw-title", json!({ "cards": "map" }));
    let old = approved(&w, "The same title", 1, &[]);
    let (went, _) = ask(&w, "withdraw", json!({ "ticket": old, "users_words": WORDS }));
    assert_eq!(went["withdrawn"], true, "{went}");

    std::fs::create_dir_all(w.project.join("map")).unwrap();
    std::fs::write(w.project.join("map").join("spec.md"), "---\ntype: Spec\n---\n\n# Problem\n").unwrap();
    let cut = json!([{ "title": "The same title", "delivers": "what it delivers, put right", "paths": ["src/**"], "checks": [{ "program": HOST, "args": [] }], "blocked_by": [], "nodes": [] }]);
    let slicer = Session { report: Some(json!({ "outcome": "cut", "tickets": cut })), closed: true, ..Session::new("slicer-1", "slicer", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }) };
    lock(&w.shared).sessions.insert("secret-slicer".into(), slicer);
    let said = cope_gate::plan::propose(&w.shared, "slicer-1", "/spec.md").unwrap();
    assert_eq!(said["proposed"], true, "{said}");
    let same: Vec<String> = w.store.list().unwrap().iter().filter(|t| t["title"] == "The same title").map(|t| t["state"].as_str().unwrap().to_string()).collect();
    assert_eq!(same, vec![states::WITHDRAWN.to_string(), states::PROPOSED.to_string()]);
}

// E1: a withdrawn ticket "cannot land".
#[test]
fn landing_a_withdrawn_ticket_is_refused() {
    let w = world("withdraw-land");
    let t = approved(&w, "T", 1, &[]);
    let (went, _) = ask(&w, "withdraw", json!({ "ticket": t, "users_words": WORDS }));
    assert_eq!(went["withdrawn"], true, "{went}");
    let why = cope_gate::land::land(&w.shared, &t, "builder-1", "checker-1", "reviewer-1").unwrap_err();
    assert!(why.contains(states::WITHDRAWN), "{why}");
    assert_eq!(recorded(&w, kinds::LANDING_REFUSED).len(), 1);
    assert_eq!(state(&w, &t), states::WITHDRAWN);
}
