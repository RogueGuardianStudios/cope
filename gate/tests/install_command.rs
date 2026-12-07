//! The install run, `cope-gate install`, as far as the plain '/cope' command: spec 06, "The plain '/cope' command".
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, and a made-up PATH folder of stand-in programs. The stand-in for Claude Code records
//! each call and answers as told. The real Claude program is never run, and the real home folder and the real
//! Claude folder are never read or written.

mod common;

use common::machine::{endings, in_folder, listing, machine_the_plugin_goes_in_on, Machine, COMMAND_FILE, COMMAND_TEXT, LIST};
use common::GATE;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// What a person's Claude folder may hold before COPE is installed, made up: a file of the program's own, and a
/// command of the person's own, whose bytes are not text.
const OF_THE_HOST: (&str, &[u8]) = (".claude/settings.json", b"{ \"made up\": true }\n");
const OF_THE_PERSON: (&str, &[u8]) = (".claude/commands/zorp.md", b"a command of the person's own \xff\x00\r\n, made up");

fn put(m: &Machine, file: (&str, &[u8])) {
    let at = in_folder(&m.home, file.0);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, file.1).unwrap();
}

/// A machine on which an install gets as far as this step, with a file of the program's and a command of the
/// person's own in the made-up home's '.claude' folder.
fn command_machine(name: &str) -> Machine {
    let m = machine_the_plugin_goes_in_on(name);
    put(&m, OF_THE_HOST);
    put(&m, OF_THE_PERSON);
    m
}

struct Ran {
    code: Option<i32>,
    report: Value,
    stdout: String,
}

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

fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn command_at(m: &Machine) -> PathBuf {
    in_folder(&m.home, COMMAND_FILE)
}

/// The made-up home's '.claude' folder, listed.
fn claude_folder(m: &Machine) -> BTreeMap<String, Option<Vec<u8>>> {
    listing(&m.home.join(".claude"))
}

/// The report's entry for the command file.
fn said_of_the_command(report: &Value) -> Value {
    let files = report["files"].as_array().unwrap_or_else(|| panic!("the report lists the files: {report}"));
    let of_it: Vec<&Value> = files.iter().filter(|file| file["name"] == "the command file").collect();
    assert_eq!(of_it.len(), 1, "the report holds one entry for the command file: {report}");
    of_it[0].clone()
}

/// Where a path begins in a text: a drive letter that is not the end of a longer word, a colon and a slash of
/// either kind; or a slash of either kind at the start of the text or after a blank, a quote or a backtick.
fn paths_begin_at(text: &str) -> Vec<usize> {
    let b = text.as_bytes();
    let after_a_break = |i: usize| i == 0 || matches!(b[i - 1], b' ' | b'\n' | b'\t' | b'"' | b'\'' | b'`');
    let slash = |i: usize| b.get(i).is_some_and(|c| *c == b'/' || *c == b'\\');
    (0..b.len()).filter(|&i| (b[i].is_ascii_alphabetic() && b.get(i + 1) == Some(&b':') && slash(i + 2) && (i == 0 || !b[i - 1].is_ascii_alphanumeric())) || (slash(i) && after_a_break(i))).collect()
}

// "The install writes one command of the person's own, 'commands/cope.md' in the '.claude' folder of the home
// folder, which tells the session to read the '/cope' command's text in this COPE folder, by its full path, and
// follow it." And: "the listing of the made-up '.claude' folder before and after differs by exactly that one file,
// with a file of the person's own put there first left byte for byte; the file's text names one path, which is
// whole, is inside the made-up COPE folder and is a file that exists; the report says the file was 'written' and
// where."
#[test]
fn the_install_writes_the_one_command_file_which_names_the_commands_text_in_this_folder_by_its_full_path() {
    assert_eq!(paths_begin_at("see `D:/a b/c.md` and \\\\server\\share, not https://made.up/a or a/b"), vec![5, 22], "the search finds a path and passes over an address");
    let m = command_machine("c-written");
    m.put_gate();
    let (home, before) = (listing(&m.home), claude_folder(&m));
    assert_eq!(before.keys().collect::<Vec<_>>(), ["commands/", "commands/zorp.md", "settings.json"]);
    let ran = install(&m);

    // The '.claude' folder differs by exactly the one file, and what was there is byte for byte as it was.
    let text = fs::read_to_string(command_at(&m)).unwrap_or_else(|why| panic!("the command file is at commands/cope.md in the made-up '.claude' folder ({why}): {}", ran.stdout));
    let mut expected = before.clone();
    expected.insert("commands/cope.md".to_string(), Some(text.clone().into_bytes()));
    let after = claude_folder(&m);
    assert!(after == expected, "{:?}", after.keys().collect::<Vec<_>>());
    assert_eq!(after["commands/zorp.md"].as_deref(), Some(OF_THE_PERSON.1), "the person's own command is byte for byte as it was");
    assert_eq!(after["settings.json"].as_deref(), Some(OF_THE_HOST.1));
    // Under the whole made-up home: that file and the defaults file, and nothing else.
    let mut expected = home;
    expected.insert(".claude/commands/cope.md".to_string(), Some(text.clone().into_bytes()));
    expected.insert(".cope/".to_string(), None);
    expected.insert(".cope/defaults.json".to_string(), Some(fs::read(m.home.join(".cope").join("defaults.json")).unwrap()));
    assert!(listing(&m.home) == expected, "{:?}", listing(&m.home).keys().collect::<Vec<_>>());

    // The text names one path: whole, written with forward slashes, inside the made-up COPE folder, a file that exists.
    let path = format!("{}/plugin/commands/cope.md", slashed(&m.cope));
    assert!(path.contains("a cope/"), "the folder's name holds a space");
    // After its words the file carries one marker line, which is its last: a line a session ignores, that says the
    // install wrote the file and for which COPE folder, by the folder's whole path written with forward slashes.
    let marker = format!("<!-- COPE's install wrote this file, for the COPE folder {} -->", slashed(&m.cope));
    assert_eq!(text.lines().last(), Some(marker.as_str()), "{text}");
    assert_eq!(text.lines().filter(|line| line.contains("<!--")).count(), 1, "one marker line: {text}");
    assert!(text.ends_with(&format!("\n\n{marker}\n")), "the marker stands apart from the words, after an empty line: {text}");
    // The words name one path, and the marker one: the folder.
    let begin = paths_begin_at(&text);
    assert_eq!(begin.len(), 2, "the text names the path of the command's text, and in its marker the folder: {text}");
    assert!(text[begin[0]..].starts_with(&path), "the path is {path}: {text}");
    assert_eq!(&text[begin[1]..], format!("{} -->\n", slashed(&m.cope)), "{text}");
    assert!(!text.replace(&path, "").replace(&slashed(&m.cope), "").contains(['/', '\\']), "outside those two the text holds no slash: {text}");
    assert!(Path::new(&path).is_absolute() && Path::new(&path).is_file(), "the path is whole and is a file that exists: {path}");
    assert!(path.starts_with(&format!("{}/", slashed(&m.cope))) && in_folder(&m.cope, COMMAND_TEXT) == Path::new(&path.replace('/', "\\")));
    // It tells the session to read that file and to follow it.
    let said = text.to_lowercase();
    let (read, follow) = (said.find("read the file").expect("it says to read the file"), said.find("follow it").expect("it says to follow it"));
    assert!(read < begin[0] && begin[0] < follow, "it says to read the file at that path and then to follow it: {text}");
    assert!(text.ends_with('\n'));

    // The report says the file was written, and where.
    assert_eq!(said_of_the_command(&ran.report), json!({ "name": "the command file", "state": "written", "path": command_at(&m) }), "{}", ran.stdout);
    assert_eq!(
        ran.report["files"],
        json!([
            { "name": "the defaults file", "state": "written", "path": m.home.join(".cope").join("defaults.json") },
            { "name": "the plugin's server file", "state": "written", "path": in_folder(&m.cope, "plugin/.mcp.json") },
            { "name": "the command file", "state": "written", "path": command_at(&m) },
        ]),
        "{}",
        ran.stdout
    );
    assert_eq!(ran.report["plugin_in_place"], true, "{}", ran.stdout);
    assert!(ran.report.get("failed_call").is_none(), "{}", ran.stdout);
    // The step is the program's own writing: the stand-in for Claude Code was called for the look and the plugin only.
    assert_eq!(m.calls("claude").len(), 6, "{:?}", m.calls("claude"));

    // Every step went through, and the Gate at its place in this folder, a copy of the built Gate, answered the try
    // at the end: 'installed'. The try itself is tested in install_try.rs.
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", ran.stdout);
    assert!(ran.report.get("why").is_none(), "{}", ran.stdout);
}

// The same on a home that holds no '.claude' folder: the folders on the way to the file are made, and they hold
// that one file.
#[test]
fn on_a_home_with_no_claude_folder_the_folder_holds_the_one_file_after_the_install() {
    let m = machine_the_plugin_goes_in_on("c-no-claude-folder");
    assert!(claude_folder(&m).is_empty());
    let ran = install(&m);
    assert_eq!(claude_folder(&m).keys().collect::<Vec<_>>(), ["commands/", "commands/cope.md"], "{}", ran.stdout);
    assert_eq!(said_of_the_command(&ran.report)["state"], "written", "{}", ran.stdout);
}

/// Change the made-up folder's own list of what COPE needs.
fn change_list(m: &Machine, change: impl FnOnce(&mut Value)) {
    let at = in_folder(&m.cope, LIST);
    let mut list: Value = serde_json::from_str(&fs::read_to_string(&at).unwrap()).unwrap();
    change(&mut list);
    fs::write(&at, serde_json::to_string_pretty(&list).unwrap()).unwrap();
}

// "The place of that text inside the folder comes from tools/install/install.json." The place of the file under
// the home folder and its words come from there too: another place for each, and other words, named only in the
// made-up folder's list, are what is written.
#[test]
fn the_place_of_the_text_the_place_of_the_file_and_its_words_come_from_the_folders_own_list() {
    let m = command_machine("c-own-list");
    change_list(&m, |list| list["command_file"] = json!({ "place": ".claude/commands/zorp blenda.md", "text": "plugin/a zorp/blenda.md", "says": ["zorp", "blenda {text} zorp"], "marker": "<!-- zorp {folder} blenda -->" }));
    fs::create_dir_all(in_folder(&m.cope, "plugin/a zorp")).unwrap();
    fs::write(in_folder(&m.cope, "plugin/a zorp/blenda.md"), "made up\n").unwrap();
    let before = claude_folder(&m);
    let ran = install(&m);
    let at = in_folder(&m.home, ".claude/commands/zorp blenda.md");
    let text = fs::read_to_string(&at).unwrap_or_else(|why| panic!("{why}: {}", ran.stdout));
    assert_eq!(text, format!("zorp\nblenda {0}/plugin/a zorp/blenda.md zorp\n\n<!-- zorp {0} blenda -->\n", slashed(&m.cope)));
    let mut expected = before;
    expected.insert("commands/zorp blenda.md".to_string(), Some(text.into_bytes()));
    assert!(claude_folder(&m) == expected, "{:?}", claude_folder(&m).keys().collect::<Vec<_>>());
    assert_eq!(said_of_the_command(&ran.report), json!({ "name": "the command file", "state": "written", "path": at }), "{}", ran.stdout);

    // The repository's own list gives the two places and the marker's fixed words, and the text is in the
    // repository at its place.
    let repository = common::machine::repository();
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository, LIST)).unwrap()).unwrap();
    assert_eq!((list["command_file"]["place"].as_str(), list["command_file"]["text"].as_str()), (Some(COMMAND_FILE), Some(COMMAND_TEXT)));
    assert_eq!((COMMAND_FILE, COMMAND_TEXT), (".claude/commands/cope.md", "plugin/commands/cope.md"));
    assert_eq!(list["command_file"]["marker"], "<!-- COPE's install wrote this file, for the COPE folder {folder} -->");
    assert!(in_folder(&repository, COMMAND_TEXT).is_file());
    // The Gate's code holds neither place.
    let source = include_str!("../src/install.rs");
    assert!(!source.contains("commands/") && !source.contains(".claude/") && !source.contains("cope.md"), "the code holds no place of the command file or of its text");
    assert!(!source.contains("<!--") && !source.contains("wrote this file"), "the code holds none of the marker's words");
}

/// A run that ended in this step with the file not written: 'failed part-way', code 5, the two files before it
/// written, and the reason the step's own and not what is not built.
fn not_written(m: &Machine, ran: &Ran, at: Option<&Path>, what: &str) -> String {
    assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{what}: {}", ran.stdout);
    assert_eq!(said_of_the_command(&ran.report), json!({ "name": "the command file", "state": "not written", "path": at }), "{what}: {}", ran.stdout);
    assert_eq!(ran.report["files"][0]["state"], "written", "{what}");
    assert_eq!(ran.report["files"][1]["state"], "written", "{what}");
    assert_eq!(m.calls("claude").len(), 6, "{what}: the plugin's step was gone through");
    let why = ran.report["why"].as_str().unwrap().to_string();
    assert!(!why.contains("not built"), "{what}: {why}");
    why
}

/// A run in which what is at the command file's place was judged before any step and stopped it: every file 'not
/// written', the made-up home and the made-up COPE folder byte for byte as before, and of Claude Code only the
/// version call and the list read for looking.
fn nothing_was_written(m: &Machine, ran: &Ran, before: &(BTreeMap<String, Option<Vec<u8>>>, BTreeMap<String, Option<Vec<u8>>>), calls_before: usize, what: &str) {
    for n in 0..3 {
        assert_eq!(ran.report["files"][n]["state"], "not written", "{what}: {}", ran.stdout);
    }
    assert_eq!(said_of_the_command(&ran.report), json!({ "name": "the command file", "state": "not written", "path": command_at(m) }), "{what}: {}", ran.stdout);
    assert!(listing(&m.home) == before.0, "{what}: the made-up home is byte for byte as before");
    assert!(listing(&m.cope) == before.1, "{what}: the made-up COPE folder is byte for byte as before");
    assert_eq!(m.calls("claude").len() - calls_before, 2, "{what}: none of the plugin's four calls was made");
}

// "where a file is already at that place, leave it byte for byte and report it 'not written'": a command of that
// name that is the person's own, and a folder of that name. Whose it is, is judged before any step, so nothing at
// all is written in that run. A command of the person's own stops the install as COPE from another folder does
// (install_other_folder.rs); a folder at that place cannot be read, and the run fails.
#[test]
fn a_command_file_that_is_already_there_is_left_byte_for_byte_and_reported_not_written() {
    let own: &[u8] = b"the person's own cope command \xfe\r\n, which names no COPE folder";
    for a_folder in [false, true] {
        let m = command_machine(&format!("c-already-{a_folder}"));
        if a_folder {
            fs::create_dir_all(command_at(&m).join("deeper")).unwrap();
        } else {
            put(&m, (COMMAND_FILE, own));
        }
        let before = (listing(&m.home), listing(&m.cope));
        let ran = install(&m);
        nothing_was_written(&m, &ran, &before, 0, "already there");
        let why = ran.report["why"].as_str().unwrap().to_string();
        assert!(why.contains(&command_at(&m).to_string_lossy().to_string()) && why.contains("run the install again"), "{why}");
        assert!(!why.contains("cannot yet"), "{why}");
        if a_folder {
            assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{}", ran.stdout);
            assert_eq!(ran.report["already_there"]["the command file"]["is"], "cannot be read", "{}", ran.stdout);
            assert!(why.contains("already there") && why.contains("not a file"), "{why}");
        } else {
            assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(4), Some("not installed: COPE is installed from another folder")), "{}", ran.stdout);
            assert_eq!(ran.report["already_there"]["the command file"]["is"], "the person's own", "{}", ran.stdout);
            assert_eq!(fs::read(command_at(&m)).unwrap(), own);
        }
    }
}

// "where something is missing the file is not written": a program taken away, and a piece of the folder.
#[test]
fn where_something_is_missing_the_command_file_is_not_written() {
    for (n, missing) in ["Beads", "playbook"].into_iter().enumerate() {
        let m = command_machine(&format!("c-missing-{n}"));
        if n == 0 {
            m.take_away("bd");
        } else {
            fs::remove_dir_all(in_folder(&m.cope, "playbooks/runner")).unwrap();
        }
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(3), Some("not installed: something is missing")), "{}", ran.stdout);
        assert_eq!(ran.report["missing"], json!([missing]));
        assert!(!command_at(&m).exists(), "the command file is not written");
        assert!(listing(&m.home) == home && listing(&m.cope) == cope, "nothing is written");
        assert!(!ran.stdout.contains("\"written\""), "the report says of nothing that it was written: {}", ran.stdout);
    }
}

// "the path it names is a file that exists": where the command's text is not in the folder, a file that named it
// would name nothing, so it is not written.
//
// This test was changed. It used to show the run failing part-way here, after the defaults file and the server file
// were written and the plugin was put in place. The command's text is now a piece of the folder that the look
// checks, so a folder without it, or with a folder standing at its place, lacks a piece: nothing at all is written,
// none of the plugin's calls is made, and the run ends 'not installed: something is missing'.
#[test]
fn where_the_commands_text_is_not_in_the_folder_it_is_a_missing_piece_and_nothing_at_all_is_written() {
    for a_folder in [false, true] {
        let m = command_machine(&format!("c-no-text-{a_folder}"));
        fs::remove_file(in_folder(&m.cope, COMMAND_TEXT)).unwrap();
        if a_folder {
            fs::create_dir_all(in_folder(&m.cope, COMMAND_TEXT)).unwrap();
        }
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        let ran = install(&m);
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(3), Some("not installed: something is missing")), "{}", ran.stdout);
        assert_eq!(ran.report["missing"], json!(["plugin_command_text"]), "{}", ran.stdout);
        let of_it: Vec<&Value> = ran.report["pieces"].as_array().unwrap().iter().filter(|piece| piece["name"] == "plugin_command_text").collect();
        assert_eq!(of_it, [&json!({ "name": "plugin_command_text", "state": "missing", "path": in_folder(&m.cope, COMMAND_TEXT) })], "{}", ran.stdout);
        assert_eq!(said_of_the_command(&ran.report), json!({ "name": "the command file", "state": "not written", "path": command_at(&m) }), "{}", ran.stdout);
        for n in 0..3 {
            assert_eq!(ran.report["files"][n]["state"], "not written", "{}", ran.stdout);
        }
        assert!(ran.report["why"].as_str().unwrap().contains("the text of the /cope command"), "{}", ran.stdout);
        assert!(listing(&m.home) == home, "the made-up home is byte for byte as before");
        assert!(listing(&m.cope) == cope, "the made-up COPE folder is byte for byte as before");
        assert_eq!(m.calls("claude"), vec![vec!["--version".to_string()]], "the version call and nothing else");
    }
}

// The step's own check stays: it does not write a command file that would name nothing. It is reached where the
// folder's list names, for the command's text, a place that is no piece's, so that the look does not check it: with
// nothing there, or with a folder there, the run fails part-way in this step and the command file is not written.
#[test]
fn where_the_list_names_a_text_that_is_no_piece_and_is_not_a_file_the_step_does_not_write_the_command_file() {
    let elsewhere = "plugin/commands/zorp.md";
    for a_folder in [false, true] {
        let m = command_machine(&format!("c-text-no-piece-{a_folder}"));
        change_list(&m, |list| list["command_file"]["text"] = json!(elsewhere));
        if a_folder {
            fs::create_dir_all(in_folder(&m.cope, elsewhere)).unwrap();
        }
        let before = claude_folder(&m);
        let ran = install(&m);
        assert_eq!(ran.report["missing"], json!([]), "no piece is missing: {}", ran.stdout);
        let why = not_written(&m, &ran, Some(&command_at(&m)), "no text");
        assert!(why.contains(&in_folder(&m.cope, elsewhere).to_string_lossy().to_string()), "{why}");
        assert!(claude_folder(&m) == before);
    }
}

// What the list must give for the file to be written: its place, the place of the text, and words that say where
// the path of the text goes. Without one of them nothing is written.
#[test]
fn where_the_list_gives_no_place_no_text_or_words_that_do_not_name_the_text_the_command_file_is_not_written() {
    let changes: [(&str, fn(&mut Value), bool); 7] = [
        ("no place", |list| list["command_file"]["place"] = json!(""), false),
        ("no text", |list| list["command_file"]["text"] = Value::Null, true),
        ("no words", |list| list["command_file"]["says"] = json!([]), true),
        ("words that do not name the text", |list| list["command_file"]["says"] = json!(["zorp", "blenda"]), true),
        ("nothing of the command file", |list| list["command_file"] = Value::Null, false),
        ("no marker", |list| list["command_file"]["marker"] = Value::Null, true),
        ("a marker that does not say where the folder's path goes", |list| list["command_file"]["marker"] = json!("<!-- zorp -->"), true),
    ];
    for (n, (what, change, has_a_place)) in changes.into_iter().enumerate() {
        let m = command_machine(&format!("c-list-lacks-{n}"));
        change_list(&m, change);
        let before = listing(&m.home.join(".claude"));
        let ran = install(&m);
        let at = command_at(&m);
        not_written(&m, &ran, has_a_place.then_some(at.as_path()), what);
        assert!(claude_folder(&m) == before, "{what}");
    }
}

// A write that cannot be made leaves nothing behind: with a file standing where the folder of the command file is
// to be, the file is not written and the home's '.claude' folder is byte for byte as before.
#[test]
fn where_the_command_file_cannot_be_written_nothing_is_left_behind() {
    let m = machine_the_plugin_goes_in_on("c-cannot-write");
    put(&m, (".claude/commands", b"a file where the folder is to be"));
    let before = claude_folder(&m);
    let ran = install(&m);
    let why = not_written(&m, &ran, Some(&command_at(&m)), "cannot write");
    assert!(why.contains("could not be written"), "{why}");
    assert!(claude_folder(&m) == before);
}

// A home folder that is not a whole path is no home folder: a file written under it would land under whatever
// folder the program was started in. It is refused, with nothing written anywhere and no program run from it.
#[test]
fn a_home_folder_that_is_not_a_whole_path_is_refused_with_nothing_written() {
    for (n, not_whole) in ["a relative home", "\\a home with no drive", "."].into_iter().enumerate() {
        let m = command_machine(&format!("c-home-not-whole-{n}"));
        let (home, cope, started_in) = (listing(&m.home), listing(&m.cope), m.path.clone());
        let ran = install_as(&m, |c| {
            c.env("USERPROFILE", not_whole).env("HOME", not_whole);
        });
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(5), Some("failed part-way")), "{not_whole}: {}", ran.stdout);
        assert_eq!(ran.report["home"], Value::Null, "{not_whole}: {}", ran.stdout);
        let why = ran.report["why"].as_str().unwrap();
        assert!(why.contains("not a whole path"), "{not_whole}: {why}");
        assert!(!ran.stdout.contains("\"written\""), "{not_whole}: the report says of nothing that it was written: {}", ran.stdout);
        assert_eq!(ran.report["files"][0]["path"], Value::Null, "{not_whole}");
        assert_eq!(said_of_the_command(&ran.report), json!({ "name": "the command file", "state": "not written", "path": null }), "{not_whole}");
        assert!(listing(&m.home) == home && listing(&m.cope) == cope, "{not_whole}: nothing is written");
        // Nothing was made under the folder the run was started in: it holds the stand-ins and their records only.
        let made: Vec<String> = listing(&started_in).into_keys().filter(|name| name.ends_with('/') || name.contains(".cope") || name.contains(".claude") || name.ends_with(".json") || name.ends_with(".md")).collect();
        assert_eq!(made, Vec::<String>::new(), "{not_whole}");
        // Its version and the list read for looking, and none of the plugin's four calls.
        assert_eq!(m.calls("claude").len(), 2, "{not_whole}: {:?}", m.calls("claude"));
    }

    // A program at the usual place under such a home is not looked for there: it would be found from the folder the
    // run was started in.
    let m = command_machine("c-home-not-whole-usual-place");
    m.take_away("claude");
    let usual = m.path.join("a relative home").join(".local").join("bin");
    fs::create_dir_all(&usual).unwrap();
    fs::copy(m.standin("git"), usual.join("claude.exe")).unwrap();
    let ran = install_as(&m, |c| {
        c.env("USERPROFILE", "a relative home").env("HOME", "a relative home");
    });
    assert_eq!((ran.code, ran.report["missing"].clone()), (Some(3), json!(["Claude Code"])), "{}", ran.stdout);
    assert_eq!(m.calls("claude"), Vec::<Vec<String>>::new(), "the program under the home that is not whole was not run");

    // An empty home, asked of the Gate's own code: a run of the Gate cannot be handed an empty name.
    use cope_gate::install as i;
    let m = command_machine("c-home-empty");
    for not_whole in ["", "a relative home"] {
        let on = i::Machine { home: Some(PathBuf::from(not_whole)), path: vec![m.path.clone()] };
        assert_eq!(i::look_on_with(&m.cope, &on, &endings(), i::LIMIT, i::HOST_LIMIT).unwrap().home, None, "{not_whole:?}");
    }
    let on = i::Machine { home: Some(m.home.clone()), path: vec![m.path.clone()] };
    assert_eq!(i::look_on_with(&m.cope, &on, &endings(), i::LIMIT, i::HOST_LIMIT).unwrap().home, Some(m.home.clone()), "a whole path is the home");
}

// The command file is written whole: first to a file beside it under a name that was not there, which then takes
// its name. A command of the person's own beside it, of the name a part file once had, is left byte for byte.
#[test]
fn a_file_of_the_persons_own_beside_the_command_file_is_left_byte_for_byte() {
    let m = command_machine("c-part-file");
    let own: &[u8] = b"the person's own, made up \xff\r\n";
    put(&m, (".claude/commands/cope.md.part", own));
    let before = claude_folder(&m);
    let ran = install(&m);
    assert_eq!(said_of_the_command(&ran.report)["state"], "written", "{}", ran.stdout);
    let mut expected = before;
    expected.insert("commands/cope.md".to_string(), Some(fs::read(command_at(&m)).unwrap()));
    assert!(claude_folder(&m) == expected, "the command file is the one thing added: {:?}", claude_folder(&m).keys().collect::<Vec<_>>());
    assert_eq!(fs::read(in_folder(&m.home, ".claude/commands/cope.md.part")).unwrap(), own);
}

/// The command file as an install from this folder writes it, read from a first install.
fn installed_once(name: &str) -> (Machine, String) {
    let m = command_machine(name);
    let ran = install(&m);
    let text = fs::read_to_string(command_at(&m)).unwrap_or_else(|why| panic!("{why}: {}", ran.stdout));
    (m, text)
}

// "Whether a command file already there is this folder's is judged by the marker and the path in it, never by its
// other words." A file with this folder's marker and other words, as an older COPE's would be, is this folder's: it
// is rewritten with no word to replace. What was there is first copied beside the file, since its other words may
// be the person's, and the report says 'replaced, copy kept at ...' (install_other_folder.rs tests the copy). The
// path in the marker is the same folder however its slashes are written and in whatever letter case.
#[test]
fn a_command_file_with_this_folders_marker_and_other_words_is_this_folders_and_is_rewritten() {
    let (m, text) = installed_once("c-marker-other-words");
    for (n, folder) in [slashed(&m.cope), m.cope.to_string_lossy().to_uppercase()].into_iter().enumerate() {
        let older = format!("the words of an older COPE, made up\r\n<!-- COPE's install wrote this file, for the COPE folder {folder} -->\r\nand more of them\n");
        fs::write(command_at(&m), &older).unwrap();
        let ran = install(&m);
        let said = said_of_the_command(&ran.report);
        let copy = said["copy"].as_str().unwrap_or_else(|| panic!("{n}: {}", ran.stdout));
        assert_eq!(said, json!({ "name": "the command file", "state": format!("replaced, copy kept at {copy}"), "path": command_at(&m), "copy": copy }), "{n}: {}", ran.stdout);
        assert_eq!(fs::read_to_string(copy).unwrap(), older, "{n}: the copy holds what was there");
        assert_eq!(fs::read_to_string(command_at(&m)).unwrap(), text, "{n}: it holds what an install from this folder writes");
    }
}

// A command file whose marker names another folder, and one with this folder's path and no marker, is not this
// folder's. One with no marker is the person's own: it is left byte for byte and reported 'not written', nothing at
// all is written in that run, and the install stops (install_other_folder.rs, where a marker that names another
// folder that is there is tested too). One whose marker names a COPE folder that is not there shows that the folder
// was moved: the file is mended with no word to replace, first copied beside itself, and the report says where the
// folder was moved from (install_moved.rs tests the move).
#[test]
fn a_command_file_whose_marker_names_a_folder_that_is_gone_is_mended_and_one_that_has_no_marker_is_left() {
    let m = command_machine("c-marker-elsewhere");
    m.put_gate();
    let first = install(&m);
    assert_eq!((first.code, first.report["outcome"].as_str()), (Some(0), Some("installed")), "{}", first.stdout);
    let text = fs::read_to_string(command_at(&m)).unwrap();
    let gone = format!("{}/a cope that is gone", slashed(&m.home));
    let beside = format!("{} two", slashed(&m.cope));
    let within = format!("{}/deeper", slashed(&m.cope));
    let ours = format!("{} -->", slashed(&m.cope));
    for (what, other, gone) in [
        ("another folder, which is not there", text.replace(&ours, &format!("{gone} -->")), Some(&gone)),
        ("a folder whose name begins as this one's does, which is not there", text.replace(&ours, &format!("{beside} -->")), Some(&beside)),
        ("a folder inside this one, which is not there", text.replace(&ours, &format!("{within} -->")), Some(&within)),
        ("no marker", text.lines().filter(|line| !line.contains("<!--")).collect::<Vec<_>>().join("\n"), None),
        ("the marker's words changed", text.replace("COPE's install wrote", "Zorp's install wrote"), None),
    ] {
        assert_ne!(other, text, "{what}");
        fs::write(command_at(&m), &other).unwrap();
        let (before, calls_before) = ((listing(&m.home), listing(&m.cope)), m.calls("claude").len());
        let ran = install(&m);
        let Some(gone) = gone else {
            assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(4), Some("not installed: COPE is installed from another folder")), "{what}: {}", ran.stdout);
            assert_eq!(ran.report["already_there"]["the command file"]["is"], "the person's own", "{what}: {}", ran.stdout);
            nothing_was_written(&m, &ran, &before, calls_before, what);
            let why = ran.report["why"].as_str().unwrap();
            assert!(why.contains(&command_at(&m).to_string_lossy().to_string()) && why.contains("run the install again"), "{what}: {why}");
            // In words a person can follow: that COPE's install did not write the file.
            assert!(why.contains("COPE's install did not write it") && !why.contains("holds no marker"), "{what}: {why}");
            assert_eq!(fs::read_to_string(command_at(&m)).unwrap(), other, "{what}: it is left byte for byte");
            continue;
        };
        let same = |said: &Value| said.as_str().is_some_and(|said| said.replace('\\', "/").to_lowercase() == gone.to_lowercase());
        assert_eq!((ran.code, ran.report["outcome"].as_str()), (Some(0), Some("installed")), "{what}: {}", ran.stdout);
        let there = &ran.report["already_there"]["the command file"];
        assert_eq!(there["is"], "left from a COPE folder that is no longer there", "{what}: {}", ran.stdout);
        assert!(same(&there["folder"]) && same(&ran.report["moved_from"]), "{what}: the folder that is gone is named, {gone}: {}", ran.stdout);
        let said = said_of_the_command(&ran.report);
        let copy = said["copy"].as_str().unwrap_or_else(|| panic!("{what}: {}", ran.stdout));
        assert_eq!(said, json!({ "name": "the command file", "state": format!("replaced, copy kept at {copy}"), "path": command_at(&m), "copy": copy }), "{what}: {}", ran.stdout);
        assert_eq!(fs::read_to_string(copy).unwrap(), other, "{what}: the copy holds what was there");
        assert_eq!(fs::read_to_string(command_at(&m)).unwrap(), text, "{what}: it holds what an install from this folder writes");
        fs::remove_file(copy).unwrap();
    }
}
