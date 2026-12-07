//! The install run, `cope-gate install`, at its last step: spec 06, "The try at the end".
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, a made-up PATH folder of stand-in programs and a made-up temp folder. The install is
//! run by the test's own Gate with `--folder`; the Gate it tries is whatever stands at the shipped Gate's place in
//! the made-up COPE folder: a copy of the built Gate where the try is to work, and a file that is not a program, or
//! a stand-in told what to answer, where it is to fail. The real Claude program is never run, and the real home
//! folder is never read or written.

mod common;

use common::machine::{answer, in_folder, listing, machine_the_plugin_goes_in_on, Answer, Machine, COMMAND_FILE};
use common::GATE;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

struct Ran {
    code: Option<i32>,
    report: Value,
    stdout: String,
}

/// The install run, by the test's own Gate, with the made-up COPE folder named.
fn install(m: &Machine) -> Ran {
    let folder = m.cope.to_string_lossy().to_string();
    let out = m.command(GATE).args(["install", "--folder", &folder]).current_dir(&m.path).stdin(std::process::Stdio::null()).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    Ran { code: out.status.code(), report: serde_json::from_str(&stdout).unwrap_or_else(|why| panic!("standard output is one JSON value ({why}): {stdout:?}")), stdout }
}

/// The report's list of files where every step before the try went through: all three written.
fn all_written(m: &Machine) -> Value {
    json!([
        { "name": "the defaults file", "state": "written", "path": m.home.join(".cope").join("defaults.json") },
        { "name": "the plugin's server file", "state": "written", "path": in_folder(&m.cope, "plugin/.mcp.json") },
        { "name": "the command file", "state": "written", "path": in_folder(&m.home, COMMAND_FILE) },
    ])
}

/// The folder the report says was made for the try. It was made in the made-up temp folder, and is there no more;
/// and the made-up temp folder holds nothing.
fn folder_of_the_try_is_gone(m: &Machine, ran: &Ran) -> PathBuf {
    let folder = PathBuf::from(ran.report["gate_tried"]["folder"].as_str().unwrap_or_else(|| panic!("the report says which folder was made for the try: {}", ran.stdout)));
    assert_eq!(folder.parent(), Some(m.temp.as_path()), "the folder was made in the temp folder: {}", ran.stdout);
    assert!(!folder.exists(), "the folder made for the try is gone: {}", folder.display());
    assert!(listing(&m.temp).is_empty(), "nothing is left in the temp folder: {:?}", listing(&m.temp).keys().collect::<Vec<_>>());
    folder
}

// "When everything is written, the install asks the shipped Gate in the COPE folder for its version, then starts it
// once as the Orc's tool server ('orc') in an empty folder it makes for the purpose, with the same home folder,
// calls 'where_am_i', reads the answer, closes it and removes the folder. The report holds the Gate's version line
// and that the Gate was tried; for 'installed' it says what to do next: open another folder in a new session and
// run '/cope'." And: "with the real built Gate copied to the shipped Gate's place in the made-up COPE folder, the
// outcome is 'installed', code 0, the report holds the version line that Gate prints for 'version', and says the
// answer was 'a new project'; the folder made for the try held nothing when it was removed and is gone afterwards,
// and nothing was added to the made-up home beyond the files of behaviours 7 to 9 (no list of projects is written)."
#[test]
fn with_the_built_gate_in_the_shipped_gates_place_the_outcome_is_installed_with_its_version_line_and_a_new_project() {
    let m = machine_the_plugin_goes_in_on("t-installed");
    m.put_gate();
    let cope = listing(&m.cope);
    assert!(listing(&m.home).is_empty() && listing(&m.temp).is_empty());
    let ran = install(&m);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert_eq!(ran.report["files"], all_written(&m), "{}", ran.stdout);
    assert!(ran.report.get("why").is_none() && ran.report.get("failed_call").is_none(), "nothing failed: {}", ran.stdout);

    // The version line is the one that Gate prints for 'version', asked here of the same file.
    let out = m.command(m.gate()).arg("version").stdin(std::process::Stdio::null()).output().unwrap();
    let line = String::from_utf8(out.stdout).unwrap().trim().to_string();
    assert!(line.split(' ').count() == 2 && !line.contains('\n'), "the Gate prints its version and its build stamp on one line: {line:?}");
    assert_eq!(ran.report["gate_version"], json!(line), "{}", ran.stdout);

    // The Gate was tried: started from its place in this folder, as the Orc's tool server, and it said the folder
    // made for it is a new project. That folder held nothing when it was removed, and is gone.
    let tried = &ran.report["gate_tried"];
    assert_eq!(tried["gate"], json!(m.gate()), "{}", ran.stdout);
    assert_eq!(tried["started_with"], json!(["orc"]), "{}", ran.stdout);
    assert_eq!(tried["folder_is"], "a new project", "{}", ran.stdout);
    assert_eq!(tried["folder_held"], json!([]), "{}", ran.stdout);
    assert_eq!(tried["folder_removed"], true, "{}", ran.stdout);
    // Its input closed, the Gate ended by itself, with 0: it was not stopped.
    assert_eq!((&tried["ended_by_itself"], &tried["ended_with"]), (&json!(true), &json!(0)), "{}", ran.stdout);
    folder_of_the_try_is_gone(&m, &ran);

    // Under the made-up home: the defaults file and the command file, and nothing else. No list of projects.
    assert_eq!(listing(&m.home).keys().collect::<Vec<_>>(), [".claude/", ".claude/commands/", ".claude/commands/cope.md", ".cope/", ".cope/defaults.json"], "{}", ran.stdout);
    // In the made-up COPE folder: the plugin's server file, and nothing else.
    let mut expected = cope;
    expected.insert("plugin/.mcp.json".to_string(), Some(fs::read(in_folder(&m.cope, "plugin/.mcp.json")).unwrap()));
    assert!(listing(&m.cope) == expected, "{:?}", listing(&m.cope).keys().collect::<Vec<_>>());

    // What to do next.
    let next = ran.report["next"].as_str().unwrap_or_else(|| panic!("the report says what to do next: {}", ran.stdout)).to_lowercase();
    assert!(next.contains("open another folder") && next.contains("in a new session") && next.contains("run '/cope'"), "{next}");
    // The session is one of the program the list names, by the name the list gives it.
    assert!(next.contains("claude code") && !ran.stdout.contains("agent host"), "{}", ran.stdout);
    // The try calls no program but the Gate: the stand-in for Claude Code was called for the look and the plugin only.
    assert_eq!(m.calls("claude").len(), 6, "{:?}", m.calls("claude"));
}

// "If the Gate does not start, or its answer does not say the folder is 'a new project', the outcome is 'failed
// part-way', code 5, and the report says what came back." And: "once more with a file that is not a program put in
// the shipped Gate's place (the install run by the test's own Gate with --folder): 'failed part-way', code 5, and
// the report holds what came back."
#[test]
fn with_a_file_that_is_not_a_program_in_the_shipped_gates_place_the_outcome_is_failed_part_way_and_the_report_holds_what_came_back() {
    let m = machine_the_plugin_goes_in_on("t-not-a-program");
    assert_eq!(fs::read(m.gate()).unwrap(), b"made up\n", "what stands at the shipped Gate's place is not a program");
    let ran = install(&m);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    // Every step before the try went through, and the report says so.
    assert_eq!(ran.report["files"], all_written(&m), "{}", ran.stdout);
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);

    // What came back: the Gate, by its whole path, what it was asked, and that it could not be started.
    let failed = &ran.report["failed_call"];
    assert_eq!(failed["program"], json!(m.gate()), "{}", ran.stdout);
    assert_eq!(failed["call"], json!(["version"]), "{}", ran.stdout);
    assert_eq!(failed["code"], Value::Null, "{}", ran.stdout);
    assert!(failed["why"].as_str().unwrap().contains("could not be started"), "{}", ran.stdout);
    let why = ran.report["why"].as_str().unwrap();
    assert!(why.contains(&m.gate().to_string_lossy().to_string()) && why.contains("could not be started"), "{why}");
    assert!(!why.contains("not built"), "{why}");
    // No version line; and what to do next is not to run the command, but to put it right and install again.
    assert!(ran.report.get("gate_version").is_none(), "{}", ran.stdout);
    assert!(ran.report["next"].as_str().is_some_and(|next| next.contains("did not finish") && !next.contains("'/cope'")), "{}", ran.stdout);
    assert!(listing(&m.temp).is_empty(), "nothing is left in the temp folder");
}

/// The line a Gate prints in answer to the message the try sends it: what it says, as the text of a tool's result,
/// the way the Orc's tool server gives it. The message's id is 1, as the shipped list gives it.
fn says(said: Value) -> Answer {
    answer(&format!("{}\n", json!({ "jsonrpc": "2.0", "id": 1, "result": { "content": [{ "type": "text", "text": said.to_string() }], "isError": false } })), "", 0)
}

/// A machine on which every step before the try goes through, with a stand-in at the shipped Gate's place that
/// prints a made-up version line. Gives the name the stand-in is told its answers by.
fn machine_with_a_standin_gate(name: &str) -> (Machine, String) {
    let m = machine_the_plugin_goes_in_on(name);
    let gate = m.put_standin_as_gate();
    m.tell(&gate, &["version"], answer("9.9.9 a-made-up-stamp\n", "", 0));
    (m, gate)
}

// "asks the shipped Gate in the COPE folder for its version, then starts it once as the Orc's tool server ('orc')
// in an empty folder it makes for the purpose, with the same home folder, calls 'where_am_i', reads the answer,
// closes it and removes the folder." Seen from the Gate's side, by a stand-in at the shipped Gate's place that
// keeps what it was called with, where it was started, what it was handed and what it was sent.
#[test]
fn the_gate_is_asked_its_version_then_started_once_with_orc_in_an_empty_folder_with_the_same_home_and_sent_where_am_i() {
    let (m, gate) = machine_with_a_standin_gate("t-heard");
    m.tell(&gate, &["orc"], says(json!({ "set_up": false, "folder_is": "a new project" })).hearing());
    let ran = install(&m);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert_eq!(ran.report["gate_version"], "9.9.9 a-made-up-stamp", "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["folder_is"], "a new project", "{}", ran.stdout);

    // Its version first, then started once, with the one word 'orc' and nothing after it.
    assert_eq!(m.calls(&gate), vec![vec!["version".to_string()], vec!["orc".to_string()]]);
    let heard = m.heard(&gate);
    assert_eq!(heard.len(), 1, "{heard:?}");
    // It was sent one message: a call of the tool 'where_am_i'.
    let message: Value = serde_json::from_str(heard[0]["line"].as_str().unwrap()).unwrap_or_else(|why| panic!("the line it was sent is one JSON value ({why}): {heard:?}"));
    assert_eq!(message, json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "where_am_i", "arguments": {} } }));
    // It was handed the home the install was given, under both names the home folder is read from.
    assert_eq!((&heard[0]["USERPROFILE"], &heard[0]["HOME"]), (&json!(m.home), &json!(m.home)), "{heard:?}");
    // It was started in the folder made for the try, which held nothing, and which is gone.
    let folder = folder_of_the_try_is_gone(&m, &ran);
    assert_eq!(PathBuf::from(heard[0]["folder"].as_str().unwrap()), folder, "{heard:?}");
    assert_eq!(heard[0]["holds"], json!([]), "the folder made for the try was empty when the Gate was started in it");

    // The folder's name is new each time: a second try, on a second machine, is made another folder.
    let (m2, gate2) = machine_with_a_standin_gate("t-heard-again");
    m2.tell(&gate2, &["orc"], says(json!({ "set_up": false, "folder_is": "a new project" })).hearing());
    let again = folder_of_the_try_is_gone(&m2, &install(&m2));
    assert_ne!(again.file_name(), folder.file_name());
}

// What the shipped list says of the try: the words that ask the Gate for its version, and the message that asks
// it where things stand. The Gate is started with the arguments the list gives the plugin's server, so what is
// tried is what the plugin's server file names.
#[test]
fn the_shipped_list_gives_the_words_that_ask_the_gate_its_version_and_the_message_that_asks_where_things_stand() {
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&common::machine::repository(), common::machine::LIST)).unwrap()).unwrap();
    assert_eq!(list["try"], json!({ "version": ["version"], "asks": { "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "where_am_i", "arguments": {} } } }));
    assert_eq!(list["plugin"]["server_args"], json!(["orc"]));
}

/// A run whose try failed: 'failed part-way', code 5, every file before it written, the version line reported, a
/// reason that names the Gate by its whole path, what to do next said and not that the command is to be run, and the
/// folder made for the try gone. Gives what the report says came back.
fn the_try_failed(m: &Machine, ran: &Ran, what: &str) -> Value {
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{what}: {}", ran.stdout);
    assert_eq!(ran.report["files"], all_written(m), "{what}: {}", ran.stdout);
    assert_eq!(ran.report["gate_version"], "9.9.9 a-made-up-stamp", "{what}: {}", ran.stdout);
    assert!(ran.report["next"].as_str().is_some_and(|next| next.contains("did not finish") && !next.contains("'/cope'")), "{what}: {}", ran.stdout);
    folder_of_the_try_is_gone(m, ran);
    let failed = ran.report["failed_call"].clone();
    assert_eq!((&failed["program"], &failed["call"]), (&json!(m.gate()), &json!(["orc"])), "{what}: {}", ran.stdout);
    let why = ran.report["why"].as_str().unwrap();
    assert!(why.contains(&m.gate().to_string_lossy().to_string()) && why.contains(failed["why"].as_str().unwrap()), "{what}: {why}");
    assert!(!ran.stdout.contains("agent host"), "{what}: {}", ran.stdout);
    failed
}

// "If the Gate does not start, or its answer does not say the folder is 'a new project', the outcome is 'failed
// part-way', code 5, and the report says what came back": a Gate that answers, and says the folder is something
// else, or says nothing of what the folder is.
#[test]
fn a_gate_whose_answer_does_not_say_a_new_project_fails_the_try_and_the_report_holds_its_answer() {
    for (n, said) in [json!({ "set_up": false, "folder_is": "code that is not yet a COPE project" }), json!({ "zorp": "a new project" }), json!("a new project")].into_iter().enumerate() {
        let (m, gate) = machine_with_a_standin_gate(&format!("t-wrong-answer-{n}"));
        m.tell(&gate, &["orc"], says(said.clone()).hearing());
        let ran = install(&m);
        let failed = the_try_failed(&m, &ran, &said.to_string());
        assert_eq!(ran.report["gate_tried"]["answer"], said, "the report holds the answer: {}", ran.stdout);
        assert!(failed["why"].as_str().unwrap().contains("does not say the folder is 'a new project'"), "{}", ran.stdout);
        // What it printed is kept as it came.
        let printed: Value = serde_json::from_str(failed["printed"].as_str().unwrap().trim()).unwrap_or_else(|why| panic!("{why}: {}", ran.stdout));
        assert_eq!(printed["result"]["content"][0]["text"], json!(said.to_string()));
        assert_eq!(failed["code"], 0, "{}", ran.stdout);
        assert_ne!(ran.report["gate_tried"]["folder_is"], "a new project");
    }
}

// A Gate that starts and ends without answering: what it printed, on both outputs, and the code it ended with.
#[test]
fn a_gate_that_ends_without_answering_fails_the_try_and_the_report_holds_what_it_printed_and_its_code() {
    let (m, gate) = machine_with_a_standin_gate("t-no-answer");
    m.tell(&gate, &["orc"], answer("this is not an answer (made up)\n", "it broke (made up)\n", 3));
    let ran = install(&m);
    let failed = the_try_failed(&m, &ran, "no answer");
    assert_eq!(failed["code"], 3, "{}", ran.stdout);
    let printed = failed["printed"].as_str().unwrap();
    assert!(printed.contains("this is not an answer (made up)") && printed.contains("it broke (made up)"), "{}", ran.stdout);
    assert!(failed["why"].as_str().unwrap().contains("without answering"), "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["answer"], Value::Null, "{}", ran.stdout);
}

// The try has a time limit, the one every program is given: ten seconds. A Gate that has not answered by then is
// stopped, the try fails, and the folder made for it is gone all the same.
#[test]
fn a_gate_that_does_not_answer_in_time_is_stopped_and_the_folder_made_for_the_try_is_gone() {
    use std::time::{Duration, Instant};
    assert_eq!(cope_gate::install::LIMIT, Duration::from_secs(10));
    let (m, gate) = machine_with_a_standin_gate("t-waits");
    m.tell(&gate, &["orc"], says(json!({ "set_up": false, "folder_is": "a new project" })).after(Duration::from_secs(45)));
    let began = Instant::now();
    let ran = install(&m);
    let took = began.elapsed();
    assert!(took < Duration::from_secs(35), "the run ended before the Gate would have answered: it took {took:?}");
    let failed = the_try_failed(&m, &ran, "waits");
    assert_eq!(failed["code"], Value::Null, "{}", ran.stdout);
    assert!(failed["why"].as_str().unwrap().contains("had not answered after 10 seconds, and was stopped"), "{}", ran.stdout);
    // It was stopped and not left running: a program that is still running cannot be taken away.
    fs::remove_file(m.gate()).expect("the Gate was stopped");
}

// "the folder made for the try held nothing when it was removed": a Gate that writes into a folder that is not set
// up has not passed the try, whatever it answers. What it left is named, and the folder is removed with it.
#[test]
fn a_gate_that_writes_into_the_folder_made_for_the_try_fails_it_and_the_folder_is_gone_with_what_it_held() {
    let (m, gate) = machine_with_a_standin_gate("t-writes");
    m.tell(&gate, &["orc"], says(json!({ "set_up": false, "folder_is": "a new project" })).hearing().writing("left by the Gate.txt"));
    let ran = install(&m);
    let failed = the_try_failed(&m, &ran, "writes");
    assert_eq!(ran.report["gate_tried"]["folder_held"], json!(["left by the Gate.txt"]), "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["folder_is"], "a new project", "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["folder_removed"], true, "{}", ran.stdout);
    assert!(failed["why"].as_str().unwrap().contains("left by the Gate.txt"), "{}", ran.stdout);
}

// A Gate that runs and gives no version: it ends with a code that is not 0, or prints nothing. The report holds
// what came back, and the Gate is not started.
#[test]
fn a_gate_that_gives_no_version_fails_the_try_before_it_is_started() {
    for (n, (bad, code, why)) in [(answer("no version here\n", "it broke (made up)\n", 4), 4, "code 4"), (answer("  \n", "", 0), 0, "printed no version")].into_iter().enumerate() {
        let (m, gate) = machine_with_a_standin_gate(&format!("t-no-version-{n}"));
        m.tell(&gate, &["version"], bad);
        m.tell(&gate, &["orc"], says(json!({ "set_up": false, "folder_is": "a new project" })));
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
        let failed = &ran.report["failed_call"];
        assert_eq!((&failed["program"], &failed["call"], &failed["code"]), (&json!(m.gate()), &json!(["version"]), &json!(code)), "{}", ran.stdout);
        assert!(failed["why"].as_str().unwrap().contains(why) && ran.report["why"].as_str().unwrap().contains(why), "{}", ran.stdout);
        if n == 0 {
            assert_eq!(failed["printed"], "no version here\nit broke (made up)\n", "{}", ran.stdout);
        }
        assert!(ran.report.get("gate_version").is_none() && ran.report.get("gate_tried").is_none(), "{}", ran.stdout);
        assert_eq!(m.calls(&gate), vec![vec!["version".to_string()]], "the Gate was not started");
        assert!(listing(&m.temp).is_empty(), "no folder was made for the try");
    }
}

// Where the folder's own list does not say how the Gate is tried, it is not tried: nothing is run and no folder
// is made.
#[test]
fn where_the_list_does_not_say_how_the_gate_is_tried_it_is_not_tried() {
    let changes: [fn(&mut Value); 3] = [|list| list["try"] = Value::Null, |list| list["try"]["version"] = json!([]), |list| list["try"]["asks"] = json!({ "method": "zorp" })];
    for (n, change) in changes.into_iter().enumerate() {
        let (m, gate) = machine_with_a_standin_gate(&format!("t-list-lacks-{n}"));
        let at = in_folder(&m.cope, common::machine::LIST);
        let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
        change(&mut list);
        fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
        assert!(ran.report["why"].as_str().unwrap().contains("does not say how the Gate is tried"), "{}", ran.stdout);
        assert_eq!(m.calls(&gate), Vec::<Vec<String>>::new());
        assert!(listing(&m.temp).is_empty());
    }
}

// "When everything is written": where a step before the try fails, the Gate is not tried. Here the folder's list
// gives the command file no words, so the step before the try fails. (This test was changed: it used to take the
// command's text out of the folder, which is now a missing piece, and with a piece missing no step is gone through.)
#[test]
fn where_a_step_before_the_try_fails_the_gate_is_not_asked_its_version_and_not_started() {
    let (m, gate) = machine_with_a_standin_gate("t-not-everything-written");
    m.tell(&gate, &["orc"], says(json!({ "set_up": false, "folder_is": "a new project" })));
    let at = in_folder(&m.cope, common::machine::LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    list["command_file"]["says"] = json!([]);
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
    let ran = install(&m);
    assert_eq!(ran.report["files"][1]["state"], "written", "the steps before it were gone through: {}", ran.stdout);
    assert!(!in_folder(&m.home, COMMAND_FILE).exists());
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    assert_eq!(ran.report["files"][2]["state"], "not written", "{}", ran.stdout);
    assert_eq!(m.calls(&gate), Vec::<Vec<String>>::new(), "the Gate was not called");
    assert!(ran.report.get("gate_version").is_none() && ran.report.get("gate_tried").is_none(), "{}", ran.stdout);
    assert!(listing(&m.temp).is_empty(), "no folder was made for the try");
}

// The wait for the Gate's answer has one limit over all of it. A Gate that prints lines without stopping, none of
// them the answer, has not answered when the limit is over: it is stopped, the try fails, and the folder made for it
// is gone. The run is given a time here, so that a wait with no limit fails this test and does not hold it up.
#[test]
fn a_gate_that_prints_without_stopping_and_never_answers_is_stopped_when_the_limit_is_over() {
    use std::time::{Duration, Instant};
    let (m, gate) = machine_with_a_standin_gate("t-prints-on");
    m.tell(&gate, &["orc"], answer("{\"this is\":\"not the answer\",\"id\":7}\n", "", 0).going_on());
    let folder = m.cope.to_string_lossy().to_string();
    let kept = m.path.join("the report.json");
    let mut run = m.command(GATE).args(["install", "--folder", &folder]).current_dir(&m.path).stdin(std::process::Stdio::null()).stdout(fs::File::create(&kept).unwrap()).spawn().unwrap();
    let began = Instant::now();
    let code = loop {
        match run.try_wait().unwrap() {
            Some(status) => break status.code(),
            None if began.elapsed() < Duration::from_secs(40) => std::thread::sleep(Duration::from_millis(100)),
            None => {
                let _ = run.kill();
                let _ = run.wait();
                panic!("the install had not ended after 40 seconds: the wait for the Gate's answer has no limit over all of it");
            }
        }
    };
    let stdout = fs::read_to_string(&kept).unwrap();
    let ran = Ran { code, report: serde_json::from_str(&stdout).unwrap_or_else(|why| panic!("standard output is one JSON value ({why}): {stdout:?}")), stdout };
    let failed = the_try_failed(&m, &ran, "prints on");
    assert_eq!(failed["code"], Value::Null, "{}", ran.stdout);
    assert!(failed["why"].as_str().unwrap().contains("had not answered after 10 seconds, and was stopped"), "{}", ran.stdout);
    // What it printed is kept as far as a report can hold it, and no further.
    let printed = failed["printed"].as_str().unwrap();
    assert!(printed.starts_with("{\"this is\":\"not the answer\",\"id\":7}\n") && printed.len() < 200_000, "{} bytes of what it printed are kept", printed.len());
    assert_eq!(ran.report["gate_tried"]["answer"], Value::Null, "{}", ran.stdout);
    // It was stopped and not left running: a program that is still running cannot be taken away.
    fs::remove_file(m.gate()).expect("the Gate was stopped");
}
