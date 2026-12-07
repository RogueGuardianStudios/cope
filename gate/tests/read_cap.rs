//! S6. A read answer is at most the answer cap (40,000 characters to start), counted as the text of the reply the
//! Runner gets, closing line included, and made of whole lines. A cut answer ends with a line giving how many lines
//! are left and 'start from line N'. The read tool takes a start line and begins there. Under the cap, read gives
//! exactly what it gives today. A single line over the cap is cut inside that line (a rare edge case).
//!
//! Through a stand-in Runner of the test PlayBook that may read, on made-up files.

mod common;
use common::world::*;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;

const CAP: usize = 40_000;

/// One read call by a stand-in Runner; what the Gate recorded as the result, without the number of the call.
fn ask(w: &World, args: Value) -> Value {
    let (id, cause) = w.run("wanderer", None, None, json!([{ "call": "read", "args": args }, report(json!({ "outcome": "done", "answer": "x", "facts": [], "not_found": [] }))]));
    assert_eq!(cause, "the report was accepted");
    let entries = w.entries();
    let call = entries.iter().find(|e| e["session"] == id && e["kind"] == kinds::CALL).unwrap();
    let came = entries.iter().find(|e| e["session"] == id && (e["kind"] == kinds::RESULT || e["kind"] == kinds::REFUSAL) && e["body"]["of"] == call["n"]).unwrap();
    assert_eq!(came["kind"], kinds::RESULT, "{came}");
    let mut body = came["body"].clone();
    body.as_object_mut().unwrap().remove("of");
    body
}

#[test]
fn a_file_of_short_lines_read_from_the_start_and_from_each_line_given_joins_into_the_whole_file_once() {
    let w = world_with("read-cap", json!({}));
    let mut text = String::new();
    let mut k = 0;
    while text.chars().count() < 100_000 {
        k += 1;
        text += &format!("line {k} with some padding to fill it out a little\n");
    }
    fs::create_dir_all(w.project.join("data")).unwrap();
    fs::write(w.project.join("data").join("big.txt"), &text).unwrap();
    let mut got = String::new();
    let mut args = json!({ "path": "data/big.txt" });
    let mut asks = 0;
    loop {
        asks += 1;
        assert!(asks < 20, "the asking does not end");
        let answer = ask(&w, args.clone());
        assert!(answer.to_string().chars().count() <= CAP, "an answer of {} characters", answer.to_string().chars().count());
        let content = answer["content"].as_str().unwrap();
        assert!(content.is_empty() || content.ends_with('\n'), "an answer of whole lines");
        got += content;
        let Some(closing) = answer.get("closing") else { break };
        let words = closing.as_str().unwrap();
        let next = answer["start_from_line"].as_u64().unwrap();
        let left = answer["lines_left"].as_u64().unwrap() as usize;
        assert!(words.contains("answer cap") && words.contains("40000"), "{words}");
        assert!(words.contains(&format!("{left} more lines")) && words.contains(&format!("start from line {next}")), "{words}");
        // What is truly left after what has come.
        assert_eq!(left, k - (next as usize - 1), "lines left");
        args = json!({ "path": "data/big.txt", "start_line": next });
    }
    assert!(asks >= 3, "100,000 characters should take three answers, took {asks}");
    assert_eq!(got, text, "the answers joined are the whole file, each line once");
}

#[test]
fn a_ten_line_file_comes_back_exactly_as_it_always_did() {
    let w = world_with("read-cap-small", json!({}));
    let text: String = (1..=10).map(|k| format!("line {k}\n")).collect();
    fs::write(w.project.join("src").join("ten.txt"), &text).unwrap();
    assert_eq!(ask(&w, json!({ "path": "src/ten.txt" })), json!({ "content": text }));
}

#[test]
fn a_start_line_begins_there_and_an_answer_under_the_cap_from_there_has_no_closing_line() {
    let w = world_with("read-cap-start", json!({}));
    let text: String = (1..=10).map(|k| format!("line {k}\n")).collect();
    fs::write(w.project.join("src").join("ten.txt"), &text).unwrap();
    let answer = ask(&w, json!({ "path": "src/ten.txt", "start_line": 8 }));
    assert_eq!(answer, json!({ "content": "line 8\nline 9\nline 10\n" }));
}

#[test]
fn a_file_of_one_line_over_the_cap_comes_back_cut_at_the_cap_with_the_closing_line() {
    let w = world_with("read-cap-long", json!({}));
    fs::write(w.project.join("src").join("long.txt"), "x".repeat(60_000)).unwrap();
    let answer = ask(&w, json!({ "path": "src/long.txt" }));
    let size = answer.to_string().chars().count();
    assert!(size <= CAP && size > CAP - 1_000, "an answer of {size} characters");
    let content = answer["content"].as_str().unwrap();
    assert!(!content.is_empty() && content.len() < 60_000 && content.chars().all(|c| c == 'x'));
    let words = answer["closing"].as_str().unwrap();
    assert!(words.contains("answer cap") && words.contains("40000"), "{words}");
}
