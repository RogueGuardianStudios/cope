//! A Retro from start to end, with no model: the PlayBook's own Retro pattern, a stand-in that proposes what its
//! script says, and what the Gate keeps, counts, holds back and adopts.

mod common;
use common::world::*;
use cope_gate::engine;
use cope_gate::gate::lock;
use cope_gate::names::kinds;
use cope_gate::retro;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let at = to.join(e.file_name());
        if e.path().is_dir() {
            copy(&e.path(), &at);
        } else {
            fs::copy(e.path(), at).unwrap();
        }
    }
}

/// The test PlayBook with the real Retro pattern in it, a retro role the stand-in can fill, and a WorkBook for
/// C++ kept beside it, as COPE's own are kept beside its PlayBooks.
fn playbook(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("cope-retro-{name}-book-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let book = home.join("playbooks").join("test");
    copy(&repo.join("playbooks").join("test"), &book);
    fs::copy(repo.join("playbooks").join("runner").join("patterns").join("retro.md"), book.join("patterns").join("retro.md")).unwrap();
    fs::write(book.join("work").join("retro.md"), "---\ntype: Role\nrole: retro\nwriting: none\nworktree: none\ntools: [past, report]\nsession: fresh\nneeds: [question]\ntier: low\nguidance_in_full: []\nguidance_rules: []\nguidance_listed: []\nreturns: [outcome, proposals, not_understood]\nstatus: draft\n---\n\n# Retro\n\nFor checks only. It proposes what its task's script says.\n").unwrap();
    let cpp = home.join("workbooks").join("cpp");
    fs::create_dir_all(cpp.join("entries").join("standards")).unwrap();
    fs::write(cpp.join("entries").join("standards").join("std-raii.md"), "# RAII\n\nUse when: you own a resource.\n\nRelease what you take.\n").unwrap();
    fs::write(cpp.join("WORKBOOK.md"), "---\nname: cpp\nkind: workbook\nsubject: \"C++\"\napplies_to_files: [**/*.cpp]\napplies_to_files_where_the_project_has_those: [**/*.h]\nversion: 1.0.0\n---\n\n# Standards\n\n- std-raii: RAII — Use when: you own a resource.\n").unwrap();
    book
}

fn proposal(name: &str, evidence: &[u64]) -> Value {
    json!({ "name": name, "kind": "workbook entry", "about": "cpp", "entry_kind": "mapping", "title": "A header goes with the part that implements it", "use_when": "you propose the parts of a project that holds C or C++.",
        "change": "Put each header in the part whose source files implement what it declares.", "because": "A mapper put every header in one part, twice.", "true_of": "this kind of work", "evidence": evidence })
}

fn retro_step(w: &World, steps: Value) -> Value {
    let notes = json!({ "retro": format!("Look over the record. <<<standin {steps} standin>>>") });
    let step = engine::start(&w.shared, "retro", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    engine::wait(&w.shared, &step).unwrap()
}

// shows: librarian:keeps-proposals-and-counts, librarian:a-proposal-points-to-the-record, librarian:adopts-only-on-the-users-word, ledger:shows-a-runner-the-record, librarian:a-playbook-change-is-an-override, librarian:playbook-cards-are-layered
#[test]
fn a_retro_proposes_from_the_record_and_the_gate_keeps_counts_holds_back_and_adopts_on_the_users_word() {
    let book = playbook("whole");
    let w = world_with("retro", json!({ "playbook": book, "retro_rounds": 1 }));
    // Some work to look back over: two sessions, each in the record.
    let (first, _) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done" }))]));
    let (second, _) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done" }))]));
    let task_of = |session: &str| w.entries().iter().find(|e| e["session"] == session && e["kind"] == kinds::TASK).unwrap()["n"].as_u64().unwrap();
    let (a, b) = (task_of(&first), task_of(&second));

    // The Retro reads the record, then proposes one change that rests on both sessions and one whose evidence is
    // not in the record. Asked again, it leaves the second out and adds a change to a role, seen in one session.
    // The PlayBook here is the test PlayBook, and the card is one of its roles. The Gate knows neither by name.
    let role_change = json!({ "name": "reporter-says-what-it-did", "kind": "playbook change", "about": "test", "card": "reporter", "find": "Shows a Runner started, reporting and ended.", "change": "Shows a Runner started, reporting and ended. Says what it did before it reports.", "because": "A reporter reported with nothing said.", "true_of": "every project", "evidence": [a] });
    let setting = json!({ "name": "one-more-retro-round", "kind": "setting", "about": "retro_rounds", "change": "2", "because": "A Retro was asked again and had no round left.", "true_of": "this project", "evidence": [a, b] });
    let said = |proposals: Value| json!({ "report": { "outcome": "proposed", "proposals": proposals, "not_understood": [] } });
    let ended = retro_step(&w, json!([
        { "on_resume": [said(json!([proposal("header-with-its-source", &[a, b]), role_change, setting]))] },
        { "call": "past", "args": {} },
        said(json!([proposal("header-with-its-source", &[a, b]), proposal("made-up", &[999_999])])),
    ]));
    assert_eq!(ended["outcome"], "kept", "{ended}");

    // The record was given to it, by a tool, and the reading is itself in the record.
    let retros: Vec<String> = w.entries().iter().filter(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == "retro").map(|e| e["session"].as_str().unwrap().to_string()).collect();
    assert_eq!(retros.len(), 2, "it was asked again once, in its own session");
    let read = &w.kept(&retros[0], kinds::RESULT)[0];
    assert!(read["sessions"].as_array().unwrap().iter().any(|s| s["session"] == first.as_str()), "{read}");
    // What did not hold was said to it, in the Gate's words.
    let told = w.kept(&retros[1], kinds::TASK)[0]["task"].as_str().unwrap().to_string();
    assert!(told.contains("What the Gate found") && told.contains("names entries the record does not have: 999999"), "{told}");

    // What is kept: the one seen in two sessions waits for the user, and comes first. The one seen once is held back.
    let list = retro::list(&w.shared);
    let names: Vec<(&str, &str, u64)> = list["proposals"].as_array().unwrap().iter().map(|p| (p["name"].as_str().unwrap(), p["stands"].as_str().unwrap(), p["times_seen"].as_u64().unwrap())).collect();
    assert_eq!(names, [("header-with-its-source", "waiting for the user", 2), ("one-more-retro-round", "waiting for the user", 2), ("reporter-says-what-it-did", "held back until it is seen again", 1)], "{list}");
    assert_eq!(list["proposals"][0]["seen"].as_array().unwrap().len(), 1, "one Retro counts once, however many times it was asked again");
    assert_eq!(list["proposals"][0]["evidence_said"][0]["session"], first.as_str(), "its evidence is shown, from the record");
    assert!(w.entries().iter().any(|e| e["kind"] == kinds::EVENT_FOR_THE_ORC && e["body"]["why"] == "a Retro's proposals are waiting for the user"));
    assert_eq!(cope_gate::orc::situation(&lock(&w.shared))["proposals"].as_array().unwrap().len(), 3);

    // Nothing is adopted without the user's words.
    assert!(retro::decide(&w.shared, "header-with-its-source", "adopt", " ", None).unwrap_err().contains("on the user's own words"));
    // Adopted: the entry is written into the project's own layer, and the guidance now reads with it in.
    let adopted = retro::decide(&w.shared, "header-with-its-source", "adopt", "yes, add that to the C++ guidance for this project", None).unwrap();
    assert_eq!(adopted["made_by_the_gate"], true, "{adopted}");
    let entry = w.project.join(".cope").join("gate").join("guidance").join("cpp-here").join("entries").join("mapping").join("header-with-its-source.md");
    assert!(fs::read_to_string(&entry).unwrap().starts_with("# A header goes with the part that implements it\n\nUse when: you propose the parts of a project that holds C or C++.\n\nPut each header"));
    let settings = lock(&w.shared).settings.clone();
    let (units, _) = cope_gate::guidance::units(&w.project, &settings).unwrap();
    let here = units.iter().find(|u| u.name == "cpp-here").expect("the project's own WorkBook is read");
    assert_eq!((here.layer.as_str(), here.entries[0].id.as_str(), here.entries[0].kind.as_str()), ("project", "header-with-its-source", "mapping"));
    assert_eq!(here.applies_to, ["**/*.cpp"], "it fits the files the WorkBook it adds to fits");
    assert!(fs::read_to_string(book.parent().unwrap().parent().unwrap().join("workbooks").join("cpp").join("WORKBOOK.md")).unwrap().lines().filter(|l| l.starts_with("- ")).count() == 1, "what COPE ships was not changed");
    // It is decided once, and the decision is in the record with the user's words.
    assert!(retro::decide(&w.shared, "header-with-its-source", "decline", "no", None).unwrap_err().contains("already decided"));
    let decided: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == kinds::PROPOSAL_DECIDED).map(|e| e["body"].clone()).collect();
    assert_eq!(decided[0]["users_words"], "yes, add that to the C++ guidance for this project");

    // A change the Gate cannot make itself is recorded as adopted, and the Gate says it is to be made by hand.
    let by_hand = retro::decide(&w.shared, "one-more-retro-round", "adopt", "yes", None).unwrap();
    assert_eq!(by_hand["made_by_the_gate"], false);
    assert!(by_hand["note"].as_str().unwrap().contains("to be made by hand"), "{by_hand}");

    // A change to the PlayBook is made by the Gate, as a card of the project's own that stands in place of the
    // PlayBook's. The PlayBook as its author wrote it is not touched.
    let own_card = book.join("work").join("reporter.md");
    let as_written = fs::read_to_string(&own_card).unwrap();
    let changed = retro::decide(&w.shared, "reporter-says-what-it-did", "adopt", "yes, for this project", None).unwrap();
    assert_eq!(changed["made_by_the_gate"], true, "{changed}");
    assert!(changed["files"][0].as_str().unwrap().ends_with(".cope/gate/playbooks/test/work/reporter.md"), "{changed}");
    let mine = w.project.join(".cope").join("gate").join("playbooks").join("test").join("work").join("reporter.md");
    assert!(fs::read_to_string(&mine).unwrap().contains("Says what it did before it reports."));
    assert_eq!(fs::read_to_string(&own_card).unwrap(), as_written, "the PlayBook itself was not changed");
    // The next Runner in that role is started with the changed words, and its task says which layer they came from.
    let (third, _) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done" }))]));
    let task = w.kept(&third, kinds::TASK)[0].clone();
    assert_eq!(task["playbook_layers"], json!([{ "card": "work/reporter.md", "layer": "project" }]), "{task}");
    let memory = fs::read_to_string(w.project.join(".cope").join("gate").join(task["guidance"]["snapshot"].as_str().unwrap())).unwrap();
    assert!(memory.contains("Says what it did before it reports."), "{memory}");
    // A Runner started before the change was told what the PlayBook said then, and its task names no layer.
    assert_eq!(w.kept(&first, kinds::TASK)[0]["playbook_layers"], json!([]));

    // A proposal seen once is held back. A second Retro that makes it again brings it to the user.
    let once = retro_step(&w, json!([said(json!([proposal("guard-against-empty-files", &[a])]))]));
    assert_eq!(once["outcome"], "kept");
    let stands = |name: &str| retro::list(&w.shared)["proposals"].as_array().unwrap().iter().find(|p| p["name"] == name).unwrap()["stands"].as_str().unwrap().to_string();
    assert_eq!(stands("guard-against-empty-files"), "held back until it is seen again");
    retro_step(&w, json!([said(json!([proposal("guard-against-empty-files", &[a])]))]));
    assert_eq!(stands("guard-against-empty-files"), "waiting for the user");
    // Adopted for every project, on the user's word: the entry goes into the WorkBook COPE ships.
    let shipped = retro::decide(&w.shared, "guard-against-empty-files", "adopt", "yes, for every project", Some("shipped")).unwrap();
    assert!(shipped["files"][0].as_str().unwrap().ends_with("workbooks/cpp/entries/mapping/guard-against-empty-files.md"), "{shipped}");

    // A Retro that finds nothing says so, and the step ends in its word.
    let nothing = retro_step(&w, json!([{ "report": { "outcome": "nothing to propose", "proposals": [], "not_understood": [] } }]));
    assert_eq!(nothing["outcome"], "nothing to propose");
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}

// shows: librarian:a-proposal-points-to-the-record
#[test]
fn a_proposal_is_held_to_where_its_change_belongs() {
    let log = vec![json!({ "n": 1, "when": 1, "session": "mapper-1", "kind": "task", "body": {} })];
    let books = vec!["cpp".to_string()];
    let book = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test");
    let weigh = |p: Value| retro::weigh(&json!({ "proposals": [p] }), &log, &books, Some(&book));
    // A PlayBook says how work is done, whatever it is done in. What is true of one kind of work is not for it.
    let change = |card: &str, find: &str, true_of: &str| json!({ "name": "headers", "kind": "playbook change", "about": "test", "card": card, "find": find, "change": "Other words.", "because": "Seen once.", "true_of": true_of, "evidence": [1] });
    let there = "Shows a Runner started, reporting and ended.";
    let (kept, problems) = weigh(change("reporter", there, "this kind of work"));
    assert!(kept.is_empty() && problems[0].contains("is an entry in that work's WorkBook"), "{problems:?}");
    // It names a card that is there, in the PlayBook the project works by, and words that are on the card once.
    assert!(weigh(change("nobody", there, "every project")).1[0].contains("has no card called nobody"));
    assert!(weigh(change("reporter", "Words that are not there.", "every project")).1[0].contains("What was given is on the card 0 times"));
    let mut other = change("reporter", there, "every project");
    other["about"] = json!("somebody-elses");
    assert!(weigh(other).1[0].contains("The PlayBook this project works by is called test"));
    // One that holds is kept with the card's place in the PlayBook. A role is a card like any other.
    let (kept, problems) = weigh(change("reporter", there, "this project"));
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!((&kept[0]["card"], &kept[0]["find"]), (&json!("work/reporter.md"), &json!(there)));
    // A WorkBook holds what is true of one kind of work, and it has to be one there is.
    let entry = |about: &str, true_of: &str| json!({ "name": "headers", "kind": "workbook entry", "about": about, "entry_kind": "mapping", "title": "Headers", "use_when": "you map C++", "change": "Text.", "because": "Seen.", "true_of": true_of, "evidence": [1] });
    assert!(weigh(entry("cpp", "every project")).1[0].contains("What is true of every project is a change to the PlayBook"));
    assert!(weigh(entry("rust", "this kind of work")).1[0].contains("there is none of that name. Those there are: cpp"));
    // One that holds is kept with the sessions its evidence is from.
    let (kept, problems) = weigh(entry("cpp", "this kind of work"));
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(kept[0]["sessions"], json!(["mapper-1"]));
    // No evidence, and a name that could lead elsewhere, are each refused.
    let mut bare = entry("cpp", "this project");
    bare["evidence"] = json!([]);
    assert!(weigh(bare).1[0].contains("has no evidence"));
    let mut named = entry("cpp", "this project");
    named["name"] = json!("../outside");
    assert!(weigh(named).1[0].contains("has no name the Gate can keep it by"));
}
