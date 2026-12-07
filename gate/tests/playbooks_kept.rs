//! Slice two, G2. Which PlayBooks there are, and one card of one. The PlayBook answer (`/api/playbooks`) sends every
//! PlayBook kept beside the one the settings name, and that one too: its name, version, state and description from
//! its front card, which of its cards is its method where it names one, whether the settings name it, and the place
//! of each of its cards. No card's text is in it. `/api/playbook-card?playbook=<name>&card=<place>` sends one card's
//! text with the layers laid as when the Orc starts work by that PlayBook, and refuses what is not a PlayBook the Gate
//! lists or a place it listed for it.

mod common;
use common::book::*;
use common::world::*;
use cope_gate::gate::lock;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

/// GET `route` on the Gate's listener, as a browser asks: the status and what came back.
fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

fn json_of(w: &World, route: &str) -> (u16, Value) {
    let (code, body) = get(w, route);
    (code, serde_json::from_str(&body).unwrap_or_else(|e| panic!("{route} answered {body:?}: {e}")))
}

/// The third PlayBook of the tests' own: it names no method, and keeps a card in a folder of its own.
const THIRD: &str = "zibbet";
const THIRD_FRONT: &str = "---\ntype: PlayBook\nname: zibbet\nversion: 0.0.9\nstate: made up for a check\ndescription: \"A third PlayBook, with no method.\"\n---\n\n# What this is\n\nNothing.\n";

/// Three PlayBooks beside each other: the copy of the test PlayBook the settings name, the stand-in, and a third.
fn three(name: &str) -> (Books, World) {
    let b = books(name);
    put(&b.home.join("playbooks").join(THIRD).join("PLAYBOOK.md"), THIRD_FRONT);
    put(&b.home.join("playbooks").join(THIRD).join("deep").join("down").join("card.md"), "A card down in a folder.\n");
    let w = world_beside(&b, name, json!({}));
    (b, w)
}

fn kept_of<'a>(answer: &'a Value, name: &str) -> &'a Value {
    answer["kept"].as_array().unwrap().iter().find(|k| k["name"] == name).unwrap_or_else(|| panic!("no PlayBook {name} in {answer}"))
}

fn card_route(playbook: &str, card: &str) -> String {
    format!("/api/playbook-card?playbook={playbook}&card={card}")
}

// shows: "The PlayBook answer sends every PlayBook kept beside the one the settings name, and that one too: for each its name, version, state and description from its front card, which of its cards is its method where it names one, whether it is the one the settings name, and the place of each of its cards"; "a test world with three PlayBooks beside each other gives all three with their fields and card places"
#[test]
fn three_playbooks_beside_each_other_are_all_given_with_their_fields_and_the_place_of_each_card() {
    let (_b, w) = three("kept-three");
    let (code, a) = json_of(&w, "/api/playbooks");
    assert_eq!(code, 200, "{a}");
    let names: Vec<&str> = a["kept"].as_array().unwrap().iter().map(|k| k["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["test", NAME, THIRD], "{a}");
    // The one the settings name.
    let t = kept_of(&a, "test");
    assert_eq!((&t["version"], &t["state"], &t["named_by_settings"], &t["method"]), (&json!("0.1.0"), &json!("for checks only"), &json!(true), &Value::Null), "{t}");
    assert!(t["description"].as_str().unwrap().starts_with("Roles that exist only to exercise the Gate"), "{t}");
    assert!(t["cards"].as_array().unwrap().contains(&json!("PLAYBOOK.md")), "{t}");
    assert!(t["cards"].as_array().unwrap().iter().all(|c| c.as_str().unwrap().ends_with(".md") && !c.as_str().unwrap().contains('\\')), "{t}");
    // The stand-in, beside it: its method is the card its front card names.
    let s = kept_of(&a, NAME);
    assert_eq!((&s["version"], &s["state"], &s["named_by_settings"], &s["method"]), (&json!(VERSION), &json!("for checks only"), &json!(false), &json!(METHOD_AT)), "{s}");
    assert_eq!(s["description"], "A stand-in for a PlayBook the Orc works by. Its method is made-up words and its one role is made up.");
    assert_eq!(s["cards"], json!(["PLAYBOOK.md", ROLE_AT, METHOD_AT]), "{s}");
    // The third names no method, and its card in a folder is given by its place in it, with forward slashes.
    let z = kept_of(&a, THIRD);
    assert_eq!((&z["version"], &z["state"], &z["named_by_settings"], &z["method"]), (&json!("0.0.9"), &json!("made up for a check"), &json!(false), &Value::Null), "{z}");
    assert_eq!(z["cards"], json!(["PLAYBOOK.md", "deep/down/card.md"]), "{z}");
    // What is given of each, and nothing more.
    let mut keys: Vec<&String> = z.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["cards", "description", "method", "name", "named_by_settings", "state", "version"]);
    // The guidance answer counts the PlayBooks there are: as many as `kept` lists.
    let (_, g) = json_of(&w, "/api/guidance");
    let count = g["kinds"].as_array().unwrap().iter().find(|k| k["kind"] == "PlayBook").unwrap()["count"].clone();
    assert_eq!(count, json!(a["kept"].as_array().unwrap().len()), "{g}");
    // The answer the page reads for the one the settings name is still there.
    assert_eq!(a["playbook"]["name"], "test", "{a}");
}

// shows: "The card texts are not part of the answer the page reads every 4 seconds"
#[test]
fn no_card_text_is_part_of_the_playbook_answer() {
    let (_b, w) = three("kept-no-text");
    let (_, body) = get(&w, "/api/playbooks");
    for words in ["Flibber the gostak", "A card down in a folder", "Follow the script in your task", "Nothing."] {
        assert!(!body.contains(words), "the answer holds card text {words:?}");
    }
}

// shows: "on the walk's set-up the list is charting, grilling, runner and test"
#[test]
fn on_the_walks_set_up_the_list_is_charting_grilling_runner_and_test() {
    let w = world("kept-walk");
    let (_, a) = json_of(&w, "/api/playbooks");
    let names: Vec<&str> = a["kept"].as_array().unwrap().iter().map(|k| k["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["charting", "grilling", "runner", "test"], "{a}");
    assert_eq!(kept_of(&a, "charting")["method"], "method.md");
    assert_eq!(kept_of(&a, "runner")["method"], Value::Null);
    let named: Vec<&str> = a["kept"].as_array().unwrap().iter().filter(|k| k["named_by_settings"] == true).map(|k| k["name"].as_str().unwrap()).collect();
    assert_eq!(named, ["test"]);
}

// shows: "sends that card's text with layers laid as when the Orc starts work by that PlayBook"; "one card's text sent whole"
#[test]
fn one_card_is_sent_whole_with_the_projects_layer_laid_as_when_work_is_started() {
    let (_b, w) = three("kept-card");
    let (code, a) = json_of(&w, &card_route(NAME, METHOD_AT));
    assert_eq!(code, 200, "{a}");
    assert_eq!(a, json!({ "playbook": NAME, "version": VERSION, "card": METHOD_AT, "text": METHOD }));
    // A card in a folder is asked for by its place.
    let (code, a) = json_of(&w, &card_route(NAME, ROLE_AT));
    assert_eq!((code, &a["text"]), (200, &json!(ROLE_CARD)));
    // The project's own layer stands in place of the card, and the same words are what work started by the PlayBook is given.
    let layered = "---\ntype: Method\n---\n\n# How to wumple, as this project has it\n";
    put(&cope_gate::playbook::project_layer(&w.project, NAME).join(METHOD_AT), layered);
    let (_, a) = json_of(&w, &card_route(NAME, METHOD_AT));
    assert_eq!(a["text"], layered, "{a}");
    card(&w, "/parts/a.md", "A", "The first part.", "# Purpose\n\nTo be first.");
    let (started, was_refused) = call(&w, "start_work", &json!({ "playbook": NAME, "about": "A subject", "must_be_settled": "A question.", "cards": ["/parts/a.md"] }));
    assert!(!was_refused, "{started}");
    assert_eq!(started["method"], layered, "the method the Orc is given is the words the page reads");
    // A card the layer adds is listed, and is read.
    put(&cope_gate::playbook::project_layer(&w.project, NAME).join("extra").join("added.md"), "Added by the layer.\n");
    let (_, list) = json_of(&w, "/api/playbooks");
    assert!(kept_of(&list, NAME)["cards"].as_array().unwrap().contains(&json!("extra/added.md")), "{list}");
    let (code, a) = json_of(&w, &card_route(NAME, "extra/added.md"));
    assert_eq!((code, &a["text"]), (200, &json!("Added by the layer.\n")));
}

/// A refusal: 404 with `why` and nothing else, in words, with nothing of the file asked for in it.
fn refused(w: &World, route: &str) -> String {
    let (code, a) = json_of(w, route);
    assert_eq!(code, 404, "{route}: {a}");
    assert_eq!(a.as_object().unwrap().keys().collect::<Vec<_>>(), ["why"], "{a}");
    a["why"].as_str().unwrap().to_string()
}

// shows: "a place outside the PlayBook, or a card that is not there, is refused in words"; "a place holding '..' and an unknown place each refused"; "a place holding .., a backslash, a drive letter, an empty value, or one not in the list is refused ... with 404 and nothing read"
#[test]
fn a_place_outside_the_playbook_an_unknown_place_and_an_unknown_playbook_are_refused_and_nothing_is_read() {
    let (b, w) = three("kept-refused");
    // A file outside the PlayBook, reachable by a path made from the query, holds words that must never come back.
    put(&b.home.join("playbooks").join("secret.md"), "THE SECRET WORDS\n");
    put(&b.stand_in.join("not-a-card.txt"), "NOT A CARD WORDS\n");
    for card in ["../secret.md", "..%2Fsecret.md", "seeking/../../secret.md", "%00", "wumple.md%00", "%252e%252e%2Fsecret.md", "%2e%2e%2Fsecret.md", "seeking%5Cthrum-seeker.md", "C:/Windows/win.ini", "C:%5Cx.md", "%2Fetc%2Fpasswd", "", "no-such-card.md", "not-a-card.txt", "WUMPLE.MD", "wumple", "seeking"] {
        let why = refused(&w, &card_route(NAME, card));
        assert!(!why.is_empty() && !why.contains("THE SECRET WORDS") && !why.contains("NOT A CARD WORDS"), "{card}: {why}");
    }
    for playbook in ["", "nobody", "..", "../wumpling", "wumpling/", "WUMPLING"] {
        refused(&w, &card_route(playbook, "PLAYBOOK.md"));
    }
    // Nothing asked at all.
    refused(&w, "/api/playbook-card");
    // A value from the query is not echoed whole.
    let long = "x".repeat(300);
    let why = refused(&w, &card_route(NAME, &long));
    assert!(!why.contains(&long) && why.contains("(cut)"), "{why}");
    let why = refused(&w, &card_route(&long, "PLAYBOOK.md"));
    assert!(!why.contains(&long) && why.contains("(cut)"), "{why}");
}

/// The same, with the card read asked for as a browser would, the card's own text kept as the file holds it.
fn text_of(w: &World, playbook: &str, place: &str) -> String {
    let (code, a) = json_of(w, &card_route(playbook, place));
    assert_eq!(code, 200, "{playbook} {place}: {a}");
    a["text"].as_str().unwrap().to_string()
}

// shows: "sends that card's text with layers laid as when the Orc starts work by that PlayBook": the settings' own PlayBook (the way `named` goes through `in_force`), with a layer the settings name
#[test]
fn a_card_of_the_playbook_the_settings_name_is_read_with_the_layers_the_settings_name_laid() {
    let b = books("kept-own");
    let studio = b.home.join("studio");
    let layered_front = "---\ntype: PlayBook\nname: test\nversion: 9.9.9\nstate: laid by a studio\ndescription: \"As the studio has it.\"\n---\n\n# What this is\n\nThe studio's front card.\n";
    put(&studio.join("PLAYBOOK.md"), layered_front);
    put(&studio.join("extra").join("studio-added.md"), "Added by the studio.\n");
    let w = world_beside(&b, "kept-own", json!({ "playbook_layers": [{ "layer": "studio", "folder": studio }] }));
    // A card the layers do not touch is the PlayBook's own, whole.
    let own = fs::read_to_string(b.in_settings.join("work").join("reader.md")).unwrap();
    assert_eq!(text_of(&w, "test", "work/reader.md"), own);
    // The front card the studio supplies stands in place of the PlayBook's, on the page as for the Orc.
    assert_eq!(text_of(&w, "test", "PLAYBOOK.md"), layered_front);
    let (_, a) = json_of(&w, "/api/playbooks");
    let t = kept_of(&a, "test");
    assert_eq!((&t["version"], &t["state"], &t["description"], &t["named_by_settings"]), (&json!("9.9.9"), &json!("laid by a studio"), &json!("As the studio has it."), &json!(true)), "{t}");
    assert!(t["cards"].as_array().unwrap().contains(&json!("extra/studio-added.md")), "{t}");
    assert_eq!(text_of(&w, "test", "extra/studio-added.md"), "Added by the studio.\n");
    // The one the Orc reads with every layer laid is the one the page was given the card of.
    let (laid, _) = cope_gate::playbook::in_force(&w.project, &lock(&w.shared).settings.clone()).unwrap();
    assert_eq!(fs::read_to_string(laid.join("extra").join("studio-added.md")).unwrap(), "Added by the studio.\n");
}

// shows: "which of its cards is its method where it names one" and "sends that card's text with layers laid as when the Orc starts work by that PlayBook": a front card and a method card a layer supplies, as start_work gives them
#[test]
fn a_front_card_and_a_method_card_a_layer_supplies_show_as_the_orc_is_given_them() {
    let (_b, w) = three("kept-layered");
    let layer = cope_gate::playbook::project_layer(&w.project, NAME);
    let front = format!("---\ntype: PlayBook\nname: {NAME}\nversion: 8.0.0\nstate: layered\nmethod: other.md\ndescription: \"Layered words.\"\n---\n\n# What this is\n\nLayered.\n");
    let method = "---\ntype: Method\n---\n\n# The layer's own method\n";
    put(&layer.join("PLAYBOOK.md"), &front);
    put(&layer.join("other.md"), method);
    let (_, a) = json_of(&w, "/api/playbooks");
    let s = kept_of(&a, NAME);
    assert_eq!((&s["version"], &s["state"], &s["description"], &s["method"]), (&json!("8.0.0"), &json!("layered"), &json!("Layered words."), &json!("other.md")), "{s}");
    assert_eq!(text_of(&w, NAME, "other.md"), method);
    assert_eq!(text_of(&w, NAME, "PLAYBOOK.md"), front);
    card(&w, "/parts/a.md", "A", "The first part.", "# Purpose\n\nTo be first.");
    let (started, was_refused) = call(&w, "start_work", &json!({ "playbook": NAME, "about": "A subject", "must_be_settled": "A question.", "cards": ["/parts/a.md"] }));
    assert!(!was_refused, "{started}");
    assert_eq!((&started["playbook"]["version"], &started["method"]), (&s["version"], &json!(method)), "the page shows what the Orc is given");
}

// shows: "refused in plain words": two folders that give one PlayBook name
#[test]
fn two_folders_that_give_one_name_are_said_in_the_answer_and_the_card_read_refuses() {
    let (b, w) = three("kept-twice");
    put(&b.home.join("playbooks").join("wumpling-again").join("PLAYBOOK.md"), FRONT);
    put(&b.home.join("playbooks").join("wumpling-again").join(METHOD_AT), "A second folder's words.\n");
    let (_, a) = json_of(&w, "/api/playbooks");
    let note = a["kept_note"].as_str().unwrap_or_else(|| panic!("no words about the name given twice: {a}"));
    assert!(note.contains(NAME) && note.contains("More than one folder"), "{note}");
    assert_eq!(a["kept"].as_array().unwrap().iter().filter(|k| k["name"] == NAME).count(), 2, "both are listed: {a}");
    let why = refused(&w, &card_route(NAME, METHOD_AT));
    assert!(why.contains("more than one folder") && !why.contains("A second folder's words") && !why.contains("Flibber"), "{why}");
    // A PlayBook of one name is still read, and with none given twice there is no note.
    assert_eq!(text_of(&w, THIRD, "deep/down/card.md"), "A card down in a folder.\n");
    let (_b2, w2) = three("kept-once");
    assert!(json_of(&w2, "/api/playbooks").1["kept_note"].is_null());
}

/// Make a link at `at` to the folder `to`: a symbolic link where one can be made, and on Windows a junction (which
/// needs no right). Says what it made, and gives the places it made one at.
fn links(to: &Path, at: &Path) -> Vec<&'static str> {
    let mut made = Vec::new();
    #[cfg(windows)]
    {
        let junction = at.with_file_name(format!("{}-junction", at.file_name().unwrap().to_string_lossy()));
        if std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&junction).arg(to).output().map(|o| o.status.success()).unwrap_or(false) {
            made.push("junction");
        }
        if std::os::windows::fs::symlink_dir(to, at).is_ok() {
            made.push("symbolic link");
        }
    }
    #[cfg(unix)]
    {
        if std::os::unix::fs::symlink(to, at).is_ok() {
            made.push("symbolic link");
        }
    }
    made
}

// shows: "the walk follows no link, and goes no deeper than a bound": nothing is listed or read through a link in a PlayBook's folder, and a link back up does not run without end
#[test]
fn a_link_inside_a_playbook_leading_outside_or_back_up_is_followed_nowhere_and_the_walk_has_a_depth() {
    let (b, w) = three("kept-links");
    let outside = b.home.join("outside");
    put(&outside.join("leak.md"), "LEAKED WORDS\n");
    let made = [links(&outside, &b.stand_in.join("out-link")), links(&b.stand_in, &b.stand_in.join("loop-link"))].concat();
    if made.is_empty() {
        println!("no link could be made here, so the links are not asserted");
    } else {
        println!("links made: {made:?}");
        let (_, body) = get(&w, "/api/playbooks");
        assert!(!body.contains("leak.md") && !body.contains("link/"), "a link was followed: {body}");
        let (_, a) = json_of(&w, "/api/playbooks");
        assert_eq!(kept_of(&a, NAME)["cards"], json!(["PLAYBOOK.md", ROLE_AT, METHOD_AT]), "{a}");
        for place in ["out-link/leak.md", "out-link-junction/leak.md", "loop-link/PLAYBOOK.md", "loop-link-junction/PLAYBOOK.md"] {
            let why = refused(&w, &card_route(NAME, place));
            assert!(!why.contains("LEAKED"), "{why}");
        }
    }
    // The walk goes eight folders down and no further.
    let eight = "a/b/c/d/e/f/g/h";
    put(&b.home.join("playbooks").join(THIRD).join(eight).join("ok.md"), "Eight down.\n");
    put(&b.home.join("playbooks").join(THIRD).join(eight).join("i").join("too-deep.md"), "Nine down.\n");
    let (_, a) = json_of(&w, "/api/playbooks");
    let cards = kept_of(&a, THIRD)["cards"].as_array().unwrap().clone();
    assert!(cards.contains(&json!(format!("{eight}/ok.md"))), "{cards:?}");
    assert!(!cards.iter().any(|c| c.as_str().unwrap().ends_with("too-deep.md")), "{cards:?}");
}

/// Ask on its own thread for `route`, as a browser does.
fn ask(port: u16, route: &'static str) -> std::thread::JoinHandle<(u16, String)> {
    std::thread::spawn(move || {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        common::read_reply(&mut s)
    })
}

/// While `route` is being made and held, the page's state read is answered. What is held is the part made with the
/// Gate let go of: for `/api/playbooks` the list of the PlayBooks (`kept`: folders listed, front cards read), for
/// `/api/playbook-card` the whole read. The patterns part of `/api/playbooks` is still made under the Gate's lock
/// by `api::playbooks` (`in_force`, the pattern files), as it was before this ticket, and is not what is held here.
fn the_state_read_is_answered_while_held(name: &str, route: &'static str) {
    let (_b, w) = three(name);
    let hold = cope_gate::page::GuidanceHold::new();
    cope_gate::page::hold_guidance_for(&w.project, Some(hold.clone()));
    let port = lock(&w.shared).port;
    let answer = ask(port, route);
    assert!(hold.reached(30), "the answer never reached its hold");
    let state = ask(port, "/api/state");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(state.join().unwrap()).unwrap());
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(!answer.is_finished(), "the answer came back while it was held");
    let Ok((code, body)) = got else {
        hold.release();
        cope_gate::page::hold_guidance_for(&w.project, None);
        panic!("the page's state read was not answered while {route} was being made: the Gate was held");
    };
    assert_eq!(code, 200, "{body}");
    hold.release();
    let (code, body) = answer.join().unwrap();
    cope_gate::page::hold_guidance_for(&w.project, None);
    assert_eq!(code, 200, "{body}");
}

// shows: "no folder is walked and no card read while the Gate is held", for the list of PlayBooks (`kept`) only: the patterns part is made under the lock as before this ticket
#[test]
fn while_the_playbooks_are_being_listed_the_pages_state_read_is_answered() {
    the_state_read_is_answered_while_held("kept-let-go-list", "/api/playbooks");
}

// shows: "no folder is walked and no card read while the Gate is held": the one card, all of it made with the Gate let go of
#[test]
fn while_one_card_is_being_read_the_pages_state_read_is_answered() {
    the_state_read_is_answered_while_held("kept-let-go-card", "/api/playbook-card?playbook=wumpling&card=wumple.md");
}

// shows: "layers laid as when the Orc starts work": a layer the settings name and the project's own both supply the same card over the PlayBook's own, and the page and the Orc agree on which wins (kept and in_force state the order twice)
#[test]
fn where_a_settings_layer_and_the_projects_layer_both_supply_a_card_the_page_shows_what_the_orc_is_given() {
    let b = books("kept-both-layers");
    let studio = b.home.join("studio");
    let front = |version: &str| format!("---
type: PlayBook
name: {NAME}
version: {version}
state: layered
method: wumple.md
description: \"Laid.\"
---

# What this is

Laid.
");
    // The settings name the stand-in itself, so that both layers apply to it, as `named` reads it.
    let w = world_beside(&b, "kept-both-layers", json!({ "playbook": b.stand_in, "playbook_layers": [{ "layer": "studio", "folder": studio }] }));
    let project = cope_gate::playbook::project_layer(&w.project, NAME);
    put(&studio.join("PLAYBOOK.md"), &front("5.0.0"));
    put(&studio.join(METHOD_AT), "The studio's method.
");
    put(&project.join("PLAYBOOK.md"), &front("6.0.0"));
    put(&project.join(METHOD_AT), "The project's method.
");
    // The PlayBook's own is 7.3.1 with the made-up method, under both.
    let (_, a) = json_of(&w, "/api/playbooks");
    let s = kept_of(&a, NAME);
    assert_eq!((&s["named_by_settings"], &s["method"]), (&json!(true), &json!(METHOD_AT)), "{s}");
    card(&w, "/parts/a.md", "A", "The first part.", "# Purpose

To be first.");
    let (started, was_refused) = call(&w, "start_work", &json!({ "playbook": NAME, "about": "A subject", "must_be_settled": "A question.", "cards": ["/parts/a.md"] }));
    assert!(!was_refused, "{started}");
    // The project's own layer is the more particular: it wins over the studio's, which wins over the PlayBook's own.
    assert_eq!(started["playbook"]["version"], "6.0.0", "the Orc is given the project's layer's front card: {started}");
    assert_eq!(s["version"], started["playbook"]["version"], "the page lists the version the Orc is given (the project's layer wins): {s}");
    assert_eq!(started["method"], "The project's method.
", "{started}");
    let read = text_of(&w, NAME, METHOD_AT);
    assert_eq!(read, started["method"].as_str().unwrap(), "the card read is the text the Orc is given: the project's layer wins over the studio's");
    let (laid, from) = cope_gate::playbook::in_force(&w.project, &lock(&w.shared).settings.clone()).unwrap();
    assert_eq!(fs::read_to_string(laid.join(METHOD_AT)).unwrap(), read, "what the laid folder holds");
    assert!(from.contains(&(METHOD_AT.to_string(), "project".to_string())), "{from:?}");
    assert_eq!(text_of(&w, NAME, "PLAYBOOK.md"), front("6.0.0"), "the front card read is the project's layer's");
}
