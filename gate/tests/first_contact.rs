//! First Contact from start to end, with no model: a small project that holds code, a PlayBook whose First
//! Contact gives the stand-in agent host a script for each stage, and what the Gate made of what came back.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::kinds;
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

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// A step that is taken only by the Runner whose task says this.
fn when(task_has: &str, then: Value) -> Value {
    json!({ "if_task_has": task_has, "then": then, "else": [] })
}

/// A report handed in twice: at once, and again when the Runner is asked again.
fn both_times(report: Value) -> Value {
    json!([{ "on_resume": [report.clone()] }, report])
}

/// A PlayBook kept in a folder of its own: the test PlayBook's roles, the four roles First Contact uses, and its
/// First Contact, with a WorkBook for C++ beside it as COPE's own are kept beside its PlayBooks.
fn playbook(name: &str, first_contact: &Value) -> PathBuf {
    let home = std::env::temp_dir().join(format!("cope-first-contact-{name}-book-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    let book = home.join("playbooks").join("test");
    copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"), &book);
    let roles = book.join("first-contact");
    fs::create_dir_all(&roles).unwrap();
    for (role, returns) in [("mapper", "outcome, parts, connections, not_understood"), ("reader", "outcome, purpose, behaviours, not_understood"), ("story-finder", "outcome, stories, not_understood"), ("map-checker", "outcome, claims")] {
        fs::write(roles.join(format!("{role}.md")), format!("---\ntype: Role\nrole: {role}\nwriting: none\nworktree: none\ntools: [report]\nsession: fresh\nneeds: [question]\ntier: low\nguidance_in_full: []\nguidance_rules: []\nguidance_listed: []\nreturns: [{returns}]\nstatus: draft\n---\n\n# {role}\n\nFor checks only. It hands in what its task's script says.\n")).unwrap();
    }
    fs::write(roles.join("first-contact.md"), format!("# First Contact\n\n```json\n{}\n```\n", serde_json::to_string_pretty(first_contact).unwrap())).unwrap();
    let cpp = home.join("workbooks").join("cpp");
    fs::create_dir_all(&cpp).unwrap();
    fs::write(cpp.join("WORKBOOK.md"), "---\nname: cpp\nkind: workbook\nsubject: \"C++\"\napplies_to_files: [**/*.cpp, **/*.h]\nkinds: [**/*.h=Header, **/*.cpp=Source file]\nfinds_uses: c-include\nfinds_things: cpp-types\nversion: 1.0.0\n---\n\n").unwrap();
    book
}

// shows: librarian:draws-the-code-graph-itself, librarian:first-contact-runs-to-the-end-with-nobody-asked, librarian:first-contact-asks-again-with-what-did-not-hold, librarian:maps-a-level-down, librarian:a-behaviour-points-to-the-code-that-shows-it, librarian:a-story-from-code-follows-the-connections, librarian:claims-checked-by-a-second-runner, librarian:says-how-right-first-contact-was, librarian:keeps-the-taxonomy-as-a-card, librarian:keeps-the-code-graph-as-cards
#[test]
fn first_contact_goes_from_a_folder_of_code_to_a_checked_map_with_nobody_asked() {
    let part = |title: &str, files: &[&str]| json!({ "title": title, "purpose": format!("What {title} is for."), "files": files, "whose": "the project's", "because": "It is one folder." });
    let top = |engine_files: &[&str]| json!({ "report": {
        "outcome": "mapped",
        "parts": [part("Engine", engine_files), part("Maths", &["src/maths"]), part("App", &["app"])],
        "connections": [{ "from": "Engine", "to": "Maths", "carries": "Vectors to add to" }, { "from": "App", "to": "Engine", "carries": "A world to step" }],
        "kinds": [{ "kind": "Program start", "path": "app/*.cpp", "because": "It holds main." }],
        "project": "A small engine with an app that steps it.",
        "not_understood": ["src/a.txt: what it is for"],
    } });
    let behaviour = |does: &str, file: &str, quote: &str| json!({ "does": does, "file": file, "quote": quote });
    let read = |purpose: &str, behaviours: Value| json!({ "report": { "outcome": "read", "purpose": purpose, "behaviours": behaviours, "not_understood": [] } });
    let story = |title: &str, who: &[&str]| json!({ "title": title, "about": format!("{title}, from start to end."), "seen_in": "app/main.cpp", "steps": who.iter().map(|w| json!({ "who": w, "does": format!("{w} does its share") })).collect::<Vec<_>>() });
    let verdicts = |all: &[(&str, &str)]| json!({ "report": { "outcome": "checked", "claims": all.iter().map(|(id, v)| json!({ "claim": id, "verdict": v, "because": "The code was read.", "where": "src/maths/vec.cpp" })).collect::<Vec<_>>() } });

    // Maths is said to do two things. One quotes its code. The other quotes what its code does not hold.
    let maths = read("Adds to a running total.", json!([behaviour("Adds what it is given to a running total", "src/maths/vec.cpp", "void Vec::Add(int n) { total += n; }"), behaviour("Doubles the total", "src/maths/vec.cpp", "return total * 2;")]));
    // The whole project is said to have two stories. One follows the connections. The other jumps past the Engine.
    let stories_of_game = json!({ "report": { "outcome": "found", "stories": [story("A step", &["App", "Engine", "Maths"]), story("A jump", &["App", "Maths"])], "not_understood": [] } });

    let first_contact = json!({
        "side_by_side": 2,
        "stages": [
            { "name": "facts" },
            // The first proposal gives one folder to two parts. The Gate says so, and the second puts it right.
            { "name": "top level", "role": "mapper", "rounds": 2, "adds": script(json!([{ "on_resume": [top(&["src/engine"])] }, top(&["src/engine", "src/maths"])])) },
            { "name": "lower levels", "role": "mapper", "rounds": 1, "where_a_part_has_more_code_files_than": 1, "levels_down": 1, "adds": script(json!([
                when("Propose the parts of Engine", json!([{ "report": { "outcome": "mapped", "parts": [part("Stepping", &["src/engine/world.cpp"]), part("Declarations", &["src/engine/world.h"])], "connections": [{ "from": "Stepping", "to": "Declarations", "carries": "The World type" }, { "from": "Stepping", "to": "Maths", "carries": "A vector to add to" }], "not_understood": [] } }])),
                when("Propose the parts of Maths", json!([{ "report": { "outcome": "one part", "parts": [], "connections": [], "not_understood": ["Maths is one thing."] } }])),
            ])) },
            { "name": "behaviours", "role": "reader", "rounds": 1, "adds": script(json!([
                when("Read the code of Stepping", json!([read("Steps the world.", json!([behaviour("Adds one to a vector on each step", "src/engine/world.cpp", "Vec v;\n   v.Add(1);")]))])),
                when("Read the code of Declarations", json!([read("Declares the world.", json!([behaviour("Declares a world that can be stepped", "src/engine/world.h", "class World { public: void Step(); };")]))])),
                when("Read the code of App", json!([read("Starts the program.", json!([behaviour("Makes a world and steps it once", "app/main.cpp", "World w; w.Step();")]))])),
                when("Read the code of Maths", both_times(maths)),
            ])) },
            { "name": "stories", "role": "story-finder", "rounds": 1, "adds": script(json!([
                when("Find the stories of Game", both_times(stories_of_game)),
                when("Find the stories of Engine", json!([{ "report": { "outcome": "found", "stories": [story("Declaring", &["Stepping", "Declarations"])], "not_understood": [] } }])),
            ])) },
            { "name": "check", "role": "map-checker", "rounds": 1, "adds": script(json!([
                when("claims about Game", json!([verdicts(&[("C1", "holds"), ("C2", "holds"), ("S1", "cannot tell")])])),
                when("claims about Engine", json!([verdicts(&[("P", "holds"), ("C1", "holds"), ("C2", "holds"), ("S1", "holds")])])),
                when("claims about Stepping", json!([verdicts(&[("P", "holds"), ("B1", "holds")])])),
                when("claims about Declarations", json!([verdicts(&[("P", "holds"), ("B1", "holds")])])),
                when("claims about App", json!([verdicts(&[("P", "holds"), ("B1", "holds")])])),
                when("claims about Maths", json!([verdicts(&[("P", "holds"), ("B1", "does not hold")])])),
            ])) },
            { "name": "report" },
        ],
    });
    let book = playbook("whole", &first_contact);
    let w = world_with("first-contact", json!({ "playbook": book, "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    for (path, text) in [
        ("src/engine/world.h", "#include \"../maths/vec.h\"\nclass World { public: void Step(); };\n"),
        ("src/engine/world.cpp", "#include \"world.h\"\n#include \"../maths/vec.h\"\nvoid World::Step() {\n  Vec v;\n  v.Add(1);\n}\n"),
        ("src/maths/vec.h", "struct Vec {\n  void Add(int n);\n  int total;\n};\n"),
        ("src/maths/vec.cpp", "#include \"vec.h\"\nvoid Vec::Add(int n) { total += n; }\n"),
        ("app/main.cpp", "#include \"../src/engine/world.h\"\nint main() { World w; w.Step(); }\n"),
        ("map/project.md", "---\ntype: Node\ntitle: \"Game\"\ndescription: \"Not yet said.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nNot yet said. Nobody has said what this is for.\n\n# Behaviours\n\nNone decided yet.\n"),
    ] {
        let at = w.project.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "code"]).unwrap();

    let came_to = cope_gate::firstcontact::run(&w.shared, "yes, map what is there");
    assert_eq!(came_to["ended"], "done", "{came_to}");
    let card = |rel: &str| fs::read_to_string(w.project.join("map").join(rel)).unwrap_or_else(|_| panic!("there is no card at {rel}"));

    // The facts: the taxonomy and the code graph are cards, and the project's own kind is among its kinds.
    let taxonomy = card("taxonomy.md");
    assert!(taxonomy.contains("| Program start | `app/*.cpp` | 1 | It holds main. |"), "{taxonomy}");
    assert!(taxonomy.contains("| Header | `**/*.h` | the cpp WorkBook | 2 |"), "{taxonomy}");
    assert!(card("facts/uses-by-file.md").contains("| src/engine/world.cpp | src/engine/world.h, src/maths/vec.h |"));
    assert!(card("facts/types-declared.md").contains("| World | class |  | src/engine/world.h line 2 |"));

    // The top level: the first proposal was refused, the mapper was asked again, and the second was written.
    let proposed: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == kinds::MAP_PROPOSED).map(|e| e["body"].clone()).collect();
    assert!(proposed[0]["problems"][0].as_str().unwrap().contains("is given to both Engine and Maths"), "{proposed:?}");
    assert_eq!(proposed[1]["problems"], json!([]));
    assert!(proposed[1]["session"].as_str().unwrap() != proposed[0]["session"].as_str().unwrap(), "the mapper was resumed, as a session of its own");
    let game = card("project.md");
    assert!(game.contains("| C1 | Engine | Maths | Vectors to add to |") && game.contains("# What it appears to be\n\nA small engine with an app that steps it."), "{game}");
    assert!(game.contains("Not yet said."), "what the project is for is still the user's to say");

    // A level down: Engine was given parts of its own, under it, from its own files. Maths was left as one part.
    let stepping = card("engine/stepping.md");
    assert!(stepping.contains("part_of: /engine.md") && stepping.contains("found: extracted"), "{stepping}");
    assert!(card("engine.md").contains("| C1 | Stepping | Declarations | The World type |"));
    assert!(!w.project.join("map").join("maths").exists());

    // Behaviours: each quotes the code, and the line is the one the Gate found the quote on.
    assert!(stepping.contains("- Adds one to a vector on each step. Shown by `src/engine/world.cpp` line 4: `Vec v;`"), "{stepping}");
    assert!(stepping.contains("# Purpose\n\nSteps the world.\n"), "the reader's purpose took the place of the mapper's: {stepping}");
    // Maths was asked again and said the same. What held was kept, and the behaviour with no such code was not.
    let maths = card("maths.md");
    assert!(!maths.contains("Doubles the total"), "{maths}");

    // Stories: the one that follows the connections was kept. The one that jumps was not.
    assert!(card("stories/a-step.md").contains("| 2 | Engine | Engine does its share |"));
    assert!(!w.project.join("map").join("stories").join("a-jump.md").exists());
    assert!(card("engine/stories/declaring.md").contains("owned_by: /engine.md"));

    // The check: each verdict is beside its claim, and the behaviour that did not hold was taken out and kept apart.
    assert!(maths.contains("# Said and not upheld\n\n- Adds what it is given to a running total. Shown by `src/maths/vec.cpp` line 2:"), "{maths}");
    assert!(maths.contains("# Behaviours\n\nNone decided yet.") && maths.contains("- B1: does not hold."), "{maths}");
    assert!(game.contains("- S1: cannot tell.") && game.contains("- C1: holds."), "{game}");
    // A story's verdict is on the story's own card too.
    assert!(card("stories/a-step.md").contains("# Checked\n\n- cannot tell, by map-checker-"), "{}", card("stories/a-step.md"));

    // The report: how right it came out, by the Gate's own counts.
    let report = &came_to["report"];
    assert_eq!(report["claims_a_second_runner_upheld"]["said"], "13 of 15, 87%", "{report}");
    assert_eq!(report["connections_the_code_confirms"]["said"], "3 of 3, 100%", "{report}");
    assert_eq!((&report["parts"], &report["behaviours"], &report["stories"]), (&json!(5), &json!(3), &json!(2)), "{report}");
    assert_eq!(report["the_map_holds_together"], true);
    let said = card("facts/first-contact.md");
    assert!(said.contains("**Claims a second Runner upheld:** 13 of 15, 87%."), "{said}");
    assert!(said.contains("- /project.md: src/a.txt: what it is for"), "what a Runner did not understand is gathered: {said}");
    assert!(said.contains("| behaviour | 3 | 1 | 0 | 0 |"), "{said}");
    assert!(said.contains("- No journey is written yet."), "{said}");

    // The page's code graph is the Gate's own reading: each file with its kind, under the deepest part it is tied to.
    let graph = cope_gate::page::code_graph(&w.shared);
    let group = |title: &str| graph["nodes"].as_array().unwrap().iter().find(|n| n["title"] == title).cloned().unwrap_or_else(|| panic!("no group for {title}: {graph}"));
    assert_eq!(group("Stepping")["files"], json!([{ "file": "src/engine/world.cpp", "kind": "Source file", "lines": 6 }]));
    assert_eq!(group("App")["files"][0]["kind"], "Program start", "the project's own kind comes first");
    assert!(graph["files"].as_array().unwrap().contains(&json!({ "from": "src/engine/world.cpp", "to": "src/maths/vec.h", "test": false })), "{graph}");
    assert!(graph["notes"][1].as_str().unwrap().contains("the code confirms 3"), "{graph}");

    // Started again, it finds nothing left to do, and starts no Runner.
    let state = || -> Value { serde_json::from_str(&fs::read_to_string(w.project.join(".cope").join("gate").join("first-contact.json")).unwrap()).unwrap() };
    let runners = state()["runners"].clone();
    let again = cope_gate::firstcontact::run(&w.shared, "yes, map what is there");
    assert_eq!(again["ended"], "done", "{again}");
    assert_eq!(state()["runners"], runners);
    assert_eq!(lock(&w.shared).first_contact.as_ref().unwrap()["running"], false);
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}

// shows: librarian:first-contact-runs-to-the-end-with-nobody-asked
#[test]
fn first_contact_that_cannot_make_a_map_of_the_whole_stops_and_says_at_which_stage() {
    // The mapper hands in one part every time. A map needs at least two.
    let one = json!({ "report": { "outcome": "mapped", "parts": [{ "title": "All of it", "purpose": "Everything.", "files": ["src"] }], "connections": [], "not_understood": [] } });
    let first_contact = json!({ "stages": [{ "name": "facts" }, { "name": "top level", "role": "mapper", "rounds": 1, "adds": script(both_times(one)) }, { "name": "report" }] });
    let book = playbook("stops", &first_contact);
    let w = world_with("first-contact-stops", json!({ "playbook": book, "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    fs::create_dir_all(w.project.join("map")).unwrap();
    fs::write(w.project.join("map").join("project.md"), "---\ntype: Node\ntitle: \"Game\"\ndescription: \"Not yet said.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nNot yet said.\n").unwrap();
    let came_to = cope_gate::firstcontact::run(&w.shared, "yes, map what is there");
    assert_eq!((&came_to["ended"], &came_to["at"]), (&json!("stopped"), &json!("top level")), "{came_to}");
    assert!(came_to["why"].as_str().unwrap().contains("A map needs at least two parts"), "{came_to}");
    assert_eq!(came_to["stages"][0]["stage"], "facts", "what was done before it stopped is said");
    assert!(w.project.join("map").join("facts").join("files-and-uses.md").is_file(), "and kept");
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}

// shows: dispatcher:holds-a-report-as-it-is-handed-in, librarian:names-the-part-between, librarian:a-story-from-code-follows-the-connections
#[test]
fn a_story_that_jumps_past_a_part_is_given_back_as_it_is_handed_in_and_put_right_in_the_same_session() {
    let part = |title: &str, files: &[&str]| json!({ "title": title, "purpose": format!("What {title} is for."), "files": files, "whose": "the project's", "because": "It is one folder." });
    let top = json!({ "report": {
        "outcome": "mapped",
        "parts": [part("Engine", &["src/engine"]), part("Maths", &["src/maths"]), part("App", &["app"])],
        "connections": [{ "from": "Engine", "to": "Maths", "carries": "Vectors to add to" }, { "from": "App", "to": "Engine", "carries": "A world to step" }],
        "not_understood": [],
    } });
    let story = |who: &[&str]| json!({ "report": { "outcome": "found", "not_understood": [], "stories": [{
        "title": "A step", "about": "A step, from start to end.", "seen_in": "app/main.cpp",
        "steps": who.iter().map(|w| json!({ "who": w, "does": format!("{w} does its share") })).collect::<Vec<_>>(),
    }] } });
    let first_contact = json!({ "stages": [
        { "name": "facts" },
        { "name": "top level", "role": "mapper", "rounds": 1, "adds": script(json!([top])) },
        // The story-finder first goes from the App straight to Maths, which no connection joins. Told so as it
        // hands in, it goes through the Engine.
        { "name": "stories", "role": "story-finder", "rounds": 1, "given_back_at_hand_in": 2, "adds": script(json!([story(&["App", "Maths"]), story(&["App", "Engine", "Maths"])])) },
        { "name": "report" },
    ] });
    let book = playbook("hand-in", &first_contact);
    let w = world_with("first-contact-hand-in", json!({ "playbook": book, "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    for (path, text) in [
        ("src/engine/world.h", "#include \"../maths/vec.h\"\nclass World { public: void Step(); };\n"),
        ("src/engine/world.cpp", "#include \"world.h\"\nvoid World::Step() {\n  Vec v;\n  v.Add(1);\n}\n"),
        ("src/maths/vec.h", "struct Vec {\n  void Add(int n);\n  int total;\n};\n"),
        ("src/maths/vec.cpp", "#include \"vec.h\"\nvoid Vec::Add(int n) { total += n; }\n"),
        ("app/main.cpp", "#include \"../src/engine/world.h\"\nint main() { World w; w.Step(); }\n"),
        ("map/project.md", "---\ntype: Node\ntitle: \"Game\"\ndescription: \"Not yet said.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nNot yet said.\n"),
    ] {
        let at = w.project.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "code"]).unwrap();

    let came_to = cope_gate::firstcontact::run(&w.shared, "yes, map what is there");
    assert_eq!(came_to["ended"], "done", "{came_to}");
    let entries = lock(&w.shared).ledger.entries();
    // The report was given back once, in the call that handed it in, and the Gate named the part between.
    let back: Vec<&Value> = entries.iter().filter(|e| e["kind"] == kinds::REPORT_GIVEN_BACK).collect();
    assert_eq!(back.len(), 1, "{back:?}");
    let said = back[0]["body"]["problems"][0].as_str().unwrap();
    assert!(said.contains("nothing connects App and Maths in Game. Both are connected to Engine."), "{said}");
    assert_eq!(back[0]["body"]["times_left"], 1);
    // One story-finder did all of it. None was started again, and none was resumed.
    let finders: Vec<&Value> = entries.iter().filter(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == "story-finder").collect();
    assert_eq!(finders.len(), 1, "{finders:?}");
    assert_eq!(back[0]["session"], finders[0]["session"]);
    // And the story that was kept goes through the Engine.
    let card = fs::read_to_string(w.project.join("map").join("stories").join("a-step.md")).unwrap();
    assert!(card.contains("| 2 | Engine | Engine does its share |"), "{card}");
    let _ = fs::remove_dir_all(book.parent().unwrap().parent().unwrap());
}
