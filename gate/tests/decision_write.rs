//! The Orc writes a decision ticket and reads one back whole: the first slice of spec 03, "Decision tickets,
//! first cut", that a person can use.
//!
//! Each test is on a Gate whose ticket store is the in-memory stand-in. It asks the Tracker's acts, or sends a
//! call as the Orc would, and then reads the store and the record directly. Nothing here reaches inside either.

mod common;
use common::world::{world_with, World};
use cope_gate::decisions::{self, Asked};
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::names::{kinds, senders, standings, states};
use cope_gate::tracker::{is_decision, Tickets};
use serde_json::{json, Value};

const AGREED: &str = "ok so we need Decision Teckets then";

fn cards(of: &[&str]) -> Vec<String> {
    of.iter().map(|c| c.to_string()).collect()
}

/// How many tickets the store holds, of both kinds.
fn count(w: &World) -> usize {
    w.store.list().unwrap().len() + w.store.decisions().unwrap().len()
}

/// Ask the Tracker to write one, with the user's words agreeing to it.
fn write(w: &World, name: &str, question: &str, cards: &[String], waits_on: &[String]) -> Result<Value, String> {
    decisions::write(&mut lock(&w.shared), &Asked { name, question, kind: None, cards, waits_on, users_words: AGREED })
}

/// The id the store gave the ticket a write's reply is about.
fn id_of(reply: &Value) -> String {
    reply["decision_ticket"]["id"].as_str().unwrap_or_else(|| panic!("the reply names no ticket: {reply}")).to_string()
}

/// A, waiting on nothing; B, waiting on A; T, a ticket that builds; E, waiting on T. Each with the reply to its
/// write.
struct Written {
    w: World,
    t: String,
    a: (String, Value),
    b: (String, Value),
    e: (String, Value),
}

const A: (&str, &str) = ("The standing word", "What does the user say once that holds until they take it back?");
const B: (&str, &str) = ("Taking a change back", "May a Retro propose taking a change back?");
const E: (&str, &str) = ("Code written outside the process", "Are the three pieces kept or taken out?");

/// What the ticket that builds is called.
const T: &str = "The page lists the open decisions";

fn written(name: &str) -> Written {
    let w = world_with(name, json!({}));
    let t = w.store.create(T, "what it delivers", &json!({ "checks": [], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[t.clone()]).unwrap();
    let a = write(&w, A.0, A.1, &cards(&["/sittings/first.md", "/orc.md"]), &[]).unwrap();
    let a = (id_of(&a), a);
    let b = write(&w, B.0, B.1, &cards(&["/journeys/cope-learns.md"]), &[a.0.clone()]).unwrap();
    let b = (id_of(&b), b);
    let e = write(&w, E.0, E.1, &cards(&["/gate.md"]), &[t.clone()]).unwrap();
    let e = (id_of(&e), e);
    Written { w, t, a, b, e }
}

// The spec's tracker:writes-a-decision-ticket, "Writing one".
// shows: tracker:decision-tickets
#[test]
fn writing_one_adds_exactly_one_ticket_which_reads_back_as_given_and_a_plan_is_still_written_after() {
    let w = world_with("decision-write-one", json!({ "cards": "map" }));
    let t = w.ticket("cmd", &["/C", "exit 0"]);
    assert_eq!(count(&w), 1, "the ticket that builds");

    let a = id_of(&write(&w, A.0, A.1, &cards(&["/sittings/first.md", "/orc.md"]), &[]).unwrap());
    assert_eq!(count(&w), 2, "after A the store holds exactly one more ticket");
    let b = id_of(&write(&w, B.0, B.1, &cards(&["/journeys/cope-learns.md"]), &[a.clone()]).unwrap());
    assert_eq!(count(&w), 3, "after B the store holds exactly one more ticket");
    let e = id_of(&write(&w, E.0, E.1, &cards(&["/gate.md"]), &[t.clone()]).unwrap());
    assert_eq!(count(&w), 4, "after E the store holds exactly one more ticket");

    // Read back from the store itself: each is as it was given, a decision, and of the type Conversation.
    let given = [
        (&a, A, json!(["/sittings/first.md", "/orc.md"]), json!([]), standings::CAN_BE_TAKEN_NOW),
        (&b, B, json!(["/journeys/cope-learns.md"]), json!([a]), standings::WAITING),
        (&e, E, json!(["/gate.md"]), json!([t]), standings::WAITING),
    ];
    for (id, (name, question), cards, waits_on, standing) in given {
        let kept = w.store.get(id).unwrap();
        assert!(is_decision(&kept), "{kept}");
        assert_eq!(kept["name"], name);
        assert_eq!(kept["question"], question);
        assert_eq!(kept["cards"], cards);
        assert_eq!(kept["waits_on"], waits_on);
        assert_eq!(kept["type"], "Conversation");
        // Open at once: it stands as an open decision ticket does, with nothing approved.
        assert_eq!(kept["standing"], standing, "{kept}");
    }
    // It belongs to no plan: the tickets that build are T alone.
    let plan: Vec<Value> = w.store.list().unwrap().iter().map(|t| t["name"].clone()).collect();
    assert_eq!(plan, vec![json!(t)]);

    // A ticket that builds is then put through a plan, and is still written: the store was not refused as holding
    // tickets COPE did not write.
    std::fs::create_dir_all(w.project.join("map")).unwrap();
    std::fs::write(w.project.join("map").join("spec.md"), "---\ntype: Spec\n---\n\n# Problem\n").unwrap();
    let cut = json!([{
        "title": "Built after the decisions", "delivers": "what it delivers", "paths": ["src/**"],
        "checks": [{ "program": std::env::current_exe().unwrap().to_string_lossy(), "args": ["--list"] }], "blocked_by": [], "nodes": ["/gate.md"],
    }]);
    let slicer = Session { report: Some(json!({ "outcome": "cut", "tickets": cut })), closed: true, ..Session::new("slicer-1", "slicer", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }) };
    lock(&w.shared).sessions.insert("k".into(), slicer);
    let said = cope_gate::plan::propose(&w.shared, "slicer-1", "/spec.md").unwrap();
    assert_eq!(said["proposed"], true, "{said}");
    assert_eq!(count(&w), 5);
    let built = w.store.get(said["tickets"][0]["ticket"].as_str().unwrap()).unwrap();
    assert_eq!((built["title"].clone(), built["state"].clone()), (json!("Built after the decisions"), json!(states::PROPOSED)));
    assert_eq!(w.store.decisions().unwrap().len(), 3, "and the three decision tickets are as they were");
}

// The spec's tracker:gives-one-whole, "Reading one back".
// shows: tracker:decision-tickets
#[test]
fn one_is_read_back_whole_with_its_cards_in_the_order_given_and_its_answer_once_it_is_settled() {
    let x = written("decision-write-read");
    let read = |id: &str| decisions::read(&lock(&x.w.shared), id);
    let (tickets, entries) = (count(&x.w), x.w.entries().len());

    assert_eq!(read(&x.a.0).unwrap(), json!({
        "id": x.a.0, "name": A.0, "question": A.1, "type": "Conversation",
        "cards": ["/sittings/first.md", "/orc.md"], "waits_on": [], "standing": standings::CAN_BE_TAKEN_NOW,
    }), "before it is settled it has no answer");
    // What it waits on is given with each one's name beside its id: a decision ticket's name, or the title of a
    // ticket that builds.
    let b = read(&x.b.0).unwrap();
    assert_eq!((b["waits_on"].clone(), b["standing"].clone()), (json!([{ "id": x.a.0, "name": A.0 }]), json!(standings::WAITING)));
    let e = read(&x.e.0).unwrap();
    assert_eq!((e["waits_on"].clone(), e["standing"].clone()), (json!([{ "id": x.t, "name": T }]), json!(standings::WAITING)));

    x.w.store.close(&x.a.0, AGREED).unwrap();
    assert_eq!(read(&x.a.0).unwrap(), json!({
        "id": x.a.0, "name": A.0, "question": A.1, "type": "Conversation",
        "cards": ["/sittings/first.md", "/orc.md"], "waits_on": [], "standing": standings::SETTLED, "answer": AGREED,
    }), "settled, it gives the same two cards in the same order, and its answer");

    // It refuses an id nobody knows and a ticket that builds, and says which.
    let unknown = read("t-99").unwrap_err();
    assert!(unknown.contains("there is no ticket called t-99"), "{unknown}");
    let builds = read(&x.t).unwrap_err();
    assert!(builds.contains("is a ticket that builds, and not a decision ticket"), "{builds}");
    assert!(!unknown.contains("a ticket that builds") && !builds.contains("there is no ticket"), "each says which it was");

    // Reading writes nothing, to the store or to the record.
    assert_eq!((count(&x.w), x.w.entries().len()), (tickets, entries));
}

/// The entries in the record that say a decision ticket was written.
fn writes_recorded(w: &World) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::DECISION_TICKET_WRITTEN).collect()
}

// The spec's tracker:records-each-step, "Keeping each step in the record", for a write.
// shows: tracker:decision-tickets
#[test]
fn a_write_is_an_entry_in_the_record_with_the_users_words_unchanged_and_a_refused_write_leaves_none() {
    let w = world_with("decision-write-record", json!({}));
    let (one, none) = (cards(&["/orc.md"]), Vec::new());
    // A spelling slip, two spaces together, and space at both ends: all of it is the user's.
    let words = "  ok so we need  Decision Teckets then \n";
    assert!(writes_recorded(&w).is_empty());

    let said = decisions::write(&mut lock(&w.shared), &Asked { name: A.0, question: A.1, kind: None, cards: &one, waits_on: &none, users_words: words }).unwrap();
    let kept = writes_recorded(&w);
    assert_eq!(kept.len(), 1, "one write, one entry");
    assert_eq!(kept[0]["session"], senders::TRACKER, "it is from the Tracker");
    assert_eq!(kept[0]["body"]["ticket"], id_of(&said).as_str(), "it names the ticket by the id the store gave it");
    assert_eq!(kept[0]["body"]["name"], A.0, "and by its name");
    assert_eq!(kept[0]["body"]["question"], A.1);
    assert_eq!(kept[0]["body"]["users_words"].as_str(), Some(words), "the user's words, character for character");

    // A refused write leaves no such entry, whether it was refused for its words or for something else.
    decisions::write(&mut lock(&w.shared), &Asked { name: B.0, question: B.1, kind: None, cards: &one, waits_on: &none, users_words: "" }).unwrap_err();
    decisions::write(&mut lock(&w.shared), &Asked { name: B.0, question: B.1, kind: None, cards: &none, waits_on: &none, users_words: words }).unwrap_err();
    assert_eq!(writes_recorded(&w), kept, "the record holds the one entry it held");
}

const WRITE: &str = "write_decision_ticket";
const READ: &str = "read_decision_ticket";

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

/// The Orc's list of tools.
fn tools(w: &World) -> Vec<Value> {
    sent(w, "tools/list", json!({}))["tools"].as_array().cloned().unwrap()
}

/// Who each entry is from and of what kind, from one place in the record on.
fn trail(w: &World, from: usize) -> Vec<(String, String)> {
    w.entries()[from..].iter().map(|e| (e["session"].as_str().unwrap().to_string(), e["kind"].as_str().unwrap().to_string())).collect()
}

fn of(who: &str, kind: &str) -> (String, String) {
    (who.to_string(), kind.to_string())
}

// The spec's desk:offers-the-acts, "The Orc's tools for decision tickets", for writing one and reading one whole.
// shows: tracker:decision-tickets
#[test]
fn the_orcs_two_tools_give_what_the_tracker_gives_and_a_refusal_comes_back_marked_with_its_reason() {
    // Two Gates that hold the same: on one the Tracker is asked itself, on the other the same is sent as the Orc
    // sends it.
    let (asked, orc) = (world_with("decision-write-asked", json!({})), world_with("decision-write-sent", json!({})));
    let names: Vec<Value> = tools(&orc).iter().map(|t| t["name"].clone()).collect();
    assert!(names.contains(&json!(WRITE)) && names.contains(&json!(READ)), "the Orc's list of tools holds both: {names:?}");
    let t = asked.ticket("cmd", &["/C", "exit 0"]);
    assert_eq!(orc.ticket("cmd", &["/C", "exit 0"]), t);
    let (two, on) = (cards(&["/sittings/first.md", "/orc.md"]), vec![t.clone()]);
    let whole = Asked { name: A.0, question: A.1, kind: None, cards: &two, waits_on: &on, users_words: AGREED };
    let args = json!({ "name": A.0, "question": A.1, "cards": two, "waits_on": on, "users_words": AGREED });

    // A write.
    let want = decisions::write(&mut lock(&asked.shared), &whole).unwrap();
    let from = orc.entries().len();
    let (got, refused) = call(&orc, WRITE, &args);
    assert!(!refused, "{got}");
    assert_eq!(got, want, "the reply is what the Tracker gives");
    assert_eq!(orc.store.decisions().unwrap(), asked.store.decisions().unwrap(), "the store holds what the Tracker's own write left");
    assert_eq!(trail(&orc, from), vec![of(senders::ORC, kinds::CALL), of(senders::TRACKER, kinds::DECISION_TICKET_WRITTEN), of(senders::ORC, kinds::RESULT)]);
    let record = orc.entries();
    assert_eq!(record[from]["body"], json!({ "tool": WRITE, "args": args }), "the call, with what it was given");
    assert_eq!(record[from + 1]["body"], writes_recorded(&asked)[0]["body"], "the Tracker's entry is the one its own write leaves");
    assert_eq!(record[from + 2]["body"], got, "the result is the reply");

    // A read.
    let id = id_of(&got);
    let from = orc.entries().len();
    let (got, refused) = call(&orc, READ, &json!({ "ticket": id }));
    assert!(!refused, "{got}");
    assert_eq!(got, decisions::read(&lock(&orc.shared), &id).unwrap(), "the reply is what the Tracker gives");
    assert_eq!(got, decisions::read(&lock(&asked.shared), &id).unwrap(), "which is the ticket the Tracker's own write left");
    assert_eq!(trail(&orc, from), vec![of(senders::ORC, kinds::CALL), of(senders::ORC, kinds::RESULT)]);
    assert_eq!(orc.entries()[from + 1]["body"], got);

    // A refused write: the same again, while the first is still open. Then one that asks for another type.
    for (args, whole) in [(args.clone(), whole), (json!({ "name": B.0, "question": B.1, "type": "Research", "cards": two, "users_words": AGREED }), Asked { name: B.0, question: B.1, kind: Some("Research"), cards: &two, waits_on: &[], users_words: AGREED })] {
        let why = decisions::write(&mut lock(&asked.shared), &whole).unwrap_err();
        let (from, tickets) = (orc.entries().len(), count(&orc));
        let (got, refused) = call(&orc, WRITE, &args);
        assert!(refused, "it comes back marked as refused: {got}");
        assert_eq!(got, json!({ "refused": true, "why": why }), "with the Tracker's reason");
        assert_eq!(count(&orc), tickets, "nothing was written");
        assert_eq!(trail(&orc, from), vec![of(senders::ORC, kinds::CALL), of(senders::ORC, kinds::REFUSAL)], "it is in the record as a refusal, and no write is");
        assert_eq!(orc.entries()[from + 1]["body"], got);
    }

    // A read that is refused comes back the same way.
    let (got, refused) = call(&orc, READ, &json!({ "ticket": t }));
    assert!(refused, "{got}");
    assert_eq!(got, json!({ "refused": true, "why": decisions::read(&lock(&orc.shared), &t).unwrap_err() }));
}

// The spec's orc:writes-one-with-the-user, "What the Orc does when it writes one": the half that code can hold.
// shows: tracker:decision-tickets
#[test]
fn the_words_the_orc_is_given_for_the_tool_that_writes_one_hold_the_rule_for_writing_one() {
    let w = world_with("decision-write-words", json!({}));
    let tool = tools(&w).into_iter().find(|t| t["name"] == WRITE).expect("the tool that writes one is in the Orc's list");
    let said = tool["description"].as_str().unwrap();
    for rule in [
        "only for a question that can be stated sharply now, whether or not it can be answered now",
        "A question too vague for that gets no ticket",
        "only with the user's words agreeing to its question, passed on unchanged",
        "with the cards it came from",
    ] {
        assert!(said.contains(rule), "the tool's words do not hold {rule:?}: {said}");
    }
    // Nothing the Orc is given for the tool, its words or what it says of each thing it is given, names a PlayBook
    // or a role.
    let all = tool.to_string().to_lowercase();
    for named in ["playbook", ["gril", "ling"].concat().as_str(), "charting", "runner", "builder", "checker", "reviewer", "slicer", "spec-writer", "finder", "mapper", "retro"] {
        assert!(!all.contains(named), "the tool's words name {named:?}: {all}");
    }
}

/// Wherever a reply holds the id of a ticket in the store, it holds what that ticket is called too.
fn holds_no_bare_id(x: &Written, reply: &str) {
    for (id, name) in [(&x.t, T), (&x.a.0, A.0), (&x.b.0, B.0), (&x.e.0, E.0)] {
        assert!(!reply.contains(id.as_str()) || reply.contains(name), "the reply holds the id {id} and not the name {name:?}: {reply}");
    }
}

// The spec's orc:calls-one-by-its-name, "Calling one by its name", for the replies of these two acts.
// shows: tracker:decision-tickets
#[test]
fn every_reply_about_a_decision_ticket_holds_a_name_beside_each_id_in_it() {
    let x = written("decision-write-names");
    let read = |id: &str| decisions::read(&lock(&x.w.shared), id);
    let one = cards(&["/gate/tracker.md"]);

    // The reply to a write, and the ticket read whole: the ticket's own name beside its id.
    for ((id, wrote), name) in [(&x.a, A.0), (&x.b, B.0), (&x.e, E.0)] {
        for about in [wrote["decision_ticket"].clone(), read(id).unwrap()] {
            assert_eq!((about["id"].as_str(), about["name"].as_str()), (Some(id.as_str()), Some(name)), "{about}");
        }
        holds_no_bare_id(&x, &wrote.to_string());
        holds_no_bare_id(&x, &read(id).unwrap().to_string());
    }
    // And the name of each ticket it waits on beside that one's id: A's for B, and for E the title of the ticket
    // that builds.
    for about in [x.b.1["decision_ticket"].clone(), read(&x.b.0).unwrap()] {
        assert_eq!(about["waits_on"], json!([{ "id": x.a.0, "name": A.0 }]), "{about}");
    }
    for about in [x.e.1["decision_ticket"].clone(), read(&x.e.0).unwrap()] {
        assert_eq!(about["waits_on"], json!([{ "id": x.t, "name": T }]), "{about}");
    }

    // A refusal that is about a ticket that exists: the open one whose name was asked for again, and the ticket
    // that builds that was asked for as a decision.
    let taken = decisions::write(&mut lock(&x.w.shared), &Asked { name: A.0, question: "Is it written twice?", kind: None, cards: &one, waits_on: &[], users_words: AGREED }).unwrap_err();
    assert!(taken.contains(&format!("\"{}\" ({})", A.0, x.a.0)), "{taken}");
    let builds = read(&x.t).unwrap_err();
    assert!(builds.contains(&format!("\"{T}\" ({})", x.t)), "{builds}");

    // The same replies as the Orc is sent them.
    let (wrote, _) = call(&x.w, WRITE, &json!({ "name": "Waits on both kinds", "question": "Is each called by its name?", "cards": one, "waits_on": [x.b.0, x.t], "users_words": AGREED }));
    assert_eq!(wrote["decision_ticket"]["name"], "Waits on both kinds");
    assert_eq!(wrote["decision_ticket"]["waits_on"], json!([{ "id": x.b.0, "name": B.0 }, { "id": x.t, "name": T }]));
    let sent = [
        wrote.clone(),
        call(&x.w, READ, &json!({ "ticket": wrote["decision_ticket"]["id"] })).0,
        call(&x.w, READ, &json!({ "ticket": x.e.0 })).0,
        call(&x.w, WRITE, &json!({ "name": B.0, "question": "Is it written twice?", "cards": one, "users_words": AGREED })).0,
        call(&x.w, READ, &json!({ "ticket": x.t })).0,
    ];
    assert_eq!((sent[3]["refused"].clone(), sent[4]["refused"].clone()), (json!(true), json!(true)));
    for reply in sent {
        holds_no_bare_id(&x, &reply.to_string());
    }
}

/// What the refusal of each of the seven says, and no other of them says.
const SEVEN: [&str; 7] = [
    "it has no name",
    "it has no question",
    "it comes with no words of the user's agreeing to it",
    "it is given no cards",
    "is still open, and no two open decision tickets have the same name",
    "a decision ticket can only be of the type Conversation",
    "which is not a ticket in the store",
];

// The spec's tracker:refuses-what-it-cannot-keep, "Refusing one it cannot keep".
// shows: tracker:decision-tickets
#[test]
fn each_of_the_seven_it_cannot_keep_is_refused_by_name_and_nothing_is_written() {
    let x = written("decision-write-refused");
    let (one, none, gone) = (cards(&["/gate/tracker.md"]), Vec::new(), vec!["t-99".to_string()]);
    let sound = || Asked { name: "A new one", question: "Is it written?", kind: None, cards: &one, waits_on: &none, users_words: AGREED };
    let seven = [
        Asked { name: "", ..sound() },
        Asked { question: "  ", ..sound() },
        Asked { users_words: "", ..sound() },
        Asked { cards: &none, ..sound() },
        // A is still open, and this has its name word for word.
        Asked { name: A.0, ..sound() },
        Asked { kind: Some("Research"), ..sound() },
        Asked { waits_on: &gone, ..sound() },
    ];
    for (i, asked) in seven.iter().enumerate() {
        let before = count(&x.w);
        let said = decisions::write(&mut lock(&x.w.shared), asked).expect_err(SEVEN[i]);
        assert_eq!(count(&x.w), before, "nothing was written: {said}");
        for (k, words) in SEVEN.iter().enumerate() {
            assert_eq!(said.contains(words), k == i, "the refusal says which of the seven it was, and only that one. It was to say {:?}, and said: {said}", SEVEN[i]);
        }
    }

    // Everything is looked at before anything is written: one that is wrong in its first and in its last is
    // refused for both, and nothing of it is in the store.
    let before = count(&x.w);
    let said = decisions::write(&mut lock(&x.w.shared), &Asked { name: "", waits_on: &gone, ..sound() }).unwrap_err();
    assert!(said.contains(SEVEN[0]) && said.contains(SEVEN[6]), "{said}");
    assert_eq!(count(&x.w), before);

    // Asking for the one type there is by its name is no fault.
    let before = count(&x.w);
    decisions::write(&mut lock(&x.w.shared), &Asked { kind: Some("Conversation"), ..sound() }).unwrap();
    assert_eq!(count(&x.w), before + 1, "what the seven were made from is written, so each was refused for its one fault");

    // The name of one that is settled is free again.
    x.w.store.close(&x.a.0, "yes").unwrap();
    let before = count(&x.w);
    let again = decisions::write(&mut lock(&x.w.shared), &Asked { name: A.0, ..sound() }).unwrap();
    assert_eq!(count(&x.w), before + 1);
    assert_ne!(id_of(&again), x.a.0, "it is a new ticket, and not the settled one");
    assert_eq!(x.w.store.get(&id_of(&again)).unwrap()["name"], A.0);
}
