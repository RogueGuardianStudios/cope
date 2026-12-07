//! The install program's look-only run, `cope-gate install --look`: spec 06, "Looking before anything is written",
//! and the first part of "The report" and of "Every path comes from the machine it runs on".
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, and a made-up PATH folder of stand-in programs. Then the one report on standard output
//! and the ending code are read. Nothing here reaches inside the Gate, the real home folder is never read or
//! written, and no real program of the five is ever run.

mod common;

use common::machine::{answer, endings, in_folder, listing, machine, whole_machine, Machine, LIST, NEEDS, PIECES, PLUGIN_LIST};
use common::GATE;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The file that ships, as it is in the repository.
fn shipped_list() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("tools").join("install").join("install.json")
}

/// What one run came to: its ending code, the report it printed, and its standard output as it was.
struct Ran {
    code: Option<i32>,
    report: Value,
    stdout: String,
}

/// Run a Gate on the made-up machine with these arguments, and see that the made-up home and the made-up COPE
/// folder are byte for byte the same after the run as before it.
fn run_as(m: &Machine, gate: &Path, args: &[&str], change: impl FnOnce(&mut std::process::Command)) -> Ran {
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let mut command = m.command(gate);
    command.args(args).current_dir(&m.path).stdin(std::process::Stdio::null());
    change(&mut command);
    let out = command.output().unwrap();
    assert!(listing(&m.home) == home, "the made-up home was changed by {args:?}");
    assert!(listing(&m.cope) == cope, "the made-up COPE folder was changed by {args:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    Ran { code: out.status.code(), report: serde_json::from_str(&stdout).unwrap_or(Value::Null), stdout }
}

/// The look-only run, with the COPE folder named.
fn look(m: &Machine) -> Ran {
    let folder = m.cope.to_string_lossy().to_string();
    run_as(m, Path::new(GATE), &["install", "--look", "--folder", &folder], |_| {})
}

/// The report's entry for the program, or the piece, of this name.
fn entry<'a>(report: &'a Value, list: &str, name: &str) -> &'a Value {
    report[list].as_array().unwrap_or_else(|| panic!("the report holds a list '{list}': {report}")).iter().find(|e| e["name"] == name).unwrap_or_else(|| panic!("'{list}' holds '{name}': {report}"))
}

// The spec's behaviour 5: "once with all five there".
#[test]
fn with_all_there_each_of_the_five_programs_and_the_yaml_library_is_found_with_its_full_path_and_the_version_it_printed() {
    let m = whole_machine("all-there");
    let ran = look(&m);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    for (name, standin, _, _, version) in NEEDS {
        assert_eq!(entry(&ran.report, "programs", name), &json!({ "name": name, "state": "found", "path": m.standin(standin), "version": version }));
    }
    assert_eq!(ran.report["programs"].as_array().unwrap().len(), 6, "{}", ran.stdout);
    assert_eq!(ran.report["missing"], json!([]));
}

/// The line the file that ships gives for getting the program of this name.
fn shipped_line(name: &str) -> String {
    let list: Value = serde_json::from_str(&fs::read_to_string(shipped_list()).unwrap()).unwrap();
    let line = list["needs"].as_array().unwrap().iter().find(|need| need["name"] == name).unwrap_or_else(|| panic!("the file that ships names '{name}'"))["get"].as_str().unwrap().to_string();
    assert!(line.len() > 10, "the line for '{name}' says how to get it: {line:?}");
    line
}

fn missing_with_its_line(report: &Value, name: &str) {
    assert_eq!(entry(report, "programs", name), &json!({ "name": name, "state": "missing", "get": shipped_line(name) }));
}

// The spec's behaviour 5: "once for each one taken away". That the PATH the run was given is walked and nothing
// else is shown by the test of a program beside the Gate, further down; no test here needs a real program on the
// machine it is run on.
#[test]
fn each_of_the_five_taken_away_in_turn_is_missing_with_its_line_word_for_word() {
    for (taken, standin) in [("Claude Code", "claude"), ("git", "git"), ("Beads", "bd"), ("Python", "python"), ("Node", "node")] {
        let m = whole_machine(&format!("taken-{standin}"));
        m.take_away(standin);
        let ran = look(&m);
        assert_eq!(ran.code, Some(0), "{taken}: {}", ran.stdout);
        missing_with_its_line(&ran.report, taken);
        // The others are found as before. The YAML library goes with the Python that would have loaded it.
        let mut gone = vec![taken];
        if standin == "python" {
            gone.push("the YAML library for Python");
            missing_with_its_line(&ran.report, "the YAML library for Python");
        }
        for (name, other, _, _, version) in NEEDS {
            if !gone.contains(&name) {
                assert_eq!(entry(&ran.report, "programs", name), &json!({ "name": name, "state": "found", "path": m.standin(other), "version": version }), "with {taken} taken away");
            }
        }
        assert_eq!(ran.report["missing"], json!(gone), "with {taken} taken away");
        assert_eq!(m.calls(standin), Vec::<Vec<String>>::new(), "nothing of that name was run");
    }
}

// The spec's behaviour 5: "once with a Python that cannot load the YAML library".
#[test]
fn with_a_python_that_cannot_load_the_yaml_library_the_library_is_missing_with_its_line_and_python_is_found() {
    let m = whole_machine("no-yaml");
    m.tell("python", &["-c"], answer("", "ModuleNotFoundError: No module named 'yaml'\n", 1));
    let ran = look(&m);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    missing_with_its_line(&ran.report, "the YAML library for Python");
    assert_eq!(entry(&ran.report, "programs", "Python"), &json!({ "name": "Python", "state": "found", "path": m.standin("python"), "version": "Python 3.99.4" }));
    assert_eq!(ran.report["missing"], json!(["the YAML library for Python"]));
    // The library was looked for by having that Python load it: the stand-in was called with the command the file gives.
    assert_eq!(m.calls("python"), vec![vec!["--version".to_string()], vec!["-c".to_string(), "import yaml; print(yaml.__version__)".to_string()]]);
}

// The spec's behaviour 5: "once with a file named as a program that cannot run".
#[test]
fn a_file_that_is_not_a_program_named_as_a_program_on_the_path_counts_as_missing() {
    for (name, standin) in [("Node", "node"), ("Claude Code", "claude")] {
        let m = whole_machine(&format!("not-a-program-{standin}"));
        m.put_not_a_program(standin);
        assert!(m.standin(standin).is_file());
        let ran = look(&m);
        assert_eq!(ran.code, Some(0), "{}", ran.stdout);
        missing_with_its_line(&ran.report, name);
        assert_eq!(ran.report["missing"], json!([name]));
    }
}

/// Add a need to the made-up folder's own list of what COPE needs.
fn add_need(m: &Machine, need: Value) {
    let at = in_folder(&m.cope, LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    list["needs"].as_array_mut().unwrap().push(need);
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
}

const SIXTH_LINE: &str = "Ask the made-up shop on Zorp Street for a zorp, and say Blenda sent you.";

fn sixth() -> Value {
    json!({ "name": "Zorp", "command": ["zorp", "--show", "two words"], "get": SIXTH_LINE })
}

// The Gate takes the list of what COPE needs from the file in the folder: a sixth program that only the made-up
// folder's file names is looked for and reported.
#[test]
fn a_sixth_needed_program_named_only_in_the_made_up_folders_file_is_looked_for_and_reported() {
    let m = whole_machine("sixth");
    add_need(&m, sixth());
    let ran = look(&m);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(entry(&ran.report, "programs", "Zorp"), &json!({ "name": "Zorp", "state": "missing", "get": SIXTH_LINE }));
    assert_eq!(ran.report["missing"], json!(["Zorp"]));

    m.put_standin("zorp");
    m.tell("zorp", &["--show"], answer("\n  zorp 7 of 9  \nand a second line\n", "", 0));
    let ran = look(&m);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(entry(&ran.report, "programs", "Zorp"), &json!({ "name": "Zorp", "state": "found", "path": m.standin("zorp"), "version": "zorp 7 of 9" }));
    assert_eq!(ran.report["programs"].as_array().unwrap().len(), 7);
    assert_eq!(ran.report["missing"], json!([]));
    assert_eq!(m.calls("zorp"), vec![vec!["--show".to_string(), "two words".to_string()]], "it was run once, with the command the file gives");
}

/// Put a copy of the built Gate at its place in the made-up COPE folder, and give that place.
fn put_gate(m: &Machine) -> PathBuf {
    let at = in_folder(&m.cope, "bin/cope-gate.exe");
    fs::copy(GATE, &at).unwrap();
    at
}

// A program is looked for in the folders of the PATH and nowhere else. Handed a bare name, Windows also looks in
// the folder the starting program sits in and in the folder it was started in; a program that is in both of
// those, and not on the PATH, is missing.
#[test]
fn a_program_beside_the_gate_and_in_the_folder_it_was_started_in_and_not_on_the_path_is_missing() {
    let m = whole_machine("beside-the-gate");
    add_need(&m, sixth());
    let gate = put_gate(&m);
    let beside = gate.with_file_name(format!("zorp{}", std::env::consts::EXE_SUFFIX));
    fs::copy(common::machine::STANDIN, &beside).unwrap();
    m.tell("zorp", &["--show"], answer("zorp 7 of 9\n", "", 0));
    let folder = m.cope.to_string_lossy().to_string();
    let started_in = gate.parent().unwrap().to_path_buf();
    let ran = run_as(&m, &gate, &["install", "--look", "--folder", &folder], |c| {
        c.current_dir(&started_in);
    });
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(entry(&ran.report, "programs", "Zorp"), &json!({ "name": "Zorp", "state": "missing", "get": SIXTH_LINE }));
    assert_eq!(m.calls("zorp"), Vec::<Vec<String>>::new(), "the program that is not on the PATH was not run");
}

const USUAL_PLACE: &str = ".local/bin";

// Claude Code is looked for on the PATH and then at the usual place under the home folder.
#[test]
fn claude_is_found_at_the_usual_place_under_the_home_folder_when_it_is_not_on_the_path() {
    let m = whole_machine("usual-place");
    m.take_away("claude");
    let at = m.put_standin_in_home(USUAL_PLACE, "claude");
    assert_eq!(at, m.home.join(".local").join("bin").join("claude.exe"));
    let ran = look(&m);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(entry(&ran.report, "programs", "Claude Code"), &json!({ "name": "Claude Code", "state": "found", "path": at, "version": "2.99.1 (Claude Code)" }));
    assert_eq!(ran.report["missing"], json!([]));
    // With nothing missing it is asked for its version and then, once, for its list of plugins, and nothing else.
    assert_eq!(m.calls("claude"), vec![vec!["--version".to_string()], PLUGIN_LIST.map(str::to_string).to_vec()]);

    // On the PATH as well, the one on the PATH is the one found.
    m.put_standin("claude");
    let ran = look(&m);
    assert_eq!(entry(&ran.report, "programs", "Claude Code")["path"], json!(m.standin("claude")));

    // A file there that is not a program counts as missing, as one on the PATH does.
    m.take_away("claude");
    fs::write(&at, "this is not a program\n").unwrap();
    let ran = look(&m);
    missing_with_its_line(&ran.report, "Claude Code");
}

// Only Claude Code has a usual place: no other program is looked for under the home folder.
#[test]
fn a_program_that_is_not_claude_is_not_looked_for_at_the_usual_place() {
    let m = whole_machine("usual-place-others");
    for standin in ["git", "bd", "python", "node"] {
        m.take_away(standin);
        m.put_standin_in_home(USUAL_PLACE, standin);
    }
    let ran = look(&m);
    assert_eq!(ran.report["missing"], json!(["git", "Beads", "Python", "Node", "the YAML library for Python"]), "{}", ran.stdout);
    for standin in ["git", "bd", "python", "node"] {
        assert_eq!(m.calls(standin), Vec::<Vec<String>>::new());
    }
}

// The home folder is read as the Gate reads it everywhere else: from USERPROFILE, and then from HOME.
#[test]
fn the_home_folder_is_read_from_userprofile_and_then_from_home() {
    let m = whole_machine("home-names");
    m.take_away("claude");
    let at = m.put_standin_in_home(USUAL_PLACE, "claude");
    let folder = m.cope.to_string_lossy().to_string();
    let args = ["install", "--look", "--folder", folder.as_str()];
    let found = json!({ "name": "Claude Code", "state": "found", "path": at, "version": "2.99.1 (Claude Code)" });
    let elsewhere = m.path.join("no such home");

    // USERPROFILE is read first: HOME names a folder that is not there.
    let ran = run_as(&m, Path::new(GATE), &args, |c| {
        c.env("HOME", &elsewhere);
    });
    assert_eq!(entry(&ran.report, "programs", "Claude Code"), &found);
    assert_eq!(ran.report["home"], json!(m.home));

    // With USERPROFILE naming the folder that is not there, HOME is not read in its place.
    let ran = run_as(&m, Path::new(GATE), &args, |c| {
        c.env("USERPROFILE", &elsewhere);
    });
    missing_with_its_line(&ran.report, "Claude Code");
    assert_eq!(ran.report["home"], json!(elsewhere));

    // With no USERPROFILE, HOME is read.
    let ran = run_as(&m, Path::new(GATE), &args, |c| {
        c.env_remove("USERPROFILE");
    });
    assert_eq!(entry(&ran.report, "programs", "Claude Code"), &found);
    assert_eq!(ran.report["home"], json!(m.home));

    // With neither, no home folder is known and none is made up: Claude Code is missing.
    let ran = run_as(&m, Path::new(GATE), &args, |c| {
        c.env_remove("USERPROFILE").env_remove("HOME");
    });
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    missing_with_its_line(&ran.report, "Claude Code");
    assert_eq!(ran.report["home"], Value::Null);
}

/// Take a piece out of the made-up COPE folder, file or folder.
fn take_piece_away(m: &Machine, place: &str) {
    let at = in_folder(&m.cope, place);
    if at.is_dir() {
        fs::remove_dir_all(&at).unwrap();
    } else {
        fs::remove_file(&at).unwrap();
    }
}

// The spec's behaviour 5: "It checks that the folder's own pieces are there: the Gate, the Runner PlayBook, the
// WorkBooks, the two map tools the defaults name, the template." And the three files the install cannot finish
// without, which are pieces too: the marketplace file, the plugin's own file and the text of the plugin's command.
#[test]
fn each_piece_of_the_folder_is_found_and_taken_away_in_turn_is_reported_missing() {
    let m = whole_machine("pieces");
    let ran = look(&m);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    for (name, place, _) in PIECES {
        assert_eq!(entry(&ran.report, "pieces", name), &json!({ "name": name, "state": "found", "path": in_folder(&m.cope, place) }));
    }
    assert_eq!(ran.report["pieces"].as_array().unwrap().len(), 9, "{}", ran.stdout);
    assert_eq!(ran.report["missing"], json!([]));

    for (taken, place, _) in PIECES {
        let m = whole_machine(&format!("piece-{}", place.replace(['/', '.'], "-")));
        take_piece_away(&m, place);
        let ran = look(&m);
        assert_eq!(ran.code, Some(0), "{taken}: {}", ran.stdout);
        for (name, place, _) in PIECES {
            let state = if name == taken { "missing" } else { "found" };
            assert_eq!(entry(&ran.report, "pieces", name), &json!({ "name": name, "state": state, "path": in_folder(&m.cope, place) }), "with {taken} taken away");
        }
        assert_eq!(ran.report["missing"], json!([taken]), "with {taken} taken away");
        assert_eq!(ran.report["programs"].as_array().unwrap().iter().filter(|p| p["state"] == "found").count(), 6, "the programs are found all the same");
    }
}

// A folder where a file is to be, or a file where a folder is to be, is not the piece.
#[test]
fn a_folder_in_a_files_place_and_a_file_in_a_folders_place_are_reported_missing() {
    let m = whole_machine("pieces-wrong-kind");
    take_piece_away(&m, "defaults.template.json");
    fs::create_dir_all(in_folder(&m.cope, "defaults.template.json")).unwrap();
    take_piece_away(&m, "workbooks");
    fs::write(in_folder(&m.cope, "workbooks"), "a file\n").unwrap();
    let ran = look(&m);
    assert_eq!(ran.report["missing"], json!(["defaults_template", "workbooks"]), "{}", ran.stdout);
}

// Without the file that names the pieces and the programs, the run cannot look. It says so in one report, writes
// nothing, runs no program, and ends with the code for something missing.
#[test]
fn where_the_file_that_names_what_cope_needs_is_not_there_or_cannot_be_read_the_run_says_it_cannot_look() {
    for unreadable in [false, true] {
        let m = whole_machine(&format!("no-list-{unreadable}"));
        if unreadable {
            fs::write(in_folder(&m.cope, LIST), "{ this is not JSON").unwrap();
        } else {
            take_piece_away(&m, LIST);
        }
        let ran = look(&m);
        assert_eq!(ran.code, Some(3), "{}", ran.stdout);
        let why = ran.report["cannot_look"].as_str().unwrap_or_else(|| panic!("the report says why it cannot look: {}", ran.stdout));
        assert!(why.contains(&in_folder(&m.cope, LIST).to_string_lossy().to_string()), "{why}");
        assert_eq!(ran.report["folder"], json!(m.cope));
        for standin in ["claude", "git", "bd", "python", "node"] {
            assert_eq!(m.calls(standin), Vec::<Vec<String>>::new());
        }
    }
}

// Without --folder, the COPE folder is the parent of the folder the running Gate sits in: the shipped Gate sits at
// bin/cope-gate.exe in the COPE folder.
#[test]
fn the_cope_folder_is_found_from_the_running_gates_own_place_when_no_folder_is_named() {
    let m = whole_machine("own-place");
    let gate = put_gate(&m);
    let ran = run_as(&m, &gate, &["install", "--look"], |_| {});
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(ran.report["folder"], json!(m.cope));
    assert_eq!(entry(&ran.report, "pieces", "gate"), &json!({ "name": "gate", "state": "found", "path": gate }));
    assert_eq!(ran.report["missing"], json!([]));
    assert_eq!(ran.report["pieces"].as_array().unwrap().len(), 9);
    assert_eq!(ran.report["programs"].as_array().unwrap().len(), 6);
}

/// Every string a JSON value holds, keys and all.
fn strings(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::String(text) => into.push(text.clone()),
        Value::Array(list) => list.iter().for_each(|v| strings(v, into)),
        Value::Object(map) => map.iter().for_each(|(key, v)| {
            into.push(key.clone());
            strings(v, into);
        }),
        _ => {}
    }
}

/// Every path a text holds, each from where it begins to the end of the text: a drive letter, a colon and a slash
/// of either kind, or two backslashes at the start. The address of a page on the web is not one.
fn paths_in(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut found: Vec<&str> = (0..b.len().saturating_sub(2))
        .filter(|&i| b[i].is_ascii_alphabetic() && b[i + 1] == b':' && (b[i + 2] == b'\\' || b[i + 2] == b'/'))
        .filter(|&i| !(b[i + 2] == b'/' && b.get(i + 3) == Some(&b'/')))
        .filter(|&i| i == 0 || !b[i - 1].is_ascii_alphanumeric())
        .map(|i| &text[i..])
        .collect();
    if text.starts_with("\\\\") || text.starts_with('/') {
        found.push(text);
    }
    found
}

// The spec's behaviour 14: the program holds no path of its own. Every path in the report is under the made-up
// home, the made-up COPE folder or the made-up PATH folder.
#[test]
fn the_report_holds_no_path_that_is_not_under_the_made_up_home_the_made_up_cope_folder_or_the_made_up_path_folder() {
    assert_eq!(paths_in("see https://made.up/a and D:\\other\\place"), vec!["D:\\other\\place"], "the search finds a path and passes over an address");
    assert_eq!(paths_in("at c:/other/place"), vec!["c:/other/place"]);
    assert_eq!(paths_in("\\\\server\\share"), vec!["\\\\server\\share"]);

    // One run that reports as much as a run can: Claude Code at the usual place, a sixth program that is missing,
    // a piece that is missing, and the folder found from the Gate's own place.
    let m = whole_machine("no-other-path");
    m.take_away("claude");
    m.put_standin_in_home(USUAL_PLACE, "claude");
    add_need(&m, sixth());
    take_piece_away(&m, "workbooks");
    let gate = put_gate(&m);
    let named = look(&m);
    let own_place = run_as(&m, &gate, &["install", "--look"], |_| {});
    let roots = [&m.home, &m.cope, &m.path].map(|root| root.to_string_lossy().to_string());
    for ran in [named, own_place] {
        assert_eq!(ran.report["missing"], json!(["Zorp", "workbooks"]), "{}", ran.stdout);
        let mut all = Vec::new();
        strings(&ran.report, &mut all);
        let paths: Vec<&str> = all.iter().flat_map(|text| paths_in(text)).collect();
        // The folder, the home, five programs and the library found, nine pieces, and the three places outside the folder.
        assert_eq!(paths.len(), 20, "{paths:?}");
        for path in paths {
            assert!(roots.iter().any(|root| Path::new(path).starts_with(root)), "the report holds {path:?}, which is under none of {roots:?}");
        }
    }
}

// The spec's behaviour 11: "one report, in a form a program can read, and nothing else on its standard output".
#[test]
fn standard_output_is_one_json_value_and_nothing_else_whatever_was_found() {
    let whole = whole_machine("one-json-whole");
    let lacking = whole_machine("one-json-lacking");
    lacking.take_away("bd");
    lacking.put_not_a_program("node");
    take_piece_away(&lacking, "playbooks/runner");
    let no_list = whole_machine("one-json-no-list");
    take_piece_away(&no_list, LIST);
    for (m, code) in [(&whole, 0), (&lacking, 0), (&no_list, 3)] {
        let ran = look(m);
        assert_eq!(ran.code, Some(code), "{}", ran.stdout);
        // The whole of standard output reads as one value: anything before or after it would not.
        let read: Value = serde_json::from_str(&ran.stdout).unwrap_or_else(|why| panic!("standard output is one JSON value ({why}): {:?}", ran.stdout));
        assert!(read.is_object(), "{}", ran.stdout);
        assert_eq!(read["run"], "look");
    }
}

// The ending codes: 0 for a look-only run that could look, and 2 for wrong usage, which prints no report.
#[test]
fn a_word_install_does_not_know_and_a_folder_word_with_no_folder_end_with_code_2_and_no_report() {
    let m = whole_machine("usage");
    let folder = m.cope.to_string_lossy().to_string();
    for args in [vec!["install", "--look", "--nope"], vec!["install", "--folder"], vec!["install", "--look", "--folder", ""], vec!["install", "look"]] {
        let ran = run_as(&m, Path::new(GATE), &args, |_| {});
        assert_eq!(ran.code, Some(2), "{args:?}");
        assert_eq!(ran.stdout, "", "{args:?}");
    }
    for standin in ["claude", "git", "bd", "python", "node"] {
        assert_eq!(m.calls(standin), Vec::<Vec<String>>::new());
    }
    // The words may come in any order, and the word to replace is known.
    let ran = run_as(&m, Path::new(GATE), &["install", "--folder", &folder, "--replace", "--look"], |_| {});
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(ran.report["folder"], json!(m.cope));
}

// The usage text of the Gate names the command and its three words.
#[test]
fn the_gates_usage_text_names_the_install_command() {
    let m = machine("usage-text", &[]);
    let out = m.command(GATE).arg("no-such-command").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let said = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(said.contains("cope-gate install [--look] [--replace] [--folder <COPE folder>]"), "{said}");
}

// A folder named in part is made whole from the folder the run was started in.
#[test]
fn a_folder_named_from_the_folder_the_run_was_started_in_is_reported_whole() {
    let m = whole_machine("folder-in-part");
    let started_in = m.cope.parent().unwrap().to_path_buf();
    let ran = run_as(&m, Path::new(GATE), &["install", "--look", "--folder", "a cope"], |c| {
        c.current_dir(&started_in);
    });
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    assert_eq!(ran.report["folder"], json!(m.cope));
    assert_eq!(ran.report["missing"], json!([]));
}

// The ending codes and the outcomes, each by its exact value: these are fixed for every later ticket.
#[test]
fn the_ending_codes_are_0_2_3_4_and_5_and_each_outcome_has_its_words() {
    use cope_gate::install as i;
    assert_eq!((i::DONE, i::WRONG_USAGE, i::SOMETHING_MISSING, i::FROM_ANOTHER_FOLDER, i::PART_WAY), (0, 2, 3, 4, 5));
    assert_eq!(i::INSTALLED, "installed");
    assert_eq!(i::NOT_INSTALLED_MISSING, "not installed: something is missing");
    assert_eq!(i::NOT_INSTALLED_OTHER_FOLDER, "not installed: COPE is installed from another folder");
    assert_eq!(i::FAILED_PART_WAY, "failed part-way");
    // Each outcome has the one code that goes with it.
    assert_eq!([i::INSTALLED, i::NOT_INSTALLED_MISSING, i::NOT_INSTALLED_OTHER_FOLDER, i::FAILED_PART_WAY].map(i::code_of), [Some(0), Some(3), Some(4), Some(5)]);
    assert_eq!(i::code_of("anything else"), None);
}

// Asked to install with something missing, the run writes nothing (`run_as` compares the home and the folder) and
// says so with code 3. With nothing missing it no longer writes nothing: it writes the defaults file under the
// made-up home, and that file alone. The step after it, the plugin, fails here before it writes or calls anything,
// because this made-up COPE folder holds no marketplace file, so the outcome is 'failed part-way' with code 5 and
// the plugin's server file is 'not written'. What the files hold is tested in install_defaults.rs and
// install_plugin.rs.
#[test]
fn asked_to_install_the_run_writes_nothing_with_something_missing_code_3_and_the_defaults_file_alone_with_nothing_missing() {
    let m = whole_machine("install-asked");
    let folder = m.cope.to_string_lossy().to_string();
    m.take_away("bd");
    let ran = run_as(&m, Path::new(GATE), &["install", "--folder", &folder], |_| {});
    assert_eq!(ran.code, Some(3), "{}", ran.stdout);
    assert_eq!(ran.report["outcome"], "not installed: something is missing");
    assert_eq!(ran.report["run"], "install");
    missing_with_its_line(&ran.report, "Beads");
    for standin in ["claude", "git", "python", "node"] {
        assert!(m.calls(standin).iter().all(|call| call.len() <= 2 && (call[0] == "--version" || call[0] == "-c")), "{standin} was asked for its version and nothing else: {:?}", m.calls(standin));
    }

    // With nothing missing. The template is to be one that can be read as settings.
    m.put_standin("bd");
    fs::write(in_folder(&m.cope, "defaults.template.json"), "{ \"cards\": \"map\" }
").unwrap();
    let cope = listing(&m.cope);
    assert!(listing(&m.home).is_empty());
    let out = m.command(GATE).args(["install", "--folder", &folder]).current_dir(&m.path).stdin(std::process::Stdio::null()).output().unwrap();
    let report: Value = serde_json::from_slice(&out.stdout).expect("standard output is one JSON value and nothing else");
    assert_eq!(out.status.code(), Some(5), "{report}");
    assert_eq!(report["outcome"], "failed part-way");
    assert_eq!(report["run"], "install");
    assert_eq!(report["missing"], json!([]));
    assert_eq!(report["files"], json!([{ "name": "the defaults file", "state": "written", "path": m.home.join(".cope").join("defaults.json") }, { "name": "the plugin's server file", "state": "not written", "path": in_folder(&m.cope, "plugin/.mcp.json") }, { "name": "the command file", "state": "not written", "path": in_folder(&m.home, ".claude/commands/cope.md") }]));
    assert_eq!(listing(&m.home).keys().collect::<Vec<_>>(), [".cope/", ".cope/defaults.json"], "the defaults file and nothing else was written under the made-up home");
    assert!(listing(&m.cope) == cope, "the made-up COPE folder is as before");
}

// What the file that ships holds, as the ticket gives it.
#[test]
fn the_file_that_ships_holds_the_places_of_the_folders_pieces_the_two_entries_for_the_defaults_and_the_five_programs() {
    let list: Value = serde_json::from_str(&fs::read_to_string(shipped_list()).unwrap()).unwrap();
    assert_eq!(
        list["pieces"],
        json!([
            { "name": "gate", "said": "the Gate program", "place": "bin/cope-gate.exe", "is": "file" },
            { "name": "defaults_template", "said": "the template of the defaults", "place": "defaults.template.json", "is": "file" },
            { "name": "playbook", "said": "the Runner PlayBook", "place": "playbooks/runner", "is": "folder" },
            { "name": "workbooks", "said": "the WorkBooks", "place": "workbooks", "is": "folder" },
            { "name": "plugin_marketplace", "said": "the marketplace file", "place": ".claude-plugin/marketplace.json", "is": "file" },
            { "name": "plugin_manifest", "said": "the plugin's own file", "place": "plugin/.claude-plugin/plugin.json", "is": "file" },
            { "name": "plugin_command_text", "said": "the text of the /cope command", "place": "plugin/commands/cope.md", "is": "file" },
        ])
    );
    assert_eq!(list["map_checks"], json!([{ "name": "the cards are OKF", "said": "the tool that checks the cards", "program": "python", "tool": "tools/okf/check.py", "args": ["{bundle}"] }]));
    assert_eq!(list["after_map_change"], json!([{ "name": "write the indexes", "said": "the tool that writes the indexes", "program": "node", "tool": "tools/okf/index.mjs", "args": ["{bundle}"] }]));
    let needs = list["needs"].as_array().unwrap();
    let commands: Vec<(&str, Value)> = needs.iter().map(|need| (need["name"].as_str().unwrap(), need["command"].clone())).collect();
    assert_eq!(
        commands,
        vec![
            ("Claude Code", json!(["claude", "--version"])),
            ("git", json!(["git", "--version"])),
            ("Beads", json!(["bd", "--version"])),
            ("Python", json!(["python", "--version"])),
            ("Node", json!(["node", "--version"])),
            ("the YAML library for Python", json!(["python", "-c", "import yaml; print(yaml.__version__)"])),
        ]
    );
    for need in needs {
        let line = need["get"].as_str().unwrap();
        assert!(line.len() > 10 && !line.contains('\n'), "each has one line that says how to get it: {line:?}");
        assert_eq!(need.as_object().unwrap().len(), 3, "an entry holds its name, its command and its line, the agent host's like the others: {need}");
    }
    // The two tools the file names are in the repository at those places.
    let repo = shipped_list().parent().unwrap().parent().unwrap().parent().unwrap().to_path_buf();
    for tool in ["tools/okf/check.py", "tools/okf/index.mjs"] {
        assert!(in_folder(&repo, tool).is_file(), "{tool}");
    }
    assert!(in_folder(&repo, "playbooks/runner").is_dir() && in_folder(&repo, "workbooks").is_dir());
}

// The Gate's code names no PlayBook, no tool, no language and no program but the agent host, and the only place
// inside the folder it holds is that of the file that names the others. It may hold the four names the file gives
// the folder's pieces, to look a piece up.
#[test]
fn the_install_programs_code_names_no_program_but_the_agent_host_no_tool_no_playbook_and_no_place_in_the_folder_but_the_lists() {
    let source = include_str!("../src/install.rs").to_lowercase();
    assert!(source.contains(&format!("\"{LIST}\"")), "the code holds the place of the file that ships");
    let words: Vec<&str> = source.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).collect();
    // The last is held as two halves, as the Gate's own search of its code holds it.
    let one_playbook = ["gril", "ling"].concat();
    for name in ["git", "bd", "beads", "python", "py", "pip", "node", "nodejs", "js", "mjs", "yaml", "pyyaml", "okf", "bundle", "runner", "charting", one_playbook.as_str(), "playbooks", "bin"] {
        // "bin" stands in the agent host's usual place and nowhere else.
        let allowed = if name == "bin" { 1 } else { 0 };
        assert_eq!(words.iter().filter(|word| **word == name).count(), allowed, "the install program's code holds the word '{name}'");
    }
    // Every text in the code that holds a slash or names a file by its ending is one of these two: the file that
    // ships, and the agent host's usual place under the home folder.
    let quoted: Vec<&str> = source.split('"').skip(1).step_by(2).filter(|text| !text.contains(' ') && text.len() > 1 && (text.contains('/') || [".exe", ".json", ".md"].iter().any(|ending| text.ends_with(ending)))).collect();
    assert_eq!(quoted, vec![LIST, ".local/bin/claude.exe"]);
    // The four names of the pieces are the ones the file that ships gives them.
    use cope_gate::install as i;
    assert_eq!([i::PIECE_GATE, i::PIECE_DEFAULTS_TEMPLATE, i::PIECE_PLAYBOOK, i::PIECE_WORKBOOKS], ["gate", "defaults_template", "playbook", "workbooks"]);
}

/// What the look finds on the made-up machine, asked of the Gate's own code and not of a run of the Gate. The
/// machine is handed to it: the made-up home and the made-up PATH folder. Nothing of the real machine is read.
fn looked_within(m: &Machine, limit: std::time::Duration) -> cope_gate::install::Looked {
    let on = cope_gate::install::Machine { home: Some(m.home.clone()), path: vec![m.path.clone()] };
    let (home, cope) = (listing(&m.home), listing(&m.cope));
    let looked = cope_gate::install::look_on_with(&m.cope, &on, &endings(), limit, cope_gate::install::HOST_LIMIT).unwrap();
    assert!(listing(&m.home) == home && listing(&m.cope) == cope, "the look changed the made-up home or the made-up COPE folder");
    looked
}

fn looked(m: &Machine) -> cope_gate::install::Looked {
    looked_within(m, cope_gate::install::LIMIT)
}

// What the look found is kept for the code that writes: each program found with its whole path and version, by the
// name of the program its command runs, so that an entry for the defaults is joined to the program it names.
#[test]
fn what_the_look_found_gives_each_programs_whole_path_and_version_by_the_program_an_entry_for_the_defaults_names() {
    let m = whole_machine("looked-programs");
    let found = looked(&m);
    for (name, standin, _, _, version) in NEEDS {
        let need = found.needs.iter().find(|need| need.name == name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!((need.program.as_str(), need.path.as_deref(), need.version.as_deref()), (standin, Some(m.standin(standin).as_path()), Some(version)));
        assert_eq!(need.get, shipped_line(name));
    }
    assert_eq!(found.needs.len(), 6);
    for (program, standin) in [("claude", "claude"), ("git", "git"), ("bd", "bd"), ("python", "python"), ("node", "node")] {
        assert_eq!(found.program(program), Some(m.standin(standin).as_path()));
    }
    assert_eq!(found.program("zorp"), None);
    // The two entries for the defaults, as the file that ships gives them, each joined to the program it names and
    // to its tool's whole path.
    let entries = |key: &str| found.entries(key).into_iter().map(|e| (e.name, e.program, e.tool, e.args)).collect::<Vec<_>>();
    assert_eq!(entries("map_checks"), vec![("the cards are OKF".to_string(), Some(m.standin("python")), in_folder(&m.cope, "tools/okf/check.py"), vec!["{bundle}".to_string()])]);
    assert_eq!(entries("after_map_change"), vec![("write the indexes".to_string(), Some(m.standin("node")), in_folder(&m.cope, "tools/okf/index.mjs"), vec!["{bundle}".to_string()])]);
    assert!(found.entries("no_such_key").is_empty());
    assert_eq!(found.missing(), Vec::<String>::new());
    assert_eq!((found.folder.as_path(), found.home.as_deref()), (m.cope.as_path(), Some(m.home.as_path())));

    // A Python that cannot load the YAML library is still the Python found: only the library is missing.
    m.tell("python", &["-c"], answer("", "no such module\n", 1));
    m.take_away("node");
    let found = looked(&m);
    assert_eq!(found.program("python"), Some(m.standin("python").as_path()));
    assert_eq!(found.program("node"), None);
    assert_eq!(found.entries("after_map_change")[0].program, None);
    assert_eq!(found.missing(), vec!["Node".to_string(), "the YAML library for Python".to_string()]);
}

// The agent host's found path is given directly, on the PATH or at its usual place.
#[test]
fn what_the_look_found_gives_the_agent_hosts_whole_path_directly() {
    let m = whole_machine("looked-host");
    assert_eq!(looked(&m).host(), Some(m.standin("claude").as_path()));
    m.take_away("claude");
    assert_eq!(looked(&m).host(), None);
    let at = m.put_standin_in_home(USUAL_PLACE, "claude");
    let on = cope_gate::install::Machine { home: Some(m.home.clone()), path: vec![m.path.clone()] };
    // Run by the test itself, the stand-in reads its answers and keeps its record beside itself, so its answers are
    // put there and the home is not compared here.
    fs::copy(m.path.join("claude.answers"), at.with_file_name("claude.answers")).unwrap();
    let found = cope_gate::install::look_on_with(&m.cope, &on, &endings(), cope_gate::install::LIMIT, cope_gate::install::HOST_LIMIT).unwrap();
    assert_eq!(found.host(), Some(at.as_path()));
}

// Each piece of the folder is looked up by its name, and has a whole path only when it is there.
#[test]
fn what_the_look_found_gives_each_piece_of_the_folder_its_whole_path_by_its_name() {
    use cope_gate::install as i;
    let m = whole_machine("looked-pieces");
    let found = looked(&m);
    for (name, place) in [(i::PIECE_GATE, "bin/cope-gate.exe"), (i::PIECE_DEFAULTS_TEMPLATE, "defaults.template.json"), (i::PIECE_PLAYBOOK, "playbooks/runner"), (i::PIECE_WORKBOOKS, "workbooks")] {
        assert_eq!(found.piece(name), Some(in_folder(&m.cope, place).as_path()), "{name}");
    }
    assert_eq!(found.piece("no such piece"), None);
    take_piece_away(&m, "playbooks/runner");
    let found = looked(&m);
    assert_eq!(found.piece(i::PIECE_PLAYBOOK), None);
    assert_eq!(found.missing(), vec!["playbook".to_string()]);
    assert_eq!(found.piece(i::PIECE_GATE), Some(in_folder(&m.cope, "bin/cope-gate.exe").as_path()));
}

// The report is made from what the look found, and is the same as the one a run of the Gate prints.
#[test]
fn the_report_made_from_what_the_look_found_is_the_report_the_run_prints() {
    let m = whole_machine("looked-report");
    m.take_away("bd");
    take_piece_away(&m, "workbooks");
    let mut printed = look(&m).report;
    assert_eq!(printed.as_object_mut().unwrap().remove("run"), Some(json!("look")));
    assert_eq!(looked(&m).report(), printed);
    // Where the file that names what COPE needs is not there, there is nothing found to hand on.
    take_piece_away(&m, LIST);
    let on = cope_gate::install::Machine { home: Some(m.home.clone()), path: vec![m.path.clone()] };
    let why = cope_gate::install::look_on_with(&m.cope, &on, &endings(), cope_gate::install::LIMIT, cope_gate::install::HOST_LIMIT).err().expect("the look cannot be made");
    assert!(why.contains(&in_folder(&m.cope, LIST).to_string_lossy().to_string()), "{why}");
}

// A path written with forward slashes, the form the defaults file holds.
#[test]
fn a_path_is_written_with_forward_slashes_by_one_function() {
    use cope_gate::install::forward;
    assert_eq!(forward(Path::new("C:\\made up\\a cope\\tools\\a.tool")), "C:/made up/a cope/tools/a.tool");
    assert_eq!(forward(Path::new("C:/made up\\mixed/b")), "C:/made up/mixed/b");
    assert_eq!(forward(Path::new("\\\\?\\C:\\made up\\exact")), "C:/made up/exact");
    let m = whole_machine("forward");
    let written = forward(looked(&m).piece(cope_gate::install::PIECE_PLAYBOOK).unwrap());
    assert!(!written.contains('\\') && written.ends_with("/a cope/playbooks/runner"), "{written}");
    assert_eq!(Path::new(&written), in_folder(&m.cope, "playbooks/runner"), "it names the same folder");
}

// A program is given a limit to print its version. One that has not ended by then is stopped and counts as
// missing; the look ends, and nothing is written (`looked_within` compares the home and the folder).
#[test]
fn a_program_that_does_not_end_within_the_limit_is_stopped_and_counts_as_missing_and_the_look_ends() {
    use std::time::{Duration, Instant};
    assert_eq!(cope_gate::install::LIMIT, Duration::from_secs(10), "the limit a run of the Gate gives each program");
    let m = whole_machine("slow");
    // A program that waits a little and answers within the limit is found. This first look also sees every
    // stand-in started once, so that the short limit below is not spent on a first start.
    m.tell("node", &["--version"], answer("v99.5.0
", "", 0).after(Duration::from_millis(300)));
    assert_eq!(looked(&m).missing(), Vec::<String>::new());

    m.tell("node", &["--version"], answer("v99.5.0
", "", 0).after(Duration::from_secs(15)));
    let began = Instant::now();
    let found = looked_within(&m, Duration::from_secs(2));
    let took = began.elapsed();
    assert!(took < Duration::from_secs(10), "the look ended before the program would have answered: it took {took:?}");
    assert_eq!(found.missing(), vec!["Node".to_string()]);
    assert_eq!(found.program("node"), None);
    assert_eq!(entry(&found.report(), "programs", "Node"), &json!({ "name": "Node", "state": "missing", "get": shipped_line("Node") }));
    assert_eq!(m.calls("node").len(), 2, "it was started, once in each look");
    // It was stopped and not left running: a program that is still running cannot be taken away.
    fs::remove_file(m.standin("node")).expect("the program was stopped");
}
