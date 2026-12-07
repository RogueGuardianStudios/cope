//! S5. Each search call stops at the search time limit (2 minutes to start). Its answer gives what it found so far,
//! says that it stopped at the limit, and gives where it had got to as the place to start again (S4). The Gate stays
//! let go of while a search runs, so the page's state data can be read meanwhile.
//!
//! Through a stand-in Runner of the test PlayBook that may search, on made-up trees, with the limit at its smallest
//! value (one millisecond) where the tree is to run past it.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::time::{Duration, Instant};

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

/// 60 small files under data/, each with one match (far under the answer cap): under the answer cap, and more than one millisecond's work.
fn tree(name: &str, change: Value) -> (World, Vec<(String, usize)>) {
    let w = world_with(name, change);
    let mut all = Vec::new();
    for d in 0..4 {
        let dir = w.project.join("data").join(format!("d{d:02}"));
        fs::create_dir_all(&dir).unwrap();
        for f in 0..15 {
            let file = format!("f{f:03}.txt");
            fs::write(dir.join(&file), format!("{WORD} one\nplain\n")).unwrap();
            all.push((format!("data/d{d:02}/{file}"), 1));
        }
    }
    (w, all)
}

// shows: S5, "Each search call stops at the search time limit ... says that it stopped at the limit, and gives where it had got to"
#[test]
fn a_content_search_past_the_limit_comes_back_with_a_closing_line_and_is_taken_up_with_no_repeats() {
    let (w, all) = tree("time-limit-content", json!({ "search_time_limit_ms": 1 }));
    let mut got: Vec<(String, usize)> = Vec::new();
    let mut args = json!({ "query": WORD, "kind": "content", "path": "data" });
    let (mut asks, mut cut_asks) = (0, 0);
    loop {
        asks += 1;
        assert!(asks < 5_000, "the asking does not end");
        let answer = ask(&w, args.clone());
        // What was found so far is given; each ask goes forward.
        for r in answer["results"].as_array().unwrap() {
            got.push((r["path"].as_str().unwrap().to_string(), r["line"].as_u64().unwrap() as usize));
        }
        let Some(closing) = answer.get("closing") else { break };
        cut_asks += 1;
        // It says that it stopped at the search time limit, and where to start again.
        let words = closing.as_str().unwrap();
        let (path, line) = (answer["start_from"]["path"].as_str().unwrap(), answer["start_from"]["line"].as_u64().unwrap());
        assert!(words.contains("search time limit") && !words.contains("answer cap"), "{words}");
        assert!(words.contains(path) && words.contains(&format!("line {line}")), "{words}");
        assert!(answer["at_least_more"].is_number(), "{answer}");
        args = json!({ "query": WORD, "kind": "content", "path": "data", "start_path": path, "start_line": line });
    }
    assert!(cut_asks >= 2, "a tree that runs past one millisecond is cut, and more than once; cut {cut_asks} times");
    assert_eq!(got, all, "the matches joined together are the whole list in path order, each once");
}

// shows: S5, the same for a search by name
#[test]
fn a_name_search_past_the_limit_is_cut_and_taken_up_the_same_way() {
    let (w, _) = tree("time-limit-names", json!({ "search_time_limit_ms": 1 }));
    let mut got: Vec<String> = Vec::new();
    let mut args = json!({ "query": "f0", "kind": "name", "path": "data" });
    let mut cut_asks = 0;
    for _ in 0..5_000 {
        let answer = ask(&w, args.clone());
        got.extend(answer["results"].as_array().unwrap().iter().map(|r| r["path"].as_str().unwrap().to_string()));
        let Some(closing) = answer.get("closing") else { break };
        cut_asks += 1;
        assert!(closing.as_str().unwrap().contains("search time limit"), "{closing}");
        assert!(answer["start_from"].get("line").is_none(), "a name search has no line: {answer}");
        args = json!({ "query": "f0", "kind": "name", "path": "data", "start_path": answer["start_from"]["path"] });
    }
    let want: Vec<String> = (0..4).flat_map(|d| (0..15).map(move |f| format!("data/d{d:02}/f{f:03}.txt"))).collect();
    assert!(cut_asks >= 2, "cut {cut_asks} times");
    assert_eq!(got, want);
}

// shows: S5, "says that it stopped at the limit" only where it did
#[test]
fn a_search_that_ends_inside_the_limit_has_no_closing_line() {
    let (w, all) = tree("time-limit-whole", json!({}));
    let answer = ask(&w, json!({ "query": WORD, "kind": "content", "path": "data/d00" }));
    assert!(answer.get("closing").is_none() && answer.get("start_from").is_none(), "{answer}");
    assert_eq!(answer["results"].as_array().unwrap().len(), all.iter().filter(|(p, _)| p.starts_with("data/d00/")).count());
}

// shows: S5, "The Gate stays let go of while a search runs ... so that the page's state data can be read while that search runs"
#[test]
fn the_pages_state_can_be_read_while_a_search_is_running() {
    let w = world_with("time-limit-state", json!({}));
    fs::create_dir_all(w.project.join("big")).unwrap();
    // Twenty files of two megabytes of lines that do not match: work that takes a while to get through.
    let line = "a plain line of text that holds nothing that is asked for\n";
    let block = line.repeat(6_000_000 / line.len());
    for f in 0..20 {
        let mut file = fs::File::create(w.project.join("big").join(format!("b{f:02}.txt"))).unwrap();
        file.write_all(block.as_bytes()).unwrap();
    }
    let id = w.start("wanderer", None, None, json!([{ "call": "search", "args": { "query": WORD, "kind": "content", "path": "big" } }, report(json!({ "outcome": "done", "answer": "x", "facts": [], "not_found": [] }))]));
    let sought = |w: &World| {
        let entries = w.entries();
        let call = entries.iter().find(|e| e["session"] == id && e["kind"] == kinds::CALL).map(|e| e["n"].clone());
        let came = call.as_ref().map(|n| entries.iter().any(|e| e["session"] == id && e["kind"] == kinds::RESULT && &e["body"]["of"] == n));
        (call.is_some(), came.unwrap_or(false))
    };
    let end = Instant::now() + Duration::from_secs(30);
    while !sought(&w).0 {
        assert!(Instant::now() < end, "the search was never called");
        std::thread::sleep(Duration::from_millis(1));
    }
    // The call is logged and its result is not: the search is running. The page's read is answered now.
    let before = sought(&w);
    let began = Instant::now();
    let (code, body) = get(&w, "/api/state");
    let took = began.elapsed();
    let after = sought(&w);
    assert_eq!(before, (true, false), "the search ended before the page could ask: make the tree bigger");
    assert_eq!(code, 200, "{body}");
    assert!(serde_json::from_str::<Value>(&body).is_ok());
    assert!(!after.1, "the search was still running when the page's read was answered (took {took:?})");
    assert_eq!(w.ended(&id), "the report was accepted");
}

/// GET `route` on the Gate's listener, as a browser asks: the status and what came back.
fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

// shows: S5, "gives where it had got to as the place to start again": inside one file too
#[test]
fn a_search_of_one_very_long_file_stops_inside_it_at_the_limit_and_goes_on_from_that_line() {
    let w = world_with("time-limit-one-file", json!({ "search_time_limit_ms": 1 }));
    fs::create_dir_all(w.project.join("data")).unwrap();
    let mut text = String::new();
    let mut all = Vec::new();
    for k in 1..=12_000usize {
        if k % 300 == 0 {
            text += &format!("a {WORD} here
");
            all.push(("data/long.txt".to_string(), k));
        } else {
            text += "nothing asked for
";
        }
    }
    fs::write(w.project.join("data").join("long.txt"), text).unwrap();
    let mut got = Vec::new();
    let mut args = json!({ "query": WORD, "kind": "content", "path": "data" });
    let mut cut_asks = 0;
    for _ in 0..5_000 {
        let answer = ask(&w, args.clone());
        got.extend(answer["results"].as_array().unwrap().iter().map(|r| (r["path"].as_str().unwrap().to_string(), r["line"].as_u64().unwrap() as usize)));
        let Some(closing) = answer.get("closing") else { break };
        cut_asks += 1;
        assert!(closing.as_str().unwrap().contains("search time limit"), "{closing}");
        assert_eq!(answer["start_from"]["path"], "data/long.txt");
        args = json!({ "query": WORD, "kind": "content", "path": "data", "start_path": "data/long.txt", "start_line": answer["start_from"]["line"] });
    }
    assert!(cut_asks >= 2, "a file of twelve thousand lines is cut inside it; cut {cut_asks} times");
    assert_eq!(got, all);
}
