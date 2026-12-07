//! The Gate switches on only the tools of the Claude program a role's card names (spec 07, B2, its automatic part),
//! and only while the project's setting for reaching the Internet is on. A Runner given such a tool is started with a
//! memory that holds its role's card and nothing read from the project (B3, the Orc's decision 50). With the stand-in
//! agent host, which keeps what it was started with and lists what it is told to, and the test PlayBook's cards.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The Gate's own tools as a session of a role asking for the report tool alone lists them.
const GATES: &str = "mcp__gate__report";

/// Each test card, with the tools of the Claude program it names, as the program writes them.
fn cards() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![("far-reader", vec!["WebSearch", "WebFetch"]), ("searcher", vec!["WebSearch"]), ("page-reader", vec!["WebFetch"]), ("reporter", vec![])]
}

fn on() -> Value {
    json!({ names::INTERNET: true })
}

/// A folder of this test's own for what the stand-in keeps.
fn kept_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cope-research-start-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn kept(at: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(at).unwrap_or_else(|e| panic!("nothing kept at {}: {e}", at.display()))).unwrap()
}

/// The word that follows a flag on the start line.
fn after(kept: &Value, flag: &str) -> String {
    let words: Vec<&str> = kept["start_line"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    let at = words.iter().position(|w| *w == flag).unwrap_or_else(|| panic!("no {flag} on the line: {words:?}"));
    words[at + 1].to_string()
}

/// A report in the shape the role asks for.
fn done(role: &str) -> Value {
    if role == "far-reader" || role == "near-reader" {
        report(json!({ "outcome": "done", "answer": "a", "facts": [], "not_found": [], "second_hand": "all of it is at second hand" }))
    } else {
        report(json!({ "outcome": "done" }))
    }
}

/// Start a role given a tool of the Claude program as it may be started (spec 07, B6): as the first slot of the test
/// PlayBook's pattern in which a reader with no tool but the report tool is given its report, with that slot's role
/// written for it through the project's own layer. Returns the step.
fn screened(w: &World, role: &str, steps: Value) -> String {
    {
        let book = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test");
        let card = std::fs::read_to_string(book.join("patterns").join("sifted.md")).unwrap().replace("\"role\": \"far-reader\"", &format!("\"role\": \"{role}\""));
        let layer = cope_gate::playbook::project_layer(&w.project, "test").join("patterns");
        std::fs::create_dir_all(&layer).unwrap();
        std::fs::write(layer.join("sifted.md"), card).unwrap();
    }
    let script = |steps: Value| format!("<<<standin {steps} standin>>>");
    let notes = json!({ "far": script(steps), "sifter": script(json!([report(json!({ "outcome": "done", "report": {}, "taken_out": [] }))])) });
    cope_gate::engine::start(&w.shared, "sifted", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string()
}

/// The same, not waited for. Returns the role's session.
fn start_screened(w: &World, role: &str, steps: Value) -> String {
    let step = screened(w, role, steps);
    let far = lock(&w.shared).runs[&step].sessions.get("far").cloned().unwrap_or_else(|| panic!("{role} was not started"));
    far
}

/// Run a role and wait for it to end, as it may be run: alone for a role given no tool of the Claude program, and
/// through the screened pattern for one given such a tool, which is waited for to its end. Returns the role's session
/// and the cause of its end.
fn run(w: &World, role: &str, steps: Value) -> (String, String) {
    if cards().iter().any(|(r, t)| *r == role && !t.is_empty()) {
        let step = screened(w, role, steps);
        let ended = cope_gate::engine::wait(&w.shared, &step).unwrap();
        let id = ended["sessions"]["far"].as_str().unwrap_or_else(|| panic!("{role} was not started: {ended}")).to_string();
        let cause = lock(&w.shared).session(&id).unwrap().cause.clone().unwrap_or_default();
        (id, cause)
    } else {
        w.run(role, None, None, steps)
    }
}

/// Whether a session's cause is the Gate ending it for the tools it listed.
fn ended_for_its_tools(cause: &str) -> bool {
    cause.contains("did not list exactly the tools it was offered")
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn the_start_line_switches_on_exactly_the_tools_a_card_names_and_allows_exactly_those() {
    let w = world_with("research-line", on());
    let dir = kept_dir("line");
    for (role, tools) in cards() {
        let at = dir.join(format!("{role}.json"));
        let (_, cause) = run(&w, role, json!([{ "keep_start_in": at }, done(role)]));
        assert_eq!(cause, "the report was accepted", "{role}");
        let k = kept(&at);
        // The tools flag names exactly the card's, as the program writes them; for a card naming none it is empty,
        // so every tool of the program is off, as before.
        assert_eq!(after(&k, "--tools"), tools.join(","), "{role}");
        // The allow rule names the Gate's tools and exactly the card's.
        let allowed = if tools.is_empty() { "mcp__gate".to_string() } else { format!("mcp__gate {}", tools.join(" ")) };
        assert_eq!(after(&k, "--allowedTools"), allowed, "{role}");
    }
    // The record card's line, word for word, for the card naming both.
    let k = kept(&dir.join("far-reader.json"));
    assert_eq!((after(&k, "--tools"), after(&k, "--allowedTools")), ("WebSearch,WebFetch".to_string(), "mcp__gate WebSearch WebFetch".to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_session_listing_exactly_the_cards_tools_beside_the_gates_is_let_through_and_one_more_or_one_fewer_is_ended() {
    let w = world_with("research-listed", on());
    for (role, tools) in cards() {
        // Exactly those: the stand-in lists what it was started with, as the program does.
        let (_, cause) = run(&w, role, json!([done(role)]));
        assert_eq!(cause, "the report was accepted", "{role}, listing exactly its tools");

        // Exactly those, written out by hand as the program writes them, in the program's own order.
        let mut exact: Vec<&str> = tools.clone();
        exact.push(GATES);
        let (_, cause) = run(&w, role, json!([{ "list_tools_as": exact }, done(role)]));
        assert_eq!(cause, "the report was accepted", "{role}, listing {exact:?}");

        // One more: a tool of the program's the card did not name.
        for extra in ["Bash", "WebSearch", "WebFetch"].into_iter().filter(|t| !tools.contains(t)) {
            let mut more = exact.clone();
            more.push(extra);
            let (id, cause) = run(&w, role, json!([{ "list_tools_as": more }, { "sleep_ms": 300 }, done(role)]));
            assert!(ended_for_its_tools(&cause), "{role} listing {more:?}: {cause}");
            assert!(cause.contains(extra), "the cause names what it listed: {cause}");
            assert!(w.kept(&id, kinds::REPORT).is_empty(), "no report was taken");
        }

        // One fewer: each name it was offered, left out in turn.
        for left_out in exact.clone() {
            let fewer: Vec<&str> = exact.iter().copied().filter(|t| *t != left_out).collect();
            let (id, cause) = run(&w, role, json!([{ "list_tools_as": fewer }, { "sleep_ms": 300 }, done(role)]));
            assert!(ended_for_its_tools(&cause), "{role} listing {fewer:?}: {cause}");
            assert!(w.kept(&id, kinds::REPORT).is_empty(), "no report was taken");
        }
    }
}

/// One call of the Orc's, as the Orc makes it: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

/// Nothing was started for a role: no task handed over, no session, and the stand-in never ran.
fn nothing_started(w: &World, role: &str, at: &Path) {
    assert!(w.entries().iter().all(|e| !(e["kind"] == kinds::TASK && e["body"]["role"]["name"] == role)), "no task was handed to {role}");
    assert!(lock(&w.shared).sessions.values().all(|s| s.role != role), "no session of {role}");
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(!at.exists(), "the stand-in was never started for {role}");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn with_the_setting_off_or_absent_no_runner_given_a_tool_of_the_program_is_started_and_the_reply_says_so() {
    let dir = kept_dir("off");
    for (name, settings) in [("research-absent", json!({})), ("research-off", json!({ names::INTERNET: false }))] {
        let w = world_with(name, settings);
        assert!(lock(&w.shared).settings.get(names::INTERNET) != Some(&json!(true)));
        for (role, tools) in cards().into_iter().filter(|(_, t)| !t.is_empty()) {
            let at = dir.join(format!("{name}-{role}.json"));
            let said = w.try_start(role, None, None, json!([{ "keep_start_in": at }, done(role)])).unwrap_err();
            assert!(said.contains(names::INTERNET), "the reply names the setting: {said}");
            assert!(said.contains("off"), "the reply says it is off: {said}");
            assert!(said.contains(tools[0]), "the reply names the tool asked for: {said}");
            nothing_started(&w, role, &at);
        }
        // A role naming no such tool is started as before.
        let (_, cause) = w.run("reporter", None, None, json!([done("reporter")]));
        assert_eq!(cause, "the report was accepted");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn the_setting_written_through_the_orcs_act_lets_the_same_start_go_ahead_with_no_restart() {
    let w = world("research-written");
    // The settings file holds what the Gate holds, as a project that is set up has.
    let held = lock(&w.shared).settings.clone();
    std::fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    let dir = kept_dir("written");
    let before = dir.join("before.json");
    let steps = |at: &Path| json!([{ "keep_start_in": at }, done("far-reader")]);
    let said = w.try_start("far-reader", None, None, steps(&before)).unwrap_err();
    assert!(said.contains(names::INTERNET), "{said}");
    nothing_started(&w, "far-reader", &before);

    let (reply, refused) = orc(&w, "write_setting", json!({ "setting": names::INTERNET, "value": true, "users_words": "yes, it may read the Internet" }));
    assert!(!refused, "{reply}");
    // The same Gate, the same start.
    let after_it = dir.join("after.json");
    let (_, cause) = run(&w, "far-reader", steps(&after_it));
    assert_eq!(cause, "the report was accepted");
    assert_eq!(after(&kept(&after_it), "--tools"), "WebSearch,WebFetch");
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: guidance:memory-file
#[test]
fn a_runner_given_a_tool_of_the_program_is_started_with_its_roles_card_and_no_workbook_part() {
    // A project that stands on the C++ WorkBook, so a Runner with no ticket is given a part of it.
    let books = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("workbooks");
    let mut settings = on();
    settings["guidance"] = json!([books]);
    let w = world_with("research-memory", settings);
    std::fs::write(w.project.join("src").join("engine.cpp"), "// c++\n").unwrap();
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "c++"]).unwrap();
    let dir = kept_dir("memory");
    let book = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test");
    let mut files = Vec::new();
    for role in ["near-reader", "far-reader"] {
        let at = dir.join(format!("{role}.json"));
        let (_, cause) = run(&w, role, json!([{ "keep_start_in": at }, done(role)]));
        assert_eq!(cause, "the report was accepted", "{role}");
        let held = kept(&at)["instructions_text"].as_str().unwrap().to_string();
        let card = cope_gate::playbook::load(&book, role).unwrap();
        assert!(held.starts_with(card.guidance.trim_end()), "{role}: the role's card on top");
        assert!(held.contains("# Your memory"), "{role}");
        files.push(held);
    }
    // The same role without such a tool is given the WorkBook's part.
    assert!(files[0].contains("# From the cpp WorkBook"), "the near-reader has a WorkBook part: {}", files[0]);
    // The one with such a tool has none, and nothing read from the project.
    assert!(!files[1].contains("# From the "), "the far-reader has a WorkBook part: {}", files[1]);
    assert!(!files[1].contains("# Guidance there is"), "{}", files[1]);
    assert!(!files[1].contains("engine.cpp"), "{}", files[1]);
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: dispatcher:starts-the-playbooks-runners, profile:where-it-writes
#[test]
fn a_card_naming_any_other_tool_of_the_program_is_refused_at_start_and_no_start_line_carries_it() {
    let w = world_with("research-stray-tool", on());
    let dir = kept_dir("stray-tool");
    let at = dir.join("stray-tool.json");
    let said = w.try_start("stray-tool", None, None, json!([{ "keep_start_in": at }, done("stray-tool")])).unwrap_err();
    assert!(said.contains("the role stray-tool is not started"), "{said}");
    assert!(said.contains("Bash"), "the reply names the tool: {said}");
    assert!(said.contains("WebSearch") && said.contains("WebFetch"), "the reply says which may be asked for: {said}");
    nothing_started(&w, "stray-tool", &at);
    // The program's file and command tools are refused the same way, each by its name.
    let card = cope_gate::playbook::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"), "stray-tool").unwrap();
    for other in ["Read", "Edit", "Write", "Bash", "Glob", "Grep", "Agent", "webfetch"] {
        let mut asks = card.clone();
        asks.program_tools = vec![other.to_string()];
        let (_, why) = cope_gate::playbook::refused(&asks).unwrap_or_else(|| panic!("{other} was let through"));
        assert!(why.contains(other), "{other}: {why}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: profile:where-it-writes
#[test]
fn a_card_with_a_tool_of_the_program_that_needs_a_ticket_writes_or_works_in_another_slots_worktree_is_refused_at_start() {
    let w = world_with("research-shut-in", on());
    let dir = kept_dir("shut-in");
    let ticket = w.ticket(HOST, &["version"]);
    let builder = w.start("builder", Some(&ticket), None, json!([done("builder")]));
    w.ended(&builder);
    for (role, ticket, of, asked) in [("ticket-reader", Some(ticket.as_str()), None, "a ticket"), ("far-writer", None, None, "to write"), ("shared-reader", None, Some(builder.as_str()), "another")] {
        let at = dir.join(format!("{role}.json"));
        let said = w.try_start(role, ticket, of, json!([{ "keep_start_in": at }, done(role)])).unwrap_err();
        assert!(said.contains("refused under R6"), "{role}: {said}");
        assert!(said.contains(&format!("the role {role} is not started")), "{role}: {said}");
        assert!(said.contains("WebFetch") && said.contains(asked), "{role}: the reply names the two things it asked for: {said}");
        nothing_started(&w, role, &at);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: starting-state:resumed-session
#[test]
fn a_resume_of_a_session_with_a_tool_of_the_program_is_refused_while_the_setting_is_off() {
    let w = world_with("research-resume-off", on());
    let held = lock(&w.shared).settings.clone();
    std::fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    let dir = kept_dir("resume-off");
    let again = dir.join("again.json");
    let (id, cause) = run(&w, "far-reader", json!([{ "on_resume": [{ "keep_start_in": again }, done("far-reader")] }, done("far-reader")]));
    assert_eq!(cause, "the report was accepted");
    let (reply, refused) = orc(&w, "write_setting", json!({ "setting": names::INTERNET, "value": false, "users_words": "no more of the Internet" }));
    assert!(!refused, "{reply}");
    let tasks_before = w.entries().iter().filter(|e| e["kind"] == kinds::TASK).count();
    let said = cope_gate::dispatch::resume_session(&w.shared, &id, "Carry on.").unwrap_err();
    assert!(said.contains(names::INTERNET) && said.contains("off"), "the same reply as a fresh start: {said}");
    assert!(said.contains("WebSearch"), "{said}");
    assert_eq!(w.entries().iter().filter(|e| e["kind"] == kinds::TASK).count(), tasks_before, "no task was handed over");
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(!again.exists(), "the stand-in was not started again");
    // With the setting on again, the same resume goes ahead with the same tools.
    let (reply, refused) = orc(&w, "write_setting", json!({ "setting": names::INTERNET, "value": true, "users_words": "yes again" }));
    assert!(!refused, "{reply}");
    let later = cope_gate::dispatch::resume_session(&w.shared, &id, "Carry on.").unwrap();
    assert_eq!(w.ended(later["session"].as_str().unwrap()), "the report was accepted");
    assert_eq!(after(&kept(&again), "--tools"), "WebSearch,WebFetch");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A world with the setting on, whose settings file holds what its Gate holds, so the Orc's act can write it.
fn on_and_kept(name: &str) -> World {
    let w = world_with(name, on());
    let held = lock(&w.shared).settings.clone();
    std::fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    w
}

/// Wait until the host has said the session began, so it is running when the test goes on.
fn begun(w: &World, id: &str) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !lock(&w.shared).sessions.values().any(|s| s.id == id && s.host_session.is_some()) {
        assert!(std::time::Instant::now() < until, "{id} never began");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// The names in the reply's list of sessions stopped.
fn stopped_in(reply: &Value) -> Vec<String> {
    reply["stopped"].as_array().unwrap_or_else(|| panic!("the reply has no list of sessions stopped: {reply}")).iter().map(|s| s.as_str().unwrap().to_string()).collect()
}

// shows: dispatcher:starts-the-playbooks-runners, dispatcher:ends-a-runner
#[test]
fn a_runner_given_a_tool_of_the_program_that_is_running_when_the_setting_is_written_off_is_stopped_and_the_reply_names_it() {
    let w = on_and_kept("research-turned-off");
    // A web-reading Runner kept busy, and beside it one given no tool of the program, busy as long.
    let far = start_screened(&w, "far-reader", json!([{ "sleep_ms": 2500 }, done("far-reader")]));
    let plain = w.start("reporter", None, None, json!([{ "sleep_ms": 2500 }, done("reporter")]));
    begun(&w, &far);
    begun(&w, &plain);
    let (reply, refused) = orc(&w, "write_setting", json!({ "setting": names::INTERNET, "value": false, "users_words": "no more of the Internet" }));
    assert!(!refused, "{reply}");
    // The reply says which sessions were stopped: the web-reading one, and not the other.
    assert_eq!(stopped_in(&reply), vec![far.clone()], "{reply}");
    // It is stopped at once, long before it would have handed its report in, and the cause says why in plain words.
    let at = std::time::Instant::now();
    let cause = w.ended(&far);
    assert!(at.elapsed() < std::time::Duration::from_millis(2000), "it was stopped at once: {:?}", at.elapsed());
    assert!(cause.contains("Internet") && cause.contains("turned off"), "{cause}");
    assert!(w.kept(&far, kinds::REPORT).is_empty(), "no report was taken from it");
    // The other works on and hands its report in.
    assert_eq!(w.ended(&plain), "the report was accepted");
    // Writing it on, or writing another setting, stops nothing.
    let (reply, refused) = orc(&w, "write_setting", json!({ "setting": names::INTERNET, "value": true, "users_words": "yes again" }));
    assert!(!refused, "{reply}");
    let busy = start_screened(&w, "far-reader", json!([{ "sleep_ms": 1500 }, done("far-reader")]));
    begun(&w, &busy);
    let (reply, _) = orc(&w, "write_setting", json!({ "setting": names::INTERNET, "value": true, "users_words": "still yes" }));
    assert!(stopped_in(&reply).is_empty(), "{reply}");
    let (reply, _) = orc(&w, "write_setting", json!({ "setting": names::COMMAND_LIMIT, "value": 60, "users_words": "a minute" }));
    assert!(reply.get("stopped").is_none_or(|s| s == &json!([])), "{reply}");
    assert_eq!(w.ended(&busy), "the report was accepted", "it was left to work");
}

/// Tickets kept in memory, which write the Internet setting off through the Orc's act the first time a ticket is
/// looked up. A start looks its ticket up after it has taken its copy of the settings and before it adds its
/// session, with the Gate not held, so this puts the write in that gap on purpose.
struct TurnsOffOnLookup {
    inner: std::sync::Arc<cope_gate::tracker::InMemory>,
    shared: cope_gate::gate::Shared,
    written: std::sync::Mutex<Option<Value>>,
}

impl cope_gate::tracker::Tickets for TurnsOffOnLookup {
    fn get(&self, name: &str) -> Result<Value, String> {
        let mut written = self.written.lock().unwrap();
        if written.is_none() {
            *written = Some(cope_gate::settings::write(&self.shared, names::INTERNET, &json!(false), Some("turn the Internet off")).unwrap());
        }
        self.inner.get(name)
    }
    fn list(&self) -> Result<Vec<Value>, String> { self.inner.list() }
    fn create(&self, title: &str, delivers: &str, cope: &Value) -> Result<String, String> { self.inner.create(title, delivers, cope) }
    fn blocks(&self, name: &str, on: &str) -> Result<(), String> { self.inner.blocks(name, on) }
    fn set(&self, name: &str, cope: &Value) -> Result<(), String> { self.inner.set(name, cope) }
    fn approve(&self, names: &[String]) -> Result<(), String> { self.inner.approve(names) }
    fn claim(&self, name: &str) -> Result<(), String> { self.inner.claim(name) }
    fn put_down(&self, name: &str) -> Result<(), String> { self.inner.put_down(name) }
    fn close(&self, name: &str, why: &str) -> Result<(), String> { self.inner.close(name, why) }
    fn close_decision(&self, id: &str, answer: &str) -> Result<(), String> { self.inner.close_decision(id, answer) }
    fn write_decision(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String]) -> Result<String, String> { self.inner.write_decision(name, question, kind, cards, waits_on) }
    fn decisions(&self) -> Result<Vec<Value>, String> { self.inner.decisions() }
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_start_under_way_when_the_setting_is_written_off_is_refused_before_its_session_is_added() {
    let w = on_and_kept("research-off-mid-start");
    let ticket = w.ticket(HOST, &["version"]);
    let store = std::sync::Arc::new(TurnsOffOnLookup { inner: w.store.clone(), shared: w.shared.clone(), written: std::sync::Mutex::new(None) });
    lock(&w.shared).tickets = store.clone();
    let dir = kept_dir("off-mid-start");
    let at = dir.join("far-reader.json");
    // The start takes its copy of the settings with the setting on; the lookup of its ticket writes it off.
    let said = w.try_start("far-reader", Some(&ticket), None, json!([{ "keep_start_in": at }, done("far-reader")])).unwrap_err();
    let written = store.written.lock().unwrap().clone().expect("the setting was written while the start was under way");
    assert_eq!(written["written"]["new"], false);
    assert!(stopped_in(&written).is_empty(), "there was no session yet for the act to stop: {written}");
    // Refused with the same reply as a fresh start while it is off, and nothing follows.
    assert!(said.contains(names::INTERNET) && said.contains("off") && said.contains("WebSearch"), "{said}");
    assert!(said.contains("the role far-reader is not started"), "{said}");
    nothing_started(&w, "far-reader", &at);
    let seat = w.project.join(".cope").join("seat");
    assert!(!std::fs::read_dir(&seat).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().starts_with("MEMORY_far-reader")), "no memory file is left for a session that was never added");
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: dispatcher:starts-the-playbooks-runners, dispatcher:ends-a-runner
#[test]
fn a_session_that_uses_a_web_tool_while_the_setting_is_not_on_is_ended_on_that_use() {
    let w = world_with("research-backstop", on());
    // With the setting on, a use of each web tool is let be, and the report is taken.
    for tool in ["WebSearch", "WebFetch"] {
        let (_, cause) = run(&w, "far-reader", json!([{ "use_program_tool": tool }, done("far-reader")]));
        assert_eq!(cause, "the report was accepted", "{tool}");
    }
    for (tool, off) in [("WebSearch", json!(false)), ("WebFetch", Value::Null)] {
        lock(&w.shared).settings[names::INTERNET] = json!(true);
        let id = start_screened(&w, "far-reader", json!([{ "sleep_ms": 600 }, { "use_program_tool": tool }, { "sleep_ms": 2500 }, done("far-reader")]));
        begun(&w, &id);
        // Turned off by other means than the Orc's act, so nothing stops the session before it uses the tool.
        lock(&w.shared).settings[names::INTERNET] = off;
        let at = std::time::Instant::now();
        let cause = w.ended(&id);
        assert!(at.elapsed() < std::time::Duration::from_millis(2500), "{tool}: it was ended on the use, not at the end: {:?}", at.elapsed());
        assert!(cause.contains(tool) && cause.contains(names::INTERNET), "{tool}: {cause}");
        assert!(w.kept(&id, kinds::REPORT).is_empty(), "{tool}: no report was taken");
    }
}

