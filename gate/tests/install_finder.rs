//! The installer uses the one finder of programs: spec 07, A3, for the installer.
//!
//! Every test runs the built Gate's look-only run, `cope-gate install --look`, on a made-up machine: a made-up home,
//! a made-up COPE folder, made-up folders of programs and the made-up machine's own list of the endings Windows can
//! run. The real home, the real PATH and the real list of endings are never read.

mod common;

use common::machine::{endings, in_folder, whole_machine, Machine, LIST, STANDIN};
use common::GATE;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// Add a need to the made-up folder's own list of what COPE needs.
fn add_need(m: &Machine, need: Value) {
    let at = in_folder(&m.cope, LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    list["needs"].as_array_mut().unwrap().push(need);
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
}

/// A need named only in the made-up folder's file, for a program 'zorp' asked for its version.
fn zorp(m: &Machine) {
    add_need(m, json!({ "name": "Zorp", "command": ["zorp", "--version"], "get": "Ask the made-up shop for a zorp." }));
}

/// Two more made-up folders of programs, beside the made-up PATH folder, made empty.
fn folders(m: &Machine) -> (PathBuf, PathBuf) {
    let (first, later) = (m.root().join("first programs"), m.root().join("later programs"));
    for folder in [&first, &later] {
        fs::create_dir_all(folder).unwrap();
    }
    (first, later)
}

/// A command file of Windows' that prints this line and ends with 0.
fn command_file(at: &Path, line: &str) {
    fs::write(at, format!("@echo {line}\r\n")).unwrap();
}

/// The look-only run on the made-up machine, with these folders as its PATH: the report it prints.
fn look_with(m: &Machine, path: &[PathBuf]) -> Value {
    let folder = m.cope.to_string_lossy().to_string();
    let out = m.command(GATE).args(["install", "--look", "--folder", &folder]).env("PATH", std::env::join_paths(path).unwrap()).current_dir(&m.path).stdin(std::process::Stdio::null()).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    serde_json::from_str(&stdout).unwrap_or_else(|why| panic!("standard output is one JSON value ({why}): {stdout:?}"))
}

fn zorp_entry(report: &Value) -> &Value {
    report["programs"].as_array().unwrap().iter().find(|e| e["name"] == "Zorp").unwrap_or_else(|| panic!("the report names Zorp: {report}"))
}

// A3: "The same made-up list is run through ... the installer's look-only run, and all three name the same file."
// For a name with a file with no ending and a '.cmd' in one folder and an '.exe' in a later one, the look names the
// '.cmd', which is the file the one finder names for that folder list and the made-up machine's list of endings.
#[test]
fn the_look_names_the_cmd_file_the_one_finder_names_before_a_later_exe_and_never_the_file_with_no_ending() {
    let m = whole_machine("finder-cmd");
    zorp(&m);
    let (first, later) = folders(&m);
    fs::write(first.join("zorp"), "a file with no ending\n").unwrap();
    command_file(&first.join("zorp.cmd"), "zorp 1.2.3 from the command file");
    fs::copy(STANDIN, later.join("zorp.exe")).unwrap();
    let path = vec![m.path.clone(), first.clone(), later.clone()];

    let report = look_with(&m, &path);
    assert_eq!(zorp_entry(&report), &json!({ "name": "Zorp", "state": "found", "path": first.join("zorp.cmd"), "version": "zorp 1.2.3 from the command file" }));
    let named = cope_gate::programs::find("zorp", &path, &endings()).unwrap();
    assert_eq!(zorp_entry(&report)["path"], json!(named), "the look names the file the one finder names");
    assert_eq!(m.calls("zorp"), Vec::<Vec<String>>::new(), "the '.exe' in the later folder was not run");
    assert_eq!(report["missing"], json!([]), "{report}");
}

// A3: "The installer finds a program that is a '.cmd' or '.bat' file as well as one ending in '.exe'."
#[test]
fn a_program_that_is_a_bat_file_is_found() {
    let m = whole_machine("finder-bat");
    zorp(&m);
    let (first, _) = folders(&m);
    fs::write(first.join("zorp"), "a file with no ending\n").unwrap();
    command_file(&first.join("zorp.bat"), "zorp 4.5.6 from the batch file");
    let report = look_with(&m, &[m.path.clone(), first.clone()]);
    assert_eq!(zorp_entry(&report), &json!({ "name": "Zorp", "state": "found", "path": first.join("zorp.bat"), "version": "zorp 4.5.6 from the batch file" }));
    assert_eq!(report["missing"], json!([]), "{report}");
}

// A3: the endings are the machine's own list and not one fixed in the Gate: with '.cmd' taken off the made-up
// machine's list, the look passes the '.cmd' by and names the '.exe' of the later folder, as the finder does.
#[test]
fn with_cmd_taken_off_the_machines_list_of_endings_the_look_names_the_later_exe() {
    let m = whole_machine("finder-list");
    zorp(&m);
    let (first, later) = folders(&m);
    command_file(&first.join("zorp.cmd"), "zorp from the command file");
    fs::copy(STANDIN, later.join("zorp.exe")).unwrap();
    m.tell("zorp", &["--version"], common::machine::answer("zorp 7.8.9\n", "", 0));
    let path = vec![m.path.clone(), first.clone(), later.clone()];
    let fewer: Vec<String> = endings().into_iter().filter(|ending| ending != ".cmd").collect();

    let report = look_with_endings(&m, &path, &fewer);
    assert_eq!(zorp_entry(&report), &json!({ "name": "Zorp", "state": "found", "path": later.join("zorp.exe"), "version": "zorp 7.8.9" }));
    assert_eq!(zorp_entry(&report)["path"], json!(cope_gate::programs::find("zorp", &path, &fewer).unwrap()));

    // With '.exe' taken off as well, nothing of that name is a file Windows can run: Zorp is missing, as the finder
    // finds nothing, and neither file was run.
    let fewer: Vec<String> = fewer.into_iter().filter(|ending| ending != ".exe").collect();
    let report = look_with_endings(&m, &path, &fewer);
    assert_eq!(zorp_entry(&report), &json!({ "name": "Zorp", "state": "missing", "get": "Ask the made-up shop for a zorp." }));
    assert!(cope_gate::programs::find("zorp", &path, &fewer).is_err());
    assert_eq!(m.calls("zorp").len(), 1, "the '.exe' was run by the first look alone");
}

// The machine's list of endings is written in capitals on most machines. The installer hands the finder the
// endings written small, so the file it names, and every path it writes from it, ends as Windows' files are
// usually named: the same file either way, since Windows does not tell the two apart.
#[test]
fn a_list_of_endings_written_in_capitals_names_the_file_with_its_ending_written_small() {
    let m = whole_machine("finder-capitals");
    zorp(&m);
    let (first, _) = folders(&m);
    command_file(&first.join("zorp.cmd"), "zorp 1.0");
    let report = look_with_endings(&m, &[m.path.clone(), first.clone()], &[".COM".to_string(), ".EXE".to_string(), ".BAT".to_string(), ".CMD".to_string()]);
    assert_eq!(zorp_entry(&report), &json!({ "name": "Zorp", "state": "found", "path": first.join("zorp.cmd"), "version": "zorp 1.0" }));
    assert_eq!(report["missing"], json!([]), "the stand-ins are found too: {report}");
}

/// The look-only run with these folders as its PATH and this list as the machine's list of endings.
fn look_with_endings(m: &Machine, path: &[PathBuf], endings: &[String]) -> Value {
    let folder = m.cope.to_string_lossy().to_string();
    let out = m.command(GATE).args(["install", "--look", "--folder", &folder]).env("PATH", std::env::join_paths(path).unwrap()).env("PATHEXT", endings.join(";")).current_dir(&m.path).stdin(std::process::Stdio::null()).output().unwrap();
    serde_json::from_slice(&out.stdout).unwrap()
}
