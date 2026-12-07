//! The install run, `cope-gate install`, as far as the defaults file: spec 06, "Something missing: nothing is
//! written" and "The defaults file".
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, and a made-up PATH folder of stand-in programs. The made-up COPE folder holds the
//! repository's own template of the defaults and its own list of what COPE needs, copied as they are. The real home
//! folder is never read or written, and no real program of the five is ever run.

mod common;

use common::machine::{answer, in_folder, listing, repository, Machine, LIST, PIECES, PLUGIN_LIST};
use common::{seat_in, GATE};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const TEMPLATE: &str = "defaults.template.json";

/// What a person's home may hold before COPE is installed, made up: a file in '.cope' that is not COPE's to touch,
/// and a file of the agent host's.
const STRAY: (&str, &str) = (".cope/a stray file.txt", "made up, and not the install's to touch\n");
const OF_THE_HOST: (&str, &str) = (".claude/settings.json", "{ \"made up\": true }\n");

/// The whole made-up machine, with the repository's own template of the defaults in its COPE folder, and in its home
/// what a person's home may hold before COPE is installed.
fn whole_machine(name: &str) -> Machine {
    let m = common::machine::whole_machine(name);
    fs::copy(in_folder(&repository(), TEMPLATE), in_folder(&m.cope, TEMPLATE)).unwrap();
    for (place, text) in [STRAY, OF_THE_HOST] {
        fs::create_dir_all(in_folder(&m.home, place).parent().unwrap()).unwrap();
        fs::write(in_folder(&m.home, place), text).unwrap();
    }
    m
}

struct Ran {
    code: Option<i32>,
    report: Value,
    stdout: String,
}

/// The install run, with the COPE folder named.
fn install_as(m: &Machine, change: impl FnOnce(&mut std::process::Command)) -> Ran {
    let folder = m.cope.to_string_lossy().to_string();
    let mut command = m.command(GATE);
    command.args(["install", "--folder", &folder]).current_dir(&m.path).stdin(std::process::Stdio::null());
    change(&mut command);
    let out = command.output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    Ran { code: out.status.code(), report: serde_json::from_str(&stdout).unwrap_or_else(|why| panic!("standard output is one JSON value ({why}): {stdout:?}")), stdout }
}

fn install(m: &Machine) -> Ran {
    install_as(m, |_| {})
}

fn take_piece_away(m: &Machine, place: &str) {
    let at = in_folder(&m.cope, place);
    if at.is_dir() {
        fs::remove_dir_all(&at).unwrap();
    } else {
        fs::remove_file(&at).unwrap();
    }
}

/// A path as the defaults file is to hold it: whole, with forward slashes.
fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn defaults_at(m: &Machine) -> PathBuf {
    m.home.join(".cope").join("defaults.json")
}

// The template that ships, value by value, as the ticket gives it. It holds no 'user' and no path: the whole file
// is this and nothing more.
#[test]
fn the_template_that_ships_holds_the_settings_that_name_no_path_and_no_user() {
    let template: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository(), TEMPLATE)).unwrap()).unwrap();
    assert_eq!(
        template,
        json!({
            "cards": "map",
            "tiers": {
                "low": { "model": "claude-haiku-5-5", "effort": "low" },
                "middle": { "model": "claude-sonnet-5-5", "effort": "medium" },
                "high": { "model": "claude-sonnet-5-5", "effort": "high" },
            },
            "grants": [],
            "command_environment": ["SYSTEMROOT", "PATH", "TEMP", "TMP", "PATHEXT", "APPDATA", "USERPROFILE", "LOCALAPPDATA", "PROGRAMDATA"],
            "refusals": { "plain": 5, "probing": 1 },
            "fix_rounds": 2,
            "plan_rounds": 2,
        })
    );
    assert!(template.get("user").is_none());
    let text = fs::read_to_string(in_folder(&repository(), TEMPLATE)).unwrap();
    assert!(!text.contains('/') && !text.contains('\\'), "the template names no path");
}

// Every place the repository's own list names, but the shipped Gate, is in the repository.
#[test]
fn every_place_the_repositorys_own_list_names_but_the_shipped_gate_is_in_the_repository() {
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository(), LIST)).unwrap()).unwrap();
    let mut seen = Vec::new();
    for piece in list["pieces"].as_array().unwrap() {
        let (name, place) = (piece["name"].as_str().unwrap(), piece["place"].as_str().unwrap());
        if name == "gate" {
            continue;
        }
        let at = in_folder(&repository(), place);
        assert!(if piece["is"] == "folder" { at.is_dir() } else { at.is_file() }, "'{name}' is at {place} in the repository");
        seen.push(place.to_string());
    }
    for key in ["map_checks", "after_map_change"] {
        for entry in list[key].as_array().unwrap() {
            let place = entry["tool"].as_str().unwrap();
            assert!(in_folder(&repository(), place).is_file(), "the tool of '{}' is at {place} in the repository", entry["name"]);
            seen.push(place.to_string());
        }
    }
    assert_eq!(seen, ["defaults.template.json", "playbooks/runner", "workbooks", ".claude-plugin/marketplace.json", "plugin/.claude-plugin/plugin.json", "plugin/commands/cope.md", "tools/okf/check.py", "tools/okf/index.mjs"]);
    // The list gives the place of the defaults file under the home folder, which is where the Gate looks for it: the
    // one name the Gate's code has for that place, which a folder is set up from.
    assert_eq!(cope_gate::setup::DEFAULTS_PLACE, ".cope/defaults.json");
    assert_eq!(list["defaults_file"], cope_gate::setup::DEFAULTS_PLACE);
}

/// One run with something missing: the outcome, the code, the home and the folder as before, and what the stand-in
/// for Claude Code was called with.
fn nothing_is_written(m: &Machine, what: &str, missing: Value, claude_was_there: bool) {
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    assert_eq!(home.len(), 4, "the made-up home holds two folders and two files before the run");
    let ran = install(m);
    assert_eq!(ran.report["outcome"], "not installed: something is missing", "{what}: {}", ran.stdout);
    assert_eq!(ran.code, Some(3), "{what}: {}", ran.stdout);
    assert_eq!(ran.report["missing"], missing, "{what}");
    assert!(listing(&m.home) == home, "{what}: the made-up home is byte for byte as before");
    assert!(listing(&m.cope) == cope, "{what}: the made-up COPE folder is byte for byte as before");
    let version_call: Vec<Vec<String>> = if claude_was_there { vec![vec!["--version".to_string()]] } else { Vec::new() };
    assert_eq!(m.calls("claude"), version_call, "{what}: the stand-in for Claude Code was asked for its version and nothing else");
    assert!(!ran.stdout.contains("\"written\""), "{what}: the report says of nothing that it was written: {}", ran.stdout);
}

// The spec's behaviour 6: "take each program away in turn".
#[test]
fn with_any_of_the_five_programs_taken_away_nothing_is_written_and_the_code_is_3() {
    for (name, standin) in [("Claude Code", "claude"), ("git", "git"), ("Beads", "bd"), ("Python", "python"), ("Node", "node")] {
        let m = whole_machine(&format!("d-taken-{standin}"));
        m.take_away(standin);
        let missing = if standin == "python" { json!([name, "the YAML library for Python"]) } else { json!([name]) };
        nothing_is_written(&m, name, missing, standin != "claude");
    }
}

// The spec's behaviour 6, for the YAML library.
#[test]
fn with_a_python_that_cannot_load_the_yaml_library_nothing_is_written_and_the_code_is_3() {
    let m = whole_machine("d-no-yaml");
    m.tell("python", &["-c"], answer("", "ModuleNotFoundError: No module named 'yaml'\n", 1));
    nothing_is_written(&m, "the YAML library", json!(["the YAML library for Python"]), true);
}

// The spec's behaviour 6, for a piece of the folder.
#[test]
fn with_a_piece_of_the_folder_missing_nothing_is_written_and_the_code_is_3() {
    for (name, place, _) in PIECES {
        let m = whole_machine(&format!("d-piece-{}", place.replace(['/', '.'], "-")));
        take_piece_away(&m, place);
        nothing_is_written(&m, name, json!([name]), true);
    }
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

// The spec's behaviour 7: the file read key by key.
#[test]
fn with_nothing_missing_the_defaults_file_is_the_template_with_the_four_settings_each_a_full_path_just_found() {
    let m = whole_machine("d-written");
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let ran = install(&m);

    // The report says the file was written, and where. After it comes the file of the step after this one, which
    // install_plugin.rs tests: it is not written here, where the made-up marketplace file gives the marketplace no name.
    assert_eq!(ran.report["files"], json!([{ "name": "the defaults file", "state": "written", "path": defaults_at(&m) }, { "name": "the plugin's server file", "state": "not written", "path": in_folder(&m.cope, "plugin/.mcp.json") }, { "name": "the command file", "state": "not written", "path": in_folder(&m.home, ".claude/commands/cope.md") }]), "{}", ran.stdout);
    assert_eq!(ran.report["missing"], json!([]));
    assert_eq!(ran.report["run"], "install");

    let text = fs::read_to_string(defaults_at(&m)).unwrap_or_else(|why| panic!("the defaults file is in '.cope' of the made-up home ({why}): {}", ran.stdout));
    let defaults: Value = serde_json::from_str(&text).unwrap();
    let (home_s, cope_s, path_s) = (slashed(&m.home), slashed(&m.cope), slashed(&m.path));
    assert!(home_s.contains("/a home") && cope_s.ends_with("/a cope"), "each name holds a space");

    // The four settings, as the spec's Value gives them.
    assert_eq!(defaults["playbook"], json!(format!("{cope_s}/playbooks/runner")));
    assert_eq!(defaults["host"], json!({ "program": format!("{path_s}/claude.exe") }));
    assert_eq!(defaults["map_checks"], json!([{ "name": "the cards are OKF", "program": format!("{path_s}/python.exe"), "args": [format!("{cope_s}/tools/okf/check.py"), "{bundle}"] }]));
    assert_eq!(defaults["after_map_change"], json!([{ "name": "write the indexes", "program": format!("{path_s}/node.exe"), "args": [format!("{cope_s}/tools/okf/index.mjs"), "{bundle}"] }]));

    // Every value of the template, one by one.
    assert_eq!(defaults["cards"], "map");
    assert_eq!(defaults["tiers"]["low"], json!({ "model": "claude-haiku-5-5", "effort": "low" }));
    assert_eq!(defaults["tiers"]["middle"], json!({ "model": "claude-sonnet-5-5", "effort": "medium" }));
    assert_eq!(defaults["tiers"]["high"], json!({ "model": "claude-sonnet-5-5", "effort": "high" }));
    assert_eq!(defaults["tiers"].as_object().unwrap().len(), 3);
    assert_eq!(defaults["grants"], json!([]));
    assert_eq!(defaults["command_environment"], json!(["SYSTEMROOT", "PATH", "TEMP", "TMP", "PATHEXT", "APPDATA", "USERPROFILE", "LOCALAPPDATA", "PROGRAMDATA"]));
    assert_eq!(defaults["refusals"], json!({ "plain": 5, "probing": 1 }));
    assert_eq!(defaults["fix_rounds"], 2);
    assert_eq!(defaults["plan_rounds"], 2);

    // No 'user', and nothing beside the template's seven settings and the four added.
    assert!(defaults.get("user").is_none(), "{text}");
    let mut keys: Vec<&str> = defaults.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["after_map_change", "cards", "command_environment", "fix_rounds", "grants", "host", "map_checks", "plan_rounds", "playbook", "refusals", "tiers"]);

    // Every path in the file is whole, holds no backslash, and names something that exists.
    assert!(!text.contains('\\'), "the file holds no backslash: {text}");
    let mut all = Vec::new();
    strings(&defaults, &mut all);
    let paths: Vec<&String> = all.iter().filter(|text| text.contains('/')).collect();
    assert_eq!(paths.len(), 6, "{paths:?}");
    for path in paths {
        assert!(Path::new(path).is_absolute(), "{path} is whole");
        assert!(Path::new(path).exists(), "{path} names something that exists");
        assert!([&home_s, &cope_s, &path_s].iter().any(|root| path.starts_with(&format!("{root}/"))), "{path} is under the made-up home, COPE folder or PATH folder");
    }

    // The stray file is unchanged, nothing else is in '.cope', and nothing else of the home or the folder changed.
    let mut expected = home.clone();
    expected.insert(".cope/defaults.json".to_string(), Some(text.clone().into_bytes()));
    assert!(listing(&m.home) == expected, "the made-up home holds what it held and the defaults file: {:?}", listing(&m.home).keys().collect::<Vec<_>>());
    assert_eq!(listing(&m.home.join(".cope")).keys().collect::<Vec<_>>(), ["a stray file.txt", "defaults.json"]);
    assert_eq!(fs::read_to_string(in_folder(&m.home, STRAY.0)).unwrap(), STRAY.1);
    assert!(listing(&m.cope) == cope, "the made-up COPE folder is as before");

    // Then the built Gate is started with that home in an empty made-up folder, and set up with a goal.
    let project = std::env::temp_dir().join(format!("cope-install-defaults-project-{}", std::process::id()));
    let _ = fs::remove_dir_all(&project);
    fs::create_dir_all(&project).unwrap();
    let goal = "A program that says hello. Done when it does.";
    let mut gate = seat_in(&project, &m.home);
    let (said, refused) = gate.call("set_up", json!({ "goal": goal }));
    assert!(!refused, "{said}");
    assert_eq!(said["set_up"], true, "{said}");
    // The Gate seated for a test is shut off from the real PATH: the one program its set-up runs by a bare name is
    // not found, whatever the machine this test runs on has, and the folder is set up all the same.
    assert!(said["notes"].as_array().unwrap().iter().any(|note| note == "git could not be run on this machine."), "{said}");
    gate.end();
    let settings: Value = serde_json::from_str(&fs::read_to_string(project.join(".cope").join("settings.json")).expect("the project's settings are written")).unwrap();
    assert_eq!(settings["goal"], goal);
    for key in ["playbook", "host", "map_checks", "after_map_change"] {
        assert_eq!(settings[key], defaults[key], "the project's settings hold '{key}' as the defaults file does");
    }
    assert_eq!(settings["playbook"], json!(format!("{cope_s}/playbooks/runner")));
    assert_eq!(settings["host"]["program"], json!(format!("{path_s}/claude.exe")));
    let cards = listing(&project.join("map"));
    assert_eq!(cards.keys().collect::<Vec<_>>(), ["index.md", "project.md"], "the project has its one card and the index that lists it");
    assert!(String::from_utf8_lossy(cards["project.md"].as_ref().unwrap()).contains(goal));
    let _ = fs::remove_dir_all(&project);
}

// A run that wrote the defaults file goes on to the plugin. On this made-up machine the COPE folder holds no
// marketplace file, so the run fails there, before the plugin's server file is written and before any of the
// plugin's four calls: 'failed part-way', with the reason. That a run which gets through every step says
// 'installed' is asserted in install_try.rs, install_command.rs and install_plugin.rs.
#[test]
fn a_run_that_wrote_the_defaults_file_goes_on_to_the_plugin_and_fails_part_way_where_that_fails() {
    let m = whole_machine("d-outcome");
    let ran = install(&m);
    assert!(defaults_at(&m).is_file(), "{}", ran.stdout);
    assert_eq!(ran.report["outcome"], "failed part-way", "{}", ran.stdout);
    assert_eq!(ran.code, Some(5));
    assert!(ran.report["why"].as_str().unwrap_or("").contains("gives the marketplace no name"), "{}", ran.stdout);
    assert!(!ran.stdout.contains("not built"), "the reason is the step that failed: {}", ran.stdout);
    // Its version, and its list of plugins read for looking; none of the plugin's four calls.
    assert_eq!(m.calls("claude"), vec![vec!["--version".to_string()], PLUGIN_LIST.map(str::to_string).to_vec()]);
}

// The four settings are taken from the folder's own list and from what was found: a second entry and another
// place for the PlayBook, named only in the made-up folder's list, are written.
#[test]
fn the_four_settings_follow_the_made_up_folders_own_list() {
    let m = whole_machine("d-own-list");
    let at = in_folder(&m.cope, LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    list["pieces"][2]["place"] = json!("books/a zorp book");
    list["after_map_change"].as_array_mut().unwrap().push(json!({ "name": "zorp the map", "program": "git", "tool": "tools/zorp.tool", "args": ["--all", "{bundle}", "two words"] }));
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
    fs::create_dir_all(in_folder(&m.cope, "books/a zorp book")).unwrap();
    fs::write(in_folder(&m.cope, "tools/zorp.tool"), "made up\n").unwrap();
    let ran = install(&m);
    let defaults: Value = serde_json::from_str(&fs::read_to_string(defaults_at(&m)).unwrap_or_else(|_| panic!("{}", ran.stdout))).unwrap();
    let (cope_s, path_s) = (slashed(&m.cope), slashed(&m.path));
    assert_eq!(defaults["playbook"], json!(format!("{cope_s}/books/a zorp book")));
    assert_eq!(defaults["after_map_change"][1], json!({ "name": "zorp the map", "program": format!("{path_s}/git.exe"), "args": [format!("{cope_s}/tools/zorp.tool"), "--all", "{bundle}", "two words"] }));
    assert_eq!(defaults["after_map_change"].as_array().unwrap().len(), 2);
}

// The agent host found at its usual place under the home folder is the one written.
#[test]
fn claude_found_at_its_usual_place_under_the_home_folder_is_the_host_program_written() {
    let m = whole_machine("d-usual-place");
    m.take_away("claude");
    m.put_standin_in_home(".local/bin", "claude");
    install(&m);
    let defaults: Value = serde_json::from_str(&fs::read_to_string(defaults_at(&m)).unwrap()).unwrap();
    assert_eq!(defaults["host"]["program"], json!(format!("{}/.local/bin/claude.exe", slashed(&m.home))));
}

// A defaults file that is already there and is not this folder's, its 'playbook' setting naming no place inside a
// COPE folder, is the person's own: it is left byte for byte, the report says 'not written' for every file, and the
// install stops as it does for COPE from another folder, with nothing written. One that is this folder's is tested
// in install_again.rs, and the word to replace in install_other_folder.rs.
#[test]
fn a_defaults_file_that_is_already_there_is_left_as_it_is_and_reported_not_written() {
    let m = whole_machine("d-already");
    fs::write(defaults_at(&m), "{ \"playbook\": \"somewhere of the person's own\" }\n").unwrap();
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let ran = install(&m);
    assert!(listing(&m.home) == home, "the made-up home is byte for byte as before");
    assert_eq!(ran.report["files"], json!([{ "name": "the defaults file", "state": "not written", "path": defaults_at(&m) }, { "name": "the plugin's server file", "state": "not written", "path": in_folder(&m.cope, "plugin/.mcp.json") }, { "name": "the command file", "state": "not written", "path": in_folder(&m.home, ".claude/commands/cope.md") }]), "{}", ran.stdout);
    assert!(listing(&m.cope) == cope, "no step was gone through");
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(4), Some("not installed: COPE is installed from another folder")), "{}", ran.stdout);
    assert_eq!(ran.report["the_persons_own"], json!(["the defaults file"]), "{}", ran.stdout);
}

// A template that cannot be read as settings, or no home folder to write under: nothing is written.
#[test]
fn with_a_template_that_is_not_settings_or_with_no_home_folder_nothing_is_written_and_the_run_fails_part_way() {
    let m = whole_machine("d-bad-template");
    fs::write(in_folder(&m.cope, TEMPLATE), "[ \"a list, not settings\" ]\n").unwrap();
    let home = listing(&m.home);
    let ran = install(&m);
    assert!(listing(&m.home) == home, "the made-up home is byte for byte as before");
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    assert_eq!(ran.report["files"], json!([{ "name": "the defaults file", "state": "not written", "path": defaults_at(&m) }, { "name": "the plugin's server file", "state": "not written", "path": in_folder(&m.cope, "plugin/.mcp.json") }, { "name": "the command file", "state": "not written", "path": in_folder(&m.home, ".claude/commands/cope.md") }]), "{}", ran.stdout);
    assert!(ran.report["why"].as_str().unwrap().contains("defaults.template.json"), "{}", ran.stdout);

    let m = whole_machine("d-no-home");
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let ran = install_as(&m, |c| {
        c.env_remove("USERPROFILE").env_remove("HOME");
    });
    assert!(listing(&m.home) == home && listing(&m.cope) == cope);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    assert_eq!(ran.report["files"], json!([{ "name": "the defaults file", "state": "not written", "path": null }, { "name": "the plugin's server file", "state": "not written", "path": in_folder(&m.cope, "plugin/.mcp.json") }, { "name": "the command file", "state": "not written", "path": null }]), "{}", ran.stdout);
}

// A template whose 'host' is there and is not a set of settings cannot be given the program's path. That is a
// failure the report says, with nothing written: the run does not stop with no report.
#[test]
fn a_template_whose_host_is_not_a_set_of_settings_is_a_failure_with_a_report_and_nothing_written() {
    for (n, host) in [json!("zorp"), json!(["zorp"]), json!(7)].into_iter().enumerate() {
        let m = whole_machine(&format!("d-host-not-settings-{n}"));
        fs::write(in_folder(&m.cope, TEMPLATE), json!({ "cards": "map", "host": host }).to_string()).unwrap();
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{host}: {}", ran.stdout);
        let why = ran.report["why"].as_str().unwrap();
        assert!(why.contains("'host'") && why.contains("defaults.template.json") && why.contains("not a set of settings"), "{host}: {why}");
        assert_eq!(ran.report["files"][0], json!({ "name": "the defaults file", "state": "not written", "path": defaults_at(&m) }), "{host}: {}", ran.stdout);
        assert!(listing(&m.home) == home && listing(&m.cope) == cope, "{host}: nothing is written");
    }
    // A 'host' that is a set of settings keeps what it holds, and is given the program.
    let m = whole_machine("d-host-settings");
    fs::write(in_folder(&m.cope, TEMPLATE), json!({ "cards": "map", "host": { "zorp": "blenda" } }).to_string()).unwrap();
    install(&m);
    let defaults: Value = serde_json::from_str(&fs::read_to_string(defaults_at(&m)).unwrap()).unwrap();
    assert_eq!(defaults["host"], json!({ "zorp": "blenda", "program": format!("{}/claude.exe", slashed(&m.path)) }));
}

// A write that fails after folders were made for it leaves nothing behind: the folders the run made are removed,
// and no part of a file is left. The name the list gives here cannot be a file's name, so the folders on the way
// to it are made and the file itself cannot be.
#[test]
fn where_the_defaults_file_cannot_be_written_the_folders_the_run_made_for_it_are_removed() {
    let m = whole_machine("d-cannot-write");
    let at = in_folder(&m.cope, LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    list["defaults_file"] = json!(".cope/made by the run/deeper/zorp*.json");
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
    let home = listing(&m.home);
    let ran = install(&m);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
    assert_eq!(ran.report["files"][0]["state"], "not written", "{}", ran.stdout);
    assert!(ran.report["why"].as_str().unwrap().contains("could not be written"), "{}", ran.stdout);
    assert!(listing(&m.home) == home, "the made-up home is byte for byte as before: {:?}", listing(&m.home).keys().collect::<Vec<_>>());
}
