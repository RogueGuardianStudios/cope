//! The install run, `cope-gate install`, run from a COPE folder that was moved: spec 06, the second half of "Run
//! again, and run after the folder was moved", and what a look-only run says of it.
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, a made-up PATH folder of stand-in programs and a made-up temp folder. The made-up COPE
//! folder is moved as a person moves a folder: it is renamed, and nothing else on the machine is changed. The
//! stand-in for Claude Code records each call and answers as told; what it is told to answer for a plugin whose
//! folder was moved is what the real Claude Code was seen to print. The Gate that is tried at the end is a copy of
//! the built Gate at the shipped Gate's place in the made-up COPE folder. The real Claude program is never run, and
//! the real home folder and the real Claude settings are never read or written.

mod common;

use common::machine::{answer, in_folder, listing, machine_the_plugin_goes_in_on, next_lists, repository, slashed, the_four, the_two, Machine, Ran, COMMAND_FILE, COMMAND_TEXT, LIST, MARKET, PIECES};
use common::GATE;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const SERVER_FILE: &str = "plugin/.mcp.json";
const TEMPLATE: &str = "defaults.template.json";

/// What a person's home may hold before COPE is installed, made up.
const STRAY: (&str, &[u8]) = (".cope/a stray file.txt", b"made up, and not the install's to touch \xff\r\n");
const OF_THE_HOST: (&str, &[u8]) = (".claude/settings.json", b"{ \"made up\": true }\n");

const THE_DEFAULTS_FILE: &str = "the defaults file";
const THE_COMMAND_FILE: &str = "the command file";
const THE_PLUGINS_ENTRY: &str = "the plugin's entry";

/// What the report says is at a place that names a COPE folder that is gone.
const A_GONE_FOLDERS: &str = "left from a COPE folder that is no longer there";

/// The name the made-up COPE folder is moved to. It holds a space, and does not begin as the old name does.
const MOVED_TO: &str = "the cope after the move";

/// A machine on which an install gets through every step: the repository's own template of the defaults, a copy of
/// the built Gate at the shipped Gate's place, in the made-up home what a person's home may hold, and the copy
/// Claude Code keeps of a plugin in its own cache under the home folder.
fn machine(name: &str) -> Machine {
    let m = machine_the_plugin_goes_in_on(name);
    fs::copy(in_folder(&repository(), TEMPLATE), in_folder(&m.cope, TEMPLATE)).unwrap();
    m.put_gate();
    for (place, bytes) in [STRAY, OF_THE_HOST] {
        fs::create_dir_all(in_folder(&m.home, place).parent().unwrap()).unwrap();
        fs::write(in_folder(&m.home, place), bytes).unwrap();
    }
    fs::create_dir_all(cache(&m).join("commands")).unwrap();
    fs::write(cache(&m).join("commands").join("cope.md"), "the cache copy, made up\n").unwrap();
    assert!(m.cope.to_string_lossy().contains("a cope") && m.home.to_string_lossy().contains("a home"), "each name holds a space");
    m
}

/// The install run from one COPE folder, with these words after 'install', made and searched by
/// `Machine::install_from`.
fn run(m: &Machine, folder: &Path, with: &[&str]) -> Ran {
    m.install_from(folder, with)
}

fn defaults_at(m: &Machine) -> PathBuf {
    m.home.join(".cope").join("defaults.json")
}

fn command_at(m: &Machine) -> PathBuf {
    in_folder(&m.home, COMMAND_FILE)
}

/// Whether a text of the report names this folder, however its slashes are written and in whatever letter case.
fn names(said: &Value, folder: &Path) -> bool {
    said.as_str().is_some_and(|said| said.replace('\\', "/").to_lowercase() == slashed(folder).to_lowercase())
}

/// The report's list of files for an install from one COPE folder, each with what the report is to say of it.
fn files(m: &Machine, folder: &Path, defaults: &str, server: &str, command: &str) -> Value {
    json!([
        { "name": THE_DEFAULTS_FILE, "state": defaults, "path": defaults_at(m) },
        { "name": "the plugin's server file", "state": server, "path": in_folder(folder, SERVER_FILE) },
        { "name": THE_COMMAND_FILE, "state": command, "path": command_at(m) },
    ])
}

/// The copy Claude Code keeps of the plugin in its own cache under the home folder.
fn cache(m: &Machine) -> PathBuf {
    m.home.join(".claude").join("plugins").join("cache").join(MARKET).join("cope").join("0.1.0")
}

/// The entry of 'cope' as the real Claude Code was seen to list a plugin installed from a folder that is there: a
/// copy in its cache under the home folder, and 'readFromFolder' naming the plugin's own folder inside the COPE folder.
fn listed_from(m: &Machine, folder: &Path) -> Value {
    json!({
        "id": format!("cope@{MARKET}"),
        "version": "0.1.0",
        "scope": "user",
        "enabled": true,
        "installPath": cache(m),
        "readFromFolder": folder.join("plugin"),
        "folderVersion": "0.1.0",
        "installedAt": "2026-11-24T10:00:00.000Z",
        "lastUpdated": "2026-11-24T10:00:00.000Z"
    })
}

/// The same entry as the real Claude Code was seen to list it after the folder was moved and nothing else done: no
/// 'readFromFolder', the install path still the cache copy, still enabled, and two more keys, 'errors', which names
/// the marketplace as failed to load, and 'errorDetails'. The old folder is named nowhere in it. (What 'errorDetails'
/// held was not written down when it was seen; what it holds here is made up.)
fn listed_after_the_move(m: &Machine) -> Value {
    let error = format!("Marketplace {MARKET} failed to load: cache-miss");
    json!({
        "id": format!("cope@{MARKET}"),
        "version": "0.1.0",
        "scope": "user",
        "enabled": true,
        "installPath": cache(m),
        "folderVersion": "0.1.0",
        "installedAt": "2026-11-24T10:00:00.000Z",
        "lastUpdated": "2026-11-24T10:00:00.000Z",
        "errors": [error],
        "errorDetails": [{ "made up": error }]
    })
}

/// Tell the stand-in for Claude Code to answer the first three of the four calls as the real Claude Code was seen to
/// answer them for a folder that was moved from one place to another: each ends with 0 and asks nothing.
fn answers_as_after_a_move(m: &Machine, old: &Path, new: &Path) {
    m.tell("claude", &["plugin", "validate"], answer("Validation passed with warnings\n", "", 0));
    let added = format!("Marketplace '{MARKET}' was already added from dir:{} and now points at dir:{}. Plugins already installed from it now update from the new source. To undo, add the previous source again.\n", old.display(), new.display());
    m.tell("claude", &["plugin", "marketplace", "add"], answer(&added, "", 0));
    let installed = format!("Plugin \"cope@{MARKET}\" is already installed (scope: user) \u{2014} it loads in place from {}, so edits there take effect at the next session start or /reload-plugins\n", new.join("plugin").display());
    m.tell("claude", &["plugin", "install"], answer(&installed, "", 0));
}

/// A first install from the machine's COPE folder, which is to end 'installed'. The list read for looking holds no
/// 'cope', and the list after the four holds it read from that folder.
fn installed(m: &Machine) -> Ran {
    next_lists(m, &[json!([]), json!([listed_from(m, &m.cope)])]);
    let ran = run(m, &m.cope, &[]);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "the first install: {}", ran.stdout);
    assert_eq!(ran.report["files"], files(m, &m.cope, "written", "written", "written"), "the first install: {}", ran.stdout);
    assert_eq!(ran.calls, [the_two(), the_four(&m.cope)].concat());
    ran
}

fn read_defaults(m: &Machine) -> Value {
    serde_json::from_slice(&fs::read(defaults_at(m)).unwrap()).unwrap()
}

/// The copy the report says was kept of a file the install rewrote: the report says 'replaced, copy kept at ...'
/// with the copy's place, the copy is beside the file under another name, and its bytes are the old file's.
fn copy_kept(ran: &Ran, name: &str, at: &Path, old: &[u8]) -> PathBuf {
    let files = ran.report["files"].as_array().unwrap_or_else(|| panic!("{}", ran.stdout));
    let said = files.iter().find(|file| file["name"] == name).unwrap_or_else(|| panic!("{name}: {}", ran.stdout));
    let copy = PathBuf::from(said["copy"].as_str().unwrap_or_else(|| panic!("{name}: the report gives the copy's place: {}", ran.stdout)));
    assert_eq!(said["state"], json!(format!("replaced, copy kept at {}", copy.to_string_lossy())), "{name}: {}", ran.stdout);
    assert_eq!(said["path"], json!(at), "{name}: {}", ran.stdout);
    assert!(copy.parent() == at.parent() && copy != at, "{name}: the copy is beside the file: {}", copy.display());
    assert_eq!(fs::read(&copy).unwrap_or_else(|why| panic!("{name}: the copy is there ({why}): {}", copy.display())), old, "{name}: the copy's bytes are the old file's");
    copy
}

/// A path from the home folder, as a listing of it gives it.
fn from_home(m: &Machine, at: &Path) -> String {
    slashed(at.strip_prefix(&m.home).unwrap())
}

/// The sentence the report holds on projects set up before the move.
fn says_of_earlier_projects(report: &Value) -> bool {
    report["earlier_projects"].as_str().is_some_and(|said| said.contains("Projects set up before the move keep the old paths in their own settings") && said.contains("does not change them"))
}

/// A machine on which COPE was installed, a tier's model then changed by the person in their defaults, a project set
/// up, and the COPE folder then moved. The stand-in for Claude Code lists the plugin as the real one does after a
/// move, for each list read for looking from now on. Gives the machine, the old place of the folder, and the place of
/// the project's settings with their bytes.
fn moved(name: &str) -> (Machine, PathBuf, (PathBuf, Vec<u8>)) {
    let mut m = machine(name);
    installed(&m);
    // A setting the person changed, in a form of their own.
    let mut theirs = read_defaults(&m);
    assert_eq!(theirs["tiers"]["middle"]["model"], "claude-sonnet-5-5", "the template's model");
    theirs["tiers"]["middle"]["model"] = json!("zorp-model-9");
    theirs["user"] = json!("Blenda");
    fs::write(defaults_at(&m), format!("{theirs}\r\n")).unwrap();
    // A project set up before the move: its settings are a copy of the defaults as they then stood, with a goal.
    let mut settings = theirs.clone();
    settings["goal"] = json!("made up");
    let project = m.home.join("a project set up before").join(".cope").join("settings.json");
    fs::create_dir_all(project.parent().unwrap()).unwrap();
    fs::write(&project, format!("{settings}\r\n")).unwrap();
    let bytes = fs::read(&project).unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains(&format!("{}/playbooks/runner", slashed(&m.cope))), "the project's settings hold the old paths");

    let old = m.move_cope(MOVED_TO);
    assert!(m.cope.to_string_lossy().contains(' ') && !slashed(&m.cope).to_lowercase().contains(&slashed(&old).to_lowercase()));
    answers_as_after_a_move(&m, &old, &m.cope);
    next_lists(&m, &[json!([listed_after_the_move(&m)])]);
    (m, old, (project, bytes))
}

// "Run from a folder that was moved, the install finds that the folder the machine's COPE points at is no longer
// there, takes that as a move and not as another install, and mends the paths without the word to replace: the four
// path settings, the '/cope' command and the server file name the new place; the four Claude calls of behaviour 8
// are made for the new folder; the report says 'moved from' with the old place, and says that projects set up before
// the move keep the old paths in their own settings and that the program does not change them." And: "install,
// rename the made-up COPE folder, install from the new place: outcome 'installed', code 0; the three files read back
// name only the new place and every path in them exists; a tier's model changed before the move is still as changed;
// the report holds 'moved from' and the old place, and the sentence on earlier projects; the stand-in's record shows
// the four calls with the new folder and the plugin counted in place from the new folder; a made-up project's
// '.cope/settings.json' written before the move is byte for byte as before."
#[test]
fn installed_then_moved_an_install_from_the_new_place_mends_the_paths_with_no_word_to_replace_and_says_moved_from() {
    let (m, old, (project, project_bytes)) = moved("m-moved");
    let (old_defaults, old_command) = (fs::read(defaults_at(&m)).unwrap(), fs::read(command_at(&m)).unwrap());
    let theirs: Value = serde_json::from_slice(&old_defaults).unwrap();
    // The lists in turn: the one read for looking, as after a move; and the one after the four, mended.
    next_lists(&m, &[json!([listed_after_the_move(&m)]), json!([listed_from(&m, &m.cope)])]);
    let (home, cope) = (listing(&m.home), listing(&m.cope));

    let ran = run(&m, &m.cope, &[]);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert!(ran.report.get("why").is_none() && ran.report.get("failed_call").is_none() && ran.report.get("other_folder").is_none(), "{}", ran.stdout);

    // The report says 'moved from' with the old place, and the sentence on earlier projects.
    assert!(names(&ran.report["moved_from"], &old), "{}", ran.stdout);
    let said = ran.report["moved"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout));
    assert!(said.contains("moved from") && said.contains(&old.to_string_lossy().to_string()) && said.contains(&m.cope.to_string_lossy().to_string()), "{said}");
    assert!(says_of_earlier_projects(&ran.report), "{}", ran.stdout);
    // What was found at the two files before they were mended: each named the folder that is gone.
    for place in [THE_DEFAULTS_FILE, THE_COMMAND_FILE] {
        let there = &ran.report["already_there"][place];
        assert_eq!(there["is"], A_GONE_FOLDERS, "{place}: {}", ran.stdout);
        assert!(names(&there["folder"], &old), "{place}: {}", ran.stdout);
    }

    // The four calls were made, in order with nothing between them, with the new folder, after the look's two.
    assert_eq!(ran.calls, [the_two(), the_four(&m.cope)].concat());
    assert_eq!(ran.report["calls_made"].as_array().map(Vec::len), Some(4), "{}", ran.stdout);
    // The plugin is counted in place from the new folder.
    assert_eq!((&ran.report["plugin_entry"], &ran.report["plugin_in_place"]), (&json!("written"), &json!(true)), "{}", ran.stdout);
    assert_eq!(ran.report["plugin_after"]["listed"][0]["place"], json!(m.cope.join("plugin")), "{}", ran.stdout);

    // The defaults file and the command file were each first copied beside themselves; the server file is written.
    let copy_of_defaults = copy_kept(&ran, THE_DEFAULTS_FILE, &defaults_at(&m), &old_defaults);
    let copy_of_command = copy_kept(&ran, THE_COMMAND_FILE, &command_at(&m), &old_command);
    assert_eq!(ran.report["files"][1], json!({ "name": "the plugin's server file", "state": "written", "path": in_folder(&m.cope, SERVER_FILE) }), "{}", ran.stdout);

    // The three files read back name only the new place, and every path in them exists.
    let (old_s, new_s) = (slashed(&old), slashed(&m.cope));
    let defaults_text = fs::read_to_string(defaults_at(&m)).unwrap();
    let defaults: Value = serde_json::from_str(&defaults_text).unwrap();
    let mut expected = theirs.clone();
    expected["playbook"] = json!(format!("{new_s}/playbooks/runner"));
    expected["map_checks"][0]["args"][0] = json!(format!("{new_s}/tools/okf/check.py"));
    expected["after_map_change"][0]["args"][0] = json!(format!("{new_s}/tools/okf/index.mjs"));
    assert_eq!(defaults, expected, "the four path settings name the new place, and every other setting is as the person left it");
    assert_eq!(defaults["host"]["program"], json!(format!("{}/claude.exe", slashed(&m.path))));
    assert_eq!(ran.report["settings_rewritten"], json!(["playbook", "map_checks", "after_map_change"]), "{}", ran.stdout);
    // A tier's model changed before the move is still as changed.
    assert_eq!(defaults["tiers"]["middle"]["model"], "zorp-model-9");
    assert_eq!(defaults["user"], "Blenda");
    let command_text = fs::read_to_string(command_at(&m)).unwrap();
    let text_named = format!("{new_s}/{COMMAND_TEXT}");
    assert!(command_text.contains(&format!("`{text_named}`")), "{command_text}");
    assert_eq!(command_text.lines().last(), Some(format!("<!-- COPE's install wrote this file, for the COPE folder {new_s} -->").as_str()));
    let server_text = fs::read_to_string(in_folder(&m.cope, SERVER_FILE)).unwrap();
    let gate_named = format!("{new_s}/{}", PIECES[0].1);
    assert_eq!(serde_json::from_str::<Value>(&server_text).unwrap(), json!({ "mcpServers": { "cope": { "command": gate_named, "args": ["orc"] } } }));
    for text in [&defaults_text, &command_text, &server_text] {
        assert!(!text.replace('\\', "/").to_lowercase().contains(&old_s.to_lowercase()), "nothing written names the old place: {text}");
    }
    let paths = [defaults["playbook"].as_str().unwrap(), defaults["host"]["program"].as_str().unwrap(), defaults["map_checks"][0]["program"].as_str().unwrap(), defaults["map_checks"][0]["args"][0].as_str().unwrap(), defaults["after_map_change"][0]["program"].as_str().unwrap(), defaults["after_map_change"][0]["args"][0].as_str().unwrap(), text_named.as_str(), new_s.as_str(), gate_named.as_str()];
    for path in paths {
        assert!(Path::new(path).is_absolute() && Path::new(path).exists(), "every path in the three files exists: {path}");
    }

    // The Gate that was tried is the one at the new place.
    assert_eq!(ran.report["gate_tried"]["gate"], json!(m.gate()), "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["folder_is"], "a new project", "{}", ran.stdout);
    assert!(ran.report["next"].as_str().is_some_and(|next| next.contains("'/cope'")), "{}", ran.stdout);

    // The project set up before the move: its settings are byte for byte as before, old paths and all.
    assert_eq!(fs::read(&project).unwrap(), project_bytes, "the project's settings are byte for byte as before");
    // The home differs by the two files and their two copies and nothing else; the folder by its server file; and
    // nothing is made at the old place.
    let mut expected = home;
    expected.insert(from_home(&m, &defaults_at(&m)), Some(defaults_text.clone().into_bytes()));
    expected.insert(from_home(&m, &command_at(&m)), Some(command_text.clone().into_bytes()));
    expected.insert(from_home(&m, &copy_of_defaults), Some(old_defaults));
    expected.insert(from_home(&m, &copy_of_command), Some(old_command));
    assert!(listing(&m.home) == expected, "{:?}", listing(&m.home).keys().collect::<Vec<_>>());
    let mut expected = cope;
    expected.insert(SERVER_FILE.to_string(), Some(server_text.into_bytes()));
    assert!(listing(&m.cope) == expected, "{:?}", listing(&m.cope).keys().collect::<Vec<_>>());
    assert!(!old.exists(), "nothing is made at the old place");
    assert!(listing(&m.temp).is_empty());

    // COPE is now installed from the new place: a run after that changes nothing, copies nothing, and says nothing
    // of a move.
    let after = (listing(&m.home), listing(&m.cope));
    let ran = run(&m, &m.cope, &[]);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert_eq!(ran.report["files"], files(&m, &m.cope, "as it was", "as it was", "as it was"), "{}", ran.stdout);
    assert_eq!(ran.calls, the_two());
    assert!(ran.report.get("moved_from").is_none() && ran.report.get("moved").is_none() && ran.report.get("earlier_projects").is_none(), "{}", ran.stdout);
    assert_eq!(ran.report["is_installed"], "from this folder", "{}", ran.stdout);
    assert!((listing(&m.home), listing(&m.cope)) == after, "nothing is changed, and no copy is made");
    assert_eq!(fs::read(&project).unwrap(), project_bytes);
}

type Listing = std::collections::BTreeMap<String, Option<Vec<u8>>>;

/// A look-only run, which is to end with 0, say it is a look, give no outcome, ask Claude Code for its version and
/// its list and nothing else, and write nothing.
fn look(m: &Machine) -> Ran {
    let before: (Listing, Listing) = (listing(&m.home), listing(&m.cope));
    let ran = run(m, &m.cope, &["--look"]);
    assert_eq!((ran.code, ran.report["run"].as_str()), (Some(0), Some("look")), "{}", ran.stdout);
    assert!(ran.report.get("outcome").is_none() && ran.report.get("files").is_none(), "{}", ran.stdout);
    assert_eq!(ran.calls, the_two());
    assert!((listing(&m.home), listing(&m.cope)) == before, "a look writes nothing");
    assert!(listing(&m.temp).is_empty(), "a look tries no Gate");
    ran
}

// "A look-only run from the new place says it was moved, from where, and writes nothing."
#[test]
fn a_look_from_the_new_place_says_it_was_moved_and_from_where_and_writes_nothing() {
    let (m, old, (project, project_bytes)) = moved("m-look");
    let ran = look(&m);
    let is = ran.report["is_installed"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout));
    assert!(is.starts_with("from this folder, which was moved"), "{is}");
    assert!(names(&ran.report["moved_from"], &old), "{}", ran.stdout);
    let said = ran.report["moved"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout));
    assert!(said.contains("moved from") && said.contains(&old.to_string_lossy().to_string()) && said.contains(&m.cope.to_string_lossy().to_string()), "{said}");
    assert!(says_of_earlier_projects(&ran.report), "{}", ran.stdout);
    // It is not called COPE from another folder, nor something of the person's own.
    assert!(ran.report.get("other_folder").is_none() && ran.report.get("points_at_it").is_none() && ran.report.get("the_persons_own").is_none(), "{}", ran.stdout);
    // Each of the two files names the folder that is gone; the plugin's entry names no folder at all.
    for place in [THE_DEFAULTS_FILE, THE_COMMAND_FILE] {
        let there = &ran.report["already_there"][place];
        assert_eq!(there["is"], A_GONE_FOLDERS, "{place}: {}", ran.stdout);
        assert!(names(&there["folder"], &old), "{place}: {}", ran.stdout);
    }
    let entry = &ran.report["already_there"][THE_PLUGINS_ENTRY];
    assert_eq!(entry["is"], "listed with no folder it is read from", "{}", ran.stdout);
    assert!(entry.get("folder").is_none() && !ran.report["plugin"].to_string().replace("\\\\", "/").to_lowercase().contains(&slashed(&old).to_lowercase()), "the old folder is not named in the list: {}", ran.stdout);
    assert_eq!(ran.report["plugin"]["listed"][0]["place"], json!(cache(&m)), "the entry gives only the cache copy: {}", ran.stdout);
    assert!(!old.exists(), "nothing is made at the old place");
    assert_eq!(fs::read(&project).unwrap(), project_bytes);
}

// What counts as a move: at least one of the defaults file and the command file names a COPE folder that is gone.
// For the plugin a move is not read from the list: whatever the list holds of this plugin from this marketplace with
// no folder that is there (the entry as after a move, the same with no errors, or no entry at all), the run is not
// stopped, the four calls are made, and they mend it.
#[test]
fn either_file_alone_naming_a_folder_that_is_gone_is_a_move_whatever_the_list_holds_of_the_plugin() {
    let lists: [(&str, fn(&Machine) -> Value); 3] = [
        ("the entry as after a move", |m| json!([listed_after_the_move(m)])),
        ("the entry with only the copy and no errors", |m| {
            let mut entry = listed_after_the_move(m);
            entry.as_object_mut().unwrap().remove("errors");
            entry.as_object_mut().unwrap().remove("errorDetails");
            json!([{ "id": "zorp@elsewhere", "scope": "user", "enabled": true, "installPath": cache(m) }, entry])
        }),
        ("no entry", |_| json!([])),
    ];
    for (n, (what, list)) in lists.into_iter().enumerate() {
        for the_one in [THE_DEFAULTS_FILE, THE_COMMAND_FILE] {
            let what = format!("{the_one} alone, {what}");
            let (m, old, _project) = moved(&format!("m-one-file-{n}-{}", the_one.len()));
            // The other of the two files is taken away.
            let (kept, taken) = if the_one == THE_DEFAULTS_FILE { (defaults_at(&m), command_at(&m)) } else { (command_at(&m), defaults_at(&m)) };
            fs::remove_file(&taken).unwrap();
            let kept_bytes = fs::read(&kept).unwrap();
            next_lists(&m, &[list(&m), list(&m), json!([listed_from(&m, &m.cope)])]);

            let ran = look(&m);
            assert!(ran.report["is_installed"].as_str().unwrap().starts_with("from this folder, which was moved"), "{what}: {}", ran.stdout);
            assert!(names(&ran.report["moved_from"], &old), "{what}: {}", ran.stdout);

            let ran = run(&m, &m.cope, &[]);
            assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{what}: {}", ran.stdout);
            assert!(names(&ran.report["moved_from"], &old) && ran.report["moved"].as_str().unwrap().contains("moved from") && says_of_earlier_projects(&ran.report), "{what}: {}", ran.stdout);
            assert_eq!(ran.calls, [the_two(), the_four(&m.cope)].concat(), "{what}: the four are made");
            assert_eq!((&ran.report["plugin_entry"], &ran.report["plugin_in_place"]), (&json!("written"), &json!(true)), "{what}: {}", ran.stdout);
            // The file that named the gone folder was copied and mended; the one that was not there is written.
            copy_kept(&ran, the_one, &kept, &kept_bytes);
            let other = if the_one == THE_DEFAULTS_FILE { THE_COMMAND_FILE } else { THE_DEFAULTS_FILE };
            let said = ran.report["files"].as_array().unwrap().iter().find(|file| file["name"] == other).unwrap();
            assert_eq!(said, &json!({ "name": other, "state": "written", "path": taken }), "{what}: {}", ran.stdout);
            let (old_s, new_s) = (slashed(&old).to_lowercase(), slashed(&m.cope));
            assert_eq!(read_defaults(&m)["playbook"], json!(format!("{new_s}/playbooks/runner")), "{what}");
            for at in [defaults_at(&m), command_at(&m), in_folder(&m.cope, SERVER_FILE)] {
                assert!(!fs::read_to_string(&at).unwrap().replace('\\', "/").to_lowercase().contains(&old_s), "{what}: {} names only the new place", at.display());
            }
        }
    }
}

/// Write a command file that holds a marker of the install's naming this folder, and other words.
fn command_of(m: &Machine, folder: &Path) {
    fs::write(command_at(m), format!("words of another COPE folder's command, made up\n\n<!-- COPE's install wrote this file, for the COPE folder {} -->\n", slashed(folder))).unwrap();
}

/// Write a defaults file whose 'playbook' setting names this place, with a tier's model of the person's own.
fn defaults_of(m: &Machine, playbook: &str) {
    fs::write(defaults_at(m), format!("{}\r\n", json!({ "cards": "map", "playbook": playbook, "tiers": { "middle": { "model": "zorp-model-9" } } }))).unwrap();
}

// "Mixed machines (one place names a gone folder, another names a folder that is there, or is the person's own) are
// not a move: the stop of ticket 8 holds for them, and the report says so." Each: the outcome 'not installed: COPE
// is installed from another folder', code 4, nothing written and none of the four calls made; no 'moved from'; and
// the reason names the folder that is gone and says that this is not taken as a move.
#[test]
fn a_machine_where_one_place_names_a_gone_folder_and_another_stands_against_it_is_not_a_move_and_the_install_stops() {
    /// What the look is to say COPE is: installed from another folder, or something of the person's own.
    #[derive(PartialEq)]
    enum Against {
        AnotherFolder(&'static str),
        ThePersonsOwn(&'static str),
    }
    use Against::*;
    let cases: [(&str, Against, fn(&Machine, &Path)); 6] = [
        ("the defaults name a gone folder, the command another that is there", AnotherFolder(THE_COMMAND_FILE), |m, second| command_of(m, second)),
        ("the command names a gone folder, the defaults another that is there", AnotherFolder(THE_DEFAULTS_FILE), |m, second| defaults_of(m, &format!("{}/playbooks/runner", slashed(second)))),
        ("the defaults name a gone folder, the command is the person's own", ThePersonsOwn(THE_COMMAND_FILE), |m, _| fs::write(command_at(m), b"the person's own cope command \xfe\r\n, which names no COPE folder").unwrap()),
        ("the command names a gone folder, the defaults are the person's own", ThePersonsOwn(THE_DEFAULTS_FILE), |m, _| defaults_of(m, "somewhere of the person's own")),
        ("both name a gone folder, the plugin is listed from another folder that is there", AnotherFolder(THE_PLUGINS_ENTRY), |m, second| next_lists(m, &[json!([listed_from(m, second)])])),
        ("both name a gone folder, a plugin of the name is listed from another marketplace", ThePersonsOwn(THE_PLUGINS_ENTRY), |m, _| {
            let theirs = m.home.join("their plugins").join("plugin");
            fs::create_dir_all(&theirs).unwrap();
            next_lists(m, &[json!([listed_after_the_move(m), { "id": "cope@elsewhere", "scope": "user", "enabled": true, "installPath": cache(m), "readFromFolder": theirs }])]);
        }),
    ];
    for (n, (what, against, put)) in cases.into_iter().enumerate() {
        let (m, old, (project, project_bytes)) = moved(&format!("m-mixed-{n}"));
        let second = m.second_cope();
        fs::copy(GATE, in_folder(&second, PIECES[0].1)).unwrap();
        put(&m, &second);
        let before = (listing(&m.home), listing(&m.cope), listing(&second));

        let ran = look(&m);
        let is = ran.report["is_installed"].as_str().unwrap();
        match &against {
            AnotherFolder(place) => {
                assert_eq!(is, "from another folder", "{what}: {}", ran.stdout);
                assert!(names(&ran.report["other_folder"], &second), "{what}: {}", ran.stdout);
                assert_eq!(ran.report["points_at_it"], json!([place]), "{what}: {}", ran.stdout);
            }
            ThePersonsOwn(place) => {
                assert!(is.starts_with("not by COPE's install"), "{what}: {}", ran.stdout);
                assert_eq!(ran.report["the_persons_own"], json!([place]), "{what}: {}", ran.stdout);
            }
        }
        assert!(ran.report.get("moved_from").is_none() && ran.report.get("moved").is_none() && ran.report.get("earlier_projects").is_none(), "{what}: a look does not call it a move: {}", ran.stdout);

        let ran = run(&m, &m.cope, &[]);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(4), Some("not installed: COPE is installed from another folder")), "{what}: {}", ran.stdout);
        assert_eq!(ran.report["files"], files(&m, &m.cope, "not written", "not written", "not written"), "{what}: {}", ran.stdout);
        assert_eq!(ran.calls, the_two(), "{what}: none of the four is made");
        assert!((listing(&m.home), listing(&m.cope), listing(&second)) == before, "{what}: nothing is written");
        assert!(listing(&m.temp).is_empty() && !old.exists(), "{what}");
        assert!(ran.report.get("moved_from").is_none() && ran.report.get("moved").is_none(), "{what}: it is not called a move: {}", ran.stdout);
        // What still names the gone folder is said to, each by its place.
        let gone: Vec<&str> = [THE_DEFAULTS_FILE, THE_COMMAND_FILE].into_iter().filter(|place| against != AnotherFolder(place) && against != ThePersonsOwn(place)).collect();
        for place in &gone {
            let there = &ran.report["already_there"][*place];
            assert_eq!(there["is"], A_GONE_FOLDERS, "{what}, {place}: {}", ran.stdout);
            assert!(names(&there["folder"], &old), "{what}, {place}: {}", ran.stdout);
        }
        // The report says so: the reason names the gone folder, and says this is not taken as a move.
        let why = ran.report["why"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout));
        assert!(why.contains(&old.to_string_lossy().to_string()) && why.contains("no longer there") && why.contains("not taken as COPE's folder having been moved") && why.contains("Nothing was written") && why.contains("--replace"), "{what}: {why}");
        for place in &gone {
            assert!(why.contains(place), "{what}: the reason names {place}: {why}");
        }
        assert_eq!(fs::read(&project).unwrap(), project_bytes, "{what}");
    }
}

// On such a machine the word to replace is what installs from this folder, as "A machine that already has COPE from
// another folder" has it. The file that named the gone folder is mended as after a move, so what the person
// changed in it is kept; the other is replaced; each is first copied beside itself; and it is not called a move.
#[test]
fn on_a_mixed_machine_the_word_to_replace_installs_and_the_file_that_named_the_gone_folder_keeps_the_persons_settings() {
    let (m, old, _project) = moved("m-mixed-replace");
    let second = m.second_cope();
    command_of(&m, &second);
    let (old_defaults, old_command) = (fs::read(defaults_at(&m)).unwrap(), fs::read(command_at(&m)).unwrap());
    next_lists(&m, &[json!([listed_after_the_move(&m)]), json!([listed_from(&m, &m.cope)])]);
    let ran = run(&m, &m.cope, &["--replace"]);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert!(ran.report.get("moved_from").is_none() && ran.report.get("moved").is_none(), "{}", ran.stdout);
    copy_kept(&ran, THE_DEFAULTS_FILE, &defaults_at(&m), &old_defaults);
    copy_kept(&ran, THE_COMMAND_FILE, &command_at(&m), &old_command);
    let defaults = read_defaults(&m);
    assert_eq!((&defaults["tiers"]["middle"]["model"], &defaults["user"]), (&json!("zorp-model-9"), &json!("Blenda")));
    assert_eq!(defaults["playbook"], json!(format!("{}/playbooks/runner", slashed(&m.cope))));
    assert!(fs::read_to_string(command_at(&m)).unwrap().ends_with(&format!("for the COPE folder {} -->\n", slashed(&m.cope))));
    assert!(!old.exists() && listing(&second).get(SERVER_FILE).is_none(), "nothing is written at the old place or in the other folder");
}

/// The last line of the '/cope' command file's words, as the repository's own list is to give it: what a session
/// tells the person where the file the command names is not there, which is so after COPE's folder was moved.
const IF_THE_TEXT_IS_NOT_THERE: &str = "If that file is not there, do nothing else: tell the user that COPE's folder has been moved or removed. Tell them that, if it was moved, they put this right by opening COPE's folder, where it is now, in Claude Code and saying yes when Claude asks whether to install COPE: the install then mends the paths. If it was removed, they unpack COPE's zip again, open the folder that makes in Claude Code, and say yes when Claude asks whether to install COPE. Either way, projects that were set up before keep the old paths in their own settings, which the install does not change; the install's report says how to mend one.";

// The '/cope' command file's last line says how a moved folder is put right, in plain words: open COPE's folder,
// where it is now, in Claude Code, and say yes to installing. That is true now that an install from the new place
// mends the paths. The words are the repository's own list's, and they are what an install writes.
#[test]
fn the_command_files_last_line_says_how_a_moved_folder_is_put_right_in_plain_words() {
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository(), LIST)).unwrap()).unwrap();
    let says: Vec<&str> = list["command_file"]["says"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect();
    assert_eq!(says.last(), Some(&IF_THE_TEXT_IS_NOT_THERE));
    let last = says.last().unwrap().to_lowercase();
    for words in ["moved or removed", "opening cope's folder", "where it is now", "in claude code", "saying yes", "install cope"] {
        assert!(last.contains(words), "the last line says '{words}': {last}");
    }
    assert!(!last.contains("puts this right") && !last.contains("running cope's install"), "it says how, and not only that an install puts it right: {last}");
    assert!(!last.contains(['/', '\\', '{']), "it names no path: {last}");
    // An install writes those words, and after a move the mended file holds them too.
    let (m, _old, _project) = moved("m-wording");
    next_lists(&m, &[json!([listed_after_the_move(&m)]), json!([listed_from(&m, &m.cope)])]);
    let ran = run(&m, &m.cope, &[]);
    assert_eq!(ran.report["outcome"], "installed", "{}", ran.stdout);
    let text = fs::read_to_string(command_at(&m)).unwrap();
    assert!(text.contains(&format!("\n\n{IF_THE_TEXT_IS_NOT_THERE}\n\n<!--")), "{text}");
}
