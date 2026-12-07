//! S1. A content search never searches inside a binary file, a file or folder a .gitignore names, or a folder whose
//! name is on the build-folders setting, at any depth. A UTF-16 file that begins with a byte-order mark is read as
//! text; one without is skipped as binary (a rare edge case). A search by name still finds a binary file.
//!
//! Through a stand-in Runner of the test PlayBook that may search (the wanderer, which also reads a made-up
//! machine), on a made-up project and a made-up machine folder that is not in a git repository.

mod common;
use common::world::*;
use cope_gate::names;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const WORD: &str = "needle";
const BUILD: [&str; 6] = ["build", "target", "node_modules", ".git", ".cope", ".beads"];

fn utf16(text: &str, mark: bool) -> Vec<u8> {
    let mut out = if mark { vec![0xFF, 0xFE] } else { vec![] };
    for u in text.encode_utf16() {
        out.extend(u.to_le_bytes());
    }
    out
}

/// A made-up machine folder beside the project, with no git repository in it.
fn other(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("cope-search-skips-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("other/sub")).unwrap();
    fs::write(base.join("other/sub/.gitignore"), "skipped.txt\nskipdir/\n").unwrap();
    fs::write(base.join("other/sub/skipped.txt"), "needle in a file the nested ignore list names\n").unwrap();
    fs::create_dir_all(base.join("other/sub/skipdir")).unwrap();
    fs::write(base.join("other/sub/skipdir/in.txt"), "needle in a folder the nested ignore list names\n").unwrap();
    fs::write(base.join("other/sub/shown.txt"), "needle in a file nothing names\n").unwrap();
    fs::canonicalize(base).unwrap()
}

fn whole(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").to_string()
}

/// A world whose project holds every kind of file the spec lists.
fn made(name: &str, change: Value) -> (World, PathBuf) {
    let base = other(name);
    let w = world_on_machine(name, change, &[base.join("other")]);
    let p = &w.project;
    fs::create_dir_all(p.join("data")).unwrap();
    fs::write(p.join("data/early-zero.dat"), b"\0needle in a binary file\n").unwrap();
    let mut late = b"needle after a late zero\n".to_vec();
    late.extend(std::iter::repeat(b'x').take(9000));
    late.extend(b"\n\0\n");
    fs::write(p.join("data/late-zero.dat"), late).unwrap();
    fs::write(p.join("data/utf16-mark.txt"), utf16("needle in utf sixteen with a mark\n", true)).unwrap();
    fs::write(p.join("data/utf16-bare.txt"), utf16("needle in utf sixteen with no mark\n", false)).unwrap();
    fs::create_dir_all(p.join("data/nested")).unwrap();
    fs::write(p.join("data/nested/.gitignore"), "named.txt\nnamedir/\n").unwrap();
    fs::write(p.join("data/nested/named.txt"), "needle in a file the nested ignore list names\n").unwrap();
    fs::create_dir_all(p.join("data/nested/namedir")).unwrap();
    fs::write(p.join("data/nested/namedir/in.txt"), "needle in a folder the nested ignore list names\n").unwrap();
    for b in BUILD {
        for at in [b.to_string(), format!("src/deep/{b}")] {
            fs::create_dir_all(p.join(&at)).unwrap();
            fs::write(p.join(&at).join("m.txt"), format!("needle inside {at}\n")).unwrap();
        }
    }
    (w, base)
}

fn calls(w: &World, steps: Vec<Value>) -> Vec<(Value, bool)> {
    let n = steps.len();
    let mut all = steps;
    all.push(report(json!({ "outcome": "done", "answer": "x", "facts": [], "not_found": [] })));
    let (id, cause) = w.run("wanderer", None, None, json!(all));
    assert_eq!(cause, "the report was accepted");
    let entries = w.entries();
    let mut out: Vec<(Value, bool)> = entries
        .iter()
        .filter(|e| e["session"] == id && e["kind"] == kinds::CALL)
        .map(|c| {
            let came = entries.iter().find(|e| e["session"] == id && (e["kind"] == kinds::RESULT || e["kind"] == kinds::REFUSAL) && e["body"]["of"] == c["n"]).unwrap();
            (came["body"].clone(), came["kind"] == kinds::REFUSAL)
        })
        .collect();
    out.truncate(n);
    out
}

fn search(path: &str, query: &str, kind: &str) -> Value {
    let mut args = json!({ "query": query, "kind": kind });
    if !path.is_empty() {
        args["path"] = json!(path);
    }
    json!({ "call": "search", "args": args })
}

fn paths(r: &Value) -> Vec<String> {
    let mut v: Vec<String> = r["results"].as_array().unwrap_or_else(|| panic!("{r}")).iter().map(|h| h["path"].as_str().unwrap().replace('\\', "/")).collect();
    v.sort();
    v
}

#[test]
fn content_matches_come_only_from_the_late_zero_file_and_the_utf16_file_with_a_mark() {
    let (w, _b) = made("only", json!({}));
    let came = calls(&w, vec![search("src", WORD, "content"), search("data", WORD, "content"), search("", WORD, "content")]);
    assert!(came.iter().all(|c| !c.1), "{came:?}");
    // No match comes from a build folder at any depth, however deep, or from a binary file.
    assert_eq!(paths(&came[0].0), Vec::<String>::new());
    assert_eq!(paths(&came[1].0), ["data/late-zero.dat", "data/utf16-mark.txt"]);
    assert_eq!(paths(&came[2].0), ["data/late-zero.dat", "data/utf16-mark.txt"]);
    let text = came[1].0["results"].as_array().unwrap().iter().map(|h| h["text"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert!(text.contains(&"needle in utf sixteen with a mark".to_string()), "{text:?}");
}

#[test]
fn a_search_by_name_still_finds_the_binary_file() {
    let (w, _b) = made("byname", json!({}));
    let came = calls(&w, vec![search("", "early-zero", "name"), search("", "utf16-bare", "name")]);
    assert_eq!(paths(&came[0].0), ["data/early-zero.dat"]);
    assert_eq!(paths(&came[1].0), ["data/utf16-bare.txt"]);
}

#[test]
fn a_folder_named_as_the_place_to_search_is_searched_though_its_name_is_on_the_setting() {
    let (w, _b) = made("named", json!({}));
    let came = calls(&w, vec![search("build", WORD, "content")]);
    assert_eq!(paths(&came[0].0), ["build/m.txt"]);
}

#[test]
fn with_target_dropped_from_the_setting_its_match_is_found() {
    let kept: Vec<&str> = BUILD.iter().copied().filter(|b| *b != "target").collect();
    let (w, _b) = made("dropped", json!({ names::BUILD_FOLDERS: kept }));
    let came = calls(&w, vec![search("", WORD, "content")]);
    assert_eq!(paths(&came[0].0), ["data/late-zero.dat", "data/utf16-mark.txt", "src/deep/target/m.txt", "target/m.txt"]);
}

#[test]
fn text_only_in_a_place_the_guard_keeps_gives_the_same_answer_as_text_found_nowhere() {
    // `.cope` is dropped from the setting, so that only the Guard stands between the search and its file.
    let kept: Vec<&str> = BUILD.iter().copied().filter(|b| *b != ".cope").collect();
    let (w, _b) = made("kept", json!({ names::BUILD_FOLDERS: kept }));
    fs::write(w.project.join(".cope").join("m.txt"), "only-the-guard-keeps-this-zq\n").unwrap();
    let came = calls(&w, vec![search("", "only-the-guard-keeps-this-zq", "content"), search("", "text-found-nowhere-zq", "content")]);
    assert_eq!(came[0].0["results"], came[1].0["results"]);
    assert_eq!(came[0].0["results"], json!([]));
    assert!(!came[0].1 && !came[1].1);
}

#[test]
fn a_gitignore_is_applied_in_a_folder_that_is_not_in_a_git_repository() {
    let (w, b) = made("norepo", json!({}));
    let came = calls(&w, vec![search(&whole(&b.join("other")), WORD, "content")]);
    let got = paths(&came[0].0);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].to_lowercase().ends_with("/other/sub/shown.txt"), "{got:?}");
    // And in the project's nested folder, which is in a repository, the nested list is applied too.
    let came = calls(&w, vec![search("data/nested", WORD, "content")]);
    assert_eq!(paths(&came[0].0), Vec::<String>::new());
}
