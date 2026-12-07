//! The stand-in agent host, started by itself with a made-up Gate behind it: the two forms of start it takes, what
//! it keeps of how it was started, and where it finds its script.
//!
//! The new form is the one the Claude program was seen to take: `-p` with no task after it, the task on standard
//! input, and the instructions named as a file after `--system-prompt-file`. The present form has the task after
//! `-p`.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const HOST: &str = env!("CARGO_BIN_EXE_standin-host");

/// A made-up Gate: it answers every message, offers two tools, and keeps each tool call it was sent.
struct MadeUpGate {
    config: String,
    calls: Arc<Mutex<Vec<Value>>>,
}

impl MadeUpGate {
    /// The tool calls it was sent, in order, each as {"name", "arguments"}.
    fn calls(&self) -> Vec<Value> {
        self.calls.lock().unwrap().clone()
    }
}

fn made_up_gate() -> MadeUpGate {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let kept = calls.clone();
    std::thread::spawn(move || {
        for s in listener.incoming() {
            let Ok(mut s) = s else { continue };
            let mut head = Vec::new();
            let mut b = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                if s.read(&mut b).unwrap_or(0) == 0 {
                    break;
                }
                head.push(b[0]);
            }
            let head = String::from_utf8_lossy(&head).to_string();
            let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse::<usize>().ok())).unwrap_or(0);
            let mut body = vec![0u8; len];
            if s.read_exact(&mut body).is_err() {
                continue;
            }
            let asked: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            let result = match asked["method"].as_str() {
                Some("tools/list") => json!({ "tools": [{ "name": "read" }, { "name": "report" }] }),
                Some("tools/call") => {
                    kept.lock().unwrap().push(asked["params"].clone());
                    json!({ "content": [{ "type": "text", "text": "{\"heard\":true}" }] })
                }
                _ => json!({}),
            };
            let reply = json!({ "jsonrpc": "2.0", "id": asked["id"], "result": result }).to_string();
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{reply}", reply.len());
        }
    });
    let config = json!({ "mcpServers": { "gate": { "type": "http", "url": format!("http://127.0.0.1:{port}/mcp"), "headers": { "Authorization": "Bearer made-up" } } } }).to_string();
    MadeUpGate { config, calls }
}

/// A folder of this test's own under the temp folder, emptied.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cope-test-standin-host-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The start line of the new form, as the Claude program was seen to take it: no task after `-p`. `more` goes on
/// its end.
fn new_start(config: &str, more: &[&str]) -> Vec<String> {
    let mut line: Vec<String> = ["-p", "--tools", "", "--mcp-config", config, "--strict-mcp-config", "--setting-sources", "", "--disable-slash-commands"].iter().map(|a| a.to_string()).collect();
    line.extend(["--allowedTools", "mcp__gate", "--permission-prompts", "none", "--model", "made-up-model", "--effort", "low"].iter().map(|a| a.to_string()));
    line.extend(["--output-format", "stream-json", "--verbose"].iter().map(|a| a.to_string()));
    line.extend(more.iter().map(|a| a.to_string()));
    line
}

/// Start the stand-in with this start line and this on its input, wait for it to end, and return its ending code
/// and the lines it printed.
fn run(line: &[String], input: &str) -> (Option<i32>, Vec<Value>) {
    let mut child = Command::new(HOST).args(line).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let text = input.to_string();
    let feeding = std::thread::spawn(move || {
        let _ = stdin.write_all(text.as_bytes());
    });
    let out = child.wait_with_output().unwrap();
    let _ = feeding.join();
    let lines = String::from_utf8_lossy(&out.stdout).lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    (out.status.code(), lines)
}

/// The session's name, from the first line the stand-in printed.
fn session_of(lines: &[Value]) -> String {
    lines.iter().find(|l| l["subtype"] == "init").and_then(|l| l["session_id"].as_str()).expect("the stand-in named its session").to_string()
}

fn forget(session: &str) {
    let _ = std::fs::remove_file(std::env::temp_dir().join(format!("cope-standin-{session}.json")));
}

#[test]
fn started_the_new_way_it_follows_the_script_in_the_task_that_came_on_its_input() {
    let gate = made_up_gate();
    let dir = folder("new-form");
    let instructions = dir.join("instructions.md");
    std::fs::write(&instructions, "You are a made-up role.").unwrap();
    let task = "Do this.\n<<<standin [{\"call\": \"read\", \"args\": {\"path\": \"from-the-input.txt\"}}, {\"report\": {\"outcome\": \"done\"}}] standin>>>\n";
    let (code, lines) = run(&new_start(&gate.config, &["--system-prompt-file", instructions.to_str().unwrap()]), task);
    assert_eq!(code, Some(0));
    assert_eq!(gate.calls(), vec![json!({ "name": "read", "arguments": { "path": "from-the-input.txt" } }), json!({ "name": "report", "arguments": { "report": { "outcome": "done" } } })]);
    let init = lines.iter().find(|l| l["subtype"] == "init").unwrap();
    assert_eq!(init["tools"], json!(["mcp__gate__read", "mcp__gate__report"]));
    assert_eq!(init["resumed"], false);
    assert_eq!(lines.last().unwrap()["type"], "result");
    assert_eq!(lines.last().unwrap()["num_turns"], 2);
    forget(&session_of(&lines));
}

/// What the stand-in kept in the place the script named.
fn kept(place: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(place).expect("the stand-in kept its start in the place named")).unwrap()
}

/// A script of one step that names the place, and a report.
fn script_keeping_in(place: &std::path::Path) -> String {
    format!("<<<standin {} standin>>>", json!([{ "keep_start_in": place.to_str().unwrap() }, { "report": { "outcome": "done" } }]))
}

#[test]
fn it_keeps_its_start_line_word_for_word_and_the_length_of_its_input_in_the_place_the_script_names() {
    let gate = made_up_gate();
    let dir = folder("keeps-line");
    let place = dir.join("kept start.json");
    let script = script_keeping_in(&place);
    // 120,000 letters that each take two bytes, so a length counted in bytes would be 240,000 and more.
    let task = format!("{script}{}", "é".repeat(120_000));
    let line = new_start(&gate.config, &["--system-prompt-file", "made up\\instructions.md", "a word with  two spaces", ""]);
    let (code, lines) = run(&line, &task);
    assert_eq!(code, Some(0));
    let kept = kept(&place);
    assert_eq!(kept["start_line"], json!(line));
    assert_eq!(kept["input_length"], json!(script.len() + 120_000));
    // The long task was read whole: the script at its head was followed.
    assert_eq!(gate.calls(), vec![json!({ "name": "report", "arguments": { "report": { "outcome": "done" } } })]);
    forget(&session_of(&lines));
}

#[test]
fn it_keeps_the_file_it_was_pointed_at_and_whether_it_could_read_it() {
    let gate = made_up_gate();
    let dir = folder("keeps-file");
    let there = dir.join("instructions here.md");
    std::fs::write(&there, "You are a made-up role.").unwrap();
    let not_there = dir.join("no such file.md");
    let a_folder = dir.join("a folder");
    std::fs::create_dir_all(&a_folder).unwrap();

    for (name, file, could_read) in [("there", &there, true), ("not-there", &not_there, false), ("a-folder", &a_folder, false)] {
        let place = dir.join(format!("{name}.json"));
        let (code, lines) = run(&new_start(&gate.config, &["--system-prompt-file", file.to_str().unwrap()]), &script_keeping_in(&place));
        assert_eq!(code, Some(0), "{name}");
        let kept = kept(&place);
        assert_eq!(kept["instructions_file"], json!(file.to_str().unwrap()), "{name}");
        assert_eq!(kept["instructions_file_read"], json!(could_read), "{name}");
        forget(&session_of(&lines));
    }

    // Pointed at no file, it says so: no file, and nothing about reading one.
    let place = dir.join("none.json");
    let (code, lines) = run(&new_start(&gate.config, &[]), &script_keeping_in(&place));
    assert_eq!(code, Some(0));
    let kept = kept(&place);
    assert!(kept.as_object().unwrap().contains_key("instructions_file"), "{kept}");
    assert_eq!(kept["instructions_file"], Value::Null);
    assert_eq!(kept["instructions_file_read"], Value::Null);
    forget(&session_of(&lines));
}

#[test]
fn resumed_the_new_way_it_follows_the_script_in_the_task_that_came_on_its_input() {
    let gate = made_up_gate();
    let dir = folder("resume-script");
    let session = format!("made-up-session-a-{}", std::process::id());
    let place = dir.join("resumed.json");
    let task = format!("Go on.\n<<<standin {} standin>>>", json!([{ "keep_start_in": place.to_str().unwrap() }, { "call": "read", "args": { "path": "on-the-resume.txt" } }]));
    let line = new_start(&gate.config, &["--resume", &session]);
    let (code, lines) = run(&line, &task);
    assert_eq!(code, Some(0));
    assert_eq!(gate.calls(), vec![json!({ "name": "read", "arguments": { "path": "on-the-resume.txt" } })]);
    let init = lines.iter().find(|l| l["subtype"] == "init").unwrap();
    assert_eq!(init["resumed"], true);
    assert_eq!(init["session_id"], json!(session));
    let kept = kept(&place);
    assert_eq!(kept["start_line"], json!(line));
    assert_eq!(kept["input_length"], json!(task.len()));
    forget(&session);
}

#[test]
fn resumed_the_new_way_with_no_script_in_its_task_it_does_what_the_first_start_said_to_do_then() {
    let gate = made_up_gate();
    let dir = folder("resume-later");
    let instructions = dir.join("instructions.md");
    std::fs::write(&instructions, "You are a made-up role.").unwrap();
    let place = dir.join("resumed.json");
    let later = json!([{ "keep_start_in": place.to_str().unwrap() }, { "call": "read", "args": { "path": "said-at-the-first-start.txt" } }]);
    let first = format!("Build it.\n<<<standin {} standin>>>", json!([{ "on_resume": later }, { "report": { "outcome": "done" } }]));
    let (code, lines) = run(&new_start(&gate.config, &["--system-prompt-file", instructions.to_str().unwrap()]), &first);
    assert_eq!(code, Some(0));
    let session = session_of(&lines);
    assert_eq!(gate.calls().len(), 1, "the first start made its one call and none of the later ones");
    assert!(!place.exists(), "a step kept for a resume is not followed at the first start");

    // The resume: a task with no script in it, and the instructions file still named.
    let line = new_start(&gate.config, &["--system-prompt-file", instructions.to_str().unwrap(), "--resume", &session]);
    let (code, lines) = run(&line, "The checks failed. Fix it.");
    assert_eq!(code, Some(0));
    assert_eq!(session_of(&lines), session);
    assert_eq!(lines.iter().find(|l| l["subtype"] == "init").unwrap()["resumed"], true);
    assert_eq!(gate.calls()[1..], [json!({ "name": "read", "arguments": { "path": "said-at-the-first-start.txt" } })]);
    let kept = kept(&place);
    assert_eq!(kept["start_line"], json!(line));
    assert_eq!(kept["instructions_file"], json!(instructions.to_str().unwrap()));
    assert_eq!(kept["instructions_file_read"], true);
    assert_eq!(kept["input_length"], 26);
    forget(&session);
}

#[test]
fn steps_chosen_by_what_the_task_says_go_by_the_task_that_came_on_its_input_with_the_script_left_out() {
    let gate = made_up_gate();
    let choose = |word: &str| json!([{ "if_task_has": word, "then": [{ "call": "read", "args": { "path": "then.txt" } }], "else": [{ "call": "read", "args": { "path": "else.txt" } }] }]);
    // A word the task holds outside its script, and a word only the script holds.
    let (_, lines_a) = run(&new_start(&gate.config, &[]), &format!("<<<standin {} standin>>> and the task says heron.", choose("heron")));
    let (_, lines_b) = run(&new_start(&gate.config, &[]), &format!("<<<standin {} standin>>> and the task says heron.", choose("then.txt")));
    assert_eq!(gate.calls(), vec![json!({ "name": "read", "arguments": { "path": "then.txt" } }), json!({ "name": "read", "arguments": { "path": "else.txt" } })]);
    forget(&session_of(&lines_a));
    forget(&session_of(&lines_b));
}

/// The start line of the present form: the task is the word after `-p`.
fn present_start(task: &str, config: &str, more: &[&str]) -> Vec<String> {
    let mut line = new_start(config, more);
    line.insert(1, task.to_string());
    line
}

#[test]
fn started_the_present_way_with_the_task_after_p_it_still_follows_its_script_and_reads_no_input() {
    let gate = made_up_gate();
    let dir = folder("present-form");
    let place = dir.join("kept.json");
    let task = format!("Do this.\n<<<standin {} standin>>>", json!([{ "keep_start_in": place.to_str().unwrap() }, { "call": "read", "args": { "path": "from-the-line.txt" } }, { "report": { "outcome": "done" } }]));
    let line = present_start(&task, &gate.config, &["--system-prompt", "You are a made-up role."]);
    // What is on its input is not its task: a script there is not followed.
    let (code, lines) = run(&line, "<<<standin [{\"call\": \"read\", \"args\": {\"path\": \"from-the-input.txt\"}}] standin>>>");
    assert_eq!(code, Some(0));
    assert_eq!(gate.calls(), vec![json!({ "name": "read", "arguments": { "path": "from-the-line.txt" } }), json!({ "name": "report", "arguments": { "report": { "outcome": "done" } } })]);
    let init = &lines[0];
    assert_eq!((&init["type"], &init["subtype"], &init["resumed"]), (&json!("system"), &json!("init"), &json!(false)));
    assert_eq!(init["tools"], json!(["mcp__gate__read", "mcp__gate__report"]));
    assert_eq!(lines.iter().filter(|l| l["type"] == "assistant").map(|l| l["called"].clone()).collect::<Vec<_>>(), vec![json!("read"), json!("report")]);
    let last = lines.last().unwrap();
    assert_eq!((&last["type"], &last["subtype"], &last["num_turns"]), (&json!("result"), &json!("success"), &json!(2)));
    let kept = kept(&place);
    assert_eq!(kept["start_line"], json!(line));
    assert_eq!(kept["instructions_file"], Value::Null);
    assert_eq!(kept["input_length"], Value::Null);
    forget(&session_of(&lines));
}

#[test]
fn resumed_the_present_way_it_still_does_what_the_first_start_said_to_do_then() {
    let gate = made_up_gate();
    let first = format!("Build it.\n<<<standin {} standin>>>", json!([{ "on_resume": [{ "call": "read", "args": { "path": "later.txt" } }] }]));
    let (code, lines) = run(&present_start(&first, &gate.config, &[]), "");
    assert_eq!(code, Some(0));
    let session = session_of(&lines);
    assert_eq!(gate.calls(), Vec::<Value>::new());
    let (code, lines) = run(&present_start("The checks failed. Fix it.", &gate.config, &["--resume", &session]), "");
    assert_eq!(code, Some(0));
    assert_eq!(session_of(&lines), session);
    assert_eq!(gate.calls(), vec![json!({ "name": "read", "arguments": { "path": "later.txt" } })]);
    forget(&session);
}

#[test]
fn asked_its_version_or_started_with_no_p_or_no_configuration_it_answers_as_before() {
    let out = Command::new(HOST).arg("version").stdin(Stdio::null()).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&out.stdout).trim().is_empty());
    for line in [vec!["--mcp-config", "{}"], vec!["-p", "a task"], vec!["-p"]] {
        let out = Command::new(HOST).args(&line).stdin(Stdio::null()).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{line:?}");
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("usage: standin-host"), "{line:?}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), "", "{line:?}");
    }
    // A configuration that names no Gate ends it, in either form.
    for line in [vec!["-p", "a task", "--mcp-config", "{}"], vec!["-p", "--mcp-config", "{}"]] {
        let out = Command::new(HOST).args(&line).stdin(Stdio::null()).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{line:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("names no Gate to reach"), "{line:?}");
    }
}
