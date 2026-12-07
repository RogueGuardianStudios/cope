//! S3. A matching line longer than the line cap (500 characters to start) comes back as that many characters that hold
//! the match, centred where the line allows. It says that it was cut ("cut": true) and how long the whole line is
//! ("length"). Shorter lines come back as they are, with neither key.
//!
//! Through a stand-in Runner of the test PlayBook that may search, on a made-up project.

mod common;
use common::world::*;
use cope_gate::names;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;

const WORD: &str = "needle";

fn calls(w: &World, steps: Vec<Value>) -> Vec<Value> {
    let n = steps.len();
    let mut all = steps;
    all.push(report(json!({ "outcome": "done", "answer": "x", "facts": [], "not_found": [] })));
    let (id, cause) = w.run("wanderer", None, None, json!(all));
    assert_eq!(cause, "the report was accepted");
    let entries = w.entries();
    let mut out: Vec<Value> = entries
        .iter()
        .filter(|e| e["session"] == id && e["kind"] == kinds::CALL)
        .map(|c| {
            let came = entries.iter().find(|e| e["session"] == id && (e["kind"] == kinds::RESULT || e["kind"] == kinds::REFUSAL) && e["body"]["of"] == c["n"]).unwrap();
            assert_eq!(came["kind"], kinds::RESULT, "{came}");
            came["body"].clone()
        })
        .collect();
    out.truncate(n);
    out
}

/// The one result of a content search for the word, in a project holding the given files.
fn found(name: &str, change: Value, files: &[(&str, String)]) -> Value {
    let w = world_with(name, change);
    fs::create_dir_all(w.project.join("data")).unwrap();
    for (f, text) in files {
        fs::write(w.project.join("data").join(f), text).unwrap();
    }
    let came = calls(&w, vec![json!({ "call": "search", "args": { "query": WORD, "kind": "content", "path": "data" } })]);
    let results = came[0]["results"].as_array().unwrap().clone();
    assert_eq!(results.len(), 1, "{came:?}");
    results[0].clone()
}

fn line_with_match_at(total: usize, at: usize) -> String {
    let mut s = "x".repeat(total);
    s.replace_range(at..at + WORD.len(), WORD);
    s
}

fn assert_cut(r: &Value, cap: usize, total: usize) {
    let text = r["text"].as_str().unwrap();
    assert_eq!(text.chars().count(), cap, "the cut is the cap");
    assert!(text.contains(WORD), "the cut holds the match");
    assert_eq!(r["cut"], json!(true));
    assert_eq!(r["length"], json!(total));
}

#[test]
fn a_long_line_with_the_match_near_its_end_is_cut_to_500_holding_the_match() {
    let line = line_with_match_at(30_000, 29_900);
    let r = found("cap-end", json!({}), &[("long.txt", format!("{line}\n"))]);
    assert_cut(&r, 500, 30_000);
    assert_eq!(r["line"], json!(1));
    assert_eq!(r["path"], json!("data/long.txt"));
}

#[test]
fn a_long_line_with_the_match_at_its_start_is_cut_to_500_holding_the_match() {
    let line = line_with_match_at(30_000, 0);
    let r = found("cap-start", json!({}), &[("long.txt", format!("{line}\n"))]);
    assert_cut(&r, 500, 30_000);
}

#[test]
fn the_match_is_centred_where_the_line_allows() {
    let line = line_with_match_at(30_000, 15_000);
    let r = found("cap-centre", json!({}), &[("long.txt", format!("{line}\n"))]);
    assert_cut(&r, 500, 30_000);
    let at = r["text"].as_str().unwrap().find(WORD).unwrap();
    // 500 characters, a match of 6: it sits at 247 of the cut.
    assert!((245..=250).contains(&at), "the match is at {at}");
}

#[test]
fn with_the_setting_at_100_the_cut_is_100_characters() {
    let line = line_with_match_at(30_000, 29_900);
    let r = found("cap-100", json!({ names::LINE_CAP: 100 }), &[("long.txt", format!("{line}\n"))]);
    assert_cut(&r, 100, 30_000);
}

#[test]
fn a_line_within_the_cap_comes_back_as_it_is_with_no_mark() {
    let line = line_with_match_at(500, 200);
    let r = found("cap-short", json!({}), &[("short.txt", format!("{line}\n"))]);
    assert_eq!(r["text"], json!(line));
    assert!(r.get("cut").is_none() && r.get("length").is_none(), "{r}");
}
