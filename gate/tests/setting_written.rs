//! The Orc writes one named setting of the project on the user's words (spec 07, the act the Seams name, which B2,
//! B10 and C7 rest on). It is written to the project's settings file and to the settings the running Gate holds, so
//! it takes hold with no restart. Only the six settings the spec names may be written (the plan's decision 2), each
//! known by its constant; any other name is refused. A call without the user's words writes nothing. The record keeps
//! the setting, its old value, its new one and the user's words.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};
use std::path::PathBuf;

/// The user's words the tests pass on.
const WORDS: &str = "yes, set it like that";

/// One call of the Orc's, as the Orc makes it, and what it is told: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

/// The project's settings file.
fn file_of(w: &World) -> PathBuf {
    w.project.join(".cope").join("settings.json")
}

/// A world whose settings file holds what its Gate holds, as a project that is set up has.
fn set_up(name: &str, change: Value) -> World {
    let w = world_with(name, change);
    let held = lock(&w.shared).settings.clone();
    std::fs::write(file_of(&w), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    w
}

/// The project's settings as the file holds them.
fn in_the_file(w: &World) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file_of(w)).unwrap()).unwrap()
}

/// The settings the running Gate holds.
fn held(w: &World) -> Value {
    lock(&w.shared).settings.clone()
}

/// What the record holds of settings written.
fn written(w: &World) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::SETTING_WRITTEN).map(|e| e["body"].clone()).collect()
}

#[test]
fn a_setting_is_written_and_read_back_from_the_file_the_running_gate_and_the_record() {
    let w = set_up("setting-written", json!({ names::COMMAND_LIMIT: 600 }));
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::COMMAND_LIMIT, "value": 42, "users_words": WORDS }));
    assert!(!refused, "{said}");
    assert_eq!(in_the_file(&w)[names::COMMAND_LIMIT], 42, "the file holds the new value");
    assert_eq!(held(&w)[names::COMMAND_LIMIT], 42, "the running Gate holds the new value");
    let kept = written(&w);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0], json!({ "setting": "command_limit_secs", "old": 600, "new": 42, "users_words": WORDS }));
    // The rest of the settings are as they were, in the file and in the Gate.
    assert_eq!(in_the_file(&w)["fix_rounds"], 1);
    assert_eq!(held(&w)["host"]["program"], HOST);
}

#[test]
fn a_call_without_the_users_words_writes_nothing() {
    let w = set_up("setting-no-words", json!({ names::COMMAND_LIMIT: 600 }));
    let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
    for args in [json!({ "setting": names::COMMAND_LIMIT, "value": 42 }), json!({ "setting": names::COMMAND_LIMIT, "value": 42, "users_words": "" }), json!({ "setting": names::COMMAND_LIMIT, "value": 42, "users_words": "   " })] {
        let (said, refused) = orc(&w, "write_setting", args.clone());
        assert!(refused, "{args}: {said}");
        assert!(said["why"].as_str().unwrap().contains("user's"), "the refusal says the user's words are wanted: {said}");
    }
    assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
    assert_eq!(held(&w), held_before, "the running Gate's settings are unchanged");
    assert!(written(&w).is_empty(), "nothing is recorded as written");
}

#[test]
fn a_setting_the_act_may_not_write_is_refused() {
    let w = set_up("setting-not-these", json!({}));
    let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
    // The host program, the grants, the allow list, where the machine's settings are read from, and a name nobody has.
    for (setting, value) in [("host", json!({ "program": "C:/elsewhere/other.exe" })), ("grants", json!([{ "program": "anything" }])), ("command_environment", json!(["PATH", "USERPROFILE"])), (cope_gate::machine::SETTING, json!("C:/elsewhere")), ("fix_rounds", json!(9)), ("no such setting", json!(true))] {
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": setting, "value": value, "users_words": WORDS }));
        assert!(refused, "{setting}: {said}");
        let why = said["why"].as_str().unwrap();
        assert!(why.contains(setting), "the refusal names the setting: {why}");
        for may in names::SETTINGS_THE_ORC_MAY_WRITE {
            assert!(why.contains(may), "the refusal lists what may be written: {why}");
        }
    }
    assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
    assert_eq!(held(&w), held_before, "the running Gate's settings are unchanged");
    assert!(written(&w).is_empty(), "nothing is recorded as written");
}

/// A good value and one in a shape the setting does not take, for each of the six settings, by its constant.
fn values() -> Vec<(&'static str, Value, Value)> {
    let folder = std::env::temp_dir().join("cope-a-source-folder").to_string_lossy().into_owned();
    vec![
        (names::INTERNET, json!(true), json!("yes")),
        (names::SOURCE_FOLDER, json!(folder), json!("not/a/whole/path")),
        (names::COMMAND_LIMIT, json!(30), json!("ten minutes")),
        (names::RESEARCH_LIMIT, json!(1200), json!(0)),
        (names::WHILE_THE_ANSWER_IS_AWAITED, json!("keeps working"), json!(7)),
        (names::NEVER_READ, json!(["**/.git", "**/.env"]), json!(".git")),
    ]
}

#[test]
fn the_six_settings_the_spec_names_are_each_written_by_their_constant() {
    assert_eq!(names::COMMAND_LIMIT, "command_limit_secs", "the command limit's constant holds the name the landed code reads");
    let mut six: Vec<&str> = names::SETTINGS_THE_ORC_MAY_WRITE.to_vec();
    six.sort();
    six.dedup();
    assert_eq!(six.len(), 6, "six settings, each with a name of its own");
    let w = set_up("setting-the-six", json!({}));
    for (setting, value, _) in values() {
        assert!(names::SETTINGS_THE_ORC_MAY_WRITE.contains(&setting), "{setting}");
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": setting, "value": value, "users_words": WORDS }));
        assert!(!refused, "{setting}: {said}");
        assert_eq!(in_the_file(&w)[setting], value, "{setting} is in the file");
        assert_eq!(held(&w)[setting], value, "{setting} is held by the running Gate");
    }
    let kept = written(&w);
    assert_eq!(kept.len(), 6, "{kept:?}");
    for (body, (setting, value, _)) in kept.iter().zip(values()) {
        assert_eq!(body["setting"], setting);
        assert_eq!(body["old"], Value::Null, "it was not set before");
        assert_eq!(body["new"], value);
        assert_eq!(body["users_words"], WORDS);
    }
}

#[test]
fn a_value_in_a_shape_the_setting_does_not_take_is_refused_and_nothing_is_written() {
    let w = set_up("setting-shapes", json!({}));
    let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
    for (setting, _, wrong) in values() {
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": setting, "value": wrong, "users_words": WORDS }));
        assert!(refused, "{setting} = {wrong}: {said}");
        assert!(said["why"].as_str().unwrap().contains(setting), "{said}");
    }
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::INTERNET, "users_words": WORDS }));
    assert!(refused, "a setting given no value is refused: {said}");
    assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
    assert_eq!(held(&w), held_before);
    assert!(written(&w).is_empty());
}

#[test]
fn a_limit_above_one_day_is_refused_and_one_day_is_taken() {
    let w = set_up("setting-limit-ceiling", json!({}));
    for setting in [names::COMMAND_LIMIT, names::RESEARCH_LIMIT] {
        let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
        for wrong in [json!(86_401), json!(u64::MAX)] {
            let (said, refused) = orc(&w, "write_setting", json!({ "setting": setting, "value": wrong, "users_words": WORDS }));
            assert!(refused, "{setting} = {wrong}: {said}");
            assert!(said["why"].as_str().unwrap().contains(setting), "{said}");
        }
        assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
        assert_eq!(held(&w), held_before);
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": setting, "value": 86_400, "users_words": WORDS }));
        assert!(!refused, "one day is taken: {said}");
        assert_eq!(held(&w)[setting], 86_400);
    }
    assert_eq!(written(&w).len(), 2, "only the two of one day are recorded");
}

#[test]
fn a_source_folder_on_the_network_is_refused() {
    let w = set_up("setting-source-network", json!({}));
    let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
    for wrong in [r"\\server\share\original", "//server/share/original"] {
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::SOURCE_FOLDER, "value": wrong, "users_words": WORDS }));
        assert!(refused, "{wrong}: {said}");
        assert!(said["why"].as_str().unwrap().contains(names::SOURCE_FOLDER), "{said}");
    }
    assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
    assert_eq!(held(&w), held_before);
    assert!(written(&w).is_empty());
}

#[test]
fn a_source_folder_that_is_the_project_holds_it_lies_in_it_or_is_the_top_of_a_drive_is_refused() {
    let w = set_up("setting-source-project", json!({}));
    let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
    let project = std::fs::canonicalize(&w.project).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let above = std::path::Path::new(&project).parent().unwrap().to_string_lossy().to_string();
    let worktree = format!(r"{project}\.cope\worktrees\builder-1");
    let drive = project[..3].to_string();
    let cases = [
        (project.clone(), "is the project"),
        (project.to_uppercase().replace('\\', "/") + "/", "is the project"),
        (above, "holds the project"),
        (worktree, "lies inside the project"),
        (drive.clone(), "the top of a drive"),
        (drive.replace('\\', "/"), "the top of a drive"),
    ];
    for (wrong, why) in cases {
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::SOURCE_FOLDER, "value": wrong, "users_words": WORDS }));
        assert!(refused, "{wrong}: {said}");
        let words = said["why"].as_str().unwrap();
        assert!(words.contains(names::SOURCE_FOLDER) && words.contains(why), "{wrong}: {said}");
    }
    assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
    assert_eq!(held(&w), held_before);
    assert!(written(&w).is_empty());
    // A folder beside the project is taken.
    let beside = std::env::temp_dir().join("cope-a-source-folder-beside").to_string_lossy().into_owned();
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::SOURCE_FOLDER, "value": beside, "users_words": WORDS }));
    assert!(!refused, "{said}");
}

#[test]
fn a_source_folder_that_leads_to_the_top_of_a_drive_however_it_is_written_is_refused() {
    // The drive is the one that holds the test's temp folder, so it is there on any PC the test runs on. Only read
    // through the junction, never written.
    let w = set_up("setting-source-drive-top", json!({}));
    let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
    let temp = std::fs::canonicalize(std::env::temp_dir()).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let drive = temp[..3].to_string();
    let links = std::env::temp_dir().join(format!("cope-setting-drive-top-{}", std::process::id()));
    let _ = std::fs::remove_dir(links.join("to-the-drive"));
    let _ = std::fs::remove_dir_all(&links);
    std::fs::create_dir_all(&links).unwrap();
    let junction = links.join("to-the-drive");
    common::junction(&junction, std::path::Path::new(&drive));
    let cases = [
        format!(r"{drive}missing-cope-folder\.."),
        format!("{}/missing-cope-folder/../", drive.replace('\\', "/")),
        junction.to_string_lossy().to_string(),
        drive.clone(),
    ];
    let mut said_of = Vec::new();
    for wrong in &cases {
        said_of.push(orc(&w, "write_setting", json!({ "setting": names::SOURCE_FOLDER, "value": wrong, "users_words": WORDS })));
    }
    // The junction is taken away before anything is asserted, so a failure leaves nothing that leads to the drive.
    std::fs::remove_dir(&junction).unwrap();
    let _ = std::fs::remove_dir_all(&links);
    for (wrong, (said, refused)) in cases.iter().zip(said_of) {
        assert!(refused, "{wrong}: {said}");
        let words = said["why"].as_str().unwrap();
        assert!(words.contains(names::SOURCE_FOLDER) && words.contains("the top of a drive"), "{wrong}: {said}");
    }
    assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
    assert_eq!(held(&w), held_before);
    assert!(written(&w).is_empty());
}

#[test]
fn an_empty_never_read_list_is_taken_on_the_users_words() {
    let w = set_up("setting-never-read-empty", json!({}));
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::NEVER_READ, "value": [], "users_words": WORDS }));
    assert!(!refused, "{said}");
    assert_eq!(held(&w)[names::NEVER_READ], json!([]));
    assert_eq!(in_the_file(&w)[names::NEVER_READ], json!([]));
}

/// The stand-in program, which a test copies under a name of its own.
const STANDIN: &str = env!("CARGO_BIN_EXE_standin-program");

/// A folder holding a copy of the stand-in that prints, starts a child and waits for ever. When dropped it tells any
/// stand-in still waiting there to end, and is taken away.
struct Hangs {
    at: PathBuf,
    program: PathBuf,
}

impl Drop for Hangs {
    fn drop(&mut self) {
        let _ = std::fs::write(self.at.join("hangs.end"), "");
        std::thread::sleep(std::time::Duration::from_millis(400));
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn hangs(name: &str) -> Hangs {
    let at = std::env::temp_dir().join(format!("cope-setting-written {name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).unwrap();
    let program = at.join(format!("hangs{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(STANDIN, &program).unwrap();
    let answers = json!([{ "begin": ["--hang"], "answers": [{ "stdout": "printed before the wait\n", "code": 0, "starts_a_child": true, "waits_for_ever": true }] }]);
    std::fs::write(at.join("hangs.answers"), answers.to_string()).unwrap();
    Hangs { at, program }
}

#[test]
fn the_command_limit_written_through_the_act_ends_a_runners_command_at_the_new_limit_with_no_restart() {
    use std::time::{Duration, Instant};
    let place = hangs("limit");
    let program = place.program.to_string_lossy().into_owned();
    // The Gate starts with a limit far longer than the one the act writes.
    let w = set_up("setting-command-limit", json!({ names::COMMAND_LIMIT: 60 }));
    let (said, refused) = orc(&w, "write_setting", json!({ "setting": names::COMMAND_LIMIT, "value": 3, "users_words": WORDS }));
    assert!(!refused, "{said}");
    // The same Gate, with no restart, runs a Runner's command.
    let t = w.ticket(&program, &["--hang"]);
    let (builder, cause) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "made\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    assert_eq!(cause, "the report was accepted");
    let started = Instant::now();
    let (checker, cause) = w.run("checker", Some(&t), Some(&builder), json!([{ "call": "run", "args": { "program": program, "args": ["--hang"] } }, report(json!({ "outcome": "ran" }))]));
    let took = started.elapsed();
    assert_eq!(cause, "the report was accepted");
    let entries = w.entries();
    let call = entries.iter().find(|e| e["session"] == checker.as_str() && e["kind"] == kinds::CALL && e["body"]["tool"] == "run").unwrap()["n"].clone();
    let result = entries.iter().find(|e| e["session"] == checker.as_str() && e["kind"] == kinds::RESULT && e["body"]["of"] == call).unwrap()["body"].clone();
    assert_eq!(result["ending"], cope_gate::names::RAN_PAST_ITS_LIMIT, "{result}");
    assert_eq!(result["limit_secs"], 3, "it was ended at the new limit: {result}");
    assert!(took >= Duration::from_secs(3) && took < Duration::from_secs(30), "ended at the new limit, not the old: {took:?}");
}
