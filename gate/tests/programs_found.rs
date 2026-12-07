//! A3 for the plan's proposing and for grants, and A6's second check: the proposing of a plan and the grants a
//! Runner's commands are matched against both find a program with the one finder, looking with the machine's
//! settings as they are now.
//!
//! The machine is made up: its list of folders and its list of endings are written into the made-up machine's
//! stored settings, which the setting `machine_settings` names, after the Gate has started, so that they are the
//! machine's settings changed while the Gate runs. The real PATH and the machine's own list of endings are never
//! what is looked through.

mod common;

use common::machine::{answer, endings, machine, Machine, ENDINGS};
use common::world::{report, world_with, World};
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::names::kinds;
use cope_gate::programs::find;
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Write the made-up machine's two lists of stored settings, in the form reg.exe prints them: its list of folders
/// and its list of endings.
fn store(place: &Path, folders: &[PathBuf], endings: &str) {
    std::fs::create_dir_all(place).unwrap();
    let joined = folders.iter().map(|f| f.to_string_lossy().into_owned()).collect::<Vec<_>>().join(";");
    let machine = format!("\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment\r\n    Path    REG_EXPAND_SZ    {joined}\r\n    PATHEXT    REG_SZ    {endings}\r\n\r\n");
    std::fs::write(place.join("machine.txt"), machine).unwrap();
    std::fs::write(place.join("user.txt"), "\r\nHKEY_CURRENT_USER\\Environment\r\n\r\n").unwrap();
}

/// A Gate on a made-up machine whose list of folders and list of endings are, from now on while it runs, these.
/// Before the Gate started the machine held other values, so these are what changed on the machine since.
fn gate_on(name: &str, m: &Machine, folders: &[PathBuf]) -> (World, PathBuf) {
    let place = m.root().join("stored settings");
    store(&place, &[m.root().join("a folder of the start")], ".start");
    let w = world_with(name, json!({ "machine_settings": place, "cards": "map" }));
    store(&place, folders, ENDINGS);
    (w, place)
}

/// A file that is not a program, under this name.
fn made_up(at: &Path) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, "made up\n").unwrap();
}

/// A '.cmd' file that hands every argument it is given on to the stand-in of this name, with nothing changed.
fn cmd_handing_on(at: &Path, m: &Machine, to: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, format!("@\"{}\" %*\r\n", m.standin(to).display())).unwrap();
}

/// What the Tracker holds as the checks of the one ticket a plan of one ticket with these checks was written as.
fn proposed_checks(w: &World, title: &str, checks: Value) -> Result<Vec<Value>, Value> {
    std::fs::create_dir_all(w.project.join("map")).unwrap();
    std::fs::write(w.project.join("map").join("spec.md"), "---\ntype: Spec\n---\n\n# Problem\n").unwrap();
    let cut = json!([{ "title": title, "delivers": "what it delivers", "paths": ["src/**"], "checks": checks, "blocked_by": [], "nodes": ["/gate.md"] }]);
    let slicer = format!("slicer-{title}");
    let session = Session { report: Some(json!({ "outcome": "cut", "tickets": cut })), closed: true, ..Session::new(&slicer, "slicer", Limits { root: w.project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }) };
    lock(&w.shared).sessions.insert(format!("key-{title}"), session);
    let said = cope_gate::plan::propose(&w.shared, &slicer, "/spec.md").unwrap();
    if said["proposed"] != true {
        return Err(said);
    }
    let ticket = w.store.get(said["tickets"][0]["ticket"].as_str().unwrap()).unwrap();
    Ok(ticket["checks"].as_array().unwrap().clone())
}

/// Start a Runner of this role that runs each program by the name given, and hands in its report. Gives the task it
/// was handed and the result of each call to run, in turn.
fn run_each(w: &World, role: &str, ticket: &str, of: Option<&str>, runs: &[(&str, &[&str])]) -> (String, Value, Vec<Value>) {
    let mut steps: Vec<Value> = runs.iter().map(|(program, args)| json!({ "call": "run", "args": { "program": program, "args": args } })).collect();
    steps.push(report(json!({ "outcome": "done", "files_changed": [] })));
    let (id, cause) = w.run(role, Some(ticket), of, Value::Array(steps));
    assert_eq!(cause, "the report was accepted");
    let task = w.kept(&id, kinds::TASK)[0].clone();
    let calls: Vec<u64> = w.entries().iter().filter(|e| e["session"] == id.as_str() && e["kind"] == kinds::CALL && e["body"]["tool"] == "run").map(|e| e["n"].as_u64().unwrap()).collect();
    let results: Vec<Value> = w.kept(&id, kinds::RESULT).into_iter().filter(|r| r["of"].as_u64().is_some_and(|of| calls.contains(&of))).collect();
    (id, task, results)
}

/// The programs a task's grants name, in turn.
fn granted(task: &Value) -> Vec<PathBuf> {
    task["grants"].as_array().unwrap().iter().map(|g| PathBuf::from(g["program"].as_str().unwrap())).collect()
}

// shows: tracker:proposes-behind-one-approval, dispatcher:assembles-the-task
#[test]
fn the_proposing_of_a_plan_and_a_grant_name_the_file_the_finder_names() {
    let m = machine("programs-found-same", &["echoes"]);
    m.tell("echoes", &[], answer("echoed\n", "", 0));
    let (first, later) = (m.root().join("first folder"), m.root().join("later folder"));
    // For one name: a file with no ending and a '.cmd' in the first folder, and an '.exe' in a later one.
    made_up(&first.join("zorp"));
    cmd_handing_on(&first.join("zorp.cmd"), &m, "echoes");
    made_up(&later.join("zorp.exe"));
    let folders = vec![first.clone(), later.clone()];
    let (w, _) = gate_on("programs-found-same", &m, &folders);
    let named = find("zorp", &folders, &endings()).unwrap();
    assert_eq!(named, first.join("zorp.cmd"), "the finder names the '.cmd' of the first folder");

    // The proposing of a plan names it.
    let checks = proposed_checks(&w, "A", json!([{ "program": "zorp", "args": ["--x"] }])).unwrap();
    assert_eq!(PathBuf::from(checks[0]["program"].as_str().unwrap()), named, "{checks:?}");

    // A grant names it: one the settings give by the name, and a ticket's check by the name.
    lock(&w.shared).settings["grants"] = json!([{ "program": "zorp", "args": ["--from-the-settings"] }]);
    let ticket = w.ticket("zorp", &["--from-the-ticket"]);
    let (_, task, results) = run_each(&w, "builder", &ticket, None, &[("zorp", &["--from-the-ticket"]), ("zorp", &["--from-the-settings"])]);
    assert_eq!(granted(&task), vec![named.clone(), named.clone()], "{task}");
    // And a command the Runner asks for by the name is matched against them, and started.
    for result in &results {
        assert_eq!(result["exit_code"], 0, "{result}");
    }
    assert_eq!(results.len(), 2);
    let heard = m.calls("echoes");
    assert_eq!(heard, vec![vec!["--from-the-ticket".to_string()], vec!["--from-the-settings".to_string()]]);
}

// shows: tracker:proposes-behind-one-approval
#[test]
fn a_name_that_carries_its_ending_names_that_file_and_a_whole_path_names_itself() {
    let m = machine("programs-found-ending", &[]);
    let (first, later) = (m.root().join("first folder"), m.root().join("later folder"));
    made_up(&first.join("zorp"));
    made_up(&first.join("zorp.cmd"));
    made_up(&later.join("zorp.exe"));
    made_up(&first.join("plugh.txt"));
    let folders = vec![first.clone(), later.clone()];
    let (w, _) = gate_on("programs-found-ending", &m, &folders);
    // A name that carries an ending on the machine's list is that file, looked for through the folders in order.
    let checks = proposed_checks(&w, "B", json!([{ "program": "zorp.exe", "args": [] }, { "program": "zorp.cmd", "args": [] }])).unwrap();
    assert_eq!(PathBuf::from(checks[0]["program"].as_str().unwrap()), later.join("zorp.exe"));
    assert_eq!(PathBuf::from(checks[1]["program"].as_str().unwrap()), first.join("zorp.cmd"));
    // A whole path to a file names that file.
    let whole = later.join("zorp.exe");
    let checks = proposed_checks(&w, "C", json!([{ "program": whole.to_string_lossy(), "args": [] }])).unwrap();
    assert_eq!(PathBuf::from(checks[0]["program"].as_str().unwrap()), whole);
    // An ending that is not on the list is no ending Windows can run; a path that is not whole is looked for nowhere.
    for program in ["plugh.txt", "first folder/zorp.cmd"] {
        let refused = proposed_checks(&w, &format!("D {program}"), json!([{ "program": program, "args": [] }])).unwrap_err();
        assert!(refused.to_string().contains("is not on this machine"), "{program}: {refused}");
    }
}

// shows: tool-runner:runs-it
#[test]
fn a_folder_added_while_the_gate_runs_is_looked_in_and_a_check_naming_its_program_starts_with_no_restart() {
    let m = machine("programs-found-added", &[]);
    let (first, added) = (m.root().join("first folder"), m.root().join("an added folder"));
    std::fs::create_dir_all(&first).unwrap();
    let (w, place) = gate_on("programs-found-added", &m, &[first.clone()]);
    let ticket = w.ticket("plugh", &["--go"]);

    // Nothing by the name is in any folder on the list: the check does not start, and the answer says not found,
    // with the name and the folders looked in.
    let (builder, _, results) = run_each(&w, "builder", &ticket, None, &[("plugh", &["--go"])]);
    let said = results[0]["failed"].as_str().unwrap_or_else(|| panic!("{}", results[0]));
    assert!(said.contains("not found") && said.contains("plugh") && said.contains(&first.display().to_string()), "{said}");

    // A folder holding the program is added to the machine's list while the Gate runs.
    std::fs::create_dir_all(&added).unwrap();
    std::fs::copy(common::machine::STANDIN, added.join("plugh.exe")).unwrap();
    std::fs::write(added.join("plugh.answers"), json!([{ "begin": [], "answers": [{ "stdout": "plugh ran\n", "code": 0 }] }]).to_string()).unwrap();
    store(&place, &[first.clone(), added.clone()], ENDINGS);

    // With no restart of the Gate, the check that names it starts.
    let (_, task, results) = run_each(&w, "checker", &ticket, Some(&builder), &[("plugh", &["--go"])]);
    assert_eq!(results[0]["exit_code"], 0, "{}", results[0]);
    assert_eq!(granted(&task), vec![added.join("plugh.exe")]);
    let calls = std::fs::read_to_string(added.join("plugh.calls")).unwrap();
    assert_eq!(calls.lines().collect::<Vec<_>>(), vec![r#"["--go"]"#]);
    // And a plan proposed now names it too.
    let checks = proposed_checks(&w, "E", json!([{ "program": "plugh", "args": [] }])).unwrap();
    assert_eq!(PathBuf::from(checks[0]["program"].as_str().unwrap()), added.join("plugh.exe"));
}

// shows: tool-runner:runs-it
#[test]
fn a_grant_is_settled_when_the_runner_starts_and_a_program_placed_after_that_is_not_run_under_it() {
    let m = machine("programs-found-settled", &[]);
    let (first, added) = (m.root().join("first folder"), m.root().join("an added folder"));
    std::fs::create_dir_all(&first).unwrap();
    let (w, place) = gate_on("programs-found-settled", &m, &[first.clone()]);
    let ticket = w.ticket("plugh", &["--go"]);

    // The Runner is started while nothing by the name is on the machine's list. It waits, then asks for the check.
    let steps = json!([{ "sleep_ms": 1500 }, { "call": "run", "args": { "program": "plugh", "args": ["--go"] } }, report(json!({ "outcome": "done", "files_changed": [] }))]);
    let builder = w.start("builder", Some(&ticket), None, steps);
    // While it waits, a folder holding a program by that name is put on the machine's list.
    std::fs::create_dir_all(&added).unwrap();
    std::fs::copy(common::machine::STANDIN, added.join("plugh.exe")).unwrap();
    std::fs::write(added.join("plugh.answers"), json!([{ "begin": [], "answers": [{ "stdout": "plugh ran\n", "code": 0 }] }]).to_string()).unwrap();
    store(&place, &[first.clone(), added.clone()], ENDINGS);
    assert_eq!(w.ended(&builder), "the report was accepted");

    // The grant was settled as not found when the Runner started: nothing is started under it, and the answer names
    // the folders looked in then, not the one added since.
    let results = w.kept(&builder, kinds::RESULT);
    let said = results.iter().find_map(|r| r["failed"].as_str()).unwrap_or_else(|| panic!("{results:?}"));
    assert!(said.contains("not found") && said.contains("plugh") && said.contains(&first.display().to_string()), "{said}");
    assert!(!said.contains(&added.display().to_string()), "{said}");
    assert!(!added.join("plugh.calls").exists(), "the program placed after the Runner started was not run");

    // A Runner started after it was placed is given it.
    let (_, task, results) = run_each(&w, "checker", &ticket, Some(&builder), &[("plugh", &["--go"])]);
    assert_eq!(granted(&task), vec![added.join("plugh.exe")]);
    assert_eq!(results[0]["exit_code"], 0, "{}", results[0]);
}

// shows: tool-runner:runs-it
#[test]
fn a_granted_cmd_file_is_started_and_its_arguments_arrive_as_they_were_given() {
    let m = machine("programs-found-cmd", &["echoes"]);
    m.tell("echoes", &[], answer("echoed\n", "", 0));
    let first = m.root().join("first folder");
    cmd_handing_on(&first.join("handon.cmd"), &m, "echoes");
    let (w, _) = gate_on("programs-found-cmd", &m, &[first.clone()]);
    let given: &[&str] = &["plain", "two words", "", "a \"quoted\" word", "trailing\\", "back\\slash", "a&b", "x|y", "^caret", "<in>", "(round)", "semi;colon", "comma,word", "100%", "%PATH%", "!bang!"];
    let ticket = w.ticket("handon", given);
    let (_, task, results) = run_each(&w, "builder", &ticket, None, &[("handon", given)]);
    assert_eq!(granted(&task), vec![first.join("handon.cmd")]);
    assert_eq!(results[0]["exit_code"], 0, "{}", results[0]);
    let given: Vec<String> = given.iter().map(|a| a.to_string()).collect();
    assert_eq!(m.calls("echoes"), vec![given]);
}
