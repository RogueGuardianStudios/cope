//! A Runner that cannot be started is told apart with its cause (spec 07, A2, the Dispatcher's part). Where the
//! Claude program cannot be launched for a Runner, or ends before its session has begun, the session ends on the
//! words 'could not start' with the cause in plain words, and the record keeps both. A Runner started outside a
//! step gets the same in the reply the Orc is given for it. A session ended for listing the wrong tools stays what
//! it is today.

mod common;
use common::world::*;
use serde_json::{json, Value};

/// One call of the Orc's, as the Orc makes it, and what it is told: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

/// A reader started by the Orc outside any step, on a script for the stand-in, and the Orc's wait for it.
fn started_and_waited_for(w: &World, steps: Value) -> (String, Value) {
    let (started, refused) = orc(w, "start_runner", json!({ "role": "reader", "question": format!("Follow this. <<<standin {steps} standin>>>") }));
    assert!(!refused, "the Runner was asked for and the asking was taken: {started}");
    let id = started["session"].as_str().unwrap().to_string();
    let (waited, refused) = orc(w, "wait_for", json!({ "session": id }));
    assert!(!refused, "{waited}");
    (id, waited)
}

/// A world whose host program is the file given.
fn world_hosted_by(name: &str, host: &std::path::Path) -> World {
    world_with(name, json!({ "host": { "program": host } }))
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_host_program_that_is_not_a_program_ends_the_session_on_could_not_start_with_which_program_and_what_windows_said() {
    let folder = std::env::temp_dir().join(format!("cope-could-not-start-file-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    // A file that is there and is not a program: words, under a name that Windows would run.
    let host = folder.join("claude.exe");
    std::fs::write(&host, "these are words and not a program\n").unwrap();
    let w = world_hosted_by("not-a-program", &host);

    let (_, waited) = started_and_waited_for(&w, json!([{ "exit": 0 }]));
    let cause = waited["cause"].as_str().unwrap_or_else(|| panic!("the reply says how it ended: {waited}"));
    // The words, first, so they are read before anything else.
    assert!(cause.starts_with("could not start"), "{cause}");
    assert_eq!(waited["ending"], "could not start", "{waited}");
    // Which program: the file the settings name.
    let program = host.to_string_lossy().to_string();
    assert!(cause.contains(&program), "the cause names the program: {cause}");
    assert_eq!(waited["could_not_start"]["program"], json!(program), "{waited}");
    // What Windows said: that the file is not a program it can run. Windows has two numbers for that, 193 and 216,
    // and gives the second for this file.
    let said = waited["could_not_start"]["windows_said"].as_str().unwrap_or_else(|| panic!("{waited}"));
    assert!(said.contains("(os error 216)") || said.contains("(os error 193)"), "{said}");
    assert!(cause.contains(said), "the cause holds what Windows said: {cause}");
    let _ = std::fs::remove_dir_all(&folder);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn the_record_keeps_the_words_and_the_cause_of_a_runner_that_could_not_start() {
    let folder = std::env::temp_dir().join(format!("cope-could-not-start-record-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let host = folder.join("claude.exe");
    std::fs::write(&host, "these are words and not a program\n").unwrap();
    let w = world_hosted_by("not-a-program-record", &host);
    let (id, _) = started_and_waited_for(&w, json!([{ "exit": 0 }]));
    let program = host.to_string_lossy().to_string();

    // What the Orc reads of the Runner's record.
    let (record, refused) = orc(&w, "runner_record", json!({ "session": id }));
    assert!(!refused, "{record}");
    let end = &record["end"];
    assert_eq!(end["ending"], "could not start", "{record}");
    assert!(end["cause"].as_str().unwrap().starts_with("could not start"), "{end}");
    assert!(end["cause"].as_str().unwrap().contains(&program), "{end}");
    assert_eq!(end["could_not_start"]["program"], json!(program), "{end}");
    let said = end["could_not_start"]["windows_said"].as_str().unwrap_or_else(|| panic!("{end}"));
    assert!(said.contains("(os error 216)") || said.contains("(os error 193)"), "{said}");
    // And the log itself, entry by entry.
    let ends = w.kept(&id, cope_gate::names::kinds::END);
    assert_eq!(ends.len(), 1);
    assert_eq!(ends[0], *end);
    let _ = std::fs::remove_dir_all(&folder);
}

/// A host program that is a program and ends before its session has begun: the stand-in for any program, put under
/// the host's name, told to print a line on its error output and end with code 5.
fn host_that_ends_at_once(folder: &std::path::Path) -> std::path::PathBuf {
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder).unwrap();
    let host = folder.join(format!("claude{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(env!("CARGO_BIN_EXE_standin-program"), &host).unwrap();
    let answers = json!([{ "begin": ["-p"], "answers": [{ "stdout": "", "stderr": "made-up words: nobody is signed in\n", "code": 5 }] }]);
    std::fs::write(folder.join("claude.answers"), answers.to_string()).unwrap();
    host
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_host_program_that_ends_before_its_session_has_begun_ends_the_session_on_could_not_start_with_how_it_ended() {
    let folder = std::env::temp_dir().join(format!("cope-could-not-start-early-{}", std::process::id()));
    let host = host_that_ends_at_once(&folder);
    let w = world_hosted_by("ends-at-once", &host);
    let (id, waited) = started_and_waited_for(&w, json!([{ "exit": 0 }]));
    let program = host.to_string_lossy().to_string();

    // The reply the Orc is given.
    let cause = waited["cause"].as_str().unwrap();
    assert!(cause.starts_with("could not start"), "{cause}");
    assert!(cause.contains(&program), "{cause}");
    assert!(cause.contains("ended before its session began"), "{cause}");
    assert!(cause.contains("exit code 5"), "{cause}");
    assert!(cause.contains("made-up words: nobody is signed in"), "what it printed is in the cause: {cause}");
    assert_eq!(waited["ending"], "could not start", "{waited}");
    assert_eq!(waited["could_not_start"]["program"], json!(program), "{waited}");
    assert_eq!(waited["could_not_start"]["windows_said"], "it ended with exit code 5", "{waited}");
    assert_eq!(waited["could_not_start"]["error_output"], "made-up words: nobody is signed in", "{waited}");
    // The record keeps both.
    let ends = w.kept(&id, cope_gate::names::kinds::END);
    assert_eq!(ends.len(), 1);
    assert_eq!(ends[0]["cause"], json!(cause));
    assert_eq!(ends[0]["ending"], "could not start");
    assert_eq!(ends[0]["could_not_start"], waited["could_not_start"]);
    let _ = std::fs::remove_dir_all(&folder);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_session_ended_for_listing_the_wrong_tools_stays_what_it_is_today_and_is_not_one_that_could_not_start() {
    let w = world("wrong-tools-not-could-not-start");
    let (id, waited) = started_and_waited_for(&w, json!([{ "list_tools_as": ["mcp__gate__read", "Bash"] }, { "exit": 0 }]));
    // Today's words, as they were before this ticket.
    assert_eq!(waited["cause"], json!("it did not list exactly the tools it was offered: it listed [\"Bash\", \"mcp__gate__read\"]"), "{waited}");
    assert!(waited.get("ending").is_none() && waited.get("could_not_start").is_none(), "{waited}");
    let ends = w.kept(&id, cope_gate::names::kinds::END);
    assert_eq!(ends.len(), 1);
    assert!(ends[0].get("ending").is_none() && ends[0].get("could_not_start").is_none(), "{}", ends[0]);

    // Nor is one that began and handed in its report.
    let (id, waited) = started_and_waited_for(&w, json!([report(json!({ "outcome": "found" })), { "exit": 0 }]));
    assert_eq!(waited["cause"], "the report was accepted", "{waited}");
    assert!(waited.get("ending").is_none(), "{waited}");
    assert!(w.kept(&id, cope_gate::names::kinds::END)[0].get("ending").is_none());
}
