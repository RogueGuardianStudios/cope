//! The two files at the top of the COPE folder that Claude Code reads: spec 06, "Opening the folder with Claude
//! Code" (the note for Claude) and the marketplace file of "What is in the zip" and "The plugin, put in place
//! through Claude Code's own commands".
//!
//! Both ship as they are in the repository, so they are read here from the repository: one level above the Gate's
//! folder. Nothing here reads the real home folder or calls Claude Code. What Claude does with the note is shown by
//! the trial, and that nothing is written before the person's yes is the look-only run writing nothing, which the
//! install program's own tests assert.
//!
//! The keys of the report that the note names are held against real reports: the built Gate is run on a made-up
//! machine (a made-up home and made-up COPE folders, with stand-in programs), and each key the note names has to be
//! a key some report of those runs holds.

mod common;

use common::machine::{answer, in_folder, machine_the_plugin_goes_in_on, next_lists, repository, Machine, COMMAND_FILE, MARKET, PIECES};
use cope_gate::install as i;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The top of the folder: one level above the Gate's folder.
fn top() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn json_at(place: &[&str]) -> Value {
    let path = place.iter().fold(top(), |at, part| at.join(part));
    let text = fs::read_to_string(&path).unwrap_or_else(|why| panic!("{} cannot be read: {why}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|why| panic!("{} is not JSON: {why}", path.display()))
}

fn marketplace() -> Value {
    json_at(&[".claude-plugin", "marketplace.json"])
}

// The marketplace file is JSON with a name: the name the plugin is installed by, after the '@'. Claude Code takes
// a name of small letters, digits and hyphens.
#[test]
fn the_marketplace_file_is_json_with_a_name() {
    let name = marketplace()["name"].as_str().expect("the marketplace file holds no name").to_string();
    assert!(!name.is_empty(), "the marketplace's name is empty");
    assert!(name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{name}");
    assert!(!name.starts_with('-') && !name.ends_with('-'), "{name}");
}

// The owner is an object with a name, and the name is the project's: no person's.
#[test]
fn the_marketplace_files_owner_is_the_project_by_name() {
    assert_eq!(marketplace()["owner"], serde_json::json!({ "name": "COPE" }));
}

// Exactly one plugin, 'cope', whose source is './plugin'.
#[test]
fn the_marketplace_file_holds_exactly_one_plugin_named_cope_at_dot_slash_plugin() {
    let file = marketplace();
    let plugins = file["plugins"].as_array().expect("the marketplace file holds no list of plugins");
    assert_eq!(plugins.len(), 1, "{plugins:?}");
    assert_eq!(plugins[0]["name"], "cope");
    assert_eq!(plugins[0]["source"], "./plugin");
}

// The plugin at that place names itself 'cope' too, so the marketplace's entry and the plugin agree.
#[test]
fn the_plugins_own_manifest_names_cope_too() {
    assert_eq!(json_at(&["plugin", ".claude-plugin", "plugin.json"])["name"], "cope");
}

/// The note for Claude, as it ships.
fn note() -> String {
    let path = top().join("CLAUDE.md");
    fs::read_to_string(&path).unwrap_or_else(|why| panic!("{} cannot be read: {why}", path.display()))
}

/// The program the note runs, as the note names it: the shipped Gate, from the top of the folder.
const SHIPPED_GATE: &str = "bin/cope-gate.exe";

const LOOK: &str = "bin/cope-gate.exe install --look";
const INSTALL: &str = "bin/cope-gate.exe install";
const REPLACE: &str = "bin/cope-gate.exe install --replace";

/// Every command of the shipped Gate the note gives, in the order each is first given. A command is given between
/// two backticks.
fn commands(note: &str) -> Vec<String> {
    let mut said: Vec<String> = Vec::new();
    for (at, span) in note.split('`').enumerate() {
        if at % 2 == 1 && span.starts_with(SHIPPED_GATE) && span != SHIPPED_GATE && !said.iter().any(|s| s == span) {
            said.push(span.to_string());
        }
    }
    said
}

// The note names three commands and no other: the look-only one, then the install one, then the one that replaces.
#[test]
fn the_note_names_the_look_only_command_before_the_install_command_and_the_one_that_replaces_last() {
    assert_eq!(commands(&note()), [LOOK, INSTALL, REPLACE]);
}

// Each command's words are words the Gate's usage text holds, and the Gate takes them as the note means them.
#[test]
fn the_notes_commands_are_made_of_the_words_the_gates_usage_text_holds() {
    let m = common::machine::machine("note-usage-text", &[]);
    let out = m.command(common::GATE).arg("no-such-command").output().unwrap();
    let usage = String::from_utf8_lossy(&out.stderr).to_string();
    let said = commands(&note());
    assert!(!said.is_empty(), "the note names no command of the shipped Gate");
    for command in &said {
        let words: Vec<String> = command.split(' ').skip(1).map(str::to_string).collect();
        assert_eq!(words.first().map(String::as_str), Some("install"), "{command}");
        assert!(usage.contains("cope-gate install "), "{usage}");
        for word in &words[1..] {
            assert!(usage.contains(&format!("[{word}]")), "'{word}' of '{command}' is not in: {usage}");
        }
        let asked = cope_gate::install::asked(&words[1..]).unwrap_or_else(|why| panic!("{command}: {why}"));
        assert_eq!(asked.look, command == LOOK, "{command}");
        assert_eq!(asked.replace, command == REPLACE, "{command}");
        assert!(asked.folder.is_none(), "{command}");
    }
}

/// The note as plain words: small letters, the marks of emphasis and of code taken out, one space between words.
fn plain(text: &str) -> String {
    text.to_lowercase().replace(['*', '`'], "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The note's paragraphs as plain words, in order. A paragraph ends at an empty line.
fn paragraphs() -> Vec<String> {
    note().replace("\r\n", "\n").split("\n\n").map(plain).filter(|p| !p.is_empty()).collect()
}

/// The one paragraph of the note that holds these words.
fn paragraph_with(words: &str) -> String {
    let with: Vec<String> = paragraphs().into_iter().filter(|p| p.contains(words)).collect();
    assert_eq!(with.len(), 1, "'{words}' is to be in one paragraph of the note, and is in {}", with.len());
    with[0].clone()
}

/// Where these words first are in the note's plain words.
fn place_of(words: &str) -> usize {
    plain(&note()).find(words).unwrap_or_else(|| panic!("the note does not hold: {words}"))
}

/// Where the install command first is: the command with no word after it.
fn place_of_install() -> usize {
    let all = plain(&note());
    all.match_indices(INSTALL).map(|(at, _)| at).find(|at| !all[at + INSTALL.len()..].starts_with(" --")).expect("the note does not hold the install command")
}

// The note's first words say when it holds: only where this folder holds the built Gate or the marker of the public
// clone. Anywhere else it asks nothing of the session.
#[test]
fn the_notes_first_words_are_the_guard_on_the_built_gate_and_the_marker_of_the_public_clone() {
    let first = paragraphs().into_iter().next().expect("the note is empty");
    assert!(first.starts_with(&format!("this note holds only where this folder holds one of two files at its top: the built gate, {SHIPPED_GATE}, or the marker of the public clone, {MARKER}.")), "{first}");
    assert!(first.contains("anywhere else this note asks nothing of you"), "{first}");
    assert_eq!(place_of(SHIPPED_GATE), paragraphs()[0].find(SHIPPED_GATE).unwrap(), "the built Gate is named before the guard");
}

/// The marker of the public clone, as the publish step writes it: `tools/pack/publish.py`, `MARKER_NAME`.
const MARKER: &str = ".cope-public-clone";

/// The build command, as the README gives it.
const BUILD: &str = r"powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1";

// The three cases are said in the first paragraph, in this order: the Gate's file is there; it is not and the marker
// is; neither is there. The first is decided by the Gate's file alone.
#[test]
fn the_notes_first_paragraph_says_the_three_cases_in_order() {
    let first = paragraphs().into_iter().next().unwrap();
    let mut from = 0;
    for words in ["where the gate's file is there", "the marker is then not looked at", "where the gate's file is not there and the marker is", "where neither is there", "say nothing about this note", "holds neither file"] {
        let at = first[from..].find(words).unwrap_or_else(|| panic!("'{words}' is not said, after what comes before it, in: {first}"));
        from += at + words.len();
    }
}

// The publish step writes the marker under the name the note looks for, and the repository COPE is made in holds no
// file of that name: there the note asks nothing.
#[test]
fn the_marker_the_note_looks_for_is_the_one_the_publish_step_writes() {
    let publish = fs::read_to_string(top().join("tools").join("pack").join("publish.py")).unwrap();
    assert!(publish.contains(&format!("MARKER_NAME = \"{MARKER}\"")), "the publish step writes another name");
    assert!(note().contains(&format!("`{MARKER}`")), "the note does not name the marker");
}

/// The part of the note for a clone that is not built: from its heading to the heading of the part for a built one.
fn not_built() -> String {
    let note = note().replace("\r\n", "\n");
    let from = note.find("# COPE: not built yet\n").expect("the note has no part for a clone that is not built");
    let to = note.find("# COPE: a note for Claude\n").expect("the note has no part for a built folder");
    assert!(from < to, "the part for a clone that is not built stands before the part for a built one");
    note[from..to].to_string()
}

// Where the Gate is not built and the marker is there, Claude tells the person to build first and gives the build
// command exactly as the README gives it. It names no command of the Gate, and Claude runs and writes nothing.
#[test]
fn the_note_tells_claude_in_a_clone_that_is_not_built_to_give_the_build_command_and_to_run_nothing() {
    let part = not_built();
    assert!(part.lines().any(|line| line.trim() == BUILD), "the build command is not given whole on a line of its own: {part}");
    let readme = fs::read_to_string(top().join("README.md")).unwrap();
    assert!(readme.lines().any(|line| line.trim() == BUILD), "the README does not give the same build command");
    assert!(top().join("build.ps1").is_file(), "the command names a file that is not there");
    assert!(commands(&part).is_empty() && !part.contains(SHIPPED_GATE), "the part names the Gate's file or a command of it: {part}");
    let said = plain(&part);
    for words in ["say that this is cope", "not built yet", "building needs rust", "tell them to run it themselves", "tell them to ask you again", "build nothing and write nothing", "you do not start the build", "you do not look at whether cope is installed"] {
        assert!(said.contains(words), "'{words}' is not in: {said}");
    }
}

// The part for a built folder is as it was: its steps are not reworded for a clone.
#[test]
fn the_part_for_a_built_folder_begins_where_the_gates_file_is_there() {
    let note = note().replace("\r\n", "\n");
    let built = &note[note.find("# COPE: a note for Claude\n").unwrap()..];
    assert!(plain(built).contains("where the gate's file is there, this folder is cope with its gate in place"), "{built}");
    assert_eq!(commands(built), [LOOK, INSTALL, REPLACE]);
}

// Claude is told to say that this is COPE, before it runs anything.
#[test]
fn the_note_tells_claude_to_say_that_this_is_cope_before_the_look() {
    assert!(place_of("say that this is cope") < place_of(LOOK));
}

// Claude is told to say, from the look's report, whether COPE is installed on this machine.
#[test]
fn the_note_tells_claude_to_say_from_the_looks_report_whether_cope_is_installed_on_this_machine() {
    let step = paragraph_with(LOOK);
    assert!(step.contains("say from its report whether cope is installed on this machine"), "{step}");
}

// The words to ask first: the question comes after the look and before the install command.
#[test]
fn the_note_tells_claude_to_ask_the_person_whether_to_install_after_the_look_and_before_the_install_command() {
    let ask = place_of("ask the person whether to install it");
    assert!(place_of(LOOK) < ask, "the question is before the look");
    assert!(ask < place_of_install(), "the install command is before the question");
}

// The install command is run only on the person's yes, and once.
#[test]
fn the_note_tells_claude_to_run_the_install_command_only_on_the_persons_yes_and_once() {
    let all = plain(&note());
    let step = paragraphs().into_iter().find(|p| all.find(p.as_str()).is_some_and(|at| at <= place_of_install() && place_of_install() < at + p.len())).unwrap();
    assert!(step.contains("only on their yes"), "{step}");
    assert!(step.contains(&format!("run {INSTALL}, once")), "{step}");
}

// Claude does none of the steps itself.
#[test]
fn the_note_tells_claude_to_do_none_of_the_steps_itself() {
    place_of("do none of the steps yourself");
}

// Claude reports only what the program's report holds, each of the five things, and adds nothing.
#[test]
fn the_note_tells_claude_to_report_only_what_the_programs_report_holds_and_to_add_nothing() {
    let rule = paragraph_with("report only what the program's report holds");
    for holds in ["each program found and where", "anything missing and how to get it", "each file written", "that the gate was tried", "what to do next", "add nothing"] {
        assert!(rule.contains(holds), "'{holds}' is not in: {rule}");
    }
}

// On the outcome 'COPE is installed from another folder' Claude says so, and replaces only if the person asks.
#[test]
fn the_note_tells_claude_to_say_so_on_another_folder_and_to_replace_only_if_the_person_asks_for_it() {
    let rule = paragraph_with(REPLACE);
    assert!(rule.contains(&cope_gate::install::NOT_INSTALLED_OTHER_FOLDER.to_lowercase()), "{rule}");
    assert!(cope_gate::install::NOT_INSTALLED_OTHER_FOLDER.ends_with("COPE is installed from another folder"));
    assert!(rule.contains("say so"), "{rule}");
    assert!(rule.contains("only if the person asks for it"), "{rule}");
}

// ---- The note against the finished install: the report's real keys and words ----

/// The note's sections: the words of each heading that begins with '## ', small letters, with the text under it up
/// to the next such heading. What stands before the first is under an empty heading.
fn sections() -> Vec<(String, String)> {
    let mut all = vec![(String::new(), String::new())];
    for line in note().replace("\r\n", "\n").lines() {
        match line.strip_prefix("## ") {
            Some(heading) => all.push((heading.trim().to_lowercase(), String::new())),
            None => {
                let under = &mut all.last_mut().unwrap().1;
                under.push_str(line);
                under.push('\n');
            }
        }
    }
    all
}

/// The text under the one heading of the note that begins with these words.
fn section(begins: &str) -> String {
    let with: Vec<String> = sections().into_iter().filter(|(heading, _)| heading.starts_with(begins)).map(|(_, text)| text).collect();
    assert_eq!(with.len(), 1, "one heading of the note is to begin with '{begins}'");
    with[0].clone()
}

/// The keys of the report a text names. A key is named between two backticks, and is small letters and underscores
/// and nothing else; a command and a file's name hold other letters, and a word the report says stands in quotes.
fn keys_named(text: &str) -> BTreeSet<String> {
    text.split('`').enumerate().filter(|(at, span)| at % 2 == 1 && !span.is_empty() && span.chars().all(|c| c.is_ascii_lowercase() || c == '_')).map(|(_, span)| span.to_string()).collect()
}

/// Every key a JSON value holds, at whatever depth.
fn keys_of(value: &Value, into: &mut BTreeSet<String>) {
    match value {
        Value::Array(list) => list.iter().for_each(|v| keys_of(v, into)),
        Value::Object(map) => map.iter().for_each(|(key, v)| {
            into.insert(key.clone());
            keys_of(v, into);
        }),
        _ => {}
    }
}

/// A made-up machine on which an install gets through every step: the repository's own template of the defaults
/// and a copy of the built Gate at the shipped Gate's place.
fn machine(name: &str) -> Machine {
    let m = machine_the_plugin_goes_in_on(name);
    let template = i::PIECE_DEFAULTS_TEMPLATE;
    let place = PIECES.iter().find(|(piece, _, _)| *piece == template).unwrap().1;
    fs::copy(in_folder(&repository(), place), in_folder(&m.cope, place)).unwrap();
    m.put_gate();
    m
}

/// The entry of the plugin as Claude Code lists one installed from a folder that is there.
fn listed_from(m: &Machine, folder: &Path) -> Value {
    json!({ "id": format!("cope@{MARKET}"), "scope": "user", "enabled": true, "installPath": m.home.join(".claude").join("plugins").join("cache"), "readFromFolder": folder.join("plugin") })
}

/// The reports of real runs of the built Gate on made-up machines, the look-only ones and the installs: a look and
/// an install with something missing, a look and an install on a clean machine, a second run, a stop for another
/// folder and an install that replaces, a look with a second entry of the plugin, a look and an install after a
/// move, a stop for something of the person's own, a run that failed part-way, and a run that cannot look.
fn real_reports() -> (Vec<Value>, Vec<Value>) {
    let (mut looks, mut installs) = (Vec::new(), Vec::new());
    let mut run = |m: &Machine, folder: &Path, with: &[&str], outcome: Option<&str>| {
        let ran = m.install_from(folder, with);
        assert_eq!(ran.report.get("outcome").and_then(Value::as_str), outcome, "{}", ran.stdout);
        if with.contains(&"--look") { looks.push(ran.report) } else { installs.push(ran.report) }
    };
    let look = ["--look"];

    let mut m = machine("note-keys");
    let second = m.second_cope();
    fs::copy(common::GATE, in_folder(&second, PIECES[0].1)).unwrap();
    // Something missing.
    m.take_away("bd");
    run(&m, &m.cope, &look, None);
    run(&m, &m.cope, &[], Some(i::NOT_INSTALLED_MISSING));
    m.put_standin("bd");
    // A clean machine: a look, an install, and a second run.
    run(&m, &m.cope, &look, None);
    next_lists(&m, &[json!([]), json!([listed_from(&m, &m.cope)])]);
    run(&m, &m.cope, &[], Some(i::INSTALLED));
    run(&m, &m.cope, &look, None);
    run(&m, &m.cope, &[], Some(i::INSTALLED));
    // From another folder: a look, the stop, and an install that replaces.
    run(&m, &second, &look, None);
    run(&m, &second, &[], Some(i::NOT_INSTALLED_OTHER_FOLDER));
    next_lists(&m, &[json!([listed_from(&m, &m.cope)]), json!([listed_from(&m, &second)])]);
    run(&m, &second, &["--replace"], Some(i::INSTALLED));
    // A second entry of the plugin beside this folder's.
    let mut other = listed_from(&m, &m.cope);
    other["id"] = json!("cope@elsewhere");
    next_lists(&m, &[json!([listed_from(&m, &second), other])]);
    run(&m, &second, &look, None);

    // A move: the folder is renamed, and Claude Code then lists the plugin with no folder it is read from.
    let mut moved = machine("note-keys-moved");
    next_lists(&moved, &[json!([]), json!([listed_from(&moved, &moved.cope)])]);
    run(&moved, &moved.cope, &[], Some(i::INSTALLED));
    moved.move_cope("the cope after the move");
    let after = json!([{ "id": format!("cope@{MARKET}"), "scope": "user", "enabled": true, "installPath": moved.home.join(".claude").join("plugins").join("cache") }]);
    next_lists(&moved, &[after.clone(), after, json!([listed_from(&moved, &moved.cope)])]);
    run(&moved, &moved.cope, &look, None);
    run(&moved, &moved.cope, &[], Some(i::INSTALLED));

    // Something of the person's own: a command file the install did not write.
    m = machine("note-keys-own");
    fs::create_dir_all(in_folder(&m.home, COMMAND_FILE).parent().unwrap()).unwrap();
    fs::write(in_folder(&m.home, COMMAND_FILE), "the person's own\n").unwrap();
    run(&m, &m.cope, &look, None);
    run(&m, &m.cope, &[], Some(i::NOT_INSTALLED_OTHER_FOLDER));

    // Failed part-way: one of Claude Code's plugin calls fails.
    m = machine("note-keys-part-way");
    m.tell("claude", &["plugin", "marketplace", "add"], answer("", "it broke (made up)\n", 1));
    run(&m, &m.cope, &[], Some(i::FAILED_PART_WAY));

    // A look where Claude Code's list of plugins cannot be read.
    m.tell("claude", &i::HOST_LISTS_PLUGINS, answer("this is no list (made up)\n", "", 0));
    run(&m, &m.cope, &look, None);

    // A folder the look cannot be made in: its list is gone.
    fs::remove_file(in_folder(&m.cope, i::LIST)).unwrap();
    run(&m, &m.cope, &look, None);
    run(&m, &m.cope, &[], Some(i::NOT_INSTALLED_MISSING));
    (looks, installs)
}

// Every key the note names is a key some real report holds; a key the note names under 'From the look' is a key
// some look-only report holds; and the note names the keys it is to have passed on, 'why' and 'next' among them.
#[test]
fn every_key_of_the_report_that_the_note_names_is_a_key_some_real_report_holds() {
    let (looks, installs) = real_reports();
    let (mut of_a_look, mut of_any) = (BTreeSet::new(), BTreeSet::new());
    looks.iter().for_each(|report| keys_of(report, &mut of_a_look));
    looks.iter().chain(&installs).for_each(|report| keys_of(report, &mut of_any));
    // The search finds what it should: a key no report holds is not among them.
    assert!(of_any.contains("outcome") && !of_a_look.contains("outcome") && !of_any.contains("zorp"));

    let named = keys_named(&note());
    assert!(named.len() >= 20, "the note names the report's keys between backticks: {named:?}");
    for key in &named {
        assert!(of_any.contains(key), "the note names the key '{key}', which no real report holds");
    }
    let from_the_look = keys_named(&section("from the look"));
    for key in &from_the_look {
        assert!(of_a_look.contains(key), "the note names the key '{key}' as the look's, and no real look-only report holds it");
    }

    // From the look: whether COPE is installed, and where they are there the move, the other folder, what is the
    // person's own, and what was found at each place, its 'also' among them.
    for key in [i::IS_INSTALLED, i::MOVED_SAID, i::MOVED_FROM, i::OTHER_FOLDER, i::POINTS_AT_IT, i::PERSONS_OWN, i::ALREADY_THERE, "also", "programs", "get"] {
        assert!(from_the_look.contains(key), "the note does not name '{key}' under 'From the look': {from_the_look:?}");
    }
    // From the install: the outcome, the programs, each file with its state and any copy kept, the plugin's entry,
    // the settings rewritten, the earlier projects, the try of the Gate, why, and what to do next.
    let from_the_install = keys_named(&section("from the install"));
    for key in ["outcome", "programs", "files", "state", "copy", i::PLUGIN_ENTRY, i::SETTINGS_REWRITTEN, i::EARLIER_PROJECTS, i::GATE_TRIED, i::GATE_VERSION, "why", i::NEXT] {
        assert!(from_the_install.contains(key), "the note does not name '{key}' under 'From the install': {from_the_install:?}");
    }
    assert!(named.contains("why") && named.contains(i::NEXT), "the note names 'why' and 'next'");
    // Each of those keys is real too, whatever the note says: the constants are the report's own.
    for key in [i::IS_INSTALLED, i::MOVED_SAID, i::MOVED_FROM, i::OTHER_FOLDER, i::POINTS_AT_IT, i::PERSONS_OWN, i::ALREADY_THERE, i::PLUGIN_ENTRY, i::SETTINGS_REWRITTEN, i::EARLIER_PROJECTS, i::GATE_TRIED, i::GATE_VERSION, i::NEXT] {
        assert!(of_any.contains(key), "'{key}' is a key some real report holds");
    }
}

// The words the note says the report holds are the install's own: the four outcomes, what is said of a file, and
// the three short answers to whether COPE is installed. Each stands in the note in quotes, word for word.
#[test]
fn the_words_the_note_says_the_report_holds_are_the_installs_own() {
    let note = note();
    for words in [i::INSTALLED, i::NOT_INSTALLED_MISSING, i::NOT_INSTALLED_OTHER_FOLDER, i::FAILED_PART_WAY, i::WRITTEN, i::AS_IT_WAS, i::NOT_WRITTEN, i::REPLACED, i::NOT_AT_ALL, i::FROM_THIS_FOLDER, i::FROM_ANOTHER] {
        assert!(note.contains(&format!("'{words}'")), "the note does not hold, in quotes: '{words}'");
    }
}

// 'is_installed' is passed on whole, and so are 'why' and 'next'.
#[test]
fn the_note_tells_claude_to_pass_on_is_installed_why_and_next_whole() {
    let look = plain(&section("from the look"));
    assert!(look.contains("is_installed, whole"), "{look}");
    let install = plain(&section("from the install"));
    assert!(install.contains("why, whole") && install.contains("next, whole"), "{install}");
}

// 'why' and 'next' are what the person needs where the outcome is not 'installed', and never the outcome alone.
#[test]
fn the_note_tells_claude_that_why_and_next_are_what_the_person_needs_and_never_the_outcome_alone() {
    let rule = paragraph_with("never the outcome alone");
    assert!(rule.contains(&format!("where the outcome is not '{}'", i::INSTALLED)), "{rule}");
    assert!(rule.contains("why") && rule.contains("next") && rule.contains("what the person needs"), "{rule}");
}

// Where the look itself cannot be run, or prints something that is not the report: say so, show what was printed,
// run nothing else.
#[test]
fn the_note_tells_claude_what_to_do_where_the_look_cannot_be_run_or_prints_something_that_is_not_the_report() {
    let rule = paragraph_with("cannot be run");
    for words in ["where the look itself cannot be run", "prints something that is not the report", "say so", "show the person what was printed", "run nothing else"] {
        assert!(rule.contains(words), "'{words}' is not in: {rule}");
    }
}

// A look may be run again; the install is run once.
#[test]
fn the_note_says_a_look_may_be_run_again_and_the_install_is_run_once() {
    let rule = paragraph_with("the look may be run again");
    assert!(rule.contains("the install is run once"), "{rule}");
}

// The look asks Claude Code at most two things: its version and, where nothing is missing, its list of plugins.
// They are the two calls a real look makes of the stand-in for Claude Code, and no other; and with something
// missing a real look makes the first alone.
#[test]
fn the_note_says_the_look_asks_claude_code_at_most_two_things_its_version_and_its_list_of_plugins() {
    let step = paragraph_with(LOOK);
    assert!(step.contains("it asks claude code at most two things: its version and, where nothing is missing, its list of plugins"), "{step}");
    assert!(!step.contains("asks claude code two things"), "{step}");
    let m = machine("note-two-things");
    let ran = m.install_from(&m.cope, &["--look"]);
    let list: Vec<String> = i::HOST_LISTS_PLUGINS.iter().map(|word| word.to_string()).collect();
    assert_eq!(ran.calls, vec![vec!["--version".to_string()], list], "{}", ran.stdout);
    m.take_away("bd");
    let ran = m.install_from(&m.cope, &["--look"]);
    assert_eq!(ran.calls, vec![vec!["--version".to_string()]], "with something missing the list is not asked for: {}", ran.stdout);
}

// Of the try of the Gate the note says which parts to say: that the Gate was started, what it answered, and that
// the folder made for the try was removed. The keys it names for them are keys of a real report's try, and what
// they hold there is what the note says they hold.
#[test]
fn the_note_says_which_parts_of_the_try_of_the_gate_to_say() {
    let install = section("from the install");
    let said = plain(&install);
    let at = said.find("where gate_tried is there").unwrap_or_else(|| panic!("{said}"));
    let rest = &said[at..];
    for words in ["the gate was started", "what it answered", "folder_is", "the folder made for the try was removed", "folder_removed"] {
        assert!(rest.contains(words), "'{words}' is not said of the try: {rest}");
    }
    let named = keys_named(&install);
    assert!(named.contains("folder_is") && named.contains("folder_removed"), "{named:?}");
    let m = machine("note-try");
    next_lists(&m, &[json!([]), json!([listed_from(&m, &m.cope)])]);
    let ran = m.install_from(&m.cope, &[]);
    let tried = &ran.report[i::GATE_TRIED];
    assert_eq!((&tried["folder_is"], &tried["folder_removed"]), (&json!(cope_gate::setup::NEW_PROJECT), &json!(true)), "{}", ran.stdout);
    assert!(install.contains(&format!("'{}'", cope_gate::setup::NEW_PROJECT)), "the note says what a Gate that works answers");
}

// The rule against doing a step itself is said whole: no program installed, no file written, no plugin command, no
// setting changed.
#[test]
fn the_rule_against_doing_a_step_itself_names_what_claude_does_not_do() {
    let rule = paragraph_with("do none of the steps yourself");
    for words in ["you install no program", "write or change no file", "run no plugin command", "change no setting"] {
        assert!(rule.contains(words), "'{words}' is not in: {rule}");
    }
}
