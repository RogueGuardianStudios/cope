//! Slice two, G4. The guidance there is, read on the Gate's listener at `/api/guidance`: every guidance unit the
//! settings name with its layers put together, each with its name, kind, version, subject, layer and where it came
//! from, the kinds of file it brings, its entries by kind each with its title, and whether the project stands on it
//! and why; how many there are of each of the four kinds of guidance, with one line for a kind that has none (and
//! none for PlayBooks); and, asked for one entry by its unit and id (`?unit=&entry=`), that entry's words.
//!
//! The answer is made with the Gate let go of, as the code graph's is, so the page's state can be read meanwhile.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

const DOMAIN_LINE: &str = "the portable part of a map: a section several levels deep, with its nodes, its connections and the stories that test its logic. It says how something should work, and nothing about the code.";
const LAWBOOK_LINE: &str = "guidance matched by code, on a condition, with no agent deciding; not built yet.";
const WORKBOOK_LINE: &str = "guidance for a kind of work: what goes wrong in it, how its tools are used, and the standards its work is held to.";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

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

/// A world that names a folder of WorkBooks, `books`, and no other guidance.
fn world_of(name: &str) -> World {
    world_with(name, json!({ "guidance": ["books"], "shipped_guidance": false }))
}

/// One WorkBook in the world's `books` folder: its front matter lines, and its entries as (kind folder, id, title, words).
fn book(w: &World, name: &str, front: &str, entries: &[(&str, &str, &str, &str)]) {
    let dir = w.project.join("books").join(name);
    fs::create_dir_all(&dir).unwrap();
    let mut index = format!("---\nname: {name}\nkind: workbook\nversion: 1.2.0\n{front}\n---\n\n");
    for (kind, id, title, words) in entries {
        index.push_str(&format!("- {id}: {title}\n"));
        fs::create_dir_all(dir.join("entries").join(kind)).unwrap();
        fs::write(dir.join("entries").join(kind).join(format!("{id}.md")), words).unwrap();
    }
    fs::write(dir.join("WORKBOOK.md"), index).unwrap();
}

/// Two WorkBooks: `texty` fits src/a.txt, which the project holds; `pictury` fits nothing it holds.
fn two_books(name: &str) -> World {
    let w = world_of(name);
    book(&w, "texty", "subject: \"text work\"\napplies_to_files: [**/*.txt]\nkinds: [**/*.txt=Note, **/*.md=Page]", &[
        ("standards", "std-plain", "Write it plainly", "# Write it plainly\n\nWords of the plain standard.\n"),
        ("standards", "std-short", "Keep it short", "Words of the short standard.\n"),
        ("gotchas", "g-trailing", "Trailing spaces", "Words of the gotcha.\n"),
    ]);
    book(&w, "pictury", "subject: \"picture work\"\napplies_to_files: [**/*.png]\nkinds: [**/*.png=Picture]", &[("skills", "sk-crop", "Crop a picture", "Words of the skill.\n")]);
    w
}

fn unit<'a>(answer: &'a Value, name: &str) -> &'a Value {
    answer["units"].as_array().unwrap().iter().find(|u| u["name"] == name).unwrap_or_else(|| panic!("no unit {name} in {answer}"))
}

fn kind<'a>(answer: &'a Value, name: &str) -> &'a Value {
    answer["kinds"].as_array().unwrap().iter().find(|k| k["kind"] == name).unwrap_or_else(|| panic!("no kind {name} in {answer}"))
}

// shows: "every guidance unit the settings name ... each with its name, kind, version, subject, layer and where it came from, the kinds of file it brings, its entries by kind each with its title, and whether this project stands on it and why"
#[test]
fn both_workbooks_are_seen_each_with_what_it_is_and_the_fitting_one_is_stood_on_with_its_reason() {
    let w = two_books("guidance-two");
    let (code, a) = json_of(&w, "/api/guidance");
    assert_eq!(code, 200, "{a}");
    assert_eq!(a["units"].as_array().unwrap().len(), 2, "{a}");
    let t = unit(&a, "texty");
    assert_eq!((&t["kind"], &t["version"], &t["subject"], &t["layer"]), (&json!("workbook"), &json!("1.2.0"), &json!("text work"), &json!("shipped")), "{t}");
    assert_eq!(t["source"], "books", "where it came from, as the settings name it: {t}");
    assert_eq!(t["brings_the_kinds"], json!(["Note", "Page"]), "{t}");
    assert_eq!(t["stands_on"], true, "{t}");
    assert_eq!(t["because"], "the project holds src/a.txt", "{t}");
    // Its entries by kind, each with its title.
    assert_eq!(t["entries"]["standards"], json!([{ "id": "std-plain", "title": "Write it plainly" }, { "id": "std-short", "title": "Keep it short" }]), "{t}");
    assert_eq!(t["entries"]["gotchas"], json!([{ "id": "g-trailing", "title": "Trailing spaces" }]), "{t}");
    assert_eq!(t["entries"].as_object().unwrap().len(), 2, "{t}");
    // The other is seen and is not stood on.
    let p = unit(&a, "pictury");
    assert_eq!((&p["subject"], &p["stands_on"], &p["because"]), (&json!("picture work"), &json!(false), &Value::Null), "{p}");
    assert_eq!(p["brings_the_kinds"], json!(["Picture"]));
    assert_eq!(p["entries"]["skills"], json!([{ "id": "sk-crop", "title": "Crop a picture" }]));
}

// shows: "the units the settings name with their layers put together": a unit's layer, and what a more particular layer set aside
#[test]
fn the_layers_are_put_together_and_a_unit_says_its_layer() {
    let w = world_with("guidance-layers", json!({ "guidance": ["books", { "folder": "mine", "layer": "project" }], "shipped_guidance": false }));
    book(&w, "texty", "subject: \"the shipped text work\"\napplies_to_files: [**/*.txt]", &[]);
    let dir = w.project.join("mine").join("texty");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("WORKBOOK.md"), "---\nname: texty\nkind: workbook\nversion: 2.0.0\nsubject: \"the project's text work\"\napplies_to_files: [**/*.txt]\n---\n\n").unwrap();
    let (_, a) = json_of(&w, "/api/guidance");
    assert_eq!(a["units"].as_array().unwrap().len(), 1, "{a}");
    assert_eq!((&unit(&a, "texty")["layer"], &unit(&a, "texty")["subject"]), (&json!("project"), &json!("the project's text work")));
    assert_eq!(a["set_aside"][0]["set_aside"], "texty", "{a}");
}

// shows: "for each of the four kinds of guidance how many there are (PlayBooks counted from the PlayBooks there are ... this read counts the PlayBooks there are: those kept beside the one the settings name, and that one)"; "LawBooks and Domain ontologies given as none, each with its line"
#[test]
fn each_of_the_four_kinds_is_counted_and_a_kind_with_none_has_its_line_and_playbooks_have_none() {
    let w = two_books("guidance-counts");
    let (_, a) = json_of(&w, "/api/guidance");
    let names: Vec<&str> = a["kinds"].as_array().unwrap().iter().map(|k| k["kind"].as_str().unwrap()).collect();
    assert_eq!(names, ["PlayBook", "LawBook", "WorkBook", "Domain ontology"], "{a}");
    // The count is the PlayBooks there are: as many as the PlayBook answer's `kept` lists for this world, and, for this
    // test world, the four of COPE's own (charting, grilling, runner and test: the settings name test, the rest are beside it).
    let (_, p) = json_of(&w, "/api/playbooks");
    assert_eq!(kind(&a, "PlayBook")["count"], p["kept"].as_array().unwrap().len(), "as many as `kept` lists");
    assert_eq!(kind(&a, "PlayBook")["count"], 4, "the four PlayBooks of the test world");
    assert!(kind(&a, "PlayBook").get("line").is_none(), "no line for PlayBooks: {a}");
    assert_eq!(kind(&a, "WorkBook")["count"], 2);
    assert!(kind(&a, "WorkBook").get("line").is_none(), "a kind with some has no line: {a}");
    assert_eq!((&kind(&a, "LawBook")["count"], &kind(&a, "LawBook")["line"]), (&json!(0), &json!(LAWBOOK_LINE)));
    assert_eq!((&kind(&a, "Domain ontology")["count"], &kind(&a, "Domain ontology")["line"]), (&json!(0), &json!(DOMAIN_LINE)));
}

// shows: "a test world naming no WorkBooks gives WorkBooks as none with the WorkBook line"; "A source holding no WorkBook gives the Gate's words, as today"
#[test]
fn a_world_naming_no_workbooks_gives_workbooks_as_none_with_the_line_and_a_source_with_none_gives_the_gates_words() {
    let w = world_with("guidance-none", json!({ "guidance": [], "shipped_guidance": false }));
    let (code, a) = json_of(&w, "/api/guidance");
    assert_eq!(code, 200, "{a}");
    assert_eq!(a["units"], json!([]), "{a}");
    assert_eq!((&kind(&a, "WorkBook")["count"], &kind(&a, "WorkBook")["line"]), (&json!(0), &json!(WORKBOOK_LINE)));
    // The PlayBooks there are, as in the test above: the four of the test world.
    let (_, p) = json_of(&w, "/api/playbooks");
    assert_eq!(kind(&a, "PlayBook")["count"], p["kept"].as_array().unwrap().len());
    assert_eq!(kind(&a, "PlayBook")["count"], 4);
    // A source that holds no WorkBook says so in the Gate's words, as the Orc is told.
    let w = world_of("guidance-empty-source");
    fs::create_dir_all(w.project.join("books")).unwrap();
    let (code, a) = json_of(&w, "/api/guidance");
    assert_eq!(code, 200, "{a}");
    assert!(a["why"].as_str().unwrap().contains("holds no WorkBook"), "{a}");
}

// shows: "Asked for one entry by its unit and id, it sends that entry's words"
#[test]
fn asked_for_one_entry_by_its_unit_and_id_it_sends_that_entrys_words() {
    let w = two_books("guidance-entry");
    let (code, e) = json_of(&w, "/api/guidance?unit=texty&entry=std-plain");
    assert_eq!(code, 200, "{e}");
    assert_eq!(e, json!({ "unit": "texty", "version": "1.2.0", "entry": "std-plain", "kind": "standards", "title": "Write it plainly", "text": "# Write it plainly\n\nWords of the plain standard.\n" }));
    let (_, e) = json_of(&w, "/api/guidance?entry=sk-crop&unit=pictury");
    assert_eq!(e["text"], "Words of the skill.\n", "{e}");
}

// shows: "refuse an unknown unit or id in plain words with 404 ... a unit name or an id from the query cannot be used to read a file outside the guidance units"
#[test]
fn an_unknown_unit_or_id_is_refused_in_plain_words_and_nothing_outside_the_units_can_be_read() {
    let w = two_books("guidance-refused");
    fs::write(w.project.join("books").join("secret.md"), "SECRET WORDS").unwrap();
    fs::write(w.project.join("books").join("texty").join("entries").join("secret.md"), "SECRET WORDS").unwrap();
    for route in [
        "/api/guidance?unit=nothing&entry=std-plain",
        "/api/guidance?unit=texty&entry=nothing",
        "/api/guidance?unit=texty",
        "/api/guidance?entry=std-plain",
        "/api/guidance?unit=texty&entry=",
        "/api/guidance?unit=..&entry=secret",
        "/api/guidance?unit=texty&entry=..%2Fsecret",
        "/api/guidance?unit=texty&entry=..\\secret",
        "/api/guidance?unit=texty&entry=standards%2Fstd-plain",
        "/api/guidance?unit=texty&entry=secret",
        "/api/guidance?unit=..%2F..&entry=secret",
        "/api/guidance?unit=texty&entry=std-plain.md",
        "/api/guidance?unit=texty&entry=%2e%2e",
        "/api/guidance?unit=C%3A&entry=x",
        &format!("/api/guidance?unit={}&entry=std-plain", "u".repeat(5000)),
        &format!("/api/guidance?unit=texty&entry={}", "e".repeat(5000)),
    ] {
        let (code, body) = get(&w, route);
        assert_eq!(code, 404, "{route}: {body}");
        let v: Value = serde_json::from_str(&body).unwrap();
        assert!(!v["why"].as_str().unwrap_or("").is_empty(), "{route}: {body}");
        assert!(!body.contains("SECRET WORDS"), "{route}: {body}");
        assert!(v.get("text").is_none(), "{route}: {body}");
        assert!(body.len() < 400, "a refusal does not echo a long value whole: {route:.80}: {} bytes", body.len());
    }
}

// shows: "while the answer is being made, the page's state read is answered"
#[test]
fn while_the_answer_is_being_made_the_pages_state_read_is_answered() {
    let w = two_books("guidance-let-go");
    // The answer's making is held, after the Gate has been let go of, until this test lets it go on.
    let hold = cope_gate::page::GuidanceHold::new();
    cope_gate::page::hold_guidance_for(&w.project, Some(hold.clone()));
    let port = lock(&w.shared).port;
    let ask = |route: &'static str| {
        std::thread::spawn(move || {
            let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
            common::read_reply(&mut s)
        })
    };
    let answer = ask("/api/guidance");
    assert!(hold.reached(30), "the answer never reached its hold");
    // The answer is under way and held. The page's read is answered meanwhile, and the answer has not come back.
    let state = ask("/api/state");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(state.join().unwrap()).unwrap());
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(!answer.is_finished(), "the answer came back while it was held");
    let Ok((code, body)) = got else {
        hold.release();
        cope_gate::page::hold_guidance_for(&w.project, None);
        panic!("the page's state read was not answered while the answer was being made: the Gate was held");
    };
    assert_eq!(code, 200, "{body}");
    assert!(serde_json::from_str::<Value>(&body).is_ok());
    // Let go, the answer comes back whole.
    hold.release();
    let (code, body) = answer.join().unwrap();
    cope_gate::page::hold_guidance_for(&w.project, None);
    assert_eq!(code, 200, "{body}");
    let a: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(a["units"].as_array().unwrap().len(), 2, "{a}");
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())).replace("\r\n", "\n")
}

// shows: "The three lines the read sends are exactly the words above, as G4 gives them" and "The test holds each line to the card it comes from"
#[test]
fn the_three_lines_are_the_words_g4_gives_and_the_cards_they_come_from_still_say_them() {
    // What the Gate sends.
    let w = world_with("guidance-lines", json!({ "guidance": [], "shipped_guidance": false }));
    let (_, a) = json_of(&w, "/api/guidance");
    assert_eq!(kind(&a, "WorkBook")["line"], WORKBOOK_LINE);
    assert_eq!(kind(&a, "Domain ontology")["line"], DOMAIN_LINE);
    assert_eq!(kind(&a, "LawBook")["line"], LAWBOOK_LINE);

    // The WorkBook line is the first sentence of workbooks/README.md with its opening taken off.
    let readme = read(&repo().join("workbooks").join("README.md"));
    let first = readme.lines().find(|l| l.starts_with("A WorkBook is ")).expect("the README has a line that begins 'A WorkBook is '");
    let sentence = &first[..first.find(". ").map(|i| i + 1).unwrap_or(first.len())];
    assert_eq!(sentence.strip_prefix("A WorkBook is ").unwrap(), WORKBOOK_LINE);

    // The Domain ontology line is the card's line that begins 'A Domain ontology is ', less its opening and its example.
    let card = read(&repo().join("map").join("artifacts").join("guidance-unit.md"));
    let line = card.lines().find(|l| l.starts_with("A Domain ontology is ")).expect("the card has a line that begins 'A Domain ontology is '");
    let made = line.strip_prefix("A Domain ontology is ").unwrap().replace(", such as where input comes from and how it reaches the player", "");
    assert_eq!(made, DOMAIN_LINE);

    // The LawBook line is made from two phrases the guidance card holds.
    let runner = read(&repo().join("map").join("runner").join("guidance.md"));
    assert!(runner.contains("matched by code, on a condition, with no agent deciding"), "the card no longer says what a LawBook is matched by");
    assert!(runner.contains("which is not built"), "the card no longer says a LawBook is not built");
}
