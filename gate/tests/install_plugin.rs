//! The install run, `cope-gate install`, as far as the plugin: spec 06, "The plugin, put in place through Claude
//! Code's own commands", and the order of every call of the Claude program.
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, and a made-up PATH folder of stand-in programs. The stand-in for Claude Code records
//! each call and answers as told. The real Claude program is never run, and the real home folder and the real
//! Claude settings are never read or written.

mod common;

use common::machine::{answer, endings, in_folder, listing, whole_machine, Answer, Machine, COMMAND_FILE, PLUGIN_LIST};
use common::GATE;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The made-up marketplace file's place in the COPE folder, and the made-up name it gives the marketplace.
const MARKETPLACE_FILE: &str = ".claude-plugin/marketplace.json";
const MARKET: &str = "zorp-market";

/// The plugin's server file, in the COPE folder.
const SERVER_FILE: &str = "plugin/.mcp.json";

/// A file of the agent host's own in the made-up home, made up.
const OF_THE_HOST: (&str, &str) = (".claude/settings.json", "{ \"made up\": true }\n");

fn write_marketplace(m: &Machine, name: &str) {
    let at = in_folder(&m.cope, MARKETPLACE_FILE);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, serde_json::to_string_pretty(&json!({ "name": name, "owner": { "name": "Made Up" }, "plugins": [{ "name": "cope", "source": "./plugin" }] })).unwrap()).unwrap();
}

/// The whole made-up machine, with a template of the defaults that reads as settings, a made-up marketplace file,
/// and a file of the agent host's in the home's '.claude' folder. The stand-in for Claude Code answers the first
/// three of the four plugin calls with code 0, and each list with one that holds no plugin, unless told otherwise.
fn plugin_machine(name: &str) -> Machine {
    let m = whole_machine(name);
    fs::write(in_folder(&m.cope, "defaults.template.json"), "{ \"cards\": \"map\" }\n").unwrap();
    write_marketplace(&m, MARKET);
    fs::create_dir_all(in_folder(&m.home, OF_THE_HOST.0).parent().unwrap()).unwrap();
    fs::write(in_folder(&m.home, OF_THE_HOST.0), OF_THE_HOST.1).unwrap();
    m.tell("claude", &["plugin", "validate"], answer("the plugin is valid (made up)\n", "", 0));
    m.tell("claude", &["plugin", "marketplace", "add"], answer("the marketplace was added (made up)\n", "", 0));
    m.tell("claude", &["plugin", "install"], answer("the plugin was installed (made up)\n", "", 0));
    m
}

/// A list of plugins as the stand-in is to print it.
fn listed(entries: Value) -> Answer {
    answer(&format!("{}\n", serde_json::to_string_pretty(&entries).unwrap()), "", 0)
}

/// The copy Claude Code keeps of a plugin in its own cache under the home folder, as the real program names it. It
/// is not made: nothing here reads it.
fn cache(m: &Machine, id: &str) -> PathBuf {
    let (name, market) = id.split_once('@').unwrap();
    m.home.join(".claude").join("plugins").join("cache").join(market).join(name).join("0.1.0")
}

/// An entry of the list for a plugin installed from a local folder, in the shape the real Claude Code was seen to
/// print (2.1.331): an 'id' and no 'name', 'installPath' a copy in its cache under the home folder, and
/// 'readFromFolder' the plugin's own folder, which is the place it was installed from.
fn entry(m: &Machine, id: &str, enabled: bool, scope: &str, read_from: &Path) -> Value {
    json!({
        "id": id,
        "version": "0.1.0",
        "scope": scope,
        "enabled": enabled,
        "installPath": cache(m, id),
        "readFromFolder": read_from,
        "folderVersion": "0.1.0",
        "installedAt": "2026-01-01T00:00:00.000Z",
        "lastUpdated": "2026-01-01T00:00:00.000Z",
        "projectPath": m.home.join("a project"),
        "projectEnabled": true
    })
}

/// An entry as the real program prints it for a plugin that is not from a local folder: no 'readFromFolder'.
fn entry_from_no_folder(m: &Machine, id: &str) -> Value {
    let mut entry = entry(m, id, true, "user", &m.cope);
    entry.as_object_mut().unwrap().remove("readFromFolder");
    entry
}

/// Another plugin, which is not COPE's, and one whose name only begins as COPE's does.
fn others(m: &Machine) -> Vec<Value> {
    vec![entry_from_no_folder(m, "zorp@elsewhere"), entry(m, "cope-helper@elsewhere", true, "user", &m.cope.join("plugin")), json!({ "id": "blenda@elsewhere", "scope": "synced", "enabled": true, "installPath": "" })]
}

/// Tell the stand-in to answer the first list with one that holds no 'cope', and the second with these entries.
fn second_list(m: &Machine, entries: Vec<Value>) {
    m.tell_in_turn("claude", &PLUGIN_LIST, &[listed(json!(others(m))), listed(json!(entries))]);
}

struct Ran {
    code: Option<i32>,
    report: Value,
    stdout: String,
}

fn run(m: &Machine, look: bool) -> Ran {
    let folder = m.cope.to_string_lossy().to_string();
    let mut command = m.command(GATE);
    command.arg("install").args(if look { vec!["--look"] } else { vec![] }).args(["--folder", &folder]).current_dir(&m.path).stdin(std::process::Stdio::null());
    let out = command.output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    Ran { code: out.status.code(), report: serde_json::from_str(&stdout).unwrap_or_else(|why| panic!("standard output is one JSON value ({why}): {stdout:?}")), stdout }
}

fn words(call: &[&str]) -> Vec<String> {
    call.iter().map(|word| word.to_string()).collect()
}

fn version_call() -> Vec<String> {
    words(&["--version"])
}

fn list_call() -> Vec<String> {
    words(&PLUGIN_LIST)
}

fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn defaults_at(m: &Machine) -> PathBuf {
    m.home.join(".cope").join("defaults.json")
}

// "'--look' with nothing missing: the record holds the version call and one list call and nothing else, and the
// report holds what the list said of 'cope'."
#[test]
fn a_look_with_nothing_missing_asks_for_the_version_and_the_list_once_and_reports_what_the_list_said_of_cope() {
    let m = plugin_machine("p-look");
    let elsewhere = m.home.join("another cope").join("plugin");
    let mut entries = others(&m);
    entries.insert(1, entry(&m, &format!("cope@{MARKET}"), false, "project", &elsewhere));
    m.tell("claude", &PLUGIN_LIST, listed(json!(entries)));
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let ran = run(&m, true);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(m.calls("claude"), vec![version_call(), list_call()]);
    // Enabled or not, its scope, its place; and nothing of the two plugins that are not 'cope'.
    assert_eq!(ran.report["plugin"], json!({ "name": "cope", "listed": [{ "id": format!("cope@{MARKET}"), "enabled": false, "scope": "project", "place": elsewhere, "copy": cache(&m, &format!("cope@{MARKET}")) }] }), "{}", ran.stdout);
    assert!(ran.report.get("failed_call").is_none() && ran.report.get("outcome").is_none(), "{}", ran.stdout);
    assert!(listing(&m.home) == home && listing(&m.cope) == cope, "a look writes nothing");

    // A list that holds no 'cope': the report says that none is listed.
    let m = plugin_machine("p-look-none");
    let ran = run(&m, true);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(ran.report["plugin"], json!({ "name": "cope", "listed": [] }), "{}", ran.stdout);
    assert_eq!(m.calls("claude"), vec![version_call(), list_call()]);
}

// The reading of the list is forgiving: the plugins under a key of an outer object, and an entry that gives its
// name under 'name'.
#[test]
fn the_list_is_read_where_it_is_inside_an_object_and_where_an_entry_gives_its_name_alone() {
    let m = plugin_machine("p-look-forgiving");
    let place = m.cope.join("plugin");
    m.tell("claude", &PLUGIN_LIST, answer(&json!({ "plugins": [{ "name": "cope", "enabled": true, "scope": "user", "installPath": place }], "more": 1 }).to_string(), "a warning on standard error\n", 0));
    let ran = run(&m, true);
    assert_eq!(ran.report["plugin"], json!({ "name": "cope", "listed": [{ "id": "cope", "enabled": true, "scope": "user", "place": place, "copy": place }] }), "{}", ran.stdout);
}

// "'--look' with something missing: the version call alone." And: "Where something is missing only (1) is made."
#[test]
fn with_something_missing_a_look_and_an_install_each_make_the_version_call_alone() {
    for look in [true, false] {
        let m = plugin_machine(&format!("p-missing-{look}"));
        m.take_away("bd");
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = run(&m, look);
        assert_eq!(ran.code, Some(if look { 0 } else { 3 }), "{}", ran.stdout);
        assert_eq!(ran.report["missing"], json!(["Beads"]));
        assert_eq!(m.calls("claude"), vec![version_call()], "look: {look}");
        assert!(ran.report.get("plugin").is_none(), "the list was not asked for, so the report says nothing of it: {}", ran.stdout);
        assert!(listing(&m.home) == home && listing(&m.cope) == cope);
    }
}

/// The two ways the list read for looking fails: the call ends with a code that is not 0, and its answer cannot be
/// read as a list.
fn bad_lists() -> [(Answer, Value, &'static str); 2] {
    [(answer("", "the list is broken (made up)\n", 1), json!(1), "the list is broken (made up)"), (answer("{ this is not a list\n", "", 0), json!(0), "{ this is not a list")]
}

// "a look-only run says the list could not be read and ends with 0."
#[test]
fn a_look_whose_list_call_fails_or_cannot_be_read_says_the_list_could_not_be_read_and_ends_with_0() {
    for (n, (bad, code, printed)) in bad_lists().into_iter().enumerate() {
        let m = plugin_machine(&format!("p-look-bad-list-{n}"));
        m.tell("claude", &PLUGIN_LIST, bad);
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = run(&m, true);
        assert_eq!(ran.code, Some(0), "{}", ran.stdout);
        assert_eq!(ran.report["plugin"], Value::Null, "{}", ran.stdout);
        let failed = &ran.report["failed_call"];
        assert_eq!(failed["call"], json!(PLUGIN_LIST), "{}", ran.stdout);
        assert_eq!(failed["program"], json!(m.standin("claude")));
        assert_eq!(failed["code"], code);
        assert!(failed["printed"].as_str().unwrap().contains(printed), "{}", ran.stdout);
        assert!(failed["why"].as_str().unwrap().contains("could not be read"), "{}", ran.stdout);
        assert!(ran.report.get("outcome").is_none());
        assert_eq!(m.calls("claude"), vec![version_call(), list_call()]);
        assert!(listing(&m.home) == home && listing(&m.cope) == cope);
    }
}

// "If that call fails or its answer cannot be read, nothing is written: an install ends 'failed part-way', code 5,
// with the call and what it printed in the report and every file 'not written'." And: "with the list read for
// looking made to fail: 'failed part-way', code 5, the call named, the made-up home and the made-up COPE folder
// byte for byte as before, and none of the four made." This is also where "nothing is written before these two"
// is seen: the second of the two has been made, and nothing is written yet.
#[test]
fn an_install_whose_list_read_for_looking_fails_writes_nothing_names_the_call_and_makes_none_of_the_four() {
    for (n, (bad, code, printed)) in bad_lists().into_iter().enumerate() {
        let m = plugin_machine(&format!("p-install-bad-list-{n}"));
        m.tell("claude", &PLUGIN_LIST, bad);
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = run(&m, false);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
        let failed = &ran.report["failed_call"];
        assert_eq!(failed["call"], json!(PLUGIN_LIST), "{}", ran.stdout);
        assert_eq!(failed["code"], code);
        assert!(failed["printed"].as_str().unwrap().contains(printed), "{}", ran.stdout);
        assert!(ran.report["why"].as_str().unwrap().contains("could not be read"), "{}", ran.stdout);
        assert_eq!(
            ran.report["files"],
            files(&m, "not written", "not written", "not written"),
            "{}",
            ran.stdout
        );
        assert!(listing(&m.home) == home, "the made-up home is byte for byte as before");
        assert!(listing(&m.cope) == cope, "the made-up COPE folder is byte for byte as before");
        assert_eq!(m.calls("claude"), vec![version_call(), list_call()], "none of the four was made");
    }
}

/// The four calls of the spec, as they are to be made on this machine: the folder is ONE argument, space and all.
fn the_four(m: &Machine, market: &str) -> Vec<Vec<String>> {
    let folder = m.cope.to_string_lossy().to_string();
    assert!(folder.contains("a cope"), "the folder's name holds a space");
    vec![
        words(&["plugin", "validate", &folder]),
        words(&["plugin", "marketplace", "add", &folder, "--scope", "user"]),
        words(&["plugin", "install", &format!("cope@{market}"), "--scope", "user"]),
        list_call(),
    ]
}

fn six_calls(m: &Machine, market: &str) -> Vec<Vec<String>> {
    [vec![version_call(), list_call()], the_four(m, market)].concat()
}

/// The entry the last list holds when the plugin is in place: 'cope', enabled, at user scope, inside this folder.
fn in_place(m: &Machine) -> Value {
    entry(m, &format!("cope@{MARKET}"), true, "user", &m.cope.join("plugin"))
}

/// The report's list of the step's calls that ended with 0, in order: the first `n` of the four.
fn made_of_the_four(m: &Machine, market: &str, n: usize) -> Value {
    json!(the_four(m, market).into_iter().take(n).map(|call| json!({ "call": call, "code": 0 })).collect::<Vec<_>>())
}

/// The report's list of files: the two of the steps as far as the plugin, and after them the command file, which
/// the step after the plugin writes.
fn files(m: &Machine, defaults: &str, server: &str, command: &str) -> Value {
    json!([
        { "name": "the defaults file", "state": defaults, "path": defaults_at(m) },
        { "name": "the plugin's server file", "state": server, "path": in_folder(&m.cope, SERVER_FILE) },
        { "name": "the command file", "state": command, "path": in_folder(&m.home, COMMAND_FILE) },
    ])
}

/// The list where the run ended in the plugin's step: the step after it was not gone through.
fn both_files(m: &Machine, defaults: &str, server: &str) -> Value {
    files(m, defaults, server, "not written")
}

/// Every string a JSON value holds, other than its keys.
fn strings(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::String(text) => into.push(text.clone()),
        Value::Array(list) => list.iter().for_each(|v| strings(v, into)),
        Value::Object(map) => map.values().for_each(|v| strings(v, into)),
        _ => {}
    }
}

// "The server file is plugin/.mcp.json in the COPE folder: one server, 'cope', whose command is the full path of
// the shipped Gate in this folder, with the one argument 'orc'." And: "the server file's content, and that the path
// in it exists"; "the server file holds no path outside the made-up COPE folder".
#[test]
fn the_server_file_names_one_server_cope_whose_command_is_the_gate_in_this_folder_with_the_one_argument_orc() {
    let m = plugin_machine("p-server-file");
    second_list(&m, vec![in_place(&m)]);
    let cope = listing(&m.cope);
    let ran = run(&m, false);
    let at = in_folder(&m.cope, SERVER_FILE);
    let text = fs::read_to_string(&at).unwrap_or_else(|why| panic!("the server file is at plugin/.mcp.json in the made-up COPE folder ({why}): {}", ran.stdout));
    let file: Value = serde_json::from_str(&text).unwrap();
    let gate = format!("{}/bin/cope-gate.exe", slashed(&m.cope));
    assert_eq!(file, json!({ "mcpServers": { "cope": { "command": gate, "args": ["orc"] } } }));
    assert!(Path::new(&gate).is_absolute() && Path::new(&gate).is_file(), "the path in it is whole and exists: {gate}");
    // Every text in it that could be a path is under the made-up COPE folder.
    let mut all = Vec::new();
    strings(&file, &mut all);
    assert_eq!(all, ["orc", gate.as_str()]);
    assert!(gate.starts_with(&format!("{}/", slashed(&m.cope))) && !text.contains('\\') && !text.contains(&slashed(&m.home)), "{text}");
    // Inside the folder the server file is the one thing written, and no part file is left beside it.
    let mut expected = cope;
    expected.insert("plugin/".to_string(), None);
    expected.insert("plugin/.mcp.json".to_string(), Some(text.into_bytes()));
    assert!(listing(&m.cope) == expected, "{:?}", listing(&m.cope).keys().collect::<Vec<_>>());
}

// "the stand-in's record of a full install holds exactly six calls, the version call, the list read for looking,
// then the four, in that order with nothing between them, with the folder (a name with a space) as ONE argument."
// And: "The plugin counts as in place only if the last list, call (6), holds 'cope', enabled, at user scope, with
// its place inside this folder"; "the made-up home's '.claude' folder holds nothing the program wrote in this step".
//
// The outcome of this run is 'installed': the run goes on to the step that writes the command file
// (install_command.rs) and to the try at the end (install_try.rs), which the Gate at its place in this folder, a
// copy of the built Gate, answers. The try calls the Gate and not the Claude program: the six calls are still all.
#[test]
fn a_full_install_makes_exactly_six_calls_in_order_and_says_the_plugin_is_in_place() {
    let m = plugin_machine("p-full");
    m.put_gate();
    second_list(&m, [others(&m), vec![in_place(&m)]].concat());
    let (home, of_the_host) = (listing(&m.home), listing(&m.home.join(".claude")));
    assert_eq!(of_the_host.keys().collect::<Vec<_>>(), ["settings.json"]);
    let ran = run(&m, false);

    assert_eq!(m.calls("claude"), six_calls(&m, MARKET), "{}", ran.stdout);
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);
    assert_eq!(ran.report["plugin"], json!({ "name": "cope", "listed": [] }), "what the list read for looking said");
    assert_eq!(ran.report["plugin_after"], json!({ "name": "cope", "listed": [{ "id": format!("cope@{MARKET}"), "enabled": true, "scope": "user", "place": m.cope.join("plugin"), "copy": cache(&m, &format!("cope@{MARKET}")) }] }), "{}", ran.stdout);
    assert_eq!(ran.report["files"], files(&m, "written", "written", "written"), "{}", ran.stdout);
    assert!(ran.report.get("failed_call").is_none(), "{}", ran.stdout);
    assert_eq!(ran.report["calls_made"], made_of_the_four(&m, MARKET, 4), "{}", ran.stdout);
    // Every step went through, the try at the end among them: 'installed'.
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert!(ran.report.get("why").is_none(), "{}", ran.stdout);

    // The home's '.claude' folder is as it was but for the command file, which is the next step's and not this
    // one's; and the home holds what it held, that file and the defaults file.
    let command = ("commands/cope.md".to_string(), Some(fs::read(in_folder(&m.home, COMMAND_FILE)).unwrap()));
    let mut expected = of_the_host;
    expected.insert("commands/".to_string(), None);
    expected.insert(command.0.clone(), command.1.clone());
    assert!(listing(&m.home.join(".claude")) == expected, "the plugin's step wrote nothing in the made-up home's '.claude' folder");
    let mut expected = home;
    expected.insert(".claude/commands/".to_string(), None);
    expected.insert(format!(".claude/{}", command.0), command.1);
    expected.insert(".cope/".to_string(), None);
    expected.insert(".cope/defaults.json".to_string(), Some(fs::read(defaults_at(&m)).unwrap()));
    assert!(listing(&m.home) == expected, "{:?}", listing(&m.home).keys().collect::<Vec<_>>());
}

// "once each with the second list lacking 'cope', with it not enabled, at another scope, and at a place outside
// the folder: 'failed part-way', code 5." And: "If one of the four fails or the last list does not show it, the
// outcome is 'failed part-way', code 5, and the report says which call, what it printed, and which files had been
// written by then."
#[test]
fn the_plugin_is_not_in_place_where_the_last_list_lacks_cope_or_has_it_not_enabled_at_another_scope_or_outside_the_folder() {
    let m0 = plugin_machine("p-not-shown-0");
    let beside = PathBuf::from(format!("{} two", m0.cope.to_string_lossy())).join("plugin");
    let cases: Vec<(&str, Box<dyn Fn(&Machine) -> Vec<Value>>)> = vec![
        ("lacking", Box::new(|m| others(m))),
        ("not enabled", Box::new(|m| vec![entry(m, "cope@zorp-market", false, "user", &m.cope.join("plugin"))])),
        ("at another scope", Box::new(|m| vec![entry(m, "cope@zorp-market", true, "project", &m.cope.join("plugin"))])),
        // The copy in the cache under the home, and the folder it was installed from another folder.
        ("outside the folder", Box::new(|m| vec![entry(m, "cope@zorp-market", true, "user", &m.home.join("another cope").join("plugin"))])),
        // The copy in the cache under the home, and no folder it was installed from: the copy is not in this folder.
        ("from no folder", Box::new(|m| vec![entry_from_no_folder(m, "cope@zorp-market")])),
        // A plugin of the same name from another marketplace is not this one, wherever it is.
        ("from another marketplace", Box::new(|m| vec![entry(m, "cope@elsewhere", true, "user", &m.cope.join("plugin"))])),
        // A folder whose name only begins as this folder's does is outside it.
        // A place that leaves the folder by '..' is outside it, though it begins as the folder does.
        ("left by two dots", Box::new(|m| vec![entry(m, "cope@zorp-market", true, "user", &m.cope.join("plugin").join("..").join("..").join("another cope").join("plugin"))])),
        ("beside the folder", Box::new(move |m| vec![entry(m, "cope@zorp-market", true, "user", &beside)])),
        ("with no place", Box::new(|_| vec![json!({ "id": "cope@zorp-market", "enabled": true, "scope": "user" })])),
    ];
    for (n, (what, entries)) in cases.iter().enumerate() {
        let m = plugin_machine(&format!("p-not-shown-{}", n + 1));
        second_list(&m, entries(&m));
        let ran = run(&m, false);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{what}: {}", ran.stdout);
        assert_eq!(ran.report["plugin_in_place"], false, "{what}: {}", ran.stdout);
        // The reason is that the list does not show it, not that a call failed and not what is not built.
        let why = ran.report["why"].as_str().unwrap();
        assert!(why.contains("does not show 'cope@zorp-market' in place: enabled, at user scope, read from") && why.contains(&m.cope.to_string_lossy().to_string()), "{what}: {why}");
        assert!(!why.contains("failed") && !why.contains("not built"), "{what}: {why}");
        assert_eq!(ran.report["failed_call"]["why"], json!(why), "{what}");
        assert_eq!(ran.report["calls_made"], made_of_the_four(&m, MARKET, 4), "{what}: every one of the four ended with 0");
        // Which call, and what it printed.
        let failed = &ran.report["failed_call"];
        assert_eq!(failed["call"], json!(PLUGIN_LIST), "{what}: {}", ran.stdout);
        let printed: Value = serde_json::from_str(failed["printed"].as_str().unwrap()).unwrap_or_else(|_| panic!("{what}: {}", ran.stdout));
        assert_eq!(printed, json!(entries(&m)), "{what}: the report holds what the last list printed");
        // Which files had been written by then, and that all six calls were made.
        assert_eq!(ran.report["files"], both_files(&m, "written", "written"), "{what}: {}", ran.stdout);
        assert_eq!(m.calls("claude"), six_calls(&m, MARKET), "{what}");
    }
}

// The same place written another way is inside the folder: with forward slashes and in other letter case.
#[test]
fn a_place_inside_the_folder_written_with_forward_slashes_and_in_other_case_is_inside_it() {
    let m = plugin_machine("p-other-form");
    let place = slashed(&m.cope.join("plugin")).to_uppercase();
    second_list(&m, vec![json!({ "id": "cope@zorp-market", "enabled": true, "scope": "user", "installPath": place })]);
    let ran = run(&m, false);
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);

    // A place whose '.' and '..' come to a folder inside this one is inside it.
    let m = plugin_machine("p-other-form-dots");
    second_list(&m, vec![entry(&m, "cope@zorp-market", true, "user", &m.cope.join("plugin").join(".").join("deeper").join("..").join("..").join("plugin"))]);
    let ran = run(&m, false);
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);
}

// "with the second of the four (marketplace add) made to fail: 'failed part-way', the report names that call,
// holds what it printed and lists the files written by then, and the later calls were not made."
#[test]
fn with_marketplace_add_made_to_fail_the_report_names_that_call_and_what_it_printed_and_the_later_calls_are_not_made() {
    let m = plugin_machine("p-add-fails");
    second_list(&m, vec![in_place(&m)]);
    m.tell("claude", &["plugin", "marketplace", "add"], answer("adding the marketplace (made up)\n", "the marketplace could not be added (made up)\n", 7));
    let ran = run(&m, false);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    let add = the_four(&m, MARKET)[1].clone();
    let failed = &ran.report["failed_call"];
    assert_eq!(failed["call"], json!(add), "{}", ran.stdout);
    assert_eq!(failed["program"], json!(m.standin("claude")));
    assert_eq!(failed["code"], 7);
    assert_eq!(failed["printed"], "adding the marketplace (made up)\nthe marketplace could not be added (made up)\n");
    assert!(ran.report["why"].as_str().unwrap().starts_with("Claude Code's 'plugin marketplace add "), "{}", ran.stdout);
    // The call of the step that ended with 0 before it: Claude Code had validated the folder.
    assert_eq!(ran.report["calls_made"], made_of_the_four(&m, MARKET, 1), "{}", ran.stdout);
    assert_eq!(ran.report["files"], both_files(&m, "written", "written"), "{}", ran.stdout);
    assert!(defaults_at(&m).is_file() && in_folder(&m.cope, SERVER_FILE).is_file(), "the files the report says were written are there");
    assert!(ran.report.get("plugin_in_place").is_none() && ran.report.get("plugin_after").is_none(), "the last list was not read: {}", ran.stdout);
    let made: Vec<Vec<String>> = six_calls(&m, MARKET).into_iter().take(4).collect();
    assert_eq!(m.calls("claude"), made, "the calls after it were not made");
}

// Each of the other two of the first three made to fail: the call is named and no later call is made.
#[test]
fn with_validate_or_install_made_to_fail_the_report_names_that_call_and_no_later_call_is_made() {
    for (n, begin) in [(0, vec!["plugin", "validate"]), (2, vec!["plugin", "install"])] {
        let m = plugin_machine(&format!("p-fails-{n}"));
        second_list(&m, vec![in_place(&m)]);
        m.tell("claude", &begin, answer("", "it failed (made up)\n", 1));
        let ran = run(&m, false);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
        assert_eq!(ran.report["failed_call"]["call"], json!(the_four(&m, MARKET)[n]), "{}", ran.stdout);
        assert_eq!(ran.report["failed_call"]["printed"], "it failed (made up)\n");
        // The server file is written before the first of the four: it is there, and reported, whichever failed.
        assert_eq!(ran.report["files"], both_files(&m, "written", "written"), "{}", ran.stdout);
        assert!(in_folder(&m.cope, SERVER_FILE).is_file(), "the server file is there");
        // The calls of the step that ended with 0 before the one that failed, in order.
        assert_eq!(ran.report["calls_made"], made_of_the_four(&m, MARKET, n), "{}", ran.stdout);
        assert!(ran.report["why"].as_str().unwrap().starts_with("Claude Code's 'plugin "), "{}", ran.stdout);
        let made: Vec<Vec<String>> = six_calls(&m, MARKET).into_iter().take(n + 3).collect();
        assert_eq!(m.calls("claude"), made);
    }
}

// "The marketplace's name is read from the folder's .claude-plugin/marketplace.json, never held in the code."
#[test]
fn the_marketplaces_name_is_read_from_the_folders_marketplace_file() {
    let m = plugin_machine("p-market-name");
    write_marketplace(&m, "blenda-and-zorp");
    m.tell_in_turn("claude", &PLUGIN_LIST, &[listed(json!([])), listed(json!([entry(&m, "cope@blenda-and-zorp", true, "user", &m.cope.join("plugin"))]))]);
    let ran = run(&m, false);
    assert_eq!(m.calls("claude"), six_calls(&m, "blenda-and-zorp"), "{}", ran.stdout);
    assert_eq!(m.calls("claude")[4], words(&["plugin", "install", "cope@blenda-and-zorp", "--scope", "user"]));
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);
    // The Gate's code holds neither the made-up names nor the repository's own marketplace file's place.
    let source = include_str!("../src/install.rs");
    assert!(!source.contains(MARKETPLACE_FILE) && !source.contains("marketplace.json") && !source.contains(SERVER_FILE), "the code holds no place of the marketplace file or the server file");
    // The repository's own list gives the two places and the names, and its own marketplace file gives a name.
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&common::machine::repository(), common::machine::LIST)).unwrap()).unwrap();
    assert_eq!(list["plugin"], json!({ "name": "cope", "marketplace_file": MARKETPLACE_FILE, "server_file": SERVER_FILE, "kept_under": ".claude", "server": "cope", "server_args": ["orc"] }));
    let market: Value = serde_json::from_str(&fs::read_to_string(in_folder(&common::machine::repository(), MARKETPLACE_FILE)).unwrap()).unwrap();
    assert_eq!(market["name"], "cope");
    assert_eq!(market["plugins"], json!([{ "name": "cope", "source": "./plugin" }]));
}

// Where the marketplace file is there and gives no name, the plugin cannot be asked for by its marketplace: the
// server file is not written and none of the four is made. This check stays inside the plugin's step.
#[test]
fn where_the_marketplace_file_gives_no_name_the_server_file_is_not_written_and_none_of_the_four_is_made() {
    let m = plugin_machine("p-no-market-name");
    fs::write(in_folder(&m.cope, MARKETPLACE_FILE), "{ \"plugins\": [] }\n").unwrap();
    let cope = listing(&m.cope);
    let ran = run(&m, false);
    assert_eq!(ran.report["missing"], json!([]), "the file is there, so no piece is missing: {}", ran.stdout);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    assert_eq!(ran.report["files"], both_files(&m, "written", "not written"), "{}", ran.stdout);
    assert!(ran.report["why"].as_str().unwrap().contains(&in_folder(&m.cope, MARKETPLACE_FILE).to_string_lossy().to_string()), "{}", ran.stdout);
    assert!(listing(&m.cope) == cope, "the made-up COPE folder is as before");
    assert_eq!(m.calls("claude"), vec![version_call(), list_call()]);
}

// Where the marketplace file is not there.
//
// This test was changed. It used to show the run failing part-way in the plugin's step, after the defaults file was
// written. The marketplace file is now a piece of the folder that the look checks, so a folder without it lacks a
// piece: nothing at all is written, the defaults file among it, the list of plugins is not asked for, and the run
// ends 'not installed: something is missing'.
#[test]
fn where_the_marketplace_file_is_not_there_it_is_a_missing_piece_and_nothing_at_all_is_written() {
    let m = plugin_machine("p-no-market-file");
    fs::remove_file(in_folder(&m.cope, MARKETPLACE_FILE)).unwrap();
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let ran = run(&m, false);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(3), Some("not installed: something is missing")), "{}", ran.stdout);
    assert_eq!(ran.report["missing"], json!(["plugin_marketplace"]), "{}", ran.stdout);
    assert_eq!(ran.report["files"], files(&m, "not written", "not written", "not written"), "{}", ran.stdout);
    assert!(ran.report["why"].as_str().unwrap().contains("the marketplace file"), "{}", ran.stdout);
    assert!(!defaults_at(&m).exists(), "the defaults file is not written");
    assert!(listing(&m.home) == home, "the made-up home is byte for byte as before");
    assert!(listing(&m.cope) == cope, "the made-up COPE folder is byte for byte as before");
    assert_eq!(m.calls("claude"), vec![version_call()], "the version call and nothing else");
}

// What matters most of the real shape: the copy in the cache under the home is not the place. With the folder the
// plugin was installed from inside this folder, the plugin is in place; the report gives both, the place as it was
// judged and the copy. The same holds where the list gives no copy at all.
#[test]
fn a_plugin_whose_copy_is_in_the_cache_under_the_home_and_which_is_read_from_this_folder_is_in_place() {
    let m = plugin_machine("p-real-shape");
    let id = format!("cope@{MARKET}");
    second_list(&m, vec![in_place(&m)]);
    let ran = run(&m, false);
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);
    let said = &ran.report["plugin_after"]["listed"][0];
    assert_eq!(said["place"], json!(m.cope.join("plugin")), "{}", ran.stdout);
    assert_eq!(said["copy"], json!(cache(&m, &id)), "{}", ran.stdout);
    assert!(cache(&m, &id).starts_with(&m.home) && !cache(&m, &id).starts_with(&m.cope));

    // From no folder: the place judged is the copy, and the report says so.
    let m = plugin_machine("p-real-shape-no-folder");
    second_list(&m, vec![entry_from_no_folder(&m, &id)]);
    let ran = run(&m, false);
    assert_eq!(ran.report["plugin_in_place"], false, "{}", ran.stdout);
    assert_eq!(ran.report["plugin_after"]["listed"], json!([{ "id": id, "enabled": true, "scope": "user", "place": cache(&m, &id), "copy": cache(&m, &id) }]), "{}", ran.stdout);

    // An empty copy, and the folder it is read from inside this folder: in place, with no copy to report.
    let m = plugin_machine("p-real-shape-empty-copy");
    second_list(&m, vec![json!({ "id": id, "scope": "user", "enabled": true, "installPath": "", "readFromFolder": m.cope.join("plugin") })]);
    let ran = run(&m, false);
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);
    assert_eq!(ran.report["plugin_after"]["listed"], json!([{ "id": id, "enabled": true, "scope": "user", "place": m.cope.join("plugin"), "copy": null }]), "{}", ran.stdout);
}

// A call of the agent host that has not ended within its limit is stopped, and is a call that failed. The limit a
// run of the Gate gives is 120 seconds; here the test sets a short one, as the look's own test of a slow program
// does. Every call of the agent host's plugin commands is made the same way, so this is the path of all five.
#[test]
fn a_plugin_call_that_does_not_end_within_its_limit_is_stopped_and_is_a_call_that_failed() {
    use cope_gate::install as i;
    use std::time::{Duration, Instant};
    assert_eq!(i::HOST_LIMIT, Duration::from_secs(120));
    let m = plugin_machine("p-slow");
    let on = i::Machine { home: Some(m.home.clone()), path: vec![m.path.clone()] };
    // A first look, so that the short limit below is not spent on a first start of the stand-in.
    assert_eq!(i::look_on_with(&m.cope, &on, &endings(), i::LIMIT, i::HOST_LIMIT).unwrap().plugins, Some(Ok(Vec::new())));
    m.tell("claude", &PLUGIN_LIST, listed(json!([])).after(Duration::from_secs(15)));
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let began = Instant::now();
    let looked = i::look_on_with(&m.cope, &on, &endings(), i::LIMIT, Duration::from_secs(2)).unwrap();
    let took = began.elapsed();
    assert!(took < Duration::from_secs(10), "the look ended before the program would have answered: it took {took:?}");
    let failed = looked.plugins.clone().expect("the list was asked for").expect_err("the call failed");
    assert_eq!((failed.call, failed.code, failed.program), (list_call(), None, m.standin("claude")));
    assert!(failed.why.contains("had not ended after 2 seconds"), "{}", failed.why);
    assert_eq!(looked.report()["failed_call"]["call"], json!(PLUGIN_LIST));
    assert!(listing(&m.home) == home && listing(&m.cope) == cope);
    // It was stopped and not left running: a program that is still running cannot be taken away.
    fs::remove_file(m.standin("claude")).expect("the program was stopped");
}

// The last list ending with a code that is not 0 is a call that failed: the report names it with its code and what
// it printed, says nothing of whether the plugin is in place, and lists the three calls that ended with 0 before it.
#[test]
fn with_the_last_list_made_to_fail_the_report_names_it_as_a_call_that_failed_after_the_three_that_did_not() {
    let m = plugin_machine("p-last-list-fails");
    m.tell_in_turn("claude", &PLUGIN_LIST, &[listed(json!([])), answer("", "the list is broken (made up)", 9)]);
    let ran = run(&m, false);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    let failed = &ran.report["failed_call"];
    assert_eq!((&failed["call"], &failed["code"], &failed["printed"]), (&json!(PLUGIN_LIST), &json!(9), &json!("the list is broken (made up)")), "{}", ran.stdout);
    let why = ran.report["why"].as_str().unwrap();
    assert!(why.starts_with("Claude Code's 'plugin list --json' failed: ") && why.contains("code 9"), "{why}");
    assert_eq!(ran.report["calls_made"], made_of_the_four(&m, MARKET, 3), "{}", ran.stdout);
    assert!(ran.report.get("plugin_in_place").is_none() && ran.report.get("plugin_after").is_none(), "{}", ran.stdout);
    assert_eq!(ran.report["files"], both_files(&m, "written", "written"));
    assert_eq!(m.calls("claude"), six_calls(&m, MARKET));
}

/// Change the made-up folder's own list of what COPE needs.
fn change_list(m: &Machine, change: impl FnOnce(&mut Value)) {
    let at = in_folder(&m.cope, common::machine::LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    change(&mut list);
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
}

// A place the list gives is a place inside a folder. One that holds '..', begins with a slash or names a drive
// could be anywhere, so it is refused: the run cannot look, nothing is written and no program is run.
#[test]
fn a_place_of_the_list_that_holds_two_dots_begins_with_a_slash_or_names_a_drive_is_refused_with_nothing_written() {
    let keys: [(&str, fn(&mut Value) -> &mut Value); 8] = [
        ("defaults_file", |list| &mut list["defaults_file"]),
        ("the folder the plugins are kept under", |list| &mut list["plugin"]["kept_under"]),
        ("server_file", |list| &mut list["plugin"]["server_file"]),
        ("marketplace_file", |list| &mut list["plugin"]["marketplace_file"]),
        ("a piece", |list| &mut list["pieces"][1]["place"]),
        ("a tool", |list| &mut list["map_checks"][0]["tool"]),
        ("the command file's place", |list| &mut list["command_file"]["place"]),
        ("the place of the command's text", |list| &mut list["command_file"]["text"]),
    ];
    let bad = ["../zorp/defaults.json", "plugin/../../zorp.json", "/zorp/defaults.json", "Z:/zorp/defaults.json", "zorp/..", "..", "a:b", "zorp\\..\\..\\blenda.json", "\\zorp\\blenda.json"];
    let mut n = 0;
    for (what, key) in keys {
        for place in bad {
            n += 1;
            let m = plugin_machine(&format!("p-bad-place-{n}"));
            change_list(&m, |list| *key(list) = json!(place));
            let (home, cope) = (listing(&m.home), listing(&m.cope));
            for look in [true, false] {
                let ran = run(&m, look);
                assert_eq!(ran.code, Some(3), "{what} {place}: {}", ran.stdout);
                let why = ran.report["cannot_look"].as_str().unwrap_or_else(|| panic!("{what} {place}: {}", ran.stdout));
                assert!(why.contains(&format!("'{place}'")), "{what} {place}: {why}");
                assert!(ran.report.get("files").is_none(), "{}", ran.stdout);
            }
            assert!(listing(&m.home) == home && listing(&m.cope) == cope, "{what} {place}: nothing was written");
            assert_eq!(m.calls("claude"), Vec::<Vec<String>>::new(), "{what} {place}: no program was run");
        }
    }
}

// The program is named, in what a person reads, by the name its entry in the list gives it, and the code holds no
// such name.
#[test]
fn the_reasons_name_the_program_by_the_name_the_list_gives_it() {
    assert!(!include_str!("../src/install.rs").to_lowercase().contains("claude code"), "the code holds no name of the program");
    let m = plugin_machine("p-named");
    change_list(&m, |list| list["needs"][0]["name"] = json!("Blenda Code"));
    m.tell("claude", &["plugin", "validate"], answer("", "no", 1));
    let ran = run(&m, false);
    assert!(ran.report["why"].as_str().unwrap().starts_with("Blenda Code's 'plugin validate "), "{}", ran.stdout);
    assert!(!ran.stdout.contains("agent host"), "{}", ran.stdout);

    let m = plugin_machine("p-named-list");
    m.tell("claude", &PLUGIN_LIST, answer("", "no", 1));
    for look in [true, false] {
        let ran = run(&m, look);
        assert!(ran.report["failed_call"]["why"].as_str().unwrap().starts_with("Claude Code's list of plugins could not be read: "), "{}", ran.stdout);
        assert!(!ran.stdout.contains("agent host"), "{}", ran.stdout);
    }
}

// The server file is written whole: first to a file beside it under a name that was not there, which then takes
// its name. A file of the person's own beside it, of the name a part file once had, is left byte for byte.
#[test]
fn a_file_of_the_persons_own_beside_the_server_file_is_left_byte_for_byte() {
    let m = plugin_machine("p-part-file");
    second_list(&m, vec![in_place(&m)]);
    let own: &[u8] = b"the person's own, made up \xff\r\n";
    let beside = in_folder(&m.cope, "plugin/.mcp.json.part");
    fs::write(&beside, own).unwrap();
    let cope = listing(&m.cope);
    let ran = run(&m, false);
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);
    assert_eq!(fs::read(&beside).unwrap_or_default(), own, "the person's own file is as it was");
    let mut expected = cope;
    expected.insert("plugin/.mcp.json".to_string(), Some(fs::read(in_folder(&m.cope, SERVER_FILE)).unwrap()));
    assert!(listing(&m.cope) == expected, "the server file is the one thing added: {:?}", listing(&m.cope).keys().collect::<Vec<_>>());
}

// A write that fails after folders were made for it leaves nothing behind. The name the list gives here cannot be a
// file's name, so the folders on the way to it are made and the file itself cannot be.
#[test]
fn where_the_server_file_cannot_be_written_the_folders_the_run_made_for_it_are_removed() {
    let m = plugin_machine("p-cannot-write");
    change_list(&m, |list| list["plugin"]["server_file"] = json!("plugin/made by the run/deeper/zorp*.json"));
    let cope = listing(&m.cope);
    let ran = run(&m, false);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    assert_eq!(ran.report["files"][1]["state"], "not written", "{}", ran.stdout);
    assert!(ran.report["why"].as_str().unwrap().contains("could not be written"), "{}", ran.stdout);
    assert!(listing(&m.cope) == cope, "the made-up COPE folder is byte for byte as before: {:?}", listing(&m.cope).keys().collect::<Vec<_>>());
    assert_eq!(m.calls("claude"), vec![version_call(), list_call()], "none of the four was made");
}
