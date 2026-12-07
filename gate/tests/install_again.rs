//! The install run, `cope-gate install`, run again from the same folder: spec 06, the first half of "Run again, and
//! run after the folder was moved", and what a look-only run says of whether COPE is installed.
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, a made-up PATH folder of stand-in programs and a made-up temp folder. The stand-in for
//! Claude Code records each call and answers as told. The Gate that is tried at the end is a copy of the built Gate
//! at the shipped Gate's place in the made-up COPE folder. The real Claude program is never run, and the real home
//! folder and the real Claude settings are never read or written.

mod common;

use common::machine::{answer, in_folder, listing, machine_the_plugin_goes_in_on, repository, slashed, the_two, words, Answer, Machine, Ran, COMMAND_FILE, MARKET, PLUGIN_LIST};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

const SERVER_FILE: &str = "plugin/.mcp.json";
const TEMPLATE: &str = "defaults.template.json";

/// What a person's home may hold before COPE is installed, made up.
const STRAY: (&str, &[u8]) = (".cope/a stray file.txt", b"made up, and not the install's to touch \xff\r\n");
const OF_THE_HOST: (&str, &[u8]) = (".claude/settings.json", b"{ \"made up\": true }\n");

/// A machine on which an install gets through every step: the repository's own template of the defaults, a copy of
/// the built Gate at the shipped Gate's place, and in the made-up home what a person's home may hold. The stand-in
/// for Claude Code answers the first 'plugin list --json' with no 'cope' and every later one with 'cope' enabled at
/// user scope, read from the plugin's folder inside this COPE folder.
fn again_machine(name: &str) -> Machine {
    let m = machine_the_plugin_goes_in_on(name);
    fs::copy(in_folder(&repository(), TEMPLATE), in_folder(&m.cope, TEMPLATE)).unwrap();
    m.put_gate();
    for (place, bytes) in [STRAY, OF_THE_HOST] {
        fs::create_dir_all(in_folder(&m.home, place).parent().unwrap()).unwrap();
        fs::write(in_folder(&m.home, place), bytes).unwrap();
    }
    m
}

/// A run of the install from the machine's COPE folder, made and searched by `Machine::install_from`.
fn run(m: &Machine, look: bool) -> Ran {
    m.install_from(&m.cope, if look { &["--look"] } else { &[] })
}

fn install(m: &Machine) -> Ran {
    run(m, false)
}

/// A first install, which is to end 'installed'.
fn installed(m: &Machine) -> Ran {
    let ran = install(m);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "the first install: {}", ran.stdout);
    assert_eq!(ran.report["files"], files(m, "written", "written", "written"), "the first install: {}", ran.stdout);
    ran
}

/// The four calls of "The plugin, put in place through Claude Code's own commands", in the order it gives.
fn the_four(m: &Machine) -> Vec<Vec<String>> {
    let folder = m.cope.to_string_lossy().to_string();
    vec![words(&["plugin", "validate", &folder]), words(&["plugin", "marketplace", "add", &folder, "--scope", "user"]), words(&["plugin", "install", &format!("cope@{MARKET}"), "--scope", "user"]), words(&PLUGIN_LIST)]
}

fn defaults_at(m: &Machine) -> PathBuf {
    m.home.join(".cope").join("defaults.json")
}

fn command_at(m: &Machine) -> PathBuf {
    in_folder(&m.home, COMMAND_FILE)
}

fn server_at(m: &Machine) -> PathBuf {
    in_folder(&m.cope, SERVER_FILE)
}

/// The report's list of files, each with what the report is to say of it.
fn files(m: &Machine, defaults: &str, server: &str, command: &str) -> Value {
    json!([
        { "name": "the defaults file", "state": defaults, "path": defaults_at(m) },
        { "name": "the plugin's server file", "state": server, "path": server_at(m) },
        { "name": "the command file", "state": command, "path": command_at(m) },
    ])
}

/// A list of plugins as the stand-in is to print it.
fn listed(entries: Value) -> Answer {
    answer(&format!("{entries}\n"), "", 0)
}

/// The entry of 'cope' in place: enabled, at user scope, read from the plugin's folder inside this COPE folder.
fn in_place(m: &Machine) -> Value {
    json!({ "id": format!("cope@{MARKET}"), "scope": "user", "enabled": true, "installPath": m.home.join(".claude").join("plugins").join("cache"), "readFromFolder": m.cope.join("plugin") })
}

/// The try at the end was made in this run, and the Gate passed it.
fn the_gate_was_tried(m: &Machine, ran: &Ran) {
    assert!(ran.report["gate_version"].as_str().is_some_and(|line| !line.is_empty()), "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["gate"], json!(m.gate()), "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["folder_is"], "a new project", "{}", ran.stdout);
    assert!(listing(&m.temp).is_empty(), "nothing is left in the temp folder");
}

// "Run a second time from the same folder the install changes nothing: outcome 'installed', code 0, every file it
// wrote byte for byte the same, and the report says 'as it was' for each." And: "where the list read for looking,
// call (2), already shows 'cope' enabled at user scope with its place inside this folder, the four calls are NOT
// made again; the plugin counts as in place from that list, the report says the plugin's entry is 'as it was', and
// the record of that run holds the version call and the one list call and nothing else."
#[test]
fn installed_twice_the_second_run_changes_nothing_says_as_it_was_for_each_and_makes_none_of_the_four_calls() {
    let m = again_machine("a-twice");
    let first = installed(&m);
    assert_eq!(first.calls, [the_two(), the_four(&m)].concat(), "the first install makes the six calls");
    assert_eq!(first.report["plugin_entry"], "written", "{}", first.stdout);
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    for place in [".cope/defaults.json", ".claude/commands/cope.md", STRAY.0, OF_THE_HOST.0] {
        assert!(home.get(place).is_some_and(Option::is_some), "the made-up home holds {place}");
    }
    assert!(cope.get(SERVER_FILE).is_some_and(Option::is_some));

    for nth in ["second", "third"] {
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "the {nth} run: {}", ran.stdout);
        assert!(ran.report.get("why").is_none() && ran.report.get("failed_call").is_none(), "the {nth} run: {}", ran.stdout);
        // Every file of the made-up home and of the made-up COPE folder, byte for byte.
        assert!(listing(&m.home) == home, "the {nth} run: the made-up home is byte for byte as before: {:?}", listing(&m.home).keys().collect::<Vec<_>>());
        assert!(listing(&m.cope) == cope, "the {nth} run: the made-up COPE folder is byte for byte as before: {:?}", listing(&m.cope).keys().collect::<Vec<_>>());
        // 'as it was' for the defaults, the server file, the command and the plugin's entry.
        assert_eq!(ran.report["files"], files(&m, "as it was", "as it was", "as it was"), "the {nth} run: {}", ran.stdout);
        assert_eq!(ran.report["plugin_entry"], "as it was", "the {nth} run: {}", ran.stdout);
        // The plugin counts as in place from the list read for looking, and none of the four was made.
        assert_eq!(ran.report["plugin_in_place"], true, "the {nth} run: {}", ran.stdout);
        assert_eq!(ran.report["plugin"]["listed"][0]["id"], json!(format!("cope@{MARKET}")), "the {nth} run: {}", ran.stdout);
        assert_eq!(ran.report["calls_made"], json!([]), "the {nth} run: {}", ran.stdout);
        assert!(ran.report.get("plugin_after").is_none(), "no list was read after the look: {}", ran.stdout);
        assert_eq!(ran.calls, the_two(), "the {nth} run: the version call and the one list call and nothing else");
        // The try at the end runs on a second run too, and what to do next is said.
        the_gate_was_tried(&m, &ran);
        assert!(ran.report["next"].as_str().is_some_and(|next| next.contains("'/cope'")), "the {nth} run: {}", ran.stdout);
    }
}

// "Where that list does not show it so (the plugin taken out or switched off by hand), the four are made, in order,
// as on a first install." And: "a second run whose list read for looking shows no 'cope': the four are made again,
// in order with nothing between them, the outcome is 'installed' and the three files are 'as it was'."
#[test]
fn a_second_run_whose_list_read_for_looking_does_not_show_cope_in_place_makes_the_four_again_in_order() {
    let cases: [(&str, fn(&Machine) -> Value); 4] = [
        ("taken out", |_| json!([])),
        ("switched off", |m| {
            let mut entry = in_place(m);
            entry["enabled"] = json!(false);
            json!([entry])
        }),
        ("at another scope", |m| {
            let mut entry = in_place(m);
            entry["scope"] = json!("project");
            json!([entry])
        }),
        ("from another marketplace", |m| {
            let mut entry = in_place(m);
            entry["id"] = json!("cope@elsewhere");
            json!([entry])
        }),
    ];
    for (n, (what, looked_at)) in cases.into_iter().enumerate() {
        let m = again_machine(&format!("a-four-again-{n}"));
        // The lists in turn: the first run's two, then the second run's list read for looking, then its last list.
        let shown = listed(json!([in_place(&m)]));
        m.tell_in_turn("claude", &PLUGIN_LIST, &[listed(json!([])), shown.clone(), listed(looked_at(&m)), shown]);
        installed(&m);
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{what}: {}", ran.stdout);
        assert_eq!(ran.calls, [the_two(), the_four(&m)].concat(), "{what}: the version call, the list read for looking, then the four in order with nothing between them");
        assert_eq!(ran.report["files"], files(&m, "as it was", "as it was", "as it was"), "{what}: {}", ran.stdout);
        assert_eq!(ran.report["plugin_entry"], "written", "{what}: the plugin's entry was made again: {}", ran.stdout);
        assert_eq!(ran.report["plugin_in_place"], true, "{what}: {}", ran.stdout);
        assert_eq!(ran.report["calls_made"].as_array().map(Vec::len), Some(4), "{what}: {}", ran.stdout);
        assert!(listing(&m.home) == home && listing(&m.cope) == cope, "{what}: the program itself changed no file");
        the_gate_was_tried(&m, &ran);
    }
}

// The server file on a second run: "as it was" where its text is what would be written, and written again where it
// is not, with the plugin's entry as it was all the same.
#[test]
fn a_server_file_whose_text_is_not_what_would_be_written_is_written_again_and_one_taken_away_too() {
    let m = again_machine("a-server-file");
    installed(&m);
    let text = fs::read(server_at(&m)).unwrap();
    for (what, change) in [("other text", Some("{ \"mcpServers\": { \"cope\": { \"command\": \"D:/another cope/zorp.exe\", \"args\": [\"orc\"] } } }\n")), ("taken away", None)] {
        match change {
            Some(other) => fs::write(server_at(&m), other).unwrap(),
            None => fs::remove_file(server_at(&m)).unwrap(),
        }
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{what}: {}", ran.stdout);
        assert_eq!(ran.report["files"], files(&m, "as it was", "written", "as it was"), "{what}: {}", ran.stdout);
        assert_eq!(fs::read(server_at(&m)).unwrap(), text, "{what}: it holds what an install from this folder writes");
        assert_eq!(ran.report["plugin_entry"], "as it was", "{what}: {}", ran.stdout);
        assert_eq!(ran.calls, the_two(), "{what}");
    }
}

fn read_defaults(m: &Machine) -> Value {
    serde_json::from_str(&fs::read_to_string(defaults_at(m)).unwrap()).unwrap()
}

/// Write the defaults file as a person would who changed it by hand: in a form of their own, not the install's.
fn write_defaults_by_hand(m: &Machine, defaults: &Value) -> Vec<u8> {
    let text = format!("{defaults}\r\n");
    fs::write(defaults_at(m), &text).unwrap();
    text.into_bytes()
}

// "Only the four path settings of the defaults are the program's to rewrite: a setting the person changed is kept."
// And: "change a tier's model, install, and read it back unchanged."
#[test]
fn a_tiers_model_the_person_changed_is_read_back_unchanged_after_an_install() {
    let m = again_machine("a-tier");
    installed(&m);
    let mut changed = read_defaults(&m);
    assert_eq!(changed["tiers"]["middle"]["model"], "claude-sonnet-5-5", "the template's model");
    changed["tiers"]["middle"]["model"] = json!("zorp-model-9");
    changed["user"] = json!("Blenda");
    let by_hand = write_defaults_by_hand(&m, &changed);
    let home = listing(&m.home);
    let ran = install(&m);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert_eq!(read_defaults(&m)["tiers"]["middle"]["model"], "zorp-model-9");
    assert_eq!(read_defaults(&m), changed, "every setting is as the person left it");
    // Nothing of the four was wrong, so the file is as the person wrote it, byte for byte, and the report says so.
    assert_eq!(fs::read(defaults_at(&m)).unwrap(), by_hand);
    assert!(listing(&m.home) == home);
    assert_eq!(ran.report["files"], files(&m, "as it was", "as it was", "as it was"), "{}", ran.stdout);
}

// "Only the four path settings of the defaults are the program's to rewrite": where one of the four no longer
// names what the look found, the four are rewritten and every other setting is kept as the person left it.
#[test]
fn where_a_path_setting_is_wrong_the_four_are_rewritten_and_every_other_setting_is_kept() {
    let m = again_machine("a-four-settings");
    installed(&m);
    let written = read_defaults(&m);
    let mut changed = written.clone();
    changed["tiers"]["low"] = json!({ "model": "zorp-model-1", "effort": "high" });
    changed["grants"] = json!(["zorp"]);
    changed["refusals"]["plain"] = json!(9);
    changed["host"] = json!({ "program": "D:/elsewhere/zorp.exe", "blenda": true });
    changed["map_checks"] = json!([]);
    changed["after_map_change"][0]["program"] = json!("D:/elsewhere/blenda.exe");
    // The PlayBook's setting still names a place inside this folder, written another way: the file is this folder's.
    changed["playbook"] = json!(format!("{}/PLAYBOOKS/zorp", slashed(&m.cope)));
    write_defaults_by_hand(&m, &changed);
    let ran = install(&m);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    // The file was written again whole, so it was first copied beside itself: install_other_folder.rs tests the copy.
    let copy = ran.report["files"][0]["copy"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout)).to_string();
    assert_eq!(ran.report["files"][0]["state"], json!(format!("replaced, copy kept at {copy}")), "{}", ran.stdout);
    assert_eq!((&ran.report["files"][1]["state"], &ran.report["files"][2]["state"]), (&json!("as it was"), &json!("as it was")), "{}", ran.stdout);
    assert_eq!(ran.report["settings_rewritten"], json!(["playbook", "host.program", "map_checks", "after_map_change"]), "{}", ran.stdout);
    let after = read_defaults(&m);
    // The four are what a first install wrote.
    assert_eq!(after["playbook"], written["playbook"]);
    assert_eq!(after["host"]["program"], written["host"]["program"]);
    assert_eq!((&after["map_checks"], &after["after_map_change"]), (&written["map_checks"], &written["after_map_change"]));
    // Every other setting is the person's, a setting beside the program's under 'host' among them.
    let mut expected = changed.clone();
    expected["playbook"] = written["playbook"].clone();
    expected["host"]["program"] = written["host"]["program"].clone();
    expected["map_checks"] = written["map_checks"].clone();
    expected["after_map_change"] = written["after_map_change"].clone();
    assert_eq!(after, expected);
    assert_eq!(after["host"]["blenda"], true);
    assert_eq!(after["tiers"]["low"], json!({ "model": "zorp-model-1", "effort": "high" }));
    // And a run after that changes nothing.
    let home = listing(&m.home);
    let ran = install(&m);
    assert_eq!(ran.report["files"], files(&m, "as it was", "as it was", "as it was"), "{}", ran.stdout);
    assert!(listing(&m.home) == home);
}

// "a defaults file that lacks other settings is not given them back." And: "take 'fix_rounds' out of the defaults,
// install, and see it still out."
#[test]
fn fix_rounds_taken_out_of_the_defaults_is_still_out_after_an_install() {
    let m = again_machine("a-lacks");
    installed(&m);
    let mut lacking = read_defaults(&m);
    assert_eq!(lacking.as_object_mut().unwrap().remove("fix_rounds"), Some(json!(2)), "the template gives 'fix_rounds'");
    // Once with nothing of the four wrong, and once with one of them wrong, so that the file is written again.
    for wrong in [false, true] {
        if wrong {
            lacking["host"]["program"] = json!("D:/elsewhere/zorp.exe");
        }
        write_defaults_by_hand(&m, &lacking);
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{wrong}: {}", ran.stdout);
        assert_eq!(ran.report["files"][0]["state"].as_str().unwrap().starts_with("replaced, copy kept at "), wrong, "{wrong}: {}", ran.stdout);
        assert_eq!(ran.report["files"][0]["state"] == "as it was", !wrong, "{wrong}: {}", ran.stdout);
        let after = read_defaults(&m);
        assert!(after.get("fix_rounds").is_none(), "{wrong}: 'fix_rounds' is still out: {after}");
        assert_eq!(after.as_object().unwrap().len(), 10, "{wrong}: the ten other settings and no more: {after}");
    }
}

/// Texts a defaults file may hold that cannot be read as JSON that holds settings.
const NOT_SETTINGS: [&[u8]; 4] = [b"{ \"playbook\": \"zorp\", this is not JSON\r\n", b"", b"[ \"a list, not settings\" ]\n", b"\xff\xfe not text at all \x00"];

// "A defaults file that cannot be read as JSON: the outcome is 'failed part-way', code 5; the file is left byte for
// byte and reported 'not written'; and nothing else is written in that run, not the server file and not the
// command, and none of the four Claude calls is made." And: "a defaults file that is not JSON, on a made-up machine
// where the server file and the command were taken away first: the made-up home and the made-up COPE folder byte
// for byte as before, 'not written' for each file, 'failed part-way', code 5, and the record holds none of the four
// calls."
#[test]
fn a_defaults_file_that_cannot_be_read_as_json_is_left_byte_for_byte_and_nothing_else_is_written_in_that_run() {
    for (n, damaged) in NOT_SETTINGS.into_iter().enumerate() {
        let m = again_machine(&format!("a-not-json-{n}"));
        // The list read for looking shows no 'cope' on the second run too, so the four would be made if a step ran.
        m.tell_in_turn("claude", &PLUGIN_LIST, &[listed(json!([])), listed(json!([in_place(&m)])), listed(json!([]))]);
        installed(&m);
        fs::write(defaults_at(&m), damaged).unwrap();
        fs::remove_file(server_at(&m)).unwrap();
        fs::remove_file(command_at(&m)).unwrap();
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{n}: {}", ran.stdout);
        assert_eq!(ran.report["files"], files(&m, "not written", "not written", "not written"), "{n}: {}", ran.stdout);
        assert_eq!(fs::read(defaults_at(&m)).unwrap(), damaged, "{n}: the file is left byte for byte");
        assert!(listing(&m.home) == home, "{n}: the made-up home is byte for byte as before");
        assert!(listing(&m.cope) == cope, "{n}: the made-up COPE folder is byte for byte as before");
        assert!(!server_at(&m).exists() && !command_at(&m).exists(), "{n}: neither the server file nor the command is written");
        assert_eq!(ran.calls, the_two(), "{n}: the record holds none of the four calls");
        // The reason names the file and says it cannot be read; the Gate was not tried.
        let why = ran.report["why"].as_str().unwrap();
        assert!(why.contains(&defaults_at(&m).to_string_lossy().to_string()) && why.contains("is not a settings file COPE can read") && why.contains("Mend the file, or move it away, and run the install again"), "{n}: {why}");
        assert!(ran.report.get("gate_version").is_none() && ran.report.get("gate_tried").is_none(), "{n}: {}", ran.stdout);
        assert!(ran.report["next"].as_str().is_some_and(|next| next.contains("did not finish") && !next.contains("'/cope'")), "{n}: what to do next is not to run the command: {}", ran.stdout);
        assert!(ran.report.get("calls_made").is_none() && ran.report["plugin_entry"] == "not written", "{n}: the plugin's step was not gone through: {}", ran.stdout);
    }
}

/// What a look-only run says of whether COPE is installed, and of each of the three places.
fn said_of(ran: &Ran) -> (&str, &str, &str, &str) {
    let there = &ran.report["already_there"];
    let is = |name: &str| there[name]["is"].as_str().unwrap_or_else(|| panic!("the report says what is at '{name}': {}", ran.stdout));
    (ran.report["is_installed"].as_str().unwrap_or_else(|| panic!("the report says whether COPE is installed: {}", ran.stdout)), is("the defaults file"), is("the command file"), is("the plugin's entry"))
}

/// A look-only run, which is to end with 0, say it is a look, give no outcome and write nothing.
fn look(m: &Machine) -> Ran {
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let ran = run(m, true);
    assert_eq!((ran.code, ran.report["run"].as_str()), (Some(0), Some("look")), "{}", ran.stdout);
    assert!(ran.report.get("outcome").is_none() && ran.report.get("files").is_none(), "{}", ran.stdout);
    assert!(listing(&m.home) == home && listing(&m.cope) == cope, "a look writes nothing");
    assert!(listing(&m.temp).is_empty(), "a look tries no Gate");
    ran
}

// "A look-only run says whether COPE is installed from this folder or not at all, from the defaults file, the
// '/cope' command file and, where nothing is missing, the list of plugins the look read." And: "'--look' on a clean
// made-up machine says 'not at all', after an install says 'from this folder', and writes nothing either time."
#[test]
fn a_look_on_a_clean_machine_says_not_at_all_and_after_an_install_says_from_this_folder_and_writes_nothing() {
    let m = again_machine("a-look");
    let ran = look(&m);
    assert_eq!(said_of(&ran), ("not at all", "not there", "not there", "not there"), "{}", ran.stdout);
    assert_eq!(ran.calls, the_two());

    installed(&m);
    let ran = look(&m);
    assert_eq!(said_of(&ran), ("from this folder", "this folder's", "this folder's", "this folder's"), "{}", ran.stdout);
    assert_eq!(ran.calls, the_two(), "a look asks for the version and the list, and nothing else");

    // Each of the three is read: with any one of them there alone, COPE is installed from this folder, but not in
    // full, and the look says so. 'from this folder' is said only where all three are this folder's.
    const IN_PART: &str = "from this folder, but not in full: one or two of the defaults file, the command file and the plugin's entry are not in place. Installing COPE from this folder puts them in place";
    let (defaults, command) = (fs::read(defaults_at(&m)).unwrap(), fs::read(command_at(&m)).unwrap());
    fs::remove_file(command_at(&m)).unwrap();
    m.tell("claude", &PLUGIN_LIST, listed(json!([])));
    let ran = look(&m);
    assert_eq!(said_of(&ran), (IN_PART, "this folder's", "not there", "not there"), "the defaults file alone: {}", ran.stdout);
    fs::remove_file(defaults_at(&m)).unwrap();
    assert_eq!(said_of(&look(&m)).0, "not at all", "none of the three");
    fs::write(command_at(&m), &command).unwrap();
    let ran = look(&m);
    assert_eq!(said_of(&ran), (IN_PART, "not there", "this folder's", "not there"), "the command file alone: {}", ran.stdout);
    fs::remove_file(command_at(&m)).unwrap();
    m.tell("claude", &PLUGIN_LIST, listed(json!([in_place(&m)])));
    let ran = look(&m);
    assert_eq!(said_of(&ran), (IN_PART, "not there", "not there", "this folder's"), "the plugin's entry alone: {}", ran.stdout);
    fs::write(defaults_at(&m), &defaults).unwrap();
    fs::write(command_at(&m), &command).unwrap();
    assert_eq!(said_of(&look(&m)).0, "from this folder");
}

// "where something is missing Claude is asked for its version and nothing else": the look then says whether COPE is
// installed from the two files alone, and says the list was not asked for.
#[test]
fn a_look_with_something_missing_asks_claude_for_its_version_alone_and_says_it_from_the_two_files() {
    let m = again_machine("a-look-missing");
    m.take_away("bd");
    let ran = look(&m);
    assert_eq!(ran.report["missing"], json!(["Beads"]));
    // The list was not asked for, so only the two files are judged, and the look says that too.
    const NOT_ASKED: &str = ", as far as the defaults file and the command file show: the list of plugins was not asked for, because something is missing";
    assert_eq!(said_of(&ran), (format!("not at all{NOT_ASKED}").as_str(), "not there", "not there", "not asked for"), "{}", ran.stdout);
    assert_eq!(ran.calls, vec![words(&["--version"])]);

    m.put_standin("bd");
    installed(&m);
    m.take_away("bd");
    let ran = look(&m);
    assert_eq!(said_of(&ran), (format!("from this folder{NOT_ASKED}").as_str(), "this folder's", "this folder's", "not asked for"), "{}", ran.stdout);
    assert_eq!(ran.calls, vec![words(&["--version"])], "its version and nothing else");
    assert!(ran.report.get("plugin").is_none(), "{}", ran.stdout);
}

// "A look-only run on such a file says it cannot be read, and writes nothing."
#[test]
fn a_look_on_a_defaults_file_that_cannot_be_read_as_json_says_it_cannot_be_read_and_writes_nothing() {
    for (n, damaged) in NOT_SETTINGS.into_iter().enumerate() {
        let m = again_machine(&format!("a-look-not-json-{n}"));
        fs::write(defaults_at(&m), damaged).unwrap();
        let ran = look(&m);
        let said = &ran.report["already_there"]["the defaults file"];
        assert_eq!(said["is"], "cannot be read", "{n}: {}", ran.stdout);
        let why = said["why"].as_str().unwrap();
        assert!(why.contains(&defaults_at(&m).to_string_lossy().to_string()) && why.contains("is not a settings file COPE can read") && why.contains("Mend the file, or move it away, and run the install again"), "{n}: {why}");
        // It is neither 'from this folder' nor 'not at all'.
        assert!(!["from this folder", "not at all"].contains(&said_of(&ran).0), "{n}: {}", ran.stdout);
        assert_eq!(fs::read(defaults_at(&m)).unwrap(), damaged);
    }
}

// "Whether a defaults file already there is this folder's is judged by its 'playbook' setting naming a place inside
// this COPE folder." A file whose setting names a place elsewhere, or that has none, is not this folder's. Whose it
// then is, is judged too:
// - one whose setting names the PlayBook's place inside a COPE folder that is no longer there shows that the folder
//   was moved: a look says so and names that folder, and an install mends the file with no word to replace, first
//   copying it beside itself (install_moved.rs tests the move);
// - one whose setting names no COPE folder is the person's own: the install stops, as for COPE from another folder,
//   leaves it byte for byte and writes nothing (install_other_folder.rs).
#[test]
fn a_defaults_file_whose_playbook_names_no_place_inside_this_folder_is_a_gone_folders_or_the_persons_own() {
    let m0 = again_machine("a-not-ours-0");
    let beside = format!("{} two", slashed(&m0.cope));
    let gone = format!("{}/a cope that is gone", slashed(&m0.home));
    let cases = [(json!({ "playbook": format!("{gone}/playbooks/runner"), "zorp": 7 }), Some(gone)), (json!({ "playbook": format!("{beside}/PlayBooks/Runner/"), "zorp": 7 }), Some(beside)), (json!({ "cards": "map" }), None), (json!({ "playbook": 7 }), None)];
    for (n, (other, gone)) in cases.into_iter().enumerate() {
        let m = again_machine(&format!("a-not-ours-{}", n + 1));
        let renamed = |text: &str| text.replace("a-not-ours-0", &format!("a-not-ours-{}", n + 1));
        let other: Value = serde_json::from_str(&renamed(&other.to_string())).unwrap();
        let by_hand = write_defaults_by_hand(&m, &other);
        // The lists in turn: read for looking by the look, read for looking by the install, and after its four.
        m.tell_in_turn("claude", &PLUGIN_LIST, &[listed(json!([])), listed(json!([])), listed(json!([in_place(&m)]))]);
        let ran = look(&m);
        let there = &ran.report["already_there"]["the defaults file"];
        assert!(ran.report.get("other_folder").is_none(), "{other}: no folder that is there is named: {}", ran.stdout);
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let Some(gone) = gone.map(|gone| renamed(&gone)) else {
            assert_eq!(there["is"], "the person's own", "{other}: {}", ran.stdout);
            assert!(said_of(&ran).0.starts_with("not by COPE's install"), "{other}: {}", ran.stdout);
            let ran = install(&m);
            assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(4), Some("not installed: COPE is installed from another folder")), "{other}: {}", ran.stdout);
            assert_eq!(ran.report["files"], files(&m, "not written", "not written", "not written"), "{other}: {}", ran.stdout);
            assert_eq!(fs::read(defaults_at(&m)).unwrap(), by_hand);
            assert!(listing(&m.home) == home && listing(&m.cope) == cope, "{other}: nothing is written");
            assert_eq!(ran.calls, the_two(), "{other}");
            // The reason names the file and says what the person can do.
            let why = ran.report["why"].as_str().unwrap();
            assert!(why.contains(&defaults_at(&m).to_string_lossy().to_string()) && why.contains("run the install again"), "{other}: {why}");
            continue;
        };
        // The folder that is gone is found as a path, worked back from the PlayBook's place inside a COPE folder.
        let same = |said: &Value| said.as_str().is_some_and(|said| said.replace('\\', "/").to_lowercase() == gone.to_lowercase());
        assert_eq!(there["is"], "left from a COPE folder that is no longer there", "{other}: {}", ran.stdout);
        assert!(same(&there["folder"]) && same(&ran.report["moved_from"]), "{other}: the folder that is gone is named, {gone}: {}", ran.stdout);
        assert!(said_of(&ran).0.starts_with("from this folder, which was moved"), "{other}: {}", ran.stdout);
        // An install mends it with no word to replace: the file is copied beside itself, the four settings that name
        // a path are written, and a setting of the person's own is kept.
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{other}: {}", ran.stdout);
        assert!(same(&ran.report["moved_from"]) && ran.report["moved"].as_str().is_some_and(|said| said.contains("moved from")), "{other}: {}", ran.stdout);
        let copy = ran.report["files"][0]["copy"].as_str().unwrap_or_else(|| panic!("{other}: {}", ran.stdout)).to_string();
        assert_eq!(ran.report["files"], json!([{ "name": "the defaults file", "state": format!("replaced, copy kept at {copy}"), "path": defaults_at(&m), "copy": copy }, { "name": "the plugin's server file", "state": "written", "path": server_at(&m) }, { "name": "the command file", "state": "written", "path": command_at(&m) }]), "{other}: {}", ran.stdout);
        assert_eq!(fs::read(&copy).unwrap(), by_hand, "{other}: the copy holds the file as it was");
        assert_eq!(ran.report["settings_rewritten"], json!(["playbook", "host.program", "map_checks", "after_map_change"]), "{other}: {}", ran.stdout);
        let after = read_defaults(&m);
        assert_eq!(after["playbook"], json!(format!("{}/playbooks/runner", slashed(&m.cope))), "{other}");
        assert_eq!((&after["zorp"], after.as_object().unwrap().len()), (&json!(7), 5), "{other}: what the person had is kept, and nothing of the template is added: {after}");
        assert_eq!(ran.calls, [the_two(), the_four(&m)].concat(), "{other}");
    }
}
