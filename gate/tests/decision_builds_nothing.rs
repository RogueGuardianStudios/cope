//! Nothing is built from a decision ticket: the refusals of "Building nothing from one" in spec 03, "Decision
//! tickets, first cut", which the spec calls tracker:builds-nothing-from-one.
//!
//! They are made at the two places the spec's Seam 5 names: the Dispatcher's start of a Runner, which a single
//! Runner and a step of a PlayBook both go through, and the Landing. Each test is on a Gate with the stand-in
//! store and the test PlayBook, and writes its decision ticket through the store's own opening.

mod common;
use common::world::*;
use cope_gate::engine;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, standings, states, INTEGRATION};
use cope_gate::tracker::{is_decision, Tickets};
use cope_gate::{git, land};
use serde_json::{json, Value};

/// What a person calls the decision ticket these tests write.
const NAME: &str = "The standing word";

/// One decision ticket, waiting on nothing, so that it can be taken now. Returns the id the store gave it.
fn decision(w: &World) -> String {
    w.store.write_decision(NAME, "What does the user say once that holds until they take it back?", "Conversation", &["/orc.md".to_string()], &[]).unwrap()
}

/// Every role of the test PlayBook that takes a ticket, and two that take none. The second of each pair says
/// whether the role works in another session's worktree, and so must be told whose.
const ROLES: [(&str, bool); 6] = [("builder", false), ("cpp-builder", false), ("checker", true), ("ticket-reviewer", true), ("reader", false), ("reporter", false)];

/// Ask for a Runner in `role` with `ticket` named, giving it whatever else its role needs: a task, which is a
/// script that hands in a report in the shape any of the six is asked for, and for a role that works in another
/// session's worktree, `made`, the session whose worktree that is.
fn ask(w: &World, role: &str, in_anothers: bool, ticket: &str, made: &str) -> Result<Value, String> {
    let whole = report(json!({ "outcome": "done", "files_changed": [], "delivered": [], "missing": [], "summary": "" }));
    w.try_start(role, Some(ticket), in_anothers.then_some(made), json!([whole]))
}

/// How many sessions the Gate holds, the worktrees git lists for the project, and the folders under
/// `.cope/worktrees`.
fn held(w: &World) -> (usize, Vec<String>, Vec<String>) {
    let sessions = lock(&w.shared).sessions.len();
    let listed: Vec<String> = git::run(&w.project, &["worktree", "list"]).unwrap().lines().map(String::from).collect();
    let mut folders: Vec<String> = std::fs::read_dir(w.project.join(".cope").join("worktrees")).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    folders.sort();
    (sessions, listed, folders)
}

/// The note that gives one slot of a step its task: a script that hands in a report, as `ask` gives a Runner.
fn note(slot: &str) -> Value {
    json!({ slot: format!("<<<standin {} standin>>>", json!([report(json!({ "outcome": "done", "files_changed": [] }))])) })
}

/// The entries of the record written after its first `from`.
fn since(w: &World, from: usize) -> Vec<Value> {
    w.entries().into_iter().skip(from).collect()
}

// The spec's own check of tracker:builds-nothing-from-one, widened to every role of the test PlayBook that takes
// a ticket and to two that take none.
// shows: tracker:decision-tickets
#[test]
fn nothing_is_built_from_a_decision_ticket_no_runner_no_step_and_no_landing() {
    let w = world("decision-builds-nothing");
    let d = decision(&w);
    let t = w.ticket(HOST, &["version"]);
    // A builder that worked on another ticket and has ended: the session whose worktree a checker and a
    // ticket-reviewer are told to read, so that the ticket is the only thing wrong with what they are asked.
    let other = w.ticket(HOST, &["version"]);
    let (made, cause) = w.run("builder", Some(&other), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    assert_eq!(cause, "the report was accepted");

    let asked = w.store.get(&d).unwrap();
    assert!(is_decision(&asked) && asked["standing"] == standings::CAN_BE_TAKEN_NOW, "{asked}");
    let ready = w.store.get(&t).unwrap();
    assert_eq!(ready["state"], states::READY);
    let before = held(&w);
    assert_eq!((before.0, before.1.len(), before.2.clone()), (1, 2, vec![made.clone()]), "one session, the project's own folder and that session's worktree: {before:?}");
    let written = w.entries().len();

    for (role, in_anothers) in ROLES {
        let said = ask(&w, role, in_anothers, &d, &made).unwrap_err();
        assert!(said.contains("is a decision ticket"), "{role}: {said}");
        assert!(said.contains("nothing is built from one"), "{role}: {said}");
        assert!(said.contains(NAME), "{role}: it is called by its name beside its id: {said}");
    }

    // A step of a PlayBook on it is refused, and not started to end as failed: no step is kept.
    let said = engine::start(&w.shared, "build", Some(&d), None, &note("builder"), &[]).unwrap_err();
    assert!(said.contains("is a decision ticket") && said.contains("nothing is built from one") && said.contains(NAME), "the step: {said}");
    assert!(lock(&w.shared).runs.is_empty(), "no step is kept");

    // A landing of it is refused, and says why. The three sessions named are not what is wrong first.
    let said = land::land(&w.shared, &d, &made, "checker-0", "ticket-reviewer-0").unwrap_err();
    assert!(said.contains("is a decision ticket") && said.contains("nothing is built from one") && said.contains(NAME), "the landing: {said}");
    assert!(!git::has(&w.project, INTEGRATION), "nothing landed");

    assert_eq!(held(&w), before, "no session was kept and no worktree was made");
    let after = since(&w, written);
    assert!(!after.iter().any(|e| e["kind"] == kinds::TASK || e["kind"] == kinds::TOKEN), "the record holds no task and no token for any of them: {after:?}");
    // As with any refused landing, the refusal is in the record, with its reason.
    let refused: Vec<&Value> = after.iter().filter(|e| e["kind"] == kinds::LANDING_REFUSED).collect();
    assert_eq!(refused.len(), 1, "{after:?}");
    assert_eq!((&refused[0]["body"]["ticket"], &refused[0]["body"]["why"]), (&json!(d), &json!(said)));
    assert!(!after.iter().any(|e| e["kind"] == kinds::LANDING_STARTED), "and no landing was begun");
    assert_eq!(w.store.get(&d).unwrap(), asked, "the decision ticket can still be taken now");
    assert_eq!(w.store.get(&t).unwrap(), ready, "the ticket that builds is as it was");
}

// The Gate cannot tell that the ticket named is not a decision ticket, and where no rule covers a case it refuses.
// shows: tracker:decision-tickets
#[test]
fn where_the_store_cannot_be_asked_an_asking_that_names_a_ticket_is_refused_with_the_stores_reason() {
    let w = world("decision-store-cannot-be-asked");
    let t = w.ticket(HOST, &["version"]);
    *w.store.fail.lock().unwrap() = Some("Beads could not be run".into());

    // A reader needs no ticket, and with the store answering it is started with this one named.
    assert_eq!(ask(&w, "reader", false, &t, ""), Err("Beads could not be run".to_string()));
    // A builder needs one, and was refused this way before there were decision tickets.
    assert_eq!(ask(&w, "builder", false, &t, ""), Err("Beads could not be run".to_string()));
    let (sessions, listed, folders) = held(&w);
    assert_eq!((sessions, listed.len(), folders), (0, 1, vec![]), "no session is kept, and the project's own folder is its only worktree: {listed:?}");

    // A step is not refused for it: it starts as it always has, and the same rule then holds for the Runner it
    // asks for, which here is one that needs no ticket.
    let step = engine::start(&w.shared, "report", Some(&t), None, &note("reporter"), &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!((&ended["outcome"], &ended["why"]), (&json!("failed"), &json!("Beads could not be run")), "{ended}");
    assert!(lock(&w.shared).sessions.is_empty());
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::TASK), "and no task is in the record");
}

/// Wait for a session that was started, and say why it ended.
fn ended(w: &World, started: Result<Value, String>) -> String {
    w.ended(started.unwrap()["session"].as_str().unwrap())
}

// What the refusals of the spec's tracker:builds-nothing-from-one leave as it was.
// shows: tracker:decision-tickets
#[test]
fn an_asking_that_names_no_decision_ticket_goes_as_it_did_before() {
    let w = world("decision-not-one");
    // A project with no tickets yet is not a store that cannot be asked: any id is nobody's there, which is no
    // decision ticket, so a role that needs no ticket is started.
    assert_eq!(ended(&w, ask(&w, "reader", false, "no-such", "")), "the report was accepted");

    // With a decision ticket in the store, and a ticket ready to build: each of the six askings that is refused
    // on the decision ticket is started on the ticket that builds, so the decision ticket was all that was wrong.
    let d = decision(&w);
    let t = w.ticket(HOST, &["version"]);
    let (made, cause) = w.run("builder", Some(&t), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    assert_eq!(cause, "the report was accepted", "a builder asked for on the ticket that builds is still started");
    assert_eq!(w.store.get(&t).unwrap()["state"], states::BUILDING, "and the Tracker is told, as it was");
    for (role, in_anothers) in ROLES {
        assert_eq!(ended(&w, ask(&w, role, in_anothers, &t, &made)), "the report was accepted", "{role}");
    }
    // An id nobody knows is still nobody's with tickets in the store: a role that needs none is started, and a
    // role that needs one is refused in the store's words.
    assert_eq!(ended(&w, ask(&w, "reader", false, "no-such", "")), "the report was accepted");
    assert_eq!(ask(&w, "builder", false, "no-such", ""), Err("there is no ticket called no-such".to_string()));

    // A step on an id nobody knows still starts, and ends as failed when its first Runner is refused.
    let step = engine::start(&w.shared, "build", Some("no-such"), None, &note("builder"), &[]).unwrap()["step"].as_str().unwrap().to_string();
    let over = engine::wait(&w.shared, &step).unwrap();
    assert_eq!((&over["outcome"], &over["why"]), (&json!("failed"), &json!("there is no ticket called no-such")), "{over}");
    assert_eq!(w.store.get(&d).unwrap()["standing"], standings::CAN_BE_TAKEN_NOW, "none of it touched the decision ticket");
}
