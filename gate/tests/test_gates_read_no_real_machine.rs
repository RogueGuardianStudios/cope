//! No Gate a test makes reads the real machine's stored settings: every Gate made through the shared helpers is
//! pointed at a made-up place, a folder under the temporary folder holding the two lists, so that it never asks
//! Windows' reg.exe for the person's own settings (A6 of the spec 'The first pass of fixes from the walk').

mod common;

use common::machine::machine;
use common::world::{world, world_with};
use serde_json::{json, Value};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The name of the Gate's own variable that names the made-up place, for a Gate started as a program.
const VARIABLE: &str = "COPE_MACHINE_SETTINGS";

/// The place is a folder under the temporary folder that holds the list for the machine and the list for the
/// person.
fn made_up(place: &Path, by: &str) {
    assert!(place.starts_with(std::env::temp_dir()), "{by}: the place is under the temporary folder: {place:?}");
    for list in ["machine.txt", "user.txt"] {
        assert!(place.join(list).is_file(), "{by}: the place holds {list}: {place:?}");
    }
}

fn named_in(settings: &Value, by: &str) -> PathBuf {
    PathBuf::from(settings["machine_settings"].as_str().unwrap_or_else(|| panic!("{by}: the settings name a place for the machine's settings: {settings}")))
}

fn handed(command: &Command, by: &str) -> PathBuf {
    let value = command.get_envs().find(|(k, _)| *k == OsStr::new(VARIABLE)).and_then(|(_, v)| v).unwrap_or_else(|| panic!("{by}: the Gate is handed {VARIABLE}"));
    PathBuf::from(value)
}

#[test]
fn a_gate_of_a_world_names_a_made_up_place() {
    let w = world("no-real-machine-world");
    made_up(&named_in(&cope_gate::gate::lock(&w.shared).settings, "world"), "world");
    let w = world_with("no-real-machine-world-with", json!({ "fix_rounds": 3 }));
    made_up(&named_in(&cope_gate::gate::lock(&w.shared).settings, "world_with"), "world_with");
}

#[test]
fn a_project_for_a_gate_started_as_a_program_names_a_made_up_place() {
    let project = common::project("no-real-machine-project", 0);
    let settings: Value = serde_json::from_str(&std::fs::read_to_string(project.join(".cope").join("settings.json")).unwrap()).unwrap();
    made_up(&named_in(&settings, "project"), "project");
    assert_eq!(settings["goal"], "test", "what the settings held before is still there");
}

#[test]
fn a_gate_started_as_a_program_is_handed_a_made_up_place() {
    let project = common::project("no-real-machine-command", 0);
    made_up(&handed(&common::gate_command(&project), "gate_command"), "gate_command");

    let home = std::env::temp_dir().join(format!("cope-no-real-machine-seat-{}", std::process::id()));
    let folder = home.with_file_name(format!("cope-no-real-machine-seated-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    made_up(&handed(&common::seat_command(&folder, &home), "seat_in"), "seat_in");

    let m = machine("no-real-machine", &[]);
    made_up(&handed(&m.command(common::GATE), "the made-up machine"), "the made-up machine");
}
