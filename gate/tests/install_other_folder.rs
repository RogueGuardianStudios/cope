//! The install run, `cope-gate install`, on a machine that already has COPE from another folder, or that holds a
//! 'cope' the install did not write: spec 06, "A machine that already has COPE from another folder", and what a
//! look-only run says of it.
//!
//! Every test runs the built Gate on a made-up machine: one made-up home folder and two made-up COPE folders, whose
//! names each hold a space, a made-up PATH folder of stand-in programs and a made-up temp folder. The stand-in for
//! Claude Code records each call and answers as told. The Gate that is tried at the end is a copy of the built Gate
//! at the shipped Gate's place in each made-up COPE folder. The real Claude program is never run, and the real home
//! folder and the real Claude settings are never read or written.

mod common;

use common::machine::{in_folder, listing, machine_the_plugin_goes_in_on, next_lists, slashed, the_four, the_two, Machine, Ran, COMMAND_FILE, MARKET, PIECES};
use common::GATE;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const SERVER_FILE: &str = "plugin/.mcp.json";

/// What a person's home may hold before COPE is installed, made up.
const STRAY: (&str, &[u8]) = (".cope/a stray file.txt", b"made up, and not the install's to touch \xff\r\n");
const OF_THE_HOST: (&str, &[u8]) = (".claude/settings.json", b"{ \"made up\": true }\n");

const THE_DEFAULTS_FILE: &str = "the defaults file";
const THE_COMMAND_FILE: &str = "the command file";
const THE_PLUGINS_ENTRY: &str = "the plugin's entry";

/// One made-up home and two made-up COPE folders, the machine's own and a second beside it, each with a copy of the
/// built Gate at the shipped Gate's place; and in the made-up home what a person's home may hold.
fn two_folders(name: &str) -> (Machine, PathBuf) {
    let m = machine_the_plugin_goes_in_on(name);
    let second = m.second_cope();
    for folder in [&m.cope, &second] {
        fs::copy(GATE, in_folder(folder, PIECES[0].1)).unwrap();
    }
    for (place, bytes) in [STRAY, OF_THE_HOST] {
        fs::create_dir_all(in_folder(&m.home, place).parent().unwrap()).unwrap();
        fs::write(in_folder(&m.home, place), bytes).unwrap();
    }
    assert!(m.cope.to_string_lossy().contains("a cope") && second.to_string_lossy().contains("another cope") && m.home.to_string_lossy().contains("a home"), "each name holds a space");
    (m, second)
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

/// The entry of 'cope' as the real Claude Code lists a plugin installed from a folder: enabled, at user scope, a
/// copy in its cache under the home folder, and read from the plugin's folder inside that COPE folder.
fn cope_in(m: &Machine, folder: &Path) -> Value {
    json!({ "id": format!("cope@{MARKET}"), "version": "0.1.0", "scope": "user", "enabled": true, "installPath": cache(m), "readFromFolder": folder.join("plugin") })
}

/// The copy Claude Code keeps of the plugin in its own cache under the home folder.
fn cache(m: &Machine) -> PathBuf {
    m.home.join(".claude").join("plugins").join("cache").join(MARKET).join("cope").join("0.1.0")
}

/// A first install from the machine's own COPE folder, which is to end 'installed'. The list read for looking holds
/// no 'cope', and the list after the four holds it inside that folder.
fn installed_from_the_first(m: &Machine) -> Ran {
    next_lists(m, &[json!([]), json!([cope_in(m, &m.cope)])]);
    let ran = run(m, &m.cope, &[]);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "the first install: {}", ran.stdout);
    assert_eq!(ran.report["files"], files(m, &m.cope, "written", "written", "written"), "the first install: {}", ran.stdout);
    assert_eq!(ran.calls, [the_two(), the_four(&m.cope)].concat());
    ran
}

type Listing = BTreeMap<String, Option<Vec<u8>>>;

/// Every file of the home and of both COPE folders.
fn everything(m: &Machine, second: &Path) -> (Listing, Listing, Listing) {
    (listing(&m.home), listing(&m.cope), listing(second))
}

/// A run that stopped because COPE is installed from another folder, or a 'cope' is there that the install did not
/// write: the outcome, code 4, every file 'not written', no step gone through, and the version call and one list
/// call and nothing else.
fn stopped(m: &Machine, folder: &Path, ran: &Ran, what: &str) {
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(4), Some("not installed: COPE is installed from another folder")), "{what}: {}", ran.stdout);
    assert_eq!(ran.report["files"], files(m, folder, "not written", "not written", "not written"), "{what}: {}", ran.stdout);
    assert_eq!(ran.calls, the_two(), "{what}: the record of the run holds the version call and one list call and nothing else");
    for key in ["calls_made", "plugin_after", "gate_version", "gate_tried", "failed_call"] {
        assert!(ran.report.get(key).is_none(), "{what}: no step was gone through, so the report holds no '{key}': {}", ran.stdout);
    }
    // The plugin's entry is said to be not written, and what to do next is not to run the command.
    assert_eq!(ran.report["plugin_entry"], "not written", "{what}: {}", ran.stdout);
    assert!(ran.report["next"].as_str().is_some_and(|next| next.contains("Nothing was written") && !next.contains("'/cope'")), "{what}: {}", ran.stdout);
    assert!(listing(&m.temp).is_empty(), "{what}: no Gate was tried");
    assert!(!ran.stdout.contains("\"written\"") && !ran.stdout.contains("replaced"), "{what}: the report says of nothing that it was written or replaced: {}", ran.stdout);
}

// "Where the defaults file, the '/cope' command or Claude Code's list of plugins shows COPE installed from another
// folder that is still there ... the install stops and writes nothing: outcome 'not installed: COPE is installed
// from another folder', code 4, the report names that folder and which of the three places point at it. The stop is
// made by the look, before anything is written: ... only the version call (1) and the list read for looking (2)
// have been made, the list of plugins is judged from call (2), and none of the four is made." And: "install from the
// first, then from the second without the word (the stand-in's list showing 'cope' enabled at user scope inside the
// first folder): the outcome, code 4, the first folder named, the places that point at it named, every file of the
// home AND of both folders byte for byte as before, and the record of that run holds the version call and one list
// call and nothing else."
#[test]
fn installed_from_the_first_folder_an_install_from_the_second_without_the_word_stops_names_the_first_and_writes_nothing() {
    let (m, second) = two_folders("o-stop");
    installed_from_the_first(&m);
    next_lists(&m, &[json!([cope_in(&m, &m.cope)])]);
    let before = everything(&m, &second);
    let ran = run(&m, &second, &[]);
    stopped(&m, &second, &ran, "from the second");
    assert!(names(&ran.report["other_folder"], &m.cope), "the first folder is named: {}", ran.stdout);
    assert_eq!(ran.report["points_at_it"], json!([THE_DEFAULTS_FILE, THE_COMMAND_FILE, THE_PLUGINS_ENTRY]), "{}", ran.stdout);
    assert!(everything(&m, &second) == before, "every file of the home and of both folders is byte for byte as before");
    assert!(!in_folder(&second, SERVER_FILE).exists(), "the second folder's server file is not written");
    // What each of the three places holds, and the folder it points at.
    for place in [THE_DEFAULTS_FILE, THE_COMMAND_FILE, THE_PLUGINS_ENTRY] {
        let said = &ran.report["already_there"][place];
        assert_eq!(said["is"], "another folder's", "{place}: {}", ran.stdout);
        assert!(names(&said["folder"], &m.cope), "{place}: {}", ran.stdout);
    }
    // The reason names the folder, and says in plain words what the person can do.
    let why = ran.report["why"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout));
    assert!(why.contains(&m.cope.to_string_lossy().to_string()) && why.contains("--replace") && why.contains("Nothing was written"), "{why}");
    assert!(!why.contains("cannot yet"), "{why}");
    // The list was judged from the look's own call: the report holds what that list said.
    assert_eq!(ran.report["plugin"]["listed"][0]["place"], json!(m.cope.join("plugin")), "{}", ran.stdout);
}

// "'--look' from the second folder says 'from another folder' and names it." And, of a look-only run: it "says the
// same thing in its is_installed and names the folder; nothing is written by either."
#[test]
fn a_look_from_the_second_folder_says_from_another_folder_names_the_first_and_writes_nothing() {
    let (m, second) = two_folders("o-look");
    installed_from_the_first(&m);
    next_lists(&m, &[json!([cope_in(&m, &m.cope)])]);
    let before = everything(&m, &second);
    let ran = run(&m, &second, &["--look"]);
    assert_eq!((ran.code, ran.report["run"].as_str()), (Some(0), Some("look")), "{}", ran.stdout);
    assert_eq!(ran.report["is_installed"], "from another folder", "{}", ran.stdout);
    assert!(names(&ran.report["other_folder"], &m.cope), "the first folder is named: {}", ran.stdout);
    assert_eq!(ran.report["points_at_it"], json!([THE_DEFAULTS_FILE, THE_COMMAND_FILE, THE_PLUGINS_ENTRY]), "{}", ran.stdout);
    assert!(ran.report.get("outcome").is_none() && ran.report.get("files").is_none(), "{}", ran.stdout);
    assert_eq!(ran.calls, the_two());
    assert!(everything(&m, &second) == before && listing(&m.temp).is_empty(), "a look writes nothing");
    // From the first folder the same machine is 'from this folder', and no other folder is named.
    let ran = run(&m, &m.cope, &["--look"]);
    assert_eq!(ran.report["is_installed"], "from this folder", "{}", ran.stdout);
    assert!(ran.report.get("other_folder").is_none() && ran.report.get("points_at_it").is_none(), "{}", ran.stdout);
}

/// Write a defaults file as an install from another COPE folder would have: its 'playbook' setting names the
/// PlayBook's place inside that folder. Gives its bytes.
fn defaults_of(m: &Machine, playbook: &str) -> Vec<u8> {
    let text = format!("{}\r\n", json!({ "cards": "map", "playbook": playbook, "tiers": { "low": { "model": "zorp-model-1" } } }));
    fs::create_dir_all(defaults_at(m).parent().unwrap()).unwrap();
    fs::write(defaults_at(m), &text).unwrap();
    text.into_bytes()
}

/// Write a command file that holds a marker of the install's naming this folder, and other words. Gives its bytes.
fn command_of(m: &Machine, folder: &str) -> Vec<u8> {
    let text = format!("words of another COPE folder's command, made up\n\n<!-- COPE's install wrote this file, for the COPE folder {folder} -->\n");
    fs::create_dir_all(command_at(m).parent().unwrap()).unwrap();
    fs::write(command_at(m), &text).unwrap();
    text.into_bytes()
}

// "the list read for looking showing 'cope' from another folder that is there, while the defaults and the command
// name none: stopped, code 4, that folder named, none of the four made." The other folder is worked back from the
// plugin's own folder, which is what the list gives, by the plugin's 'source' in the marketplace file.
#[test]
fn the_list_alone_showing_cope_from_another_folder_that_is_there_stops_the_install_and_names_that_folder() {
    // However the list writes the plugin's folder, and whether or not 'cope' is enabled there or at user scope.
    let forms: [(&str, fn(&Machine, &Path) -> Value); 4] = [
        ("as Claude Code prints it", |m, first| cope_in(m, first)),
        ("with forward slashes and a slash at its end", |m, first| {
            let mut entry = cope_in(m, first);
            entry["readFromFolder"] = json!(format!("{}/plugin/", slashed(first)));
            entry
        }),
        ("not enabled, at project scope", |m, first| {
            let mut entry = cope_in(m, first);
            entry["enabled"] = json!(false);
            entry["scope"] = json!("project");
            entry
        }),
        ("with no copy", |_, first| json!({ "id": format!("cope@{MARKET}"), "scope": "user", "enabled": true, "installPath": "", "readFromFolder": first.join("plugin") })),
    ];
    for (n, (what, entry)) in forms.into_iter().enumerate() {
        let (m, second) = two_folders(&format!("o-list-alone-{n}"));
        next_lists(&m, &[json!([{ "id": "zorp@elsewhere", "scope": "user", "enabled": true, "installPath": cache(&m) }, entry(&m, &m.cope)])]);
        assert!(!defaults_at(&m).exists() && !command_at(&m).exists(), "the defaults and the command name none");
        let before = everything(&m, &second);
        let ran = run(&m, &second, &[]);
        stopped(&m, &second, &ran, what);
        assert!(names(&ran.report["other_folder"], &m.cope), "{what}: that folder is named: {}", ran.stdout);
        assert_eq!(ran.report["points_at_it"], json!([THE_PLUGINS_ENTRY]), "{what}: {}", ran.stdout);
        assert_eq!(ran.report["already_there"][THE_DEFAULTS_FILE]["is"], "not there", "{what}");
        assert_eq!(ran.report["already_there"][THE_COMMAND_FILE]["is"], "not there", "{what}");
        assert!(everything(&m, &second) == before, "{what}: nothing is written");
    }
}

// The other folder from each of the other two places alone. From the defaults file: its 'playbook' setting, worked
// back from the place of the PlayBook inside a COPE folder as the list gives it. From the command file: its marker,
// which holds the folder's whole path.
#[test]
fn the_defaults_file_alone_or_the_command_file_alone_naming_another_folder_that_is_there_stops_the_install() {
    let cases: [(&str, &str, fn(&Machine, &Path)); 4] = [
        ("the defaults file", THE_DEFAULTS_FILE, |m, first| {
            defaults_of(m, &format!("{}/playbooks/runner", slashed(first)));
        }),
        ("the defaults file, its path written with backslashes and in other letter case", THE_DEFAULTS_FILE, |m, first| {
            defaults_of(m, &format!("{}\\PlayBooks\\Runner\\", first.to_string_lossy().to_uppercase()));
        }),
        ("the command file", THE_COMMAND_FILE, |m, first| {
            command_of(m, &slashed(first));
        }),
        ("the command file, its path written with backslashes", THE_COMMAND_FILE, |m, first| {
            command_of(m, &first.to_string_lossy());
        }),
    ];
    for (n, (what, place, put)) in cases.into_iter().enumerate() {
        let (m, second) = two_folders(&format!("o-one-place-{n}"));
        put(&m, &m.cope);
        let before = everything(&m, &second);
        let ran = run(&m, &second, &[]);
        stopped(&m, &second, &ran, what);
        assert!(names(&ran.report["other_folder"], &m.cope), "{what}: that folder is named: {}", ran.stdout);
        assert_eq!(ran.report["points_at_it"], json!([place]), "{what}: {}", ran.stdout);
        assert_eq!(ran.report["already_there"][THE_PLUGINS_ENTRY]["is"], "not there", "{what}: {}", ran.stdout);
        assert!(everything(&m, &second) == before, "{what}: nothing is written");
        // A look says the same.
        let ran = run(&m, &second, &["--look"]);
        assert_eq!(ran.report["is_installed"], "from another folder", "{what}: {}", ran.stdout);
        assert!(names(&ran.report["other_folder"], &m.cope), "{what}: {}", ran.stdout);
        assert!(everything(&m, &second) == before, "{what}: a look writes nothing");
    }
}

// Claude Code's cache copy is never another COPE folder: an entry of 'cope' that gives only its copy in the cache
// under the home folder, a folder that is there, is not evidence of another folder. The install goes on, and makes
// the four calls. It is so too where the copy's own folder ends as the plugin's place in a COPE folder does.
#[test]
fn an_entry_of_cope_that_gives_only_claude_codes_cache_copy_is_not_evidence_of_another_folder() {
    for (n, ends) in ["0.1.0", "plugin"].into_iter().enumerate() {
        let (m, second) = two_folders(&format!("o-cache-copy-{n}"));
        // The cache copy is there, and holds what a plugin's folder holds.
        let copy = cache(&m).with_file_name(ends);
        fs::create_dir_all(copy.join("commands")).unwrap();
        let only_a_copy = json!({ "id": format!("cope@{MARKET}"), "version": "0.1.0", "scope": "user", "enabled": true, "installPath": copy });
        next_lists(&m, &[json!([only_a_copy]), json!([only_a_copy]), json!([cope_in(&m, &second)])]);
        let look = run(&m, &second, &["--look"]);
        assert!(look.report["is_installed"].as_str().unwrap().starts_with("cannot be said"), "{ends}: {}", look.stdout);
        assert!(look.report.get("other_folder").is_none() && look.report.get("the_persons_own").is_none(), "{ends}: no folder is named: {}", look.stdout);
        assert_eq!(look.report["already_there"][THE_PLUGINS_ENTRY]["is"], "listed with no folder it is read from", "{ends}: {}", look.stdout);
        assert!(look.report.get("moved_from").is_none(), "{ends}: a move is not read from the list: {}", look.stdout);

        let ran = run(&m, &second, &[]);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{ends}: {}", ran.stdout);
        assert_eq!(ran.calls, [the_two(), the_four(&second)].concat(), "{ends}: the four are made, as where no 'cope' is listed");
        assert!(ran.report.get("other_folder").is_none(), "{ends}: {}", ran.stdout);
    }
}

/// The date of a moment, as the name of a copy holds it: worked out here by counting whole years and then whole
/// months off the days since 1970, by the clock the whole world shares.
fn date_of(secs: u64) -> String {
    let leap = |year: u64| (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let (mut days, mut year, mut month) = (secs / 86400, 1970, 1);
    while days >= if leap(year) { 366 } else { 365 } {
        days -= if leap(year) { 366 } else { 365 };
        year += 1;
    }
    for length in [31, if leap(year) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", days + 1)
}

fn today() -> String {
    date_of(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs())
}

/// The copy the report says was kept of a file the install replaced: the report says 'replaced, copy kept at ...'
/// with the copy's place; the copy is beside the file, under a name that begins as the file's does and holds
/// today's date, and is not a name Claude Code would read a command from; and its bytes are the old file's.
/// `days` is today's date before the run and after it.
fn copy_kept(ran: &Ran, name: &str, at: &Path, old: &[u8], days: &(String, String)) -> PathBuf {
    let files = ran.report["files"].as_array().unwrap_or_else(|| panic!("{}", ran.stdout));
    let said = files.iter().find(|file| file["name"] == name).unwrap_or_else(|| panic!("{name}: {}", ran.stdout));
    let copy = PathBuf::from(said["copy"].as_str().unwrap_or_else(|| panic!("{name}: the report gives the copy's place: {}", ran.stdout)));
    assert_eq!(said["state"], json!(format!("replaced, copy kept at {}", copy.to_string_lossy())), "{name}: {}", ran.stdout);
    assert_eq!(said["path"], json!(at), "{name}: {}", ran.stdout);
    assert_eq!(copy.parent(), at.parent(), "{name}: the copy is beside the file: {}", copy.display());
    let (copy_name, file_name) = (copy.file_name().unwrap().to_string_lossy().to_string(), at.file_name().unwrap().to_string_lossy().to_string());
    assert!(copy_name != file_name && copy_name.starts_with(&file_name), "{name}: the copy's name begins as the file's does: {copy_name}");
    assert!(copy_name.contains(&days.0) || copy_name.contains(&days.1), "{name}: the copy's name holds today's date, {}: {copy_name}", days.1);
    assert!(!copy_name.ends_with(".md") && !copy_name.ends_with(".json"), "{name}: the copy is not a file that is read as the file it copies: {copy_name}");
    assert_eq!(fs::read(&copy).unwrap_or_else(|why| panic!("{name}: the copy is there ({why}): {}", copy.display())), old, "{name}: the copy's bytes are the old file's");
    copy
}

/// A path from the home folder, as a listing of it gives it.
fn from_home(m: &Machine, at: &Path) -> String {
    slashed(at.strip_prefix(&m.home).unwrap())
}

// "With '--replace': each file it is about to replace is first copied beside itself under a name holding the date,
// the report gives each copy's place and says 'replaced, copy kept at ...', and the install then goes on as on a
// clean machine, the four calls made in order, with nothing between them, after the look's two." And: "then with
// '--replace' (the stand-in told to answer the list after the four with 'cope' inside the second folder):
// 'installed', the record holds the look's two calls and then the four in order, each replaced file has a copy
// beside it whose name holds today's date and whose bytes are the old file's, the report gives each copy's place,
// and the defaults, the command and the server file now name the second folder."
#[test]
fn with_the_word_to_replace_each_replaced_file_is_first_copied_beside_itself_and_the_install_goes_on_as_on_a_clean_machine() {
    assert_eq!([date_of(0), date_of(1795478400), date_of(1709251199), date_of(4107542400)], ["1970-01-01", "2026-11-24", "2024-02-29", "2100-03-01"]);
    let (m, second) = two_folders("o-replace");
    installed_from_the_first(&m);
    // A setting the person gave the first folder's defaults: it stays in the copy, and a clean machine has none.
    let mut theirs: Value = serde_json::from_slice(&fs::read(defaults_at(&m)).unwrap()).unwrap();
    theirs["user"] = json!("Blenda");
    fs::write(defaults_at(&m), format!("{theirs}\r\n")).unwrap();
    let (old_defaults, old_command) = (fs::read(defaults_at(&m)).unwrap(), fs::read(command_at(&m)).unwrap());

    // The lists in turn: read for looking by the run without the word, read for looking by the run with it, and
    // after its four.
    next_lists(&m, &[json!([cope_in(&m, &m.cope)]), json!([cope_in(&m, &m.cope)]), json!([cope_in(&m, &second)])]);
    let before = everything(&m, &second);
    let ran = run(&m, &second, &[]);
    stopped(&m, &second, &ran, "without the word");
    assert!(everything(&m, &second) == before, "without the word nothing is written");

    let day_before = today();
    let ran = run(&m, &second, &["--replace"]);
    let days = (day_before, today());
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert_eq!(ran.calls, [the_two(), the_four(&second)].concat(), "the look's two calls and then the four in order, with nothing between them");
    assert_eq!(ran.report["calls_made"].as_array().map(Vec::len), Some(4), "{}", ran.stdout);
    assert_eq!((&ran.report["plugin_entry"], &ran.report["plugin_in_place"]), (&json!("written"), &json!(true)), "{}", ran.stdout);

    // Each replaced file has a copy beside it, and the report gives each copy's place.
    let copy_of_defaults = copy_kept(&ran, THE_DEFAULTS_FILE, &defaults_at(&m), &old_defaults, &days);
    let copy_of_command = copy_kept(&ran, THE_COMMAND_FILE, &command_at(&m), &old_command, &days);
    let said = |copy: &Path| format!("replaced, copy kept at {}", copy.to_string_lossy());
    assert_eq!(
        ran.report["files"],
        json!([
            { "name": THE_DEFAULTS_FILE, "state": said(&copy_of_defaults), "path": defaults_at(&m), "copy": copy_of_defaults },
            { "name": "the plugin's server file", "state": "written", "path": in_folder(&second, SERVER_FILE) },
            { "name": THE_COMMAND_FILE, "state": said(&copy_of_command), "path": command_at(&m), "copy": copy_of_command },
        ]),
        "{}",
        ran.stdout
    );

    // The defaults, the command and the server file now name the second folder, and none of them the first.
    let (first_s, second_s) = (slashed(&m.cope), slashed(&second));
    let defaults_text = fs::read_to_string(defaults_at(&m)).unwrap();
    let defaults: Value = serde_json::from_str(&defaults_text).unwrap();
    assert_eq!(defaults["playbook"], json!(format!("{second_s}/playbooks/runner")));
    assert_eq!(defaults["map_checks"][0]["args"][0], json!(format!("{second_s}/tools/okf/check.py")));
    assert_eq!(defaults["after_map_change"][0]["args"][0], json!(format!("{second_s}/tools/okf/index.mjs")));
    let command_text = fs::read_to_string(command_at(&m)).unwrap();
    assert!(command_text.contains(&format!("`{second_s}/plugin/commands/cope.md`")), "{command_text}");
    assert_eq!(command_text.lines().last(), Some(format!("<!-- COPE's install wrote this file, for the COPE folder {second_s} -->").as_str()));
    let server_text = fs::read_to_string(in_folder(&second, SERVER_FILE)).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&server_text).unwrap(), json!({ "mcpServers": { "cope": { "command": format!("{second_s}/bin/cope-gate.exe"), "args": ["orc"] } } }));
    for text in [&defaults_text, &command_text, &server_text] {
        assert!(!text.to_lowercase().contains(&format!("{}/", first_s.to_lowercase())), "nothing written names the first folder: {text}");
    }
    // As on a clean machine: the defaults are the template with the four settings, and hold nothing of the old file.
    assert!(defaults.get("user").is_none() && defaults.as_object().unwrap().len() == 5, "{defaults_text}");
    // The Gate that was tried is the second folder's.
    assert_eq!(ran.report["gate_tried"]["gate"], json!(in_folder(&second, PIECES[0].1)), "{}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["folder_is"], "a new project", "{}", ran.stdout);

    // The home differs by the two files and the two copies and nothing else; the first folder is byte for byte as
    // before; the second differs by its server file.
    let mut home = before.0.clone();
    home.insert(from_home(&m, &defaults_at(&m)), Some(defaults_text.clone().into_bytes()));
    home.insert(from_home(&m, &command_at(&m)), Some(command_text.clone().into_bytes()));
    home.insert(from_home(&m, &copy_of_defaults), Some(old_defaults.clone()));
    home.insert(from_home(&m, &copy_of_command), Some(old_command.clone()));
    assert!(listing(&m.home) == home, "{:?}", listing(&m.home).keys().collect::<Vec<_>>());
    assert!(listing(&m.cope) == before.1, "the first folder is byte for byte as before");
    let mut of_the_second = before.2.clone();
    of_the_second.insert("plugin/.mcp.json".to_string(), Some(server_text.into_bytes()));
    assert!(listing(&second) == of_the_second, "{:?}", listing(&second).keys().collect::<Vec<_>>());
    assert!(listing(&m.temp).is_empty());

    // COPE is now installed from the second folder: a run from it after that changes nothing and copies nothing.
    let after = everything(&m, &second);
    for with in [&[][..], &["--replace"]] {
        let ran = run(&m, &second, with);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{with:?}: {}", ran.stdout);
        assert_eq!(ran.report["files"], files(&m, &second, "as it was", "as it was", "as it was"), "{with:?}: {}", ran.stdout);
        assert_eq!(ran.calls, the_two(), "{with:?}");
        assert!(everything(&m, &second) == after, "{with:?}: nothing is changed, and no copy is made");
    }
}

/// The three places, each holding a 'cope' the install did not write and nothing of another COPE folder: what is
/// put there, the name the report gives the place, and the file a run with the word to replace copies, if any.
fn of_the_persons_own() -> [(&'static str, fn(&Machine) -> Option<PathBuf>); 5] {
    [
        (THE_COMMAND_FILE, |m| {
            // A '/cope' command file of the person's own that names no COPE folder, and whose bytes are not text.
            fs::create_dir_all(command_at(m).parent().unwrap()).unwrap();
            fs::write(command_at(m), b"the person's own cope command \xfe\r\n, which names no COPE folder").unwrap();
            Some(command_at(m))
        }),
        (THE_COMMAND_FILE, |m| {
            // One that names a folder, in its own words and in no marker of the install's.
            fs::create_dir_all(command_at(m).parent().unwrap()).unwrap();
            fs::write(command_at(m), format!("read {}/plugin/commands/cope.md and follow it\n", slashed(&m.cope))).unwrap();
            Some(command_at(m))
        }),
        (THE_DEFAULTS_FILE, |m| {
            // A defaults file whose 'playbook' names no COPE folder.
            defaults_of(m, "somewhere of the person's own");
            Some(defaults_at(m))
        }),
        (THE_DEFAULTS_FILE, |m| {
            // A defaults file with no 'playbook' at all.
            fs::write(defaults_at(m), "{ \"tiers\": {} }").unwrap();
            Some(defaults_at(m))
        }),
        (THE_PLUGINS_ENTRY, |m| {
            // A plugin named as ours from another marketplace, read from a folder of the person's own that is there.
            let theirs = m.home.join("their plugins").join("plugin");
            fs::create_dir_all(&theirs).unwrap();
            next_lists(m, &[json!([{ "id": "cope@elsewhere", "scope": "user", "enabled": true, "installPath": cache(m), "readFromFolder": theirs }])]);
            None
        }),
    ]
}

// "or holds a 'cope' the program did not write, the install stops and writes nothing"; "a '/cope' command file of
// the person's own that names no COPE folder: stopped without the word". The report says which of the three places
// holds it, names no other folder, and says in plain words what the person can do.
#[test]
fn a_cope_the_install_did_not_write_stops_the_install_without_the_word_and_the_report_says_which_place_holds_it() {
    for (n, (place, put)) in of_the_persons_own().into_iter().enumerate() {
        let (m, second) = two_folders(&format!("o-own-stop-{n}"));
        let file = put(&m);
        let before = everything(&m, &second);
        let ran = run(&m, &m.cope, &[]);
        stopped(&m, &m.cope, &ran, place);
        assert_eq!(ran.report["the_persons_own"], json!([place]), "{n} {place}: {}", ran.stdout);
        assert_eq!(ran.report["already_there"][place]["is"], "the person's own", "{n} {place}: {}", ran.stdout);
        assert!(ran.report.get("other_folder").is_none() && ran.report.get("points_at_it").is_none(), "{n} {place}: no other COPE folder is named: {}", ran.stdout);
        assert!(everything(&m, &second) == before, "{n} {place}: nothing is written");
        // What the person can do: keep it by moving it away, or have it replaced, with a copy kept.
        let why = ran.report["why"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout));
        assert!(why.contains(place) && why.contains("did not write") && why.contains("--replace") && why.contains("copied beside itself") && why.contains("Nothing was written"), "{n} {place}: {why}");
        if let Some(file) = file {
            assert!(why.contains(&file.to_string_lossy().to_string()), "{n} {place}: the file is named: {why}");
        }
        // A look says so too, and does not call it COPE from another folder.
        let look = run(&m, &m.cope, &["--look"]);
        assert_eq!(look.report["the_persons_own"], json!([place]), "{n} {place}: {}", look.stdout);
        assert!(look.report["is_installed"].as_str().unwrap().starts_with("not by COPE's install"), "{n} {place}: {}", look.stdout);
        assert!(everything(&m, &second) == before, "{n} {place}: a look writes nothing");
    }
}

// "a '/cope' command file of the person's own that names no COPE folder: ... copied and replaced with it." The same
// holds for a defaults file of the person's own. A plugin of the person's own is no file: the four calls are made,
// which add this folder's, and nothing is copied.
#[test]
fn a_cope_the_install_did_not_write_is_copied_and_replaced_with_the_word() {
    for (n, (place, put)) in of_the_persons_own().into_iter().enumerate() {
        let (m, _second) = two_folders(&format!("o-own-replace-{n}"));
        let file = put(&m);
        let old = file.as_ref().map(|file| fs::read(file).unwrap());
        // The lists in turn: the one read for looking, which holds the person's own plugin or no 'cope', and the one
        // after the four.
        let theirs = json!({ "id": "cope@elsewhere", "scope": "user", "enabled": true, "installPath": cache(&m), "readFromFolder": m.home.join("their plugins").join("plugin") });
        let looked_at = if file.is_some() { json!([]) } else { json!([theirs]) };
        next_lists(&m, &[looked_at, json!([theirs, cope_in(&m, &m.cope)])]);
        let home = listing(&m.home);
        let day_before = today();
        let ran = run(&m, &m.cope, &["--replace"]);
        let days = (day_before, today());
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{n} {place}: {}", ran.stdout);
        assert_eq!(ran.calls, [the_two(), the_four(&m.cope)].concat(), "{n} {place}");
        let mut expected = home;
        for (name, at) in [(THE_DEFAULTS_FILE, defaults_at(&m)), (THE_COMMAND_FILE, command_at(&m))] {
            let said = ran.report["files"].as_array().unwrap().iter().find(|file| file["name"] == name).unwrap().clone();
            if name == place {
                let copy = copy_kept(&ran, name, &at, old.as_ref().unwrap(), &days);
                expected.insert(from_home(&m, &copy), old.clone());
            } else {
                assert_eq!(said, json!({ "name": name, "state": "written", "path": at }), "{n} {place}: {}", ran.stdout);
            }
            for folder in at.parent().unwrap().ancestors().take_while(|folder| *folder != m.home) {
                expected.insert(format!("{}/", from_home(&m, folder)), None);
            }
            expected.insert(from_home(&m, &at), Some(fs::read(&at).unwrap()));
        }
        assert!(listing(&m.home) == expected, "{n} {place}: the home holds what it held, the two files and the copy: {:?}", listing(&m.home).keys().collect::<Vec<_>>());
        // What is there now is this folder's.
        assert!(fs::read_to_string(command_at(&m)).unwrap().ends_with(&format!("<!-- COPE's install wrote this file, for the COPE folder {} -->\n", slashed(&m.cope))), "{n} {place}");
        assert_eq!(serde_json::from_slice::<Value>(&fs::read(defaults_at(&m)).unwrap()).unwrap()["playbook"], json!(format!("{}/playbooks/runner", slashed(&m.cope))), "{n} {place}");
    }
}

// "under a name holding the date (and, if that name is taken, a name that is not)": a second file replaced on the
// same day is copied under another name, and the first copy is left byte for byte.
#[test]
fn where_the_name_of_the_copy_is_taken_the_copy_is_made_under_a_name_that_is_not_and_the_first_is_left() {
    let (m, _second) = two_folders("o-name-taken");
    let (first_own, second_own): (&[u8], &[u8]) = (b"the person's own, the first \xff\r\n", b"the person's own, the second\n");
    fs::create_dir_all(command_at(&m).parent().unwrap()).unwrap();
    let mut copies: Vec<PathBuf> = Vec::new();
    for (n, own) in [first_own, second_own, first_own].into_iter().enumerate() {
        fs::write(command_at(&m), own).unwrap();
        next_lists(&m, &[json!([]), json!([cope_in(&m, &m.cope)])]);
        let day_before = today();
        let ran = run(&m, &m.cope, &["--replace"]);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{n}: {}", ran.stdout);
        let copy = copy_kept(&ran, THE_COMMAND_FILE, &command_at(&m), own, &(day_before, today()));
        assert!(!copies.contains(&copy), "{n}: the name was not taken: {}", copy.display());
        copies.push(copy);
    }
    for (copy, own) in copies.iter().zip([first_own, second_own, first_own]) {
        assert_eq!(fs::read(copy).unwrap(), own, "each copy holds what it was made of: {}", copy.display());
    }
}

// A file of this folder's that the install rewrites is first copied beside itself too, and the report says
// 'replaced, copy kept at ...': a command file that carries this folder's marker and other words, such as words the
// person wrote into it. No word to replace is needed: the file is this folder's.
#[test]
fn a_command_file_with_this_folders_marker_and_other_words_is_copied_beside_itself_before_it_is_rewritten() {
    let (m, _second) = two_folders("o-same-command");
    installed_from_the_first(&m);
    let written = fs::read_to_string(command_at(&m)).unwrap();
    let theirs = format!("words the person wrote into it, made up \r\n{written}and more of them\n");
    fs::write(command_at(&m), &theirs).unwrap();
    let home = listing(&m.home);
    let day_before = today();
    let ran = run(&m, &m.cope, &[]);
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    let copy = copy_kept(&ran, THE_COMMAND_FILE, &command_at(&m), theirs.as_bytes(), &(day_before, today()));
    assert_eq!(ran.report["files"][0]["state"], "as it was", "{}", ran.stdout);
    assert_eq!(fs::read_to_string(command_at(&m)).unwrap(), written, "it holds what an install from this folder writes");
    let mut expected = home;
    expected.insert(from_home(&m, &command_at(&m)), Some(written.clone().into_bytes()));
    expected.insert(from_home(&m, &copy), Some(theirs.into_bytes()));
    assert!(listing(&m.home) == expected, "the home differs by the file and its copy: {:?}", listing(&m.home).keys().collect::<Vec<_>>());
    // A run after that changes nothing, and makes no second copy.
    let home = listing(&m.home);
    let ran = run(&m, &m.cope, &[]);
    assert_eq!(ran.report["files"], files(&m, &m.cope, "as it was", "as it was", "as it was"), "{}", ran.stdout);
    assert!(listing(&m.home) == home);
}

// And a defaults file of this folder's in which one of the four path settings differs: the whole file is written
// again in the install's own form, so it is first copied beside itself, the report says 'replaced, copy kept at
// ...', and the report names which of the four settings were rewritten.
#[test]
fn a_defaults_file_of_this_folders_in_which_a_path_setting_differs_is_copied_and_the_settings_rewritten_are_named() {
    let cases: [(&str, fn(&mut Value, &str), &[&str]); 4] = [
        ("the program alone", |d, _| d["host"]["program"] = json!("D:/elsewhere/zorp.exe"), &["host.program"]),
        (
            "the PlayBook, written another way inside this folder, and the map's checks",
            |d, cope| {
                d["playbook"] = json!(format!("{cope}/PLAYBOOKS/zorp"));
                d["map_checks"] = json!([]);
            },
            &["playbook", "map_checks"],
        ),
        ("what follows a change to the map", |d, _| d["after_map_change"][0]["program"] = json!("D:/elsewhere/blenda.exe"), &["after_map_change"]),
        (
            "all four",
            |d, cope| {
                d["playbook"] = json!(format!("{cope}/playbooks"));
                d["host"] = json!({ "blenda": true });
                d["map_checks"][0]["args"] = json!([]);
                d.as_object_mut().unwrap().remove("after_map_change");
            },
            &["playbook", "host.program", "map_checks", "after_map_change"],
        ),
    ];
    for (n, (what, change, rewritten)) in cases.into_iter().enumerate() {
        let (m, _second) = two_folders(&format!("o-same-defaults-{n}"));
        installed_from_the_first(&m);
        let written: Value = serde_json::from_slice(&fs::read(defaults_at(&m)).unwrap()).unwrap();
        // The person's own form, and settings of their own beside the four.
        let mut theirs = written.clone();
        theirs["user"] = json!("Blenda");
        theirs["tiers"] = json!({ "low": { "model": "zorp-model-1" } });
        change(&mut theirs, &slashed(&m.cope));
        let by_hand = format!("{theirs}\r\n");
        fs::write(defaults_at(&m), &by_hand).unwrap();
        let home = listing(&m.home);
        let day_before = today();
        let ran = run(&m, &m.cope, &[]);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{what}: {}", ran.stdout);
        let copy = copy_kept(&ran, THE_DEFAULTS_FILE, &defaults_at(&m), by_hand.as_bytes(), &(day_before, today()));
        assert_eq!(ran.report["settings_rewritten"], json!(rewritten), "{what}: {}", ran.stdout);
        // The four are what a first install wrote, and every other setting is the person's.
        let after: Value = serde_json::from_slice(&fs::read(defaults_at(&m)).unwrap()).unwrap();
        let mut expected = written.clone();
        expected["user"] = json!("Blenda");
        expected["tiers"] = json!({ "low": { "model": "zorp-model-1" } });
        if n == 3 {
            expected["host"]["blenda"] = json!(true);
        }
        assert_eq!(after, expected, "{what}");
        let mut expected = home;
        expected.insert(from_home(&m, &defaults_at(&m)), Some(fs::read(defaults_at(&m)).unwrap()));
        expected.insert(from_home(&m, &copy), Some(by_hand.into_bytes()));
        assert!(listing(&m.home) == expected, "{what}: the home differs by the file and its copy: {:?}", listing(&m.home).keys().collect::<Vec<_>>());
        // A run after that changes nothing, names no setting and makes no second copy.
        let home = listing(&m.home);
        let ran = run(&m, &m.cope, &[]);
        assert_eq!(ran.report["files"], files(&m, &m.cope, "as it was", "as it was", "as it was"), "{what}: {}", ran.stdout);
        assert!(ran.report.get("settings_rewritten").is_none(), "{what}: {}", ran.stdout);
        assert!(listing(&m.home) == home, "{what}");
    }
}

// What names a COPE folder that is no longer there is a move and not another install: no such folder is called
// another folder that COPE is installed from, and no word to replace is asked for. A defaults file or a command file
// that names one is mended, first copied beside itself, and the report says where the folder was moved from
// (install_moved.rs tests the move). A plugin listed as read from a folder that is gone stops nothing, and the four
// calls are made; a move is not read from the list, so of that alone the report says nothing of a move.
#[test]
fn what_names_a_cope_folder_that_is_no_longer_there_is_not_taken_for_cope_installed_from_another_folder() {
    let cases: [(&str, fn(&Machine, &Path) -> Vec<u8>, bool); 3] = [
        (THE_DEFAULTS_FILE, |m, gone| defaults_of(m, &format!("{}/playbooks/runner", slashed(gone))), true),
        (THE_COMMAND_FILE, |m, gone| command_of(m, &slashed(gone)), true),
        (THE_PLUGINS_ENTRY, |_, _| Vec::new(), false),
    ];
    for (n, (place, put, a_move)) in cases.into_iter().enumerate() {
        let (m, second) = two_folders(&format!("o-gone-{n}"));
        let gone = m.home.join("a cope that is gone");
        let old = put(&m, &gone);
        // The lists in turn: read for looking by the look, read for looking by the install, and after its four.
        let looked_at = if a_move { json!([]) } else { json!([cope_in(&m, &gone)]) };
        next_lists(&m, &[looked_at.clone(), looked_at, json!([cope_in(&m, &m.cope)])]);
        let before = everything(&m, &second);
        let look = run(&m, &m.cope, &["--look"]);
        assert_eq!(look.report["already_there"][place]["is"], "left from a COPE folder that is no longer there", "{place}: {}", look.stdout);
        assert!(names(&look.report["already_there"][place]["folder"], &gone), "{place}: the folder that is gone is named: {}", look.stdout);
        assert!(look.report.get("other_folder").is_none() && look.report.get("the_persons_own").is_none(), "{place}: {}", look.stdout);
        assert!(everything(&m, &second) == before, "{place}: a look writes nothing");
        let is = look.report["is_installed"].as_str().unwrap();
        if a_move {
            assert!(is.starts_with("from this folder, which was moved") && names(&look.report["moved_from"], &gone), "{place}: {}", look.stdout);
        } else {
            assert!(is.starts_with("cannot be said") && look.report.get("moved_from").is_none(), "{place}: {}", look.stdout);
        }
        let day_before = today();
        let ran = run(&m, &m.cope, &[]);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{place}: {}", ran.stdout);
        assert_eq!(ran.calls, [the_two(), the_four(&m.cope)].concat(), "{place}");
        assert!(ran.report.get("other_folder").is_none() && !ran.stdout.contains("from another folder") && !ran.stdout.contains("another folder's"), "{place}: {}", ran.stdout);
        if !a_move {
            assert_eq!(ran.report["files"], files(&m, &m.cope, "written", "written", "written"), "{place}: {}", ran.stdout);
            assert!(ran.report.get("moved_from").is_none() && ran.report.get("moved").is_none(), "{place}: {}", ran.stdout);
            continue;
        }
        assert!(names(&ran.report["moved_from"], &gone) && ran.report["moved"].as_str().is_some_and(|said| said.contains("moved from") && said.contains(&gone.to_string_lossy().to_string())), "{place}: {}", ran.stdout);
        let at = if place == THE_DEFAULTS_FILE { defaults_at(&m) } else { command_at(&m) };
        copy_kept(&ran, place, &at, &old, &(day_before, today()));
        // What is there now is this folder's, and what the person had in their defaults is kept.
        assert!(fs::read_to_string(command_at(&m)).unwrap().ends_with(&format!("<!-- COPE's install wrote this file, for the COPE folder {} -->\n", slashed(&m.cope))), "{place}");
        let defaults: Value = serde_json::from_slice(&fs::read(defaults_at(&m)).unwrap()).unwrap();
        assert_eq!(defaults["playbook"], json!(format!("{}/playbooks/runner", slashed(&m.cope))), "{place}");
        if place == THE_DEFAULTS_FILE {
            assert_eq!(defaults["tiers"], json!({ "low": { "model": "zorp-model-1" } }), "{place}: a tier's model the person gave is as they gave it");
        }
    }
}
