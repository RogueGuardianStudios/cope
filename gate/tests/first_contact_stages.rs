//! Slice two, G3. The PlayBook answer (`/api/playbooks`) sends, under `first_contact`, the stages of the First Contact
//! of the PlayBook in force, in their order, as `firstcontact::procedure` reads them to run First Contact, each with its
//! name and the role that fills it (null for the Gate's own stages, which name no role): `{ "stages": [ { name, role } ] }`.
//! Where the PlayBook has no First Contact, or it cannot be read, it is `{ "why": <the Gate's words> }`, the words First
//! Contact gives when started without one. It is made with the Gate let go of, and holds no card text.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

fn answer(w: &World) -> Value {
    let (code, body) = get(w, "/api/playbooks");
    assert_eq!(code, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let at = to.join(e.file_name());
        if e.path().is_dir() { copy(&e.path(), &at) } else { fs::copy(e.path(), at).unwrap(); }
    }
}

const PROSE: &str = "Words of the card that must never be in the answer: gather the parts, then ponder them.";

/// A copy of the test PlayBook, with a First Contact of the given stages.
fn playbook(name: &str, stages: &Value) -> PathBuf {
    // Kept as COPE's own are, in a folder of PlayBooks of its own: PlayBooks beside it are listed, so none but this one may be.
    let book = std::env::temp_dir().join(format!("cope-fc-stages-{name}-{}", std::process::id())).join("playbooks").join("test");
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
    copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"), &book);
    fs::create_dir_all(book.join("first-contact")).unwrap();
    fs::write(book.join("first-contact").join("first-contact.md"), format!("# First Contact\n\n{PROSE}\n\n```json\n{}\n```\n", json!({ "stages": stages }))).unwrap();
    book
}

fn three() -> Value {
    json!([{ "name": "facts" }, { "name": "top level", "role": "reporter", "rounds": 2, "adds": "<<<standin [{\"report\": {\"outcome\": \"done\"}}] standin>>>" }, { "name": "report" }])
}

fn world_on(name: &str, book: &Path) -> World {
    world_with(name, json!({ "playbook": book }))
}

// shows: "a PlayBook whose First Contact has three stages gives the three in order with their roles"
#[test]
fn three_stages_are_given_in_order_with_their_roles() {
    let book = playbook("three", &three());
    let w = world_on("fc-stages-three", &book);
    let a = answer(&w);
    assert_eq!(a["first_contact"], json!({ "stages": [{ "name": "facts", "role": null }, { "name": "top level", "role": "reporter" }, { "name": "report", "role": null }] }), "{}", a["first_contact"]);
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}

// shows: "a PlayBook with no First Contact gives the reason"; "where the PlayBook has no First Contact, or it cannot be read, the Gate's own words for why"
#[test]
fn a_playbook_with_no_first_contact_or_one_that_cannot_be_read_gives_the_gates_words() {
    // The test PlayBook as it is holds no First Contact.
    let w = world("fc-stages-none");
    let a = answer(&w);
    let book = lock(&w.shared).settings["playbook"].as_str().map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"));
    let why = cope_gate::firstcontact::procedure(&book).unwrap_err();
    assert!(why.contains("has no First Contact"), "{why}");
    assert_eq!(a["first_contact"]["why"].as_str().map(|s| s.replace(&*book.display().to_string(), "")), Some(why.replace(&*book.display().to_string(), "")), "{}", a["first_contact"]);
    assert!(a["first_contact"].get("stages").is_none());
    // One that holds a stage the Gate knows nothing of.
    let bad = playbook("unreadable", &json!([{ "name": "guess" }]));
    let w = world_on("fc-stages-unreadable", &bad);
    let a = answer(&w);
    assert_eq!(a["first_contact"]["why"], cope_gate::firstcontact::procedure(&bad).unwrap_err().as_str(), "{}", a["first_contact"]);
    assert!(a["first_contact"].get("stages").is_none());
    let _ = fs::remove_dir_all(bad.parent().unwrap().parent().unwrap());
}

// shows: "no card text" in the answer
#[test]
fn the_playbook_answer_holds_no_card_text_of_first_contact() {
    let book = playbook("text", &three());
    let w = world_on("fc-stages-text", &book);
    let (code, body) = get(&w, "/api/playbooks");
    assert_eq!(code, 200);
    assert!(!body.contains("ponder them") && !body.contains("must never be in the answer"), "the answer holds the card's words");
    assert!(!body.contains("standin"), "the answer holds the stage's script");
    let a: Value = serde_json::from_str(&body).unwrap();
    for s in a["first_contact"]["stages"].as_array().unwrap() {
        let mut keys: Vec<&String> = s.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(keys, ["name", "role"], "{s}");
    }
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}

// shows: "the stages the answer sends are the ones First Contact runs"
#[test]
fn the_stages_sent_are_the_ones_first_contact_runs() {
    let book = playbook("runs", &three());
    let w = world_with("fc-stages-runs", json!({ "playbook": book, "cards": "map", names::INTERNET: true, "map_checks": [], "after_map_change": [] }));
    fs::write(w.project.join("src").join("engine.cpp"), "int main() {}\n").unwrap();
    fs::create_dir_all(w.project.join("map")).unwrap();
    fs::write(w.project.join("map").join("project.md"), "---\ntype: Node\ntitle: \"Game\"\ndescription: \"Not yet said.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nNot yet said.\n\n# Behaviours\n\nNone decided yet.\n").unwrap();
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "code"]).unwrap();
    let sent: Vec<String> = answer(&w)["first_contact"]["stages"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap().to_string()).collect();
    let _ = cope_gate::firstcontact::run(&w.shared, "yes, map what is there");
    let begun: Vec<String> = w.entries().into_iter().filter(|e| e["kind"] == kinds::FIRST_CONTACT && e["body"]["said"] == "begun").map(|e| e["body"]["stage"].as_str().unwrap().to_string()).collect();
    assert!(begun.len() >= 2 && sent.starts_with(&begun), "the stages run {begun:?} are the first of those sent {sent:?}");
    assert_eq!(sent, ["facts", "top level", "report"]);
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}

fn ask(port: u16, route: &'static str) -> std::thread::JoinHandle<(u16, String)> {
    std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        common::read_reply(&mut s)
    })
}

// shows: "what is read from disk for the stages is read with the Gate let go of"
#[test]
fn while_the_stages_are_being_made_the_pages_state_read_is_answered() {
    let book = playbook("held", &three());
    let w = world_on("fc-stages-held", &book);
    let hold = cope_gate::page::GuidanceHold::new();
    cope_gate::page::hold_guidance_for(&w.project, Some(hold.clone()));
    let port = lock(&w.shared).port;
    let held = ask(port, "/api/playbooks");
    assert!(hold.reached(30), "the answer never reached its hold");
    let state = ask(port, "/api/state");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(state.join().unwrap()).unwrap());
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(!held.is_finished(), "the answer came back while it was held");
    let Ok((code, body)) = got else {
        hold.release();
        cope_gate::page::hold_guidance_for(&w.project, None);
        panic!("the page's state read was not answered while the PlayBook answer was being made");
    };
    assert_eq!(code, 200, "{body}");
    hold.release();
    let (code, body) = held.join().unwrap();
    cope_gate::page::hold_guidance_for(&w.project, None);
    assert_eq!(code, 200, "{body}");
    let a: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(a["first_contact"]["stages"].as_array().map(|s| s.len()), Some(3), "{}", a["first_contact"]);
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}

// Not a sentence of the ticket: what the real Runner PlayBook gives, said by the test's output.
#[test]
fn what_the_real_runner_playbook_gives() {
    let runner = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("runner");
    let w = world_with("fc-stages-runner", json!({ "playbook": runner }));
    let start = std::time::Instant::now();
    let a = answer(&w);
    println!("runner PlayBook: first_contact = {} (one asking took {:?})", a["first_contact"], start.elapsed());
    let names: Vec<&str> = a["first_contact"]["stages"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names.first(), Some(&"facts"));
    assert_eq!(names.last(), Some(&"report"));
}
