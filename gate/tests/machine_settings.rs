//! A6, its first check: the machine's settings are read afresh at each start of a command and of a Runner.
//!
//! The machine's stored settings are made up: a folder that the setting `machine_settings` names, holding the two
//! lists in the form Windows' own reg.exe prints them, one for the whole machine and one for the person. No test
//! here asks reg.exe for anything, and none reads the person's own settings.

mod common;

use common::machine::{machine, Machine};
use common::world::{report, world_with, World};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const ON_THE_LIST: &str = "COPE_MADE_UP_ON_THE_LIST";
const NOT_ON_IT: &str = "COPE_MADE_UP_NOT_ON_IT";
/// A setting the Gate has in its own environment, which the made-up machine holds with another value that does not
/// change while the Gate runs. The allow lists name it in capitals; the made-up machine stores it as Windows does,
/// in mixed case.
const UNCHANGED: &str = "SYSTEMROOT";
const UNCHANGED_AS_STORED: &str = "SystemRoot";
/// The setting on the allow list as the made-up machine stores it: in a letter case other than the list's.
const ON_THE_LIST_AS_STORED: &str = "Cope_Made_Up_On_The_List";

/// The two lists of the made-up machine, written in the form reg.exe prints them: the key, then one line for each
/// value, its name, its kind and the value, four spaces apart.
fn store(place: &Path, on: &str, not_on: &str) {
    std::fs::create_dir_all(place).unwrap();
    let machine = format!(
        "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment\r\n    {ON_THE_LIST}    REG_SZ    {on}\r\n    {NOT_ON_IT}    REG_SZ    {not_on}\r\n    {UNCHANGED}    REG_SZ    C:\\a made-up windows\r\n\r\n"
    );
    std::fs::write(place.join("machine.txt"), machine).unwrap();
    std::fs::write(place.join("user.txt"), "\r\nHKEY_CURRENT_USER\\Environment\r\n\r\n").unwrap();
}

/// A stand-in that, whatever it is called with, prints its settings and keeps them.
fn shower(m: &Machine, name: &str) -> PathBuf {
    std::fs::write(m.path.join(format!("{name}.answers")), json!([{ "begin": [], "answers": [{ "stdout": "", "code": 0, "shows_settings": true }] }]).to_string()).unwrap();
    m.standin(name)
}

/// What the stand-in of this name was started with, each time it was started, in turn.
fn shown(m: &Machine, name: &str) -> Vec<Value> {
    std::fs::read_to_string(m.path.join(format!("{name}.settings"))).unwrap_or_default().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// The value of a setting in what a program was started with, its name matched whatever its letter case, as Windows
/// matches it. A setting held twice, under two letter cases of its name, is a failure.
fn setting<'a>(shown: &'a Value, name: &str) -> Option<&'a str> {
    let found: Vec<&Value> = shown.as_object().unwrap().iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v).collect();
    assert!(found.len() <= 1, "{name} is held {} times: {shown}", found.len());
    found.first().map(|v| v.as_str().unwrap())
}

fn gates_own(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is set wherever tests run"))
}

/// Start a Runner of this role that runs the program once and hands in its report. Gives the session's name.
fn run_it(w: &World, role: &str, ticket: &str, of: Option<&str>, program: &Path) -> String {
    let call = json!({ "call": "run", "args": { "program": program.to_string_lossy(), "args": [] } });
    let (id, cause) = w.run(role, Some(ticket), of, json!([call, report(json!({ "outcome": "done", "files_changed": [] }))]));
    assert_eq!(cause, "the report was accepted");
    id
}

// shows: tool-runner:runs-it
#[test]
fn a_command_is_started_with_the_machines_settings_as_they_are_now() {
    let m = machine("machine-settings-command", &["shows"]);
    let program = shower(&m, "shows");
    let place = m.root().join("stored settings");
    store(&place, "first", "first");
    let w = world_with("machine-settings-command", json!({ "machine_settings": place, "command_environment": [UNCHANGED, "PATH", "TEMP", "TMP", ON_THE_LIST] }));

    // The Gate is running. Both made-up settings are changed on the machine.
    store(&place, "second", "second");
    let ticket = w.ticket(&program.to_string_lossy(), &[]);
    let builder = run_it(&w, "builder", &ticket, None, &program);
    let first = &shown(&m, "shows")[0];
    assert_eq!(setting(first, ON_THE_LIST), Some("second"), "the setting on the allow list takes its new value");
    assert!(setting(first, NOT_ON_IT).is_none(), "the one not on the allow list is not passed on");
    assert_eq!(setting(first, UNCHANGED), Some(gates_own(UNCHANGED).as_str()), "a setting that did not change stays as the Gate has it");

    // It is read again at the next start, with no restart of the Gate.
    store(&place, "third", "third");
    run_it(&w, "checker", &ticket, Some(&builder), &program);
    let all = shown(&m, "shows");
    assert_eq!(all.len(), 2);
    assert_eq!(setting(&all[1], ON_THE_LIST), Some("third"));
    assert!(setting(&all[1], NOT_ON_IT).is_none());
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_runners_host_is_started_with_the_machines_settings_as_they_are_now() {
    let m = machine("machine-settings-host", &["host"]);
    let host = shower(&m, "host");
    let place = m.root().join("stored settings");
    store(&place, "first", "first");
    let w = world_with("machine-settings-host", json!({ "machine_settings": place, "host": { "program": host }, "host_environment": [UNCHANGED, ON_THE_LIST] }));

    // The Gate is running. Both made-up settings are changed on the machine, and a Runner is started. The host is a
    // stand-in that shows what it was started with and ends before any session begins.
    store(&place, "second", "second");
    w.run("reader", None, None, json!([]));
    let first = &shown(&m, "host")[0];
    assert_eq!(setting(first, ON_THE_LIST), Some("second"), "the setting on the allow list takes its new value");
    assert!(setting(first, NOT_ON_IT).is_none(), "the one not on the allow list is not passed on");
    assert_eq!(setting(first, UNCHANGED), Some(gates_own(UNCHANGED).as_str()), "a setting that did not change stays as the Gate has it");

    // It is read again when the next Runner is started, with no restart of the Gate.
    store(&place, "third", "third");
    w.run("reader", None, None, json!([]));
    let all = shown(&m, "host");
    assert_eq!(all.len(), 2);
    assert_eq!(setting(&all[1], ON_THE_LIST), Some("third"));
    assert!(setting(&all[1], NOT_ON_IT).is_none());
}
