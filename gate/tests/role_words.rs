//! Slice two, G1. The PlayBook answer (`/api/playbooks`) lists every role of the PlayBook in force under `roles`, each
//! as `{ role, guidance_hash }` or, where its card cannot be loaded, `{ role, why }`, and holds no role's words. One
//! role's own words, as the Dispatcher hands them to a Runner (the layers laid), are read by `GET /api/role-words?role=<name>`
//! as `{ role, words, guidance_hash }`; the hash of those words is the one in the list and the one a Runner's task names.
//! Both are made with the Gate let go of.

mod common;
use common::book::*;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::io::Write;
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

fn words_of(w: &World, role: &str) -> (u16, Value) {
    let (code, body) = get(w, &format!("/api/role-words?role={role}"));
    (code, serde_json::from_str(&body).unwrap_or_else(|e| panic!("{body:?}: {e}")))
}

fn listed<'a>(a: &'a Value, role: &str) -> &'a Value {
    a["roles"].as_array().unwrap().iter().find(|r| r["role"] == role).unwrap_or_else(|| panic!("no role {role} in {}", a["roles"]))
}

fn in_a_slot(a: &Value, role: &str) -> bool {
    a["patterns"].as_array().unwrap().iter().any(|p| p["roles"].as_object().into_iter().flatten().any(|(_, r)| r["role"] == role))
}

fn hash_in_the_record(w: &World, role: &str, ticket: Option<&str>, steps: Value) -> String {
    let (session, _) = w.run(role, ticket, None, steps);
    let task = w.entries().into_iter().find(|e| e["kind"] == kinds::TASK && e["session"] == session).unwrap();
    task["body"]["guidance"]["role_hash"].as_str().unwrap().to_string()
}

// shows: "For every role of the PlayBook in force, with its layers, whether it is in a pattern's slot or in none, the PlayBook answer sends the role's own words as the Dispatcher hands them to a Runner, beside the hash it sends today; the hash of those words equals that hash"; "see their hash equal to the hash a Runner's task in the record names for that role"
#[test]
fn a_role_in_a_slot_and_a_role_in_no_pattern_give_their_words_and_the_hash_a_runner_was_given() {
    let w = world("role-words");
    let a = answer(&w);
    assert!(in_a_slot(&a, "builder") && !in_a_slot(&a, "reader"), "the test needs one role in a slot and one in none");
    let t = w.ticket("git", &["status"]);
    for (role, ticket, steps) in [("builder", Some(t.as_str()), json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))])), ("reader", None, json!([report(json!({ "outcome": "done" }))]))] {
        let in_record = hash_in_the_record(&w, role, ticket, steps);
        let (code, said) = words_of(&w, role);
        assert_eq!(code, 200, "{said}");
        let text = said["words"].as_str().unwrap_or_else(|| panic!("no words for {role}: {said}"));
        assert!(text.starts_with("# What every role holds to"), "{text}");
        assert_eq!((said["role"].as_str(), said["guidance_hash"].as_str()), (Some(role), Some(in_record.as_str())), "{role}: the hash the read gives is the one the Runner's task names");
        assert_eq!(cope_gate::dispatch::words_hash(text), in_record, "{role}: the hash of the words is that hash");
        assert_eq!(listed(&a, role)["guidance_hash"], in_record.as_str(), "{role}: the list gives the same hash");
    }
    // Beside the hash the answer sends today for a role in a slot.
    let build = a["patterns"].as_array().unwrap().iter().find(|p| p["name"] == "build").unwrap();
    assert_eq!(build["roles"]["builder"]["guidance_hash"], listed(&a, "builder")["guidance_hash"]);
}

// shows: "the PlayBook answer holds no role's words": a phrase from a role's words is not in its body, and each role is listed with only its name and hash
#[test]
fn the_playbook_answer_holds_no_roles_words() {
    let w = world("role-words-none");
    let (_, whole) = words_of(&w, "reader");
    let words = whole["words"].as_str().unwrap();
    let (code, body) = get(&w, "/api/playbooks");
    assert_eq!(code, 200);
    // A line of the words every role holds to, and a line of the role's own.
    for line in words.lines().filter(|l| l.trim().len() > 20).take(6) {
        assert!(!body.contains(line.trim()), "the answer holds {line:?}");
    }
    let a: Value = serde_json::from_str(&body).unwrap();
    for r in a["roles"].as_array().unwrap() {
        let mut keys: Vec<&String> = r.as_object().unwrap().keys().collect();
        keys.sort();
        assert!(keys == ["guidance_hash", "role"] || keys == ["role", "why"], "{r}");
    }
}

// shows: "with its layers"; "every role of the PlayBook": layers laid, and every role card is listed
#[test]
fn the_words_are_those_with_the_projects_layer_laid_and_every_role_card_is_listed() {
    let w = world("role-words-layers");
    let before = words_of(&w, "reader").1["words"].as_str().unwrap().to_string();
    let was = listed(&answer(&w), "reader")["guidance_hash"].clone();
    let layer = cope_gate::playbook::project_layer(&w.project, "test").join("work").join("reader.md");
    put(&layer, "---\ntype: Role\nrole: reader\nwriting: none\nworktree: none\ntools: [report]\nsession: fresh\nneeds: [question]\ntier: low\nreturns: [outcome]\n---\n\n# Reader\n\nAs this project has it.\n");
    let a = answer(&w);
    let now = words_of(&w, "reader").1;
    assert!(now["words"].as_str().unwrap().contains("As this project has it.") && !before.contains("As this project has it."), "{now}");
    assert_ne!(listed(&a, "reader")["guidance_hash"], was);
    assert_eq!(listed(&a, "reader")["guidance_hash"], hash_in_the_record(&w, "reader", None, json!([report(json!({ "outcome": "done" }))])));
    let names: Vec<&str> = a["roles"].as_array().unwrap().iter().map(|r| r["role"].as_str().unwrap()).collect();
    assert!(names.contains(&"greedy") && names.contains(&"builder"), "{names:?}");
    assert!(!names.contains(&"index") && !names.contains(&"PLAYBOOK"), "{names:?}");
    assert!(names.windows(2).all(|p| p[0] < p[1]), "sorted by name, none twice: {names:?}");
}

// shows: "a role whose card cannot be loaded gives the Gate's reason instead, as today"; "a broken role card gives its reason"; "a slot naming a role with no card gives { role, why }"
#[test]
fn a_broken_role_card_and_a_slot_with_no_card_give_the_gates_reason_and_no_words() {
    let b = books("role-words-broken");
    let w = world_beside(&b, "role-words-broken", json!({}));
    let card = b.in_settings.join("work").join("reader.md");
    let mut bytes = std::fs::read(&card).unwrap();
    bytes.extend_from_slice(&[0xff, 0xfe, 0xfd]);
    std::fs::write(&card, bytes).unwrap();
    // A slot of a pattern that names a role no card gives.
    let pattern = b.in_settings.join("patterns").join("report.md");
    let text = std::fs::read_to_string(&pattern).unwrap();
    std::fs::write(&pattern, text.replace("\"role\": \"reporter\"", "\"role\": \"ghost\"")).unwrap();
    let a = answer(&w);
    for role in ["reader", "ghost"] {
        let r = listed(&a, role);
        assert!(r["why"].as_str().is_some_and(|why| !why.is_empty()) && r.get("guidance_hash").is_none(), "{role}: {r}");
        let (code, said) = words_of(&w, role);
        assert_eq!(code, 200, "{said}");
        assert_eq!(said["why"], r["why"], "{role}");
        assert!(said.get("words").is_none() && said.get("guidance_hash").is_none(), "{said}");
    }
    assert!(listed(&a, "builder")["guidance_hash"].is_string());
}

// shows: "the role is found by equality with a name in the list the Gate made": unknown or hostile names are refused with 404 and `why` only, and nothing leaks
#[test]
fn an_unknown_or_hostile_name_is_refused_with_its_reason_only() {
    let w = world("role-words-hostile");
    // A file outside the PlayBook holding words that must never come back.
    put(&w.project.join("secret.md"), "---\ntype: Role\n---\n\nSECRET WORDS\n");
    for asked in ["", "nobody", "..", "../builder", "work/builder", "work%2Fbuilder", "..%5Cbuilder", "C:builder", "c%3A%5Cx", "build%00er", "Builder", "builder%20", "../../../../secret"] {
        let (code, body) = get(&w, &format!("/api/role-words?role={asked}"));
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(code, 404, "{asked:?}: {body}");
        assert_eq!(v.as_object().unwrap().keys().collect::<Vec<_>>(), ["why"], "{asked:?}: {body}");
        assert!(!body.contains("SECRET") && !body.contains("What every role holds to"), "{asked:?}: {body}");
    }
    let long = "x".repeat(300);
    let (_, body) = get(&w, &format!("/api/role-words?role={long}"));
    assert!(body.len() < 250 && body.contains("(cut)"), "{body}");
    assert_eq!(get(&w, "/api/role-words").0, 404);
}

fn ask(port: u16, route: &'static str) -> std::thread::JoinHandle<(u16, String)> {
    std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        common::read_reply(&mut s)
    })
}

/// While `route` is being made and held, the page's state read is answered.
fn the_state_read_is_answered_while_held(name: &str, route: &'static str) {
    let w = world(name);
    let hold = cope_gate::page::GuidanceHold::new();
    cope_gate::page::hold_guidance_for(&w.project, Some(hold.clone()));
    let port = lock(&w.shared).port;
    let held = ask(port, route);
    assert!(hold.reached(30), "the answer never reached its hold");
    let state = ask(port, "/api/state");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(state.join().unwrap()).unwrap());
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(!held.is_finished(), "the answer came back while it was held");
    let Ok((code, body)) = got else {
        hold.release();
        cope_gate::page::hold_guidance_for(&w.project, None);
        panic!("the page's state read was not answered while {route} was being made");
    };
    assert_eq!(code, 200, "{body}");
    hold.release();
    let (code, body) = held.join().unwrap();
    cope_gate::page::hold_guidance_for(&w.project, None);
    assert_eq!(code, 200, "{body}");
}

// shows: "no folder is walked and no card read while the Gate is held", for the list of roles
#[test]
fn while_the_roles_are_being_listed_the_pages_state_read_is_answered() {
    the_state_read_is_answered_while_held("role-words-let-go-list", "/api/playbooks");
}

// shows: "no folder is walked and no card read while the Gate is held", for one role's words
#[test]
fn while_one_roles_words_are_being_made_the_pages_state_read_is_answered() {
    the_state_read_is_answered_while_held("role-words-let-go-one", "/api/role-words?role=reader");
}

// Not a sentence of the ticket: the time one asking of the PlayBook answer takes on the real Runner PlayBook, said by the test's output.
#[test]
fn how_long_one_asking_takes_on_the_real_runner_playbook() {
    let runner = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("runner");
    let w = world_with("role-words-runner", json!({ "playbook": runner }));
    let start = std::time::Instant::now();
    let a = answer(&w);
    let took = start.elapsed();
    let roles = a["roles"].as_array().unwrap().len();
    let bytes = serde_json::to_string(&a["roles"]).unwrap().len();
    println!("runner PlayBook: {roles} roles listed, {bytes} bytes of list, one asking took {took:?}");
    assert!(roles > 10 && a["roles"].as_array().unwrap().iter().all(|r| r["guidance_hash"].is_string()), "{}", a["roles"]);
}

const FACT_KEYS: [&str; 5] = ["returns", "tier", "tools", "worktree", "writing"];

fn facts_of(v: &Value) -> Value {
    let mut m = serde_json::Map::new();
    for k in FACT_KEYS {
        m.insert(k.to_string(), v.get(k).cloned().unwrap_or_else(|| panic!("no key {k} in {v}")));
    }
    Value::Object(m)
}

// shows: "also sends, for every role whether it fills a slot or none, its tier, what it may write (writing and worktree), its tools and what it returns, ... under the same key names and shapes as a slot's role has in the PlayBook answer"; "for a role in no pattern and for one in a slot the read gives those keys, equal to what the slot's role in the PlayBook answer gives for the one in a slot"; "The words and their hash are unchanged"
#[test]
fn the_words_read_gives_the_roles_facts_as_a_slots_role_has_them() {
    let w = world("role-words-facts");
    let a = answer(&w);
    assert!(in_a_slot(&a, "builder") && !in_a_slot(&a, "reader"), "the test needs one role in a slot and one in none");
    let build = a["patterns"].as_array().unwrap().iter().find(|p| p["name"] == "build").unwrap();
    let slot = &build["roles"]["builder"];
    let (_, said) = words_of(&w, "builder");
    assert_eq!(facts_of(&said), facts_of(slot), "{said} against {slot}");
    assert!(said["tools"].as_array().unwrap().iter().any(|t| t == "write") && said["returns"].as_array().unwrap().iter().any(|t| t == "outcome"), "{said}");
    assert_eq!(said["guidance_hash"], slot["guidance_hash"]);
    // A role in no pattern gives the same keys, from its own card.
    let (code, none) = words_of(&w, "reader");
    assert_eq!(code, 200, "{none}");
    let f = facts_of(&none);
    assert!(f["tier"].is_string() && f["writing"].is_string() && f["worktree"].is_string() && f["tools"].is_array() && f["returns"].is_array(), "{none}");
    let mut keys: Vec<&String> = none.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["guidance_hash", "returns", "role", "tier", "tools", "words", "worktree", "writing"], "no session, needs or refused: a slot's, not a role's");
    // The slot's own keys are still all there.
    for k in ["session", "needs", "refused"] {
        assert!(slot.get(k).is_some(), "{k} in {slot}");
    }
}

// shows: "A role whose card cannot be loaded still answers { role, why } and nothing else", and the answer read every 4 seconds gets none of the facts under its list of roles
#[test]
fn a_role_that_cannot_be_loaded_gives_no_facts_and_the_list_holds_none() {
    let b = books("role-words-facts-broken");
    let w = world_beside(&b, "role-words-facts-broken", json!({}));
    let card = b.in_settings.join("work").join("reader.md");
    let mut bytes = std::fs::read(&card).unwrap();
    bytes.extend_from_slice(&[0xff, 0xfe, 0xfd]);
    std::fs::write(&card, bytes).unwrap();
    let (code, said) = words_of(&w, "reader");
    assert_eq!(code, 200);
    let mut keys: Vec<&String> = said.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["role", "why"], "{said}");
    for r in answer(&w)["roles"].as_array().unwrap() {
        for k in FACT_KEYS {
            assert!(r.get(k).is_none(), "{k} in the list entry {r}");
        }
    }
}

// Not a sentence of the ticket: what the real Runner PlayBook's role in no pattern gives, said by the test's output.
#[test]
fn what_the_real_runner_playbook_gives_for_a_role_in_no_pattern() {
    let runner = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("runner");
    let w = world_with("role-words-facts-runner", json!({ "playbook": runner }));
    let a = answer(&w);
    let none = a["roles"].as_array().unwrap().iter().map(|r| r["role"].as_str().unwrap()).find(|r| !in_a_slot(&a, r)).expect("a role in no pattern").to_string();
    let (code, said) = words_of(&w, &none);
    assert_eq!(code, 200, "{said}");
    let mut shown = said.clone();
    shown["words"] = json!(format!("({} bytes)", said["words"].as_str().unwrap().len()));
    println!("runner PlayBook, role in no pattern {none}: {shown}");
    assert!(said["tier"].is_string() && said["tools"].is_array() && said["returns"].is_array(), "{said}");
}
