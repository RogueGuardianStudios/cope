//! The three files of the COPE folder that the install cannot finish without, as pieces the look checks: spec 06,
//! "looks first and writes after" and "Something missing: nothing is written". They are the marketplace file, the
//! plugin's own file and the text of the '/cope' command.
//!
//! Every test runs the built Gate on a made-up machine: a made-up home folder and a made-up COPE folder, whose
//! names each hold a space, and a made-up PATH folder of stand-in programs. The stand-in for Claude Code records
//! each call and answers as told. The real Claude program is never run, and the real home folder and the real
//! Claude settings are never read or written.

mod common;

use common::machine::{in_folder, listing, machine_the_plugin_goes_in_on, repository, words, Machine, LIST};
use serde_json::{json, Value};
use std::fs;

/// The three: (the name the list gives the piece, its place in the folder, what a person is told it is).
const THREE: [(&str, &str, &str); 3] = [
    ("plugin_marketplace", ".claude-plugin/marketplace.json", "the marketplace file"),
    ("plugin_manifest", "plugin/.claude-plugin/plugin.json", "the plugin's own file"),
    ("plugin_command_text", "plugin/commands/cope.md", "the text of the /cope command"),
];

/// A file of the agent host's own in the made-up home, made up: something there to be left byte for byte.
const OF_THE_HOST: (&str, &[u8]) = (".claude/settings.json", b"{ \"made up\": true } \xff\r\n");

/// A machine on which an install would get through the defaults file and the plugin, with a file in its home.
fn machine(name: &str) -> Machine {
    let m = machine_the_plugin_goes_in_on(name);
    let at = in_folder(&m.home, OF_THE_HOST.0);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, OF_THE_HOST.1).unwrap();
    m
}

fn piece<'a>(report: &'a Value, name: &str) -> &'a Value {
    report["pieces"].as_array().unwrap().iter().find(|piece| piece["name"] == name).unwrap_or_else(|| panic!("the report holds no piece '{name}': {report}"))
}

/// The version call: all that a run with something missing asks of Claude Code.
fn the_version_call() -> Vec<Vec<String>> {
    vec![words(&["--version"])]
}

// The three are pieces in the file that ships, each with its place, that it is a file, and what it is in plain
// words; and each is in the repository at that place.
#[test]
fn the_file_that_ships_gives_the_three_as_pieces_each_a_file_with_its_place_and_what_it_is_in_plain_words() {
    let list: Value = serde_json::from_str(&fs::read_to_string(in_folder(&repository(), LIST)).unwrap()).unwrap();
    let pieces = list["pieces"].as_array().unwrap();
    for (name, place, said) in THREE {
        let found: Vec<&Value> = pieces.iter().filter(|piece| piece["name"] == name).collect();
        assert_eq!(found, [&json!({ "name": name, "said": said, "place": place, "is": "file" })], "the list gives '{name}' once, as this");
        assert!(in_folder(&repository(), place).is_file(), "{place} is a file in the repository");
    }
    // The places are the ones the list already gives the steps that read the first and the last of them.
    assert_eq!((&list["plugin"]["marketplace_file"], &list["command_file"]["text"]), (&json!(THREE[0].1), &json!(THREE[2].1)));
}

// Pieces are data: the Gate's code holds none of the three names and none of the three places.
#[test]
fn the_install_programs_code_holds_no_name_and_no_place_of_any_of_the_three() {
    let source = include_str!("../src/install.rs").to_lowercase();
    for (name, place, _) in THREE {
        assert!(!source.contains(name), "the code holds the name '{name}'");
        assert!(!source.contains(place), "the code holds the place '{place}'");
    }
    for last in ["marketplace.json", "plugin.json", "cope.md"] {
        assert!(!source.contains(last), "the code holds '{last}'");
    }
}

// With all three there, a look finds them among the nine pieces, and nothing is missing.
#[test]
fn with_the_three_there_a_look_reports_each_found_among_the_nine_pieces() {
    let m = machine("pc-there");
    let ran = m.install_from(&m.cope, &["--look"]);
    assert_eq!(ran.code, Some(0), "{}", ran.stdout);
    for (name, place, _) in THREE {
        assert_eq!(piece(&ran.report, name), &json!({ "name": name, "state": "found", "path": in_folder(&m.cope, place) }), "{}", ran.stdout);
    }
    assert_eq!(ran.report["pieces"].as_array().unwrap().len(), 9, "{}", ran.stdout);
    assert_eq!(ran.report["missing"], json!([]), "{}", ran.stdout);
}

// "A test takes each of the three away in turn and asserts, for a look and for an install: the piece reported
// missing; the outcome and code; the made-up home and the made-up COPE folder byte for byte as before; the stand-in
// Claude's record holding its version call and nothing else."
#[test]
fn with_any_of_the_three_taken_away_a_look_reports_it_missing_and_an_install_writes_nothing_and_ends_with_3() {
    for (n, (name, place, said)) in THREE.into_iter().enumerate() {
        let m = machine(&format!("pc-taken-{n}"));
        fs::remove_file(in_folder(&m.cope, place)).unwrap();
        let (home, cope) = (listing(&m.home), listing(&m.cope));
        assert!(home.values().any(|bytes| bytes.as_deref() == Some(OF_THE_HOST.1)), "the made-up home holds a file before the run");
        let missing = json!({ "name": name, "state": "missing", "path": in_folder(&m.cope, place) });

        // A look: it reports the piece missing among the pieces, gives no outcome, and ends with 0.
        let look = m.install_from(&m.cope, &["--look"]);
        assert_eq!(look.code, Some(0), "{name}: {}", look.stdout);
        assert_eq!(look.report["run"], "look", "{name}");
        assert_eq!(piece(&look.report, name), &missing, "{name}: {}", look.stdout);
        assert_eq!(look.report["missing"], json!([name]), "{name}: {}", look.stdout);
        assert_eq!(look.report["pieces"].as_array().unwrap().iter().filter(|piece| piece["state"] == "found").count(), 8, "the other eight are found: {}", look.stdout);
        assert!(look.report.get("outcome").is_none(), "{name}: {}", look.stdout);
        assert!(listing(&m.home) == home, "{name}, a look: the made-up home is byte for byte as before");
        assert!(listing(&m.cope) == cope, "{name}, a look: the made-up COPE folder is byte for byte as before");
        assert_eq!(look.calls, the_version_call(), "{name}, a look: the stand-in for Claude Code was asked for its version and nothing else");

        // An install: nothing at all is written, and it ends 'not installed: something is missing', code 3.
        let ran = m.install_from(&m.cope, &[]);
        assert_eq!((ran.report["outcome"].as_str(), ran.code), (Some("not installed: something is missing"), Some(3)), "{name}: {}", ran.stdout);
        assert_eq!(ran.report["run"], "install", "{name}");
        assert_eq!(piece(&ran.report, name), &missing, "{name}: {}", ran.stdout);
        assert_eq!(ran.report["missing"], json!([name]), "{name}: {}", ran.stdout);
        assert!(listing(&m.home) == home, "{name}, an install: the made-up home is byte for byte as before");
        assert!(listing(&m.cope) == cope, "{name}, an install: the made-up COPE folder is byte for byte as before");
        assert_eq!(ran.calls, the_version_call(), "{name}, an install: the stand-in for Claude Code was asked for its version and nothing else");
        assert_eq!(m.calls("claude"), [the_version_call(), the_version_call()].concat(), "{name}: one version call in each run and nothing else");
        for file in ran.report["files"].as_array().unwrap() {
            assert_eq!(file["state"], "not written", "{name}: {}", ran.stdout);
        }
        assert_eq!(ran.report["plugin_entry"], "not written", "{name}: {}", ran.stdout);
        assert!(!ran.stdout.contains("\"written\""), "{name}: the report says of nothing that it was written: {}", ran.stdout);

        // Its 'why' and its 'next' name the piece by what it is in plain words, and not by its name in the list.
        let (why, next) = (ran.report["why"].as_str().unwrap(), ran.report["next"].as_str().unwrap());
        assert_eq!(why, format!("Missing: {said}. Nothing was written."), "{name}");
        assert!(next.starts_with("Nothing was written.") && next.contains(&format!("This folder lacks {said}, so it is not a whole COPE folder")), "{name}: {next}");
        assert!(!why.contains(name) && !next.contains(name), "{name}: {why} {next}");
    }
}
