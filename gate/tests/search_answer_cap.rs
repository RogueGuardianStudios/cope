//! S4. A search answer is at most the answer cap (40,000 characters to start), the closing line included. The old cap
//! of 500 results is gone. Results come by path, then by line. A cut answer ends with a closing line that says it was
//! cut, by which cap, "at least N more matches", and where to start again (a path and a line); asking again from there
//! skips nothing and repeats nothing.
//!
//! Through a stand-in Runner of the test PlayBook that may search, on a made-up tree of 2,000 matches, more than 500 of
//! them in one file.

mod common;
use common::world::*;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;

const CAP: usize = 40_000;
const WORD: &str = "needle";

/// One search call by a stand-in Runner; what the Gate recorded as the result, without the number of the call.
fn ask(w: &World, args: Value) -> Value {
    let (id, cause) = w.run("wanderer", None, None, json!([{ "call": "search", "args": args }, report(json!({ "outcome": "done", "answer": "x", "facts": [], "not_found": [] }))]));
    assert_eq!(cause, "the report was accepted");
    let entries = w.entries();
    let call = entries.iter().find(|e| e["session"] == id && e["kind"] == kinds::CALL).unwrap();
    let came = entries.iter().find(|e| e["session"] == id && (e["kind"] == kinds::RESULT || e["kind"] == kinds::REFUSAL) && e["body"]["of"] == call["n"]).unwrap();
    assert_eq!(came["kind"], kinds::RESULT, "{came}");
    let mut body = came["body"].clone();
    body.as_object_mut().unwrap().remove("of");
    body
}

/// A tree of 2,000 matches under data/: 19 files of 68, 69 or 71, and one, f05.txt, of 700.
fn tree(name: &str) -> (World, Vec<(String, usize)>) {
    let w = world_with(name, json!({}));
    let mut all = Vec::new();
    fs::create_dir_all(w.project.join("data")).unwrap();
    for f in 1..=20 {
        let file = format!("f{f:02}.txt");
        let count = if f == 5 { 700 } else if f <= 14 { 68 } else if f < 20 { 69 } else { 71 };
        let mut text = String::new();
        for k in 1..=count {
            // Lines between the matches that do not match, so that the lines asked for are not every line.
            text += &format!("plain line {k}\nmatch of {WORD} number {k} in {file} with some padding to fill the line out\n");
            all.push((format!("data/{file}"), 2 * k));
        }
        fs::write(w.project.join("data").join(&file), text).unwrap();
    }
    assert_eq!(all.len(), 2_000);
    (w, all)
}

#[test]
fn asking_again_from_each_closing_line_gives_every_match_once_in_path_order_and_no_answer_is_over_the_cap() {
    let (w, all) = tree("answer-cap");
    let mut got: Vec<(String, usize)> = Vec::new();
    let mut args = json!({ "query": WORD, "kind": "content", "path": "data" });
    let mut asks = 0;
    loop {
        asks += 1;
        assert!(asks < 50, "the asking does not end");
        let answer = ask(&w, args.clone());
        assert!(answer.to_string().chars().count() <= CAP, "an answer of {} characters", answer.to_string().chars().count());
        for r in answer["results"].as_array().unwrap() {
            got.push((r["path"].as_str().unwrap().to_string(), r["line"].as_u64().unwrap() as usize));
        }
        let Some(closing) = answer.get("closing") else { break };
        let (path, line) = (answer["start_from"]["path"].as_str().unwrap(), answer["start_from"]["line"].as_u64().unwrap());
        // The closing line says that it was cut, by which cap, how many at least, and where to start again.
        let words = closing.as_str().unwrap();
        assert!(words.contains("cut") && words.contains("answer cap") && words.contains("40000"), "{words}");
        assert!(words.contains(&format!("at least {} more", answer["at_least_more"])), "{words}");
        assert!(words.contains(path) && words.contains(&format!("line {line}")), "{words}");
        // 'At least' is never more than what is truly left.
        let left = all.len() - got.len();
        let at_least = answer["at_least_more"].as_u64().unwrap() as usize;
        assert!(at_least >= 1 && at_least <= left, "at least {at_least} more, with {left} left");
        // The next ask starts where the closing line says, and the first match it gives is that one.
        args = json!({ "query": WORD, "kind": "content", "path": "data", "start_path": path, "start_line": line });
    }
    assert!(asks > 5, "2,000 matches should take more than five answers, took {asks}");
    assert_eq!(got, all, "the matches joined together are the whole list in path order, each once");
}

#[test]
fn an_answer_that_holds_everything_has_no_closing_line() {
    let w = world_with("answer-cap-whole", json!({}));
    fs::create_dir_all(w.project.join("data")).unwrap();
    fs::write(w.project.join("data").join("a.txt"), format!("one {WORD}\ntwo {WORD}\n")).unwrap();
    let answer = ask(&w, json!({ "query": WORD, "kind": "content", "path": "data" }));
    assert_eq!(answer["results"].as_array().unwrap().len(), 2);
    assert!(answer.get("closing").is_none() && answer.get("start_from").is_none(), "{answer}");
}

#[test]
fn a_name_search_is_cut_and_taken_up_the_same_way() {
    let w = world_with("answer-cap-names", json!({ "answer_cap_chars": 3000 }));
    fs::create_dir_all(w.project.join("data")).unwrap();
    let mut all = Vec::new();
    for k in 1..=300 {
        let name = format!("needle-{k:03}.txt");
        fs::write(w.project.join("data").join(&name), "x").unwrap();
        all.push(format!("data/{name}"));
    }
    let mut got: Vec<String> = Vec::new();
    let mut args = json!({ "query": WORD, "kind": "name", "path": "data" });
    for _ in 0..50 {
        let answer = ask(&w, args.clone());
        assert!(answer.to_string().chars().count() <= 3000);
        got.extend(answer["results"].as_array().unwrap().iter().map(|r| r["path"].as_str().unwrap().to_string()));
        let Some(_) = answer.get("closing") else { break };
        args = json!({ "query": WORD, "kind": "name", "path": "data", "start_path": answer["start_from"]["path"] });
    }
    assert_eq!(got, all);
}
