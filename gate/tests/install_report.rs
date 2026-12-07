//! The install's report whole, and every path from the machine: spec 06, "The report" and "Every path comes from
//! the machine it runs on".
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and made-up COPE folders, whose names
//! each hold a space, a made-up PATH folder of stand-in programs and a made-up temp folder. The stand-in for Claude
//! Code records each call and answers as told. Every run is made through `Machine::install_from`, which reads the
//! whole of standard output as one JSON value and searches every file the run wrote for a path that is under none of
//! the made-up home, the COPE folder and the folder the programs were found in. The real Claude program is never
//! run, and the real home folder and the real Claude settings are never read or written.

mod common;

use common::machine::{answer, in_folder, listing, machine_the_plugin_goes_in_on, make_cope_folder, next_lists, paths_in, paths_under_none, repository, slashed, strings, the_four, the_two, under_one_of, Machine, Ran, COMMAND_FILE, COPY_MARK, LIST, MARKET, NEEDS, PIECES};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const TEMPLATE: &str = "defaults.template.json";
const SERVER_FILE: &str = "plugin/.mcp.json";

const THE_DEFAULTS_FILE: &str = "the defaults file";
const THE_SERVER_FILE: &str = "the plugin's server file";
const THE_COMMAND_FILE: &str = "the command file";
const THE_PLUGINS_ENTRY: &str = "the plugin's entry";

/// The four outcomes, word for word as the spec gives them, each with the code the program ends with.
const INSTALLED: (&str, i32) = ("installed", 0);
const SOMETHING_MISSING: (&str, i32) = ("not installed: something is missing", 3);
const ANOTHER_FOLDER: (&str, i32) = ("not installed: COPE is installed from another folder", 4);
const PART_WAY: (&str, i32) = ("failed part-way", 5);

/// What to do next once COPE is installed, word for word.
const NEXT_WHEN_INSTALLED: &str = "Open another folder in a new session of Claude Code and run '/cope'.";

/// The keys every report holds whose run could look, a look-only run's among them.
const ALWAYS: [&str; 9] = ["already_there", "folder", "home", "is_installed", "missing", "pieces", "places_outside_the_folder", "programs", "run"];
/// The keys every report of an install holds beside them, whatever its outcome.
const OF_AN_INSTALL: [&str; 4] = ["files", "next", "outcome", "plugin_entry"];

/// A machine on which an install gets through every step: the repository's own template of the defaults and a copy
/// of the built Gate at the shipped Gate's place.
fn machine(name: &str) -> Machine {
    let m = machine_the_plugin_goes_in_on(name);
    fs::copy(in_folder(&repository(), TEMPLATE), in_folder(&m.cope, TEMPLATE)).unwrap();
    m.put_gate();
    assert!(m.cope.to_string_lossy().contains("a cope") && m.home.to_string_lossy().contains("a home"), "each name holds a space");
    m
}

/// A second whole COPE folder on the machine, with a copy of the built Gate at the shipped Gate's place.
fn second_folder(m: &Machine) -> PathBuf {
    let second = m.second_cope();
    fs::copy(common::GATE, in_folder(&second, PIECES[0].1)).unwrap();
    assert!(second.to_string_lossy().contains("another cope"));
    second
}

fn defaults_at(m: &Machine) -> PathBuf {
    m.home.join(".cope").join("defaults.json")
}

fn command_at(m: &Machine) -> PathBuf {
    in_folder(&m.home, COMMAND_FILE)
}

/// The copy Claude Code keeps of the plugin in its own cache under the home folder.
fn cache(m: &Machine) -> PathBuf {
    m.home.join(".claude").join("plugins").join("cache").join(MARKET).join("cope").join("0.1.0")
}

/// The entry of 'cope' as Claude Code lists a plugin installed from a folder that is there.
fn listed_from(m: &Machine, folder: &Path) -> Value {
    json!({ "id": format!("cope@{MARKET}"), "version": "0.1.0", "scope": "user", "enabled": true, "installPath": cache(m), "readFromFolder": folder.join("plugin") })
}

/// The same entry as Claude Code lists it after the folder was moved: no folder it is read from, and an error.
fn listed_after_the_move(m: &Machine) -> Value {
    json!({ "id": format!("cope@{MARKET}"), "version": "0.1.0", "scope": "user", "enabled": true, "installPath": cache(m), "errors": [format!("Marketplace {MARKET} failed to load: cache-miss")] })
}

/// A first install from one COPE folder, which is to end 'installed'.
fn installed(m: &Machine, folder: &Path) -> Ran {
    next_lists(m, &[json!([]), json!([listed_from(m, folder)])]);
    let ran = m.install_from(folder, &[]);
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(INSTALLED.0), Some(INSTALLED.1)), "the first install: {}", ran.stdout);
    ran
}

/// The keys of a report, in order.
fn keys(report: &Value) -> Vec<&str> {
    report.as_object().unwrap().keys().map(String::as_str).collect()
}

/// The keys a report is to hold: those every report holds, those of an install, and these beside them.
fn keys_with(of_an_install: bool, more: &[&'static str]) -> Vec<&'static str> {
    let mut all: Vec<&str> = ALWAYS.iter().chain(if of_an_install { &OF_AN_INSTALL[..] } else { &[][..] }).chain(more).copied().collect();
    all.sort();
    all
}

/// The report's entry of this name in one of its lists.
fn entry<'a>(report: &'a Value, list: &str, name: &str) -> &'a Value {
    report[list].as_array().unwrap_or_else(|| panic!("the report holds a list '{list}': {report}")).iter().find(|e| e["name"] == name).unwrap_or_else(|| panic!("'{list}' holds '{name}': {report}"))
}

/// What every report of an install holds, whatever its outcome: the outcome in the spec's words with its code; the
/// run; each of the five programs and the YAML library with found or missing, and where found its path and version;
/// each of the three files with one of the four words, and the plugin's entry with one of three of them; the three
/// places outside the folder, by their whole paths; and what to do next. Gives the words said of the three files and
/// the plugin's entry.
fn holds_what_every_install_report_holds(m: &Machine, ran: &Ran, outcome: (&str, i32), missing: &[&str]) -> Vec<String> {
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(outcome.0), Some(outcome.1)), "{}", ran.stdout);
    assert_eq!(ran.report["run"], "install", "{}", ran.stdout);
    // Standard output is one JSON value and nothing else: the whole of it reads as the report.
    assert_eq!(serde_json::from_str::<Value>(&ran.stdout).unwrap(), ran.report);
    assert!(ran.stdout.trim_start().starts_with('{') && ran.stdout.trim_end().ends_with('}'), "{}", ran.stdout);

    assert_eq!(ran.report["programs"].as_array().map(Vec::len), Some(6), "{}", ran.stdout);
    for (name, standin, _, _, version) in NEEDS {
        let said = entry(&ran.report, "programs", name);
        if missing.contains(&name) {
            assert_eq!((said["state"].as_str(), said.get("path"), said.get("version")), (Some("missing"), None, None), "{name}: {}", ran.stdout);
            assert!(said["get"].as_str().is_some_and(|line| line.len() > 10), "{name}: the line that says how to get it: {}", ran.stdout);
        } else {
            assert_eq!(said, &json!({ "name": name, "state": "found", "path": m.standin(standin), "version": version }), "{}", ran.stdout);
        }
    }
    assert_eq!(ran.report["missing"], json!(missing), "{}", ran.stdout);

    let files = ran.report["files"].as_array().unwrap_or_else(|| panic!("the report holds its files: {}", ran.stdout));
    assert_eq!(files.iter().map(|file| file["name"].as_str().unwrap()).collect::<Vec<_>>(), [THE_DEFAULTS_FILE, THE_SERVER_FILE, THE_COMMAND_FILE], "{}", ran.stdout);
    let mut words: Vec<String> = files.iter().map(|file| file["state"].as_str().unwrap().to_string()).collect();
    for (file, word) in files.iter().zip(&words) {
        assert!(["written", "as it was", "not written"].contains(&word.as_str()) || word.starts_with("replaced, copy kept at "), "{word}");
        assert!(file["path"].as_str().is_some_and(|path| Path::new(path).is_absolute()), "each file is named by its whole path: {file}");
    }
    let entry_word = ran.report["plugin_entry"].as_str().unwrap_or_else(|| panic!("the report says what was done with the plugin's entry: {}", ran.stdout));
    assert!(["written", "as it was", "not written"].contains(&entry_word), "{entry_word}");
    words.push(entry_word.to_string());

    // The three places outside the folder, a key of their own, each by its whole path.
    assert_eq!(
        ran.report["places_outside_the_folder"].as_array().map(|places| places.iter().map(|place| (place["name"].clone(), place["path"].clone())).collect::<Vec<_>>()),
        Some(vec![(json!(THE_DEFAULTS_FILE), json!(defaults_at(m))), (json!(THE_COMMAND_FILE), json!(command_at(m))), (json!(THE_PLUGINS_ENTRY), json!(m.home.join(".claude")))]),
        "{}",
        ran.stdout
    );
    for place in ran.report["places_outside_the_folder"].as_array().unwrap() {
        assert!(place["how"].as_str().is_some_and(|how| how.len() > 10), "each place says how it is written to: {place}");
    }
    assert!(ran.report["places_outside_the_folder"][2]["how"].as_str().unwrap().contains("Claude Code's own plugin commands"), "{}", ran.stdout);

    // What to do next is said whatever the outcome, and only 'installed' says to run the command.
    let next = ran.report["next"].as_str().unwrap_or_else(|| panic!("the report says what to do next: {}", ran.stdout));
    assert_eq!(next == NEXT_WHEN_INSTALLED, outcome == INSTALLED, "{next}");
    assert_eq!(ran.report.get("why").is_some(), outcome != INSTALLED, "why is said of each outcome but 'installed': {}", ran.stdout);
    assert!(!ran.stdout.contains("agent host"), "{}", ran.stdout);
    words
}

// "The report holds: an outcome, one of 'installed', 'not installed: something is missing', 'not installed: COPE is
// installed from another folder', 'failed part-way'; each program with found or missing, its path and version; each
// file with 'written', 'as it was', 'replaced, copy kept at ...' or 'not written'; the three places outside the
// folder it writes to; the Gate's version line; and what to do next, which for 'installed' is: open another folder
// in a new session and run '/cope'. The program ends with code 0 for 'installed' and with another code for each of
// the other three." And: the set of keys of the report, for each of the four outcomes and for a look-only run.
#[test]
fn in_each_of_the_four_cases_the_report_holds_its_outcome_its_code_and_the_keys_that_are_settled_for_it() {
    assert_eq!([INSTALLED.1, SOMETHING_MISSING.1, ANOTHER_FOLDER.1, PART_WAY.1], [0, 3, 4, 5], "each of the four has a code of its own");
    let mut seen: Vec<String> = Vec::new();

    // A look-only run on a clean machine: no outcome, no files, nothing of what to do next.
    let m = machine("r-four");
    let second = second_folder(&m);
    let look = m.install_from(&m.cope, &["--look"]);
    assert_eq!((look.code, look.report["run"].as_str()), (Some(0), Some("look")), "{}", look.stdout);
    assert_eq!(keys(&look.report), keys_with(false, &["plugin"]), "{}", look.stdout);
    assert_eq!(look.report["is_installed"], "not at all");

    // Something is missing: nothing is written, and the plugin's list is not asked for.
    m.take_away("bd");
    let before = (m.before(&m.cope), listing(&second));
    let ran = m.install_from(&m.cope, &[]);
    seen.extend(holds_what_every_install_report_holds(&m, &ran, SOMETHING_MISSING, &["Beads"]));
    assert_eq!(keys(&ran.report), keys_with(true, &["why"]), "{}", ran.stdout);
    assert!((m.before(&m.cope), listing(&second)) == before, "nothing is written");
    let (next, why) = (ran.report["next"].as_str().unwrap(), ran.report["why"].as_str().unwrap());
    assert!(why.contains("Beads") && why.contains("Nothing was written"), "{why}");
    assert!(next.contains("Beads") && next.contains("how to get") && next.contains("say yes"), "{next}");
    assert!(ran.report.get("gate_version").is_none() && ran.report.get("gate_tried").is_none(), "the Gate was not tried: {}", ran.stdout);
    // A look with something missing holds the same keys as any look, but for the plugin's list.
    assert_eq!(keys(&m.install_from(&m.cope, &["--look"]).report), keys_with(false, &[]));
    m.put_standin("bd");

    // Installed: every file written, the Gate tried, its version line there.
    let ran = installed(&m, &m.cope);
    seen.extend(holds_what_every_install_report_holds(&m, &ran, INSTALLED, &[]));
    assert_eq!(keys(&ran.report), keys_with(true, &["calls_made", "gate_tried", "gate_version", "plugin", "plugin_after", "plugin_in_place"]), "{}", ran.stdout);
    let line = String::from_utf8(m.command(m.gate()).arg("version").stdin(std::process::Stdio::null()).output().unwrap().stdout).unwrap().trim().to_string();
    assert!(!line.is_empty() && ran.report["gate_version"] == json!(line), "the Gate's version line: {}", ran.stdout);
    assert_eq!(ran.report["gate_tried"]["folder_is"], "a new project", "{}", ran.stdout);
    assert_eq!(ran.report["is_installed"], "not at all", "what the look found before anything was written");

    // Run again: every file as it was, and the same keys but for the list read after the four calls.
    let ran = m.install_from(&m.cope, &[]);
    seen.extend(holds_what_every_install_report_holds(&m, &ran, INSTALLED, &[]));
    assert_eq!(keys(&ran.report), keys_with(true, &["calls_made", "gate_tried", "gate_version", "plugin", "plugin_in_place"]), "{}", ran.stdout);
    assert_eq!(ran.report["is_installed"], "from this folder");

    // From another folder, without the word to replace: stopped, nothing written.
    next_lists(&m, &[json!([listed_from(&m, &m.cope)])]);
    let before = (m.before(&m.cope), listing(&second));
    let ran = m.install_from(&second, &[]);
    seen.extend(holds_what_every_install_report_holds(&m, &ran, ANOTHER_FOLDER, &[]));
    assert_eq!(keys(&ran.report), keys_with(true, &["other_folder", "plugin", "points_at_it", "why"]), "{}", ran.stdout);
    assert!((m.before(&m.cope), listing(&second)) == before, "nothing is written");
    let next = ran.report["next"].as_str().unwrap();
    assert!(next.contains("do nothing") && next.contains("replace") && next.contains(&m.cope.to_string_lossy().to_string()), "{next}");

    // With the word: the two files under the home are replaced, each with a copy kept.
    next_lists(&m, &[json!([listed_from(&m, &m.cope)]), json!([listed_from(&m, &second)])]);
    let ran = m.install_from(&second, &["--replace"]);
    seen.extend(holds_what_every_install_report_holds(&m, &ran, INSTALLED, &[]));
    assert_eq!(keys(&ran.report), keys_with(true, &["calls_made", "earlier_projects", "gate_tried", "gate_version", "other_folder", "plugin", "plugin_after", "plugin_in_place", "points_at_it"]), "{}", ran.stdout);

    // Failed part-way: Claude Code's second plugin call fails, after the defaults file and the server file are written.
    let m = machine("r-part-way");
    m.tell("claude", &["plugin", "marketplace", "add"], answer("", "it broke (made up)\n", 1));
    let ran = m.install_from(&m.cope, &[]);
    seen.extend(holds_what_every_install_report_holds(&m, &ran, PART_WAY, &[]));
    assert_eq!(keys(&ran.report), keys_with(true, &["calls_made", "failed_call", "plugin", "why"]), "{}", ran.stdout);
    assert_eq!(ran.report["files"].as_array().unwrap().iter().map(|file| file["state"].as_str().unwrap()).collect::<Vec<_>>(), ["written", "written", "not written"], "{}", ran.stdout);
    assert_eq!(ran.report["plugin_entry"], "not written", "{}", ran.stdout);
    let next = ran.report["next"].as_str().unwrap();
    assert!(next.contains("did not finish") && next.contains("Run the install again") && next.contains("say yes"), "{next}");
    // If it fails the same way: where what the program printed is, and who to show it to.
    assert!(next.contains("fails the same way") && next.contains("'failed_call'") && next.contains("whoever gave you COPE"), "{next}");
    assert!(ran.report["failed_call"]["printed"].as_str().unwrap().contains("it broke (made up)"), "{}", ran.stdout);
    assert!(ran.report.get("gate_version").is_none() && ran.report.get("gate_tried").is_none(), "the Gate was not tried: {}", ran.stdout);

    // Each of the four words was seen in some case.
    for word in ["written", "as it was", "not written"] {
        assert!(seen.iter().any(|said| said == word), "'{word}' is said in some case: {seen:?}");
    }
    assert!(seen.iter().any(|said| said.starts_with("replaced, copy kept at ")), "{seen:?}");
}

// Where the run cannot look at all, because the folder's list is not there, the one report holds the few keys it
// can, and says what to do next.
#[test]
fn where_the_run_cannot_look_the_report_holds_why_and_what_to_do_next() {
    let m = machine("r-cannot-look");
    fs::remove_file(in_folder(&m.cope, LIST)).unwrap();
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(SOMETHING_MISSING.0), Some(SOMETHING_MISSING.1)), "{}", ran.stdout);
    assert_eq!(keys(&ran.report), ["cannot_look", "folder", "home", "next", "outcome", "run", "why"], "{}", ran.stdout);
    let next = ran.report["next"].as_str().unwrap();
    assert!(next.contains("Unpack COPE") && next.contains("say yes"), "{next}");
    let look = m.install_from(&m.cope, &["--look"]);
    assert_eq!((keys(&look.report), look.code), (vec!["cannot_look", "folder", "home", "run"], Some(3)), "{}", look.stdout);
}

/// Every path a report holds that is under none of the made-up home, the COPE folder the run was from and the
/// folder the programs were found in, nor under one of the other COPE folders the machine's own files name.
fn other_paths(m: &Machine, folder: &Path, ran: &Ran, named_by_the_machine: &[&Path]) -> Vec<String> {
    m.other_paths_in(folder, &ran.report, named_by_the_machine)
}

/// A report that holds no path of the program's own: every path in it is under the made-up home, the COPE folder or
/// the folder the programs were found in, or is the old place or the other COPE folder that the machine's own files
/// name; but for one, where the Gate was tried: the folder made for the try, in the temp folder, which stands under
/// the one key that says what the try came to (as the folder that was made, and in the Gate's own answer, which
/// names the folder it was started in) and nowhere else in the report.
fn the_report_holds_no_other_path(m: &Machine, folder: &Path, ran: &Ran, named_by_the_machine: &[&Path]) {
    let mut but_the_try = ran.report.clone();
    let tried = but_the_try.as_object_mut().unwrap().remove("gate_tried");
    assert_eq!(m.other_paths_in(folder, &but_the_try, named_by_the_machine), Vec::<String>::new(), "{}", ran.stdout);
    if let Some(tried) = tried {
        let made = tried["folder"].as_str().unwrap_or_else(|| panic!("the report names the folder made for the try: {}", ran.stdout));
        let others = m.other_paths_in(folder, &tried, named_by_the_machine);
        assert!(!others.is_empty() && others.iter().all(|other| other == made), "the one other path is the folder made for the try: {others:?}");
        assert_eq!(Path::new(made).parent(), Some(m.temp.as_path()), "it was made in the temp folder: {made}");
        assert!(!Path::new(made).exists(), "and it is gone");
    }
    let mut all = Vec::new();
    strings(&ran.report, &mut all);
    assert!(all.iter().flat_map(|text| paths_in(text)).count() >= 14, "the search finds the report's paths: {}", ran.stdout);
}

// "With a home folder and a COPE folder whose names each hold a space, every behaviour above holds. Nothing the
// program writes holds a path that is not under that home, that COPE folder, or where a program was found." Across a
// first install, a second run, a replace and a move: every file the program wrote and every report is searched.
#[test]
fn across_a_first_install_a_second_run_a_replace_and_a_move_nothing_written_and_no_report_holds_another_path() {
    // The search finds what it is to find.
    let roots = [PathBuf::from("C:\\made up\\a home"), PathBuf::from("C:/made up/a cope")];
    let found = |text: &str| paths_under_none(&[text.to_string()], &roots);
    assert_eq!(found("see https://made.up/a and D:\\other\\place"), ["D:\\other\\place"], "the search finds a path and passes over an address");
    assert_eq!(found("c:/MADE UP/a home/.cope/defaults.json and C:\\made up\\a cope\\bin"), Vec::<String>::new(), "in whatever letter case and with either slash");
    assert_eq!(found("C:/made up/a copernicus/x"), ["C:/made up/a copernicus/x"], "a name that only begins as the folder's does is not under it");
    assert_eq!(found("moved from C:\\made up\\a cope to C:\\elsewhere\\b."), ["C:\\elsewhere\\b."]);
    assert!(under_one_of("C:\\made up\\a home", &roots) && !under_one_of("C:\\made up", &roots));
    assert_eq!(found("\\\\server\\share"), ["\\\\server\\share"]);

    let mut m = machine("r-paths");
    let second = second_folder(&m);
    let before = m.before(&m.cope);

    // A first install. `install_from` searches what each run wrote; here what was written is counted too.
    let ran = installed(&m, &m.cope);
    the_report_holds_no_other_path(&m, &m.cope, &ran, &[]);
    let written = m.written_since(&m.cope, &before);
    assert_eq!(written.files, [command_at(&m), defaults_at(&m), in_folder(&m.cope, SERVER_FILE)], "the three files and nothing else");
    assert!(written.other_paths.is_empty() && written.copies.is_empty(), "{:?}", written.other_paths);
    // The three files do hold paths, each written with forward slashes, so the search had something to find.
    for at in &written.files {
        let text = fs::read_to_string(at).unwrap();
        assert!(text.contains(&slashed(&m.cope)) && !text.contains('\\'), "{}: {text}", at.display());
    }
    // The folder made for the try is in no file that was written: it is printed in the report and nowhere else.
    let made = ran.report["gate_tried"]["folder"].as_str().unwrap().to_string();
    let temp = slashed(&m.temp).to_lowercase();
    for (name, bytes) in listing(&m.home).into_iter().chain(listing(&m.cope)) {
        let Some(bytes) = bytes else { continue };
        if name != PIECES[0].1 {
            let text = String::from_utf8_lossy(&bytes).replace('\\', "/").to_lowercase();
            assert!(!text.contains(&temp) && !text.contains(&slashed(Path::new(&made)).to_lowercase()), "{name} holds the temp folder");
        }
    }

    // A second run: nothing is written at all.
    let before = m.before(&m.cope);
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.report["outcome"], "installed", "{}", ran.stdout);
    the_report_holds_no_other_path(&m, &m.cope, &ran, &[]);
    assert!(m.written_since(&m.cope, &before).files.is_empty());

    // From the second folder: stopped without the word, and with it the two files are replaced, each copied first.
    // The reports name the first folder, which the machine's own files name; nothing written does.
    next_lists(&m, &[json!([listed_from(&m, &m.cope)]), json!([listed_from(&m, &m.cope)]), json!([listed_from(&m, &second)])]);
    let ran = m.install_from(&second, &[]);
    assert_eq!(ran.report["outcome"], ANOTHER_FOLDER.0, "{}", ran.stdout);
    assert!(!other_paths(&m, &second, &ran, &[]).is_empty(), "the report names the other folder");
    the_report_holds_no_other_path(&m, &second, &ran, &[&m.cope]);
    let before = m.before(&second);
    let ran = m.install_from(&second, &["--replace"]);
    assert_eq!(ran.report["outcome"], "installed", "{}", ran.stdout);
    the_report_holds_no_other_path(&m, &second, &ran, &[&m.cope]);
    let written = m.written_since(&second, &before);
    assert_eq!(written.copies.len(), 2, "{:?}", written.copies);
    assert_eq!(written.files.len(), 5, "the two files, their two copies and the second folder's server file: {:?}", written.files);
    assert!(written.other_paths.is_empty(), "{:?}", written.other_paths);
    for copy in &written.copies {
        assert!(copy.file_name().unwrap().to_string_lossy().contains(COPY_MARK) && fs::read_to_string(copy).unwrap().contains(&slashed(&m.cope)), "a copy holds what the file held: {}", copy.display());
    }

    // A move, on a machine of its own: installed, the folder renamed, installed from the new place.
    drop(m);
    m = machine("r-paths-move");
    installed(&m, &m.cope);
    let old = m.move_cope("the cope after the move");
    next_lists(&m, &[json!([listed_after_the_move(&m)]), json!([listed_after_the_move(&m)]), json!([listed_from(&m, &m.cope)])]);
    let look = m.install_from(&m.cope, &["--look"]);
    assert!(!other_paths(&m, &m.cope, &look, &[]).is_empty(), "the report names the old place");
    the_report_holds_no_other_path(&m, &m.cope, &look, &[&old]);
    let before = m.before(&m.cope);
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.report["outcome"], "installed", "{}", ran.stdout);
    the_report_holds_no_other_path(&m, &m.cope, &ran, &[&old]);
    // 'moved from' and the folder each of the two files named are paths in the form the others have.
    for said in [&ran.report["moved_from"], &ran.report["already_there"][THE_DEFAULTS_FILE]["folder"], &ran.report["already_there"][THE_COMMAND_FILE]["folder"]] {
        assert_eq!(said, &json!(old), "{}", ran.stdout);
    }
    let written = m.written_since(&m.cope, &before);
    assert_eq!((written.files.len(), written.copies.len()), (5, 2), "{:?}", written.files);
    assert!(written.other_paths.is_empty(), "{:?}", written.other_paths);
    for at in written.files.iter().filter(|at| !written.copies.contains(at)) {
        assert!(!fs::read_to_string(at).unwrap().to_lowercase().contains(&slashed(&old).to_lowercase()), "{} names only the new place", at.display());
    }
}

// "It holds no path of its own": the install program's source holds no path with a drive letter, and none of the
// places the folder's list names. (A place that is one word, with no slash and no ending, is also the name the list
// gives that piece, which the source holds to look the piece up by; such a place is not searched for.)
#[test]
fn the_install_programs_source_holds_no_drive_letter_path_and_none_of_the_places_the_list_names() {
    let source = include_str!("../src/install.rs");
    // A line of the source that begins with a slash is a comment, not a path: only a drive letter is looked for.
    assert_eq!(source.lines().flat_map(paths_in).filter(|path| !path.starts_with('/')).collect::<Vec<_>>(), Vec::<&str>::new(), "the source holds no path with a drive letter");
    assert_eq!(paths_in("x = \"C:\\\\made up\"; y = 'd:/made up'").len(), 2, "the search finds a path in source");
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository(), LIST)).unwrap()).unwrap();
    let mut places: Vec<String> = Vec::new();
    for (key, place) in [("pieces", "place"), ("map_checks", "tool"), ("after_map_change", "tool")] {
        places.extend(list[key].as_array().unwrap().iter().map(|entry| entry[place].as_str().unwrap().to_string()));
    }
    for place in [&list["defaults_file"], &list["plugin"]["marketplace_file"], &list["plugin"]["server_file"], &list["plugin"]["kept_under"], &list["command_file"]["place"], &list["command_file"]["text"]] {
        places.push(place.as_str().unwrap_or_else(|| panic!("the list gives each of its places: {list}")).to_string());
    }
    assert_eq!(places.len(), 15, "{places:?}");
    let searched: Vec<&String> = places.iter().filter(|place| place.contains(['/', '.'])).collect();
    assert_eq!(searched.len(), 14, "every place but the one that is one word: {searched:?}");
    for place in searched {
        assert!(!source.to_lowercase().contains(&place.to_lowercase()), "the source holds the place '{place}'");
    }
    assert!(source.contains(&format!("\"{LIST}\"")) && !places.iter().any(|place| place == LIST), "the list's own place is the one it holds");
}

/// Write a command file that holds a marker of the install's naming this folder, and other words.
fn command_of(m: &Machine, folder: &Path) {
    fs::create_dir_all(command_at(m).parent().unwrap()).unwrap();
    fs::write(command_at(m), format!("words of a COPE folder's command, made up\n\n<!-- COPE's install wrote this file, for the COPE folder {} -->\n", slashed(folder))).unwrap();
}

/// Write a defaults file whose 'playbook' setting names the PlayBook's place inside this folder, with a tier's model
/// of the person's own.
fn defaults_of(m: &Machine, folder: &Path) {
    fs::create_dir_all(defaults_at(m).parent().unwrap()).unwrap();
    fs::write(defaults_at(m), format!("{}\r\n", json!({ "cards": "map", "playbook": format!("{}/playbooks/runner", slashed(folder)), "tiers": { "middle": { "model": "zorp-model-9" } } }))).unwrap();
}

/// What the report says is at a place that names a COPE folder that is gone.
const A_GONE_FOLDERS: &str = "left from a COPE folder that is no longer there";

// Two files that name two DIFFERENT folders that are gone are not a move: the run stops as for a mixed machine,
// nothing is written, and the reason says both. With the word to replace it installs.
#[test]
fn the_defaults_file_and_the_command_file_naming_two_different_gone_folders_is_not_a_move_and_the_install_stops() {
    let m = machine("r-two-gone");
    let (one, other) = (m.root().join("a cope that was"), m.root().join("another cope that was"));
    defaults_of(&m, &one);
    command_of(&m, &other);
    next_lists(&m, &[json!([]), json!([]), json!([]), json!([listed_from(&m, &m.cope)])]);
    let before = m.before(&m.cope);

    let look = m.install_from(&m.cope, &["--look"]);
    for (place, folder) in [(THE_DEFAULTS_FILE, &one), (THE_COMMAND_FILE, &other)] {
        assert_eq!(look.report["already_there"][place], json!({ "is": A_GONE_FOLDERS, "folder": folder, "why": look.report["already_there"][place]["why"] }), "{}", look.stdout);
    }
    let is = look.report["is_installed"].as_str().unwrap();
    assert!(is.starts_with("cannot be said") && is.contains("two different"), "{is}");
    assert!(look.report.get("moved_from").is_none() && look.report.get("moved").is_none(), "a look does not call it a move: {}", look.stdout);

    let ran = m.install_from(&m.cope, &[]);
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(ANOTHER_FOLDER.0), Some(ANOTHER_FOLDER.1)), "{}", ran.stdout);
    assert!(m.before(&m.cope) == before && listing(&m.temp).is_empty(), "nothing is written");
    assert_eq!(ran.calls, the_two(), "none of the four is made");
    assert!(ran.report.get("moved_from").is_none() && ran.report.get("moved").is_none(), "{}", ran.stdout);
    assert!(ran.report["files"].as_array().unwrap().iter().all(|file| file["state"] == "not written"), "{}", ran.stdout);
    let why = ran.report["why"].as_str().unwrap();
    for said in [one.to_string_lossy().to_string(), other.to_string_lossy().to_string(), defaults_at(&m).to_string_lossy().to_string(), command_at(&m).to_string_lossy().to_string()] {
        assert!(why.contains(&said), "the reason says both: {said}: {why}");
    }
    assert!(why.contains("two different") && why.contains("not taken as COPE's folder having been moved") && why.contains("Nothing was written") && why.contains("--replace"), "{why}");
    the_report_holds_no_other_path(&m, &m.cope, &ran, &[&one, &other]);
    // What to do next does not speak of keeping a COPE that is not there.
    let next = ran.report["next"].as_str().unwrap();
    assert!(!next.contains("To keep") && !next.contains("do nothing") && next.contains("no longer there") && next.contains("replace"), "{next}");

    // The same two files naming one and the same gone folder are a move.
    let same = machine("r-two-gone-same");
    defaults_of(&same, &one);
    fs::create_dir_all(command_at(&same).parent().unwrap()).unwrap();
    fs::write(command_at(&same), format!("words\n<!-- COPE's install wrote this file, for the COPE folder {} -->\n", one.to_string_lossy().to_uppercase())).unwrap();
    let look = same.install_from(&same.cope, &["--look"]);
    assert!(look.report["is_installed"].as_str().unwrap().starts_with("from this folder, which was moved"), "{}", look.stdout);

    // With the word to replace, the install goes on; it is not called a move, and earlier projects are spoken of.
    let ran = m.install_from(&m.cope, &["--replace"]);
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some("installed"), Some(0)), "{}", ran.stdout);
    assert_eq!(ran.calls, [the_two(), the_four(&m.cope)].concat());
    assert!(ran.report.get("moved_from").is_none() && ran.report.get("moved").is_none() && ran.report["earlier_projects"].is_string(), "{}", ran.stdout);
    let defaults: Value = serde_json::from_slice(&fs::read(defaults_at(&m)).unwrap()).unwrap();
    assert_eq!((&defaults["playbook"], &defaults["tiers"]["middle"]["model"]), (&json!(format!("{}/playbooks/runner", slashed(&m.cope))), &json!("zorp-model-9")));
}

// 'Still there' is judged by what the file points at. A COPE folder the defaults file names is still there where the
// very path its 'playbook' setting names is a folder that exists, or the folder holds COPE's list; one the command
// file names, where the command's text inside it exists, or it holds the list; a plugin's folder, where it exists.
// So an old place emptied and left behind is gone, and the folder was moved; a folder with its PlayBook still in
// place and no list is another folder that is there, and the run stops with nothing written.
#[test]
fn an_old_place_left_empty_is_gone_and_a_folder_whose_playbook_is_still_in_place_is_another_folder_that_is_there() {
    let mut m = machine("r-still-there");
    installed(&m, &m.cope);
    let old = m.move_cope("the cope after the move");
    // The old place is a folder again, and holds something, but nothing the files point at.
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("left behind.txt"), "made up\n").unwrap();
    next_lists(&m, &[json!([listed_from(&m, &old)]), json!([listed_after_the_move(&m)]), json!([listed_from(&m, &m.cope)]), json!([listed_from(&m, &m.cope)])]);
    let look = m.install_from(&m.cope, &["--look"]);
    assert!(look.report["is_installed"].as_str().unwrap().starts_with("from this folder, which was moved"), "{}", look.stdout);
    assert_eq!(look.report["moved_from"], json!(old), "{}", look.stdout);
    for place in [THE_DEFAULTS_FILE, THE_COMMAND_FILE, THE_PLUGINS_ENTRY] {
        assert_eq!(look.report["already_there"][place]["is"], A_GONE_FOLDERS, "{place}: {}", look.stdout);
    }
    assert!(look.report.get("other_folder").is_none(), "{}", look.stdout);
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some("installed"), Some(0)), "{}", ran.stdout);
    assert_eq!(ran.report["moved_from"], json!(old), "{}", ran.stdout);
    assert_eq!(listing(&old).keys().collect::<Vec<_>>(), ["left behind.txt"], "nothing is written at the old place");

    // The same machine, moved again. At the old place each thing a file points at is put back in turn, with no list:
    // the PlayBook the defaults name, the command's text, the plugin's folder. Each is another folder that is there.
    let older = m.move_cope("the cope after a second move");
    let cases: [(&str, &str, Option<&str>); 3] = [(THE_DEFAULTS_FILE, "playbooks/runner", None), (THE_COMMAND_FILE, "plugin/commands", Some("plugin/commands/cope.md")), (THE_PLUGINS_ENTRY, "plugin", None)];
    for (place, folder, file) in cases {
        let _ = fs::remove_dir_all(&older);
        fs::create_dir_all(in_folder(&older, folder)).unwrap();
        if let Some(file) = file {
            fs::write(in_folder(&older, file), "made up\n").unwrap();
        }
        assert!(!in_folder(&older, LIST).exists());
        // The plugin's entry is read from the old place only in its own case; in the others it gives only a copy.
        let list = if place == THE_PLUGINS_ENTRY { json!([listed_from(&m, &older)]) } else { json!([listed_after_the_move(&m)]) };
        next_lists(&m, &[list]);
        let before = (m.before(&m.cope), listing(&older));
        let look = m.install_from(&m.cope, &["--look"]);
        assert_eq!((&look.report["is_installed"], &look.report["other_folder"]), (&json!("from another folder"), &json!(older)), "{place}: {}", look.stdout);
        assert_eq!(look.report["points_at_it"], json!([place]), "{place}: {}", look.stdout);
        let ran = m.install_from(&m.cope, &[]);
        assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(ANOTHER_FOLDER.0), Some(ANOTHER_FOLDER.1)), "{place}: {}", ran.stdout);
        assert!((m.before(&m.cope), listing(&older)) == before, "{place}: nothing is written");
        assert_eq!(ran.calls, the_two(), "{place}");
        assert!(ran.report.get("moved_from").is_none(), "{place}: {}", ran.stdout);
        // The reason says what was found, and does not speak as if it were surely a COPE that works.
        let (why, next) = (ran.report["why"].as_str().unwrap(), ran.report["next"].as_str().unwrap());
        assert!(why.contains("still there") && why.contains(&older.to_string_lossy().to_string()) && why.contains("Nothing was written") && why.contains("--replace"), "{place}: {why}");
        assert!(!why.contains("To go on using that one") && !next.contains("To go on using"), "{place}: {why} {next}");
        if place == THE_DEFAULTS_FILE {
            assert!(why.contains("PlayBook") && why.contains(&format!("{}/playbooks/runner", slashed(&older))), "{why}");
        }
    }
    // With the list alone at the old place it is another folder too.
    let _ = fs::remove_dir_all(&older);
    make_cope_folder(&older);
    fs::remove_dir_all(in_folder(&older, "playbooks")).unwrap();
    fs::remove_dir_all(in_folder(&older, "plugin")).unwrap();
    next_lists(&m, &[json!([listed_after_the_move(&m)])]);
    let look = m.install_from(&m.cope, &["--look"]);
    assert_eq!((&look.report["other_folder"], &look.report["points_at_it"]), (&json!(older), &json!([THE_DEFAULTS_FILE, THE_COMMAND_FILE])), "{}", look.stdout);
}

// The two files name a folder that is gone, and the plugin's entry is read from another folder, neither this one nor
// that one, which is gone too: it is not a move. The run stops as for a mixed machine, and the reason names both.
#[test]
fn two_files_naming_a_gone_folder_and_a_plugin_entry_read_from_another_gone_folder_is_not_a_move() {
    let mut m = machine("r-plugin-elsewhere");
    installed(&m, &m.cope);
    let old = m.move_cope("the cope after the move");
    let elsewhere = m.root().join("yet another cope that was");
    next_lists(&m, &[json!([listed_from(&m, &elsewhere)])]);
    let before = m.before(&m.cope);
    let look = m.install_from(&m.cope, &["--look"]);
    let is = look.report["is_installed"].as_str().unwrap();
    assert!(is.starts_with("cannot be said") && is.contains("two different"), "{is}");
    assert!(look.report.get("moved_from").is_none() && look.report.get("moved").is_none(), "{}", look.stdout);
    assert_eq!(look.report["already_there"][THE_PLUGINS_ENTRY]["folder"], json!(elsewhere), "{}", look.stdout);
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(ANOTHER_FOLDER.0), Some(ANOTHER_FOLDER.1)), "{}", ran.stdout);
    assert!(m.before(&m.cope) == before, "nothing is written");
    assert_eq!(ran.calls, the_two(), "none of the four is made");
    let why = ran.report["why"].as_str().unwrap();
    assert!(why.contains(&old.to_string_lossy().to_string()) && why.contains(&elsewhere.to_string_lossy().to_string()) && why.contains("two different") && why.contains(THE_PLUGINS_ENTRY) && why.contains("--replace"), "{why}");
    // An entry read from the same gone folder as the files name is a move still.
    next_lists(&m, &[json!([listed_from(&m, &old)])]);
    assert_eq!(m.install_from(&m.cope, &["--look"]).report["moved_from"], json!(old));
}

// What a person hears is said in plain words: a missing piece by what it is and not by its key; a damaged defaults
// file with what to do; the line the install puts in a command file, not 'marker'; and advice that fits what the
// thing of the person's own is.
#[test]
fn the_texts_a_person_hears_name_things_by_what_they_are_and_say_what_to_do() {
    // A missing piece of the folder.
    let m = machine("r-plain-words");
    fs::remove_file(in_folder(&m.cope, TEMPLATE)).unwrap();
    fs::remove_file(m.gate()).unwrap();
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.report["missing"], json!(["gate", "defaults_template"]), "the names stay as the list gives them: {}", ran.stdout);
    for said in [ran.report["why"].as_str().unwrap(), ran.report["next"].as_str().unwrap()] {
        assert!(said.contains("the Gate program") && said.contains("the template of the defaults") && !said.contains("defaults_template") && !said.contains("gate and"), "{said}");
    }
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository(), LIST)).unwrap()).unwrap();
    let said: Vec<&str> = ["pieces", "map_checks", "after_map_change"].iter().flat_map(|key| list[*key].as_array().unwrap()).map(|piece| piece["said"].as_str().unwrap_or_else(|| panic!("each piece says what it is: {piece}"))).collect();
    assert_eq!(said, ["the Gate program", "the template of the defaults", "the Runner PlayBook", "the WorkBooks", "the marketplace file", "the plugin's own file", "the text of the /cope command", "the tool that checks the cards", "the tool that writes the indexes"]);

    // A defaults file that is damaged: what is wrong and what to do.
    let m = machine("r-plain-damaged");
    fs::create_dir_all(defaults_at(&m).parent().unwrap()).unwrap();
    fs::write(defaults_at(&m), "{ this is not JSON").unwrap();
    let ran = m.install_from(&m.cope, &[]);
    let why = ran.report["why"].as_str().unwrap();
    assert!(why.contains(&defaults_at(&m).to_string_lossy().to_string()) && why.contains("is not a settings file COPE can read") && why.contains("Mend the file, or move it away, and run the install again"), "{why}");
    fs::write(defaults_at(&m), json!({ "playbook": format!("{}/playbooks/runner", slashed(&m.cope)), "host": 7 }).to_string()).unwrap();
    let ran = m.install_from(&m.cope, &[]);
    let why = ran.report["why"].as_str().unwrap();
    assert!(ran.code == Some(PART_WAY.1) && why.contains("'host'") && why.contains("Mend the file, or move it away, and run the install again"), "{why}");

    // A command file of the person's own, and one a gone folder's install wrote: no 'marker'.
    let m = machine("r-plain-own");
    fs::create_dir_all(command_at(&m).parent().unwrap()).unwrap();
    fs::write(command_at(&m), "the person's own\n").unwrap();
    let ran = m.install_from(&m.cope, &[]);
    let why = ran.report["why"].as_str().unwrap();
    assert!(why.contains("move it away or give it another name") && !why.contains("/plugin") && !ran.stdout.contains("marker"), "{}", ran.stdout);
    command_of(&m, &m.root().join("a cope that was"));
    let look = m.install_from(&m.cope, &["--look"]);
    assert!(look.report["already_there"][THE_COMMAND_FILE]["why"].as_str().unwrap().contains("the line COPE's install puts at the end of a command file it writes") && !look.stdout.contains("marker"), "{}", look.stdout);
    assert!(!look.report["places_outside_the_folder"][2]["how"].as_str().unwrap().contains("this folder"), "{}", look.stdout);
    // A plugin of the person's own is taken out in Claude Code's own plugin screen.
    fs::remove_file(command_at(&m)).unwrap();
    next_lists(&m, &[json!([{ "id": "cope@elsewhere", "scope": "user", "enabled": true, "installPath": cache(&m) }])]);
    let ran = m.install_from(&m.cope, &[]);
    let why = ran.report["why"].as_str().unwrap();
    assert!(ran.code == Some(ANOTHER_FOLDER.1) && why.contains("/plugin") && why.contains("plugin screen") && !why.contains("give it another name"), "{why}");
    assert!(!ran.report["next"].as_str().unwrap().contains("do nothing"), "{}", ran.stdout);
}

// What 'moved' and 'moved_from' hold for each outcome. 'moved_from' is the old place, a path, wherever the look found
// that the folder was moved. 'moved' is one sentence that fits the run: a look says an install will mend the paths;
// 'installed' says they were mended; 'something is missing' says nothing was mended; 'failed part-way' says the
// install did not finish.
#[test]
fn moved_from_is_the_old_place_and_moved_is_a_sentence_that_fits_the_outcome() {
    let mut m = machine("r-moved-said");
    installed(&m, &m.cope);
    let old = m.move_cope("the cope after the move");
    let after = json!([listed_after_the_move(&m)]);
    next_lists(&m, &[after.clone(), after.clone(), json!([listed_from(&m, &m.cope)])]);
    let both = |said: &str| said.contains(&old.to_string_lossy().to_string()) && said.contains(&m.cope.to_string_lossy().to_string());

    let look = m.install_from(&m.cope, &["--look"]);
    let said = look.report["moved"].as_str().unwrap();
    assert_eq!(look.report["moved_from"], json!(old), "{}", look.stdout);
    assert!(both(said) && said.contains("moved from") && said.contains("mends the paths") && !said.contains("word to replace") && !said.contains("mended the paths"), "{said}");

    // Something is missing: nothing was mended.
    m.take_away("bd");
    let before = m.before(&m.cope);
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.code, Some(SOMETHING_MISSING.1), "{}", ran.stdout);
    let said = ran.report["moved"].as_str().unwrap();
    assert_eq!(ran.report["moved_from"], json!(old), "{}", ran.stdout);
    assert!(both(said) && said.contains("Nothing was mended") && !said.contains("mended the paths") && !said.contains("mends the paths, and"), "{said}");
    assert!(m.before(&m.cope) == before);
    m.put_standin("bd");

    // Failed part-way: the install did not finish.
    m.tell("claude", &["plugin", "marketplace", "add"], answer("", "it broke (made up)\n", 1));
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.code, Some(PART_WAY.1), "{}", ran.stdout);
    let said = ran.report["moved"].as_str().unwrap();
    assert_eq!(ran.report["moved_from"], json!(old), "{}", ran.stdout);
    assert!(both(said) && said.contains("did not finish") && !said.contains("mended the paths"), "{said}");
    assert!(ran.report["earlier_projects"].is_string(), "{}", ran.stdout);
}

// "Projects set up before the move keep the old paths in their own settings ... the report says so": and the report
// says it wherever a path setting of the defaults was rewritten or replaced, not only after a move. The sentence
// names the file a project keeps its settings in and the four settings, in words a person can act on.
#[test]
fn earlier_projects_are_spoken_of_wherever_a_path_setting_of_the_defaults_was_rewritten_or_replaced() {
    let m = machine("r-earlier");
    let second = second_folder(&m);
    let first = installed(&m, &m.cope);
    assert!(first.report.get("earlier_projects").is_none(), "a first install on a clean machine rewrote no setting: {}", first.stdout);
    let again = m.install_from(&m.cope, &[]);
    assert!(again.report.get("earlier_projects").is_none(), "a run that left the defaults as they were: {}", again.stdout);

    // A defaults file of this folder's in which one path setting differs.
    let mut theirs: Value = serde_json::from_slice(&fs::read(defaults_at(&m)).unwrap()).unwrap();
    theirs["host"]["program"] = json!(format!("{}/zorp.exe", slashed(&m.path)));
    fs::write(defaults_at(&m), format!("{theirs}\n")).unwrap();
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.report["settings_rewritten"], json!(["host.program"]), "{}", ran.stdout);
    let said = ran.report["earlier_projects"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout));
    for words in ["Projects set up before this install", "in their own settings", ".cope/settings.json", "does not change them", "'playbook'", "the program setting under 'host'", "'map_checks'", "'after_map_change'", &defaults_at(&m).to_string_lossy()] {
        assert!(said.contains(words), "it says '{words}': {said}");
    }
    assert!(!said.contains("yours to do") && !said.contains("host.program"), "{said}");

    // Replaced, from another folder, with the word.
    next_lists(&m, &[json!([listed_from(&m, &m.cope)]), json!([listed_from(&m, &second)])]);
    let ran = m.install_from(&second, &["--replace"]);
    assert_eq!(ran.report["outcome"], "installed", "{}", ran.stdout);
    assert!(ran.report["files"][0]["state"].as_str().unwrap().starts_with("replaced, copy kept at "), "{}", ran.stdout);
    assert!(ran.report["earlier_projects"].as_str().is_some_and(|said| said.contains("Projects set up before this install")), "{}", ran.stdout);
}

/// What a look-only run says of whether COPE is installed.
fn is_installed(m: &Machine) -> String {
    let look = m.install_from(&m.cope, &["--look"]);
    assert_eq!(look.code, Some(0), "{}", look.stdout);
    look.report["is_installed"].as_str().unwrap().to_string()
}

// 'is_installed' where only some of the three places are this folder's, and where the list of plugins was not asked
// for: 'from this folder' is said only where all three are this folder's.
#[test]
fn is_installed_says_from_this_folder_only_where_all_three_places_are_this_folders() {
    let m = machine("r-in-part");
    installed(&m, &m.cope);
    assert_eq!(is_installed(&m), "from this folder");

    // With something missing the list is not asked for, and that is said.
    m.take_away("bd");
    let said = is_installed(&m);
    assert!(said.starts_with("from this folder, as far as the defaults file and the command file show") && said.contains("not asked for"), "{said}");
    m.put_standin("bd");

    // The plugin taken out of Claude Code: two of the three.
    next_lists(&m, &[json!([])]);
    let said = is_installed(&m);
    assert!(said.starts_with("from this folder, but not in full"), "{said}");
    let (defaults, command) = (fs::read(defaults_at(&m)).unwrap(), fs::read(command_at(&m)).unwrap());
    fs::remove_file(command_at(&m)).unwrap();
    assert!(is_installed(&m).starts_with("from this folder, but not in full"), "the defaults file alone");
    fs::remove_file(defaults_at(&m)).unwrap();
    assert_eq!(is_installed(&m), "not at all");
    m.take_away("bd");
    let said = is_installed(&m);
    assert!(said.starts_with("not at all, as far as the defaults file and the command file show") && said.contains("not asked for"), "{said}");
    m.put_standin("bd");
    next_lists(&m, &[json!([listed_from(&m, &m.cope)])]);
    assert!(is_installed(&m).starts_with("from this folder, but not in full"), "the plugin's entry alone");
    fs::write(defaults_at(&m), defaults).unwrap();
    fs::write(command_at(&m), command).unwrap();
    assert_eq!(is_installed(&m), "from this folder");
    // An install from here puts in place what is not.
    next_lists(&m, &[json!([]), json!([listed_from(&m, &m.cope)])]);
    fs::remove_file(command_at(&m)).unwrap();
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!((ran.report["outcome"].as_str(), ran.report["files"][2]["state"].as_str(), ran.report["plugin_entry"].as_str()), (Some("installed"), Some("written"), Some("written")), "{}", ran.stdout);
}

// A second entry of the plugin, from another folder, beside this folder's: it is seen and said, and it stops
// nothing, since the plugin is in place from this folder.
#[test]
fn a_second_entry_of_the_plugin_from_another_folder_beside_this_folders_is_said_and_stops_nothing() {
    let m = machine("r-second-entry");
    let second = second_folder(&m);
    installed(&m, &m.cope);
    let mut from_the_second = listed_from(&m, &second);
    from_the_second["id"] = json!("cope@elsewhere");
    for (n, both) in [json!([listed_from(&m, &m.cope), from_the_second]), json!([from_the_second, listed_from(&m, &m.cope)])].into_iter().enumerate() {
        next_lists(&m, &[both]);
        let look = m.install_from(&m.cope, &["--look"]);
        let entry = &look.report["already_there"][THE_PLUGINS_ENTRY];
        assert_eq!((&look.report["is_installed"], &entry["is"]), (&json!("from this folder"), &json!("this folder's")), "{n}: {}", look.stdout);
        let also = entry["also"].as_array().unwrap_or_else(|| panic!("{n}: the second entry is said: {}", look.stdout));
        assert_eq!(also.len(), 1, "{n}: {}", look.stdout);
        let said = also[0].as_str().unwrap();
        assert!(said.contains("cope@elsewhere") && said.contains(&second.to_string_lossy().to_string()), "{n}: {said}");
        // How the one that is not wanted is taken out is said, as the stop's reason says it.
        assert!(said.contains("plugin screen") && said.contains("type /plugin") && !said.contains("own plugin commands"), "{n}: {said}");
        let before = (m.before(&m.cope), listing(&second));
        let ran = m.install_from(&m.cope, &[]);
        assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some("installed"), Some(0)), "{n}: {}", ran.stdout);
        assert_eq!(ran.calls, the_two(), "{n}: the plugin is in place, so none of the four is made");
        assert_eq!(ran.report["already_there"][THE_PLUGINS_ENTRY]["also"].as_array().map(Vec::len), Some(1), "{n}: {}", ran.stdout);
        assert!((m.before(&m.cope), listing(&second)) == before, "{n}: nothing is written");
    }
    // With this folder's entry alone nothing more is said.
    next_lists(&m, &[json!([listed_from(&m, &m.cope)])]);
    assert!(m.install_from(&m.cope, &["--look"]).report["already_there"][THE_PLUGINS_ENTRY].get("also").is_none());
    // Where this folder's entry is not there, the same second entry is COPE from another folder, and stops the run.
    next_lists(&m, &[json!([from_the_second])]);
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!((ran.report["outcome"].as_str(), &ran.report["other_folder"], &ran.report["points_at_it"]), (Some(ANOTHER_FOLDER.0), &json!(second), &json!([THE_PLUGINS_ENTRY])), "{}", ran.stdout);
}

/// The line a Gate prints in answer to the message the try sends it.
fn says_a_new_project() -> common::machine::Answer {
    let said = json!({ "set_up": false, "folder_is": "a new project" });
    answer(&format!("{}\n", json!({ "jsonrpc": "2.0", "id": 1, "result": { "content": [{ "type": "text", "text": said.to_string() }], "isError": false } })), "", 0)
}

// "starts it once ... with the same home folder": the Gate that is tried is handed the home folder the install read,
// under both names the home folder is read from, whatever the install's own environment holds under the other name.
#[test]
fn the_tried_gate_is_handed_the_home_the_install_read_under_both_names_whatever_the_other_name_held() {
    let m = machine_the_plugin_goes_in_on("r-same-home");
    let gate = m.put_standin_as_gate();
    m.tell(&gate, &["version"], answer("9.9.9 a-made-up-stamp\n", "", 0));
    m.tell(&gate, &["orc"], says_a_new_project().hearing());
    let elsewhere = m.path.join("no such home");
    // The install reads USERPROFILE; HOME names another folder. The tried Gate is handed the first under both names.
    let ran = m.install_as(&m.cope, &[], |c| {
        c.env("HOME", &elsewhere);
    });
    assert_eq!(ran.report["outcome"], "installed", "{}", ran.stdout);
    // With no USERPROFILE the install reads HOME, and the tried Gate is handed that under both names.
    let ran = m.install_as(&m.cope, &[], |c| {
        c.env_remove("USERPROFILE");
    });
    assert_eq!(ran.report["outcome"], "installed", "{}", ran.stdout);
    let heard = m.heard(&gate);
    assert_eq!(heard.len(), 2, "{heard:?}");
    for heard in &heard {
        assert_eq!((&heard["USERPROFILE"], &heard["HOME"]), (&json!(m.home), &json!(m.home)), "{heard}");
    }
}

// The words a person may not follow, each said plainly; and the command file's last line.
#[test]
fn the_command_files_last_line_says_what_to_do_if_the_folder_was_removed_and_that_earlier_projects_keep_the_old_paths() {
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository(), LIST)).unwrap()).unwrap();
    let last = list["command_file"]["says"].as_array().unwrap().last().unwrap().as_str().unwrap().to_lowercase();
    for words in ["moved or removed", "if it was moved", "saying yes", "if it was removed", "unpack cope", "open the folder that makes", "set up before", "keep the old paths", "does not change"] {
        assert!(last.contains(words), "the last line says '{words}': {last}");
    }
    assert!(!last.contains(['/', '\\', '{']), "it names no path: {last}");
    // An install writes it.
    let m = machine("r-last-line");
    installed(&m, &m.cope);
    assert!(fs::read_to_string(command_at(&m)).unwrap().to_lowercase().contains(&last));
}

/// Change the list of the made-up COPE folder.
fn change_list(m: &Machine, change: impl FnOnce(&mut Value)) {
    let at = in_folder(&m.cope, LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    change(&mut list);
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
}

/// What the report says to do next after a run that is to have failed part-way.
fn next_after_failing(ran: &Ran) -> &str {
    assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(PART_WAY.0), Some(PART_WAY.1)), "{}", ran.stdout);
    let next = ran.report["next"].as_str().unwrap();
    assert!(next.contains("did not finish") && next.contains("Run the install again") && next.contains("fails the same way"), "{next}");
    next
}

// 'next' for 'failed part-way' does not say that what was written can stay where nothing was written. It says so
// where a file was written, and where Claude Code took something in although no file was written in that run.
#[test]
fn next_for_failed_part_way_says_that_what_was_written_can_stay_only_where_something_was_written() {
    const CAN_STAY: &str = "What it wrote before it stopped can stay";
    const NOTHING: &str = "it wrote nothing";

    // A damaged defaults file: the run stops before any step, and nothing is written.
    let m = machine("r-next-nothing");
    fs::create_dir_all(defaults_at(&m).parent().unwrap()).unwrap();
    fs::write(defaults_at(&m), "{ this is damaged").unwrap();
    let before = m.before(&m.cope);
    let ran = m.install_from(&m.cope, &[]);
    let next = next_after_failing(&ran);
    assert!(m.before(&m.cope) == before, "nothing was written");
    assert!(ran.report["files"].as_array().unwrap().iter().all(|file| file["state"] == "not written") && ran.report["plugin_entry"] == "not written", "{}", ran.stdout);
    assert!(next.contains(NOTHING) && !next.contains("can stay") && !next.contains("goes on from where it stopped"), "{next}");

    // Claude Code's second plugin call fails after two files were written.
    let m = machine("r-next-written");
    m.tell("claude", &["plugin", "marketplace", "add"], answer("", "it broke (made up)\n", 1));
    let ran = m.install_from(&m.cope, &[]);
    let next = next_after_failing(&ran);
    assert_eq!(ran.report["files"][0]["state"], "written", "{}", ran.stdout);
    assert!(next.contains(CAN_STAY) && !next.contains(NOTHING), "{next}");

    // Every file is as it was, and Claude Code took the folder as a marketplace before its next call failed: the
    // run wrote no file, and something was written all the same.
    let m = machine("r-next-taken");
    installed(&m, &m.cope);
    next_lists(&m, &[json!([])]);
    m.tell("claude", &["plugin", "install"], answer("", "it broke (made up)\n", 1));
    let ran = m.install_from(&m.cope, &[]);
    let next = next_after_failing(&ran);
    assert!(ran.report["files"].as_array().unwrap().iter().all(|file| file["state"] == "as it was" || file["state"] == "not written"), "{}", ran.stdout);
    assert_eq!(ran.report["calls_made"].as_array().map(Vec::len), Some(2), "{}", ran.stdout);
    assert!(next.contains(CAN_STAY) && !next.contains(NOTHING), "{next}");

    // The Gate does not answer on a second run: every file is as it was and no call was made, so nothing was written.
    let m = machine("r-next-as-it-was");
    installed(&m, &m.cope);
    next_lists(&m, &[json!([listed_from(&m, &m.cope)])]);
    fs::write(m.gate(), "this is not a program\n").unwrap();
    let ran = m.install_from(&m.cope, &[]);
    let next = next_after_failing(&ran);
    assert!(next.contains(NOTHING) && !next.contains("can stay"), "{next}");
}

// A reason that says 'the list' says what list it is the first time it says it: the list in the COPE folder of what
// COPE needs.
#[test]
fn a_reason_that_speaks_of_the_list_says_what_list_it_is() {
    const THE_LIST: &str = "the list in the COPE folder of what COPE needs";
    let said_whole = |why: &str| {
        assert!(!why.contains("The list"), "{why}");
        let first = why.find("the list").unwrap_or_else(|| panic!("the reason speaks of the list: {why}"));
        assert!(why[first..].starts_with(THE_LIST), "the first time the list is named it is said what list it is: {why}");
    };
    let changes: [(&str, fn(&mut Value)); 7] = [
        ("words for the command file that do not name the text", |list| list["command_file"]["says"] = json!(["zorp", "blenda"])),
        ("no place for the command's text", |list| list["command_file"]["text"] = Value::Null),
        ("no way of trying the Gate", |list| list["try"] = Value::Null),
        ("no name for the plugin's server", |list| list["plugin"]["server"] = Value::Null),
        ("no name for the plugin", |list| list["plugin"]["name"] = Value::Null),
        ("no place for the marketplace file", |list| list["plugin"]["marketplace_file"] = Value::Null),
        ("no place for the defaults file", |list| list["defaults_file"] = Value::Null),
    ];
    for (n, (what, change)) in changes.into_iter().enumerate() {
        let m = machine(&format!("r-the-list-{n}"));
        change_list(&m, change);
        let ran = m.install_from(&m.cope, &[]);
        assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some(PART_WAY.0), Some(PART_WAY.1)), "{what}: {}", ran.stdout);
        said_whole(ran.report["why"].as_str().unwrap());
    }
    // A command file that is there, and a list that does not give the line a command file is known again by.
    let m = machine("r-the-list-line");
    fs::create_dir_all(command_at(&m).parent().unwrap()).unwrap();
    fs::write(command_at(&m), "the person's own\n").unwrap();
    change_list(&m, |list| list["command_file"]["marker"] = Value::Null);
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.report["outcome"], PART_WAY.0, "{}", ran.stdout);
    said_whole(ran.report["why"].as_str().unwrap());
    said_whole(ran.report["already_there"][THE_COMMAND_FILE]["why"].as_str().unwrap());
}

// What is wrong with a defaults file that cannot be read is said in plain words: no 'JSON'.
#[test]
fn a_defaults_file_that_cannot_be_read_is_spoken_of_in_plain_words() {
    for (n, damaged) in ["{ this is damaged", "[1, 2]", "7"].into_iter().enumerate() {
        let m = machine(&format!("r-plain-settings-{n}"));
        fs::create_dir_all(defaults_at(&m).parent().unwrap()).unwrap();
        fs::write(defaults_at(&m), damaged).unwrap();
        for with in [&["--look"][..], &[]] {
            let ran = m.install_from(&m.cope, with);
            let why = ran.report["already_there"][THE_DEFAULTS_FILE]["why"].as_str().unwrap_or_else(|| panic!("{n}: {}", ran.stdout));
            assert!(why.contains(&defaults_at(&m).to_string_lossy().to_string()) && why.contains("is not a settings file COPE can read"), "{n}: {why}");
            assert!(why.contains("names, each with its value, between curly brackets") && why.contains("Mend the file, or move it away, and run the install again"), "{n}: {why}");
            assert!(!ran.stdout.contains("JSON"), "{n}: no report says 'JSON' to a person: {}", ran.stdout);
        }
    }
}
