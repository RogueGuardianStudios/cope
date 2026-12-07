//! The small fields readers filter on, held in the index view of each entry (spec 08, R5).

use cope_gate::ledger::{self, Ledger};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-record-index-fields-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

/// Every kind in names::kinds, read from the source of the module, so a kind added later is covered too.
fn all_kinds() -> Vec<String> {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/names.rs")).unwrap();
    let from = text.find("pub mod kinds {").unwrap();
    let block = &text[from..];
    let block = &block[..block.find("\n}\n").unwrap()];
    block
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub const "))
        .filter_map(|l| l.split_once(": &str = \"").and_then(|(_, v)| v.strip_suffix("\";")).map(String::from))
        .collect()
}

/// What each kind that has fields is given, and what its index view holds of it. The values are written out here.
fn with_fields() -> Vec<(&'static str, &'static str, Value, Value)> {
    vec![
        (kinds::CALL, "s1", json!({ "tool": "read", "args": { "path": "src/a.txt" } }), json!({ "tool": "read" })),
        (
            kinds::CALL,
            "s2",
            json!({ "tool": "run", "args": { "program": "git", "args": ["status", "-s"] } }),
            json!({ "tool": "run", "args": { "program": "git", "args": ["status", "-s"] } }),
        ),
        // A result that names its call.
        (
            kinds::RESULT,
            "s3",
            json!({ "of": 1, "exit_code": 2, "failed": "it did not run", "output": "output/9-abc.txt", "hash": "h", "lines": 4, "ending": "could not start" }),
            json!({ "of": 1, "exit_code": 2, "failed": "it did not run", "has_output": true, "ending": "could not start" }),
        ),
        // Results and a refusal that name no call: paired by order, as all_calls pairs them.
        (kinds::RESULT, "s1", json!({ "content": "text" }), json!({ "of": 1, "has_output": false })),
        (kinds::REFUSAL, "s2", json!({ "rule": "r", "why": "w" }), json!({ "of": 2 })),
        (kinds::REFUSAL, "s3", json!({ "rule": "r", "why": "w", "of": 1 }), json!({ "of": 1 })),
        (kinds::HANDLED, "orc", json!({ "event": 7, "by": "wait_for" }), json!({ "event": 7 })),
        (kinds::PLAN_PROPOSED, "tracker", json!({ "plan": 12, "from": "slicer-3", "spec": "s", "tickets": [1, 2] }), json!({ "plan": 12, "from": "slicer-3" })),
        (
            kinds::TASK,
            "b1",
            json!({ "role": { "name": "builder", "x": 1 }, "root": "w/sp-1", "write_set": ["w/sp-1"], "read_set": ["a"], "program_tools": ["WebSearch"], "research_limit": true,
                    "taken_up_at_stop": "b0", "screens": ["r1", "r2"], "task": "words", "tools": ["read"] }),
            json!({ "role": { "name": "builder" }, "root": "w/sp-1", "writes": true, "program_tools": ["WebSearch"], "research_limit": true, "taken_up_at_stop": "b0", "screens": ["r1", "r2"] }),
        ),
        (
            kinds::TASK,
            "b2",
            json!({ "role": { "name": "mapper" }, "root": "w/m", "write_set": [], "program_tools": [], "research_limit": false, "screens": [], "task": "words" }),
            json!({ "role": { "name": "mapper" }, "root": "w/m", "writes": false, "program_tools": [], "research_limit": false, "screens": [] }),
        ),
        (kinds::END, "b1", json!({ "cause": "the report was accepted", "tokens": { "turns": 3 }, "ending": "dropped" }), json!({ "cause": "the report was accepted", "ending": "dropped" })),
        (kinds::LANDING_FINISHED, "landing", json!({ "ticket": "t-1", "landed": true, "commit": "abc", "files": ["a"] }), json!({ "ticket": "t-1", "landed": true, "commit": "abc" })),
        (kinds::EVENT_FOR_THE_ORC, "b1", json!({ "why": "a Runner has ended", "more": { "role": "builder" } }), json!({ "why": "a Runner has ended", "more": { "role": "builder" } })),
        (
            kinds::MAP_BROUGHT_IN,
            "library",
            json!({ "original": "Glad", "folder": "x/y", "on": "2026-11-27", "commit": "c", "links_turned": [1] }),
            json!({ "original": "Glad", "folder": "x/y", "on": "2026-11-27" }),
        ),
        (
            kinds::TOKEN,
            "run-1",
            json!({ "pattern": "p", "pattern_hash": "h", "ticket": "t", "from": null, "sessions": ["a"], "rounds_left": { "x": 1 }, "move": 2, "after": ["s"], "outcomes": { "s": "done" }, "then": "n", "why": "w", "added": 5, "details": { "s": { "big": "x" } } }),
            json!({ "pattern": "p", "pattern_hash": "h", "ticket": "t", "from": null, "sessions": ["a"], "rounds_left": { "x": 1 }, "move": 2, "after": ["s"], "outcomes": { "s": "done" }, "then": "n", "why": "w", "added": 5 }),
        ),
    ]
}

fn made(d: &std::path::Path) -> (Ledger, BTreeMap<u64, (String, Value)>) {
    let mut l = Ledger::open(d).unwrap();
    // Which entry was added, and what its view should hold.
    let mut want = BTreeMap::new();
    let fielded: Vec<&str> = with_fields().iter().map(|f| f.0).collect();
    for (kind, session, body, view) in with_fields() {
        let n = l.add(session, kind, body).unwrap();
        want.insert(n, (kind.to_string(), view));
    }
    // Every other kind in names::kinds, and the research module's own, holds no field in the index.
    let mut others = all_kinds();
    others.push(cope_gate::research::WENT_ON.to_string());
    for kind in others.iter().filter(|k| !fielded.contains(&k.as_str())) {
        let n = l.add("x", kind, json!({ "why": "not kept", "event": 1, "tool": "t", "cause": "c", "details": "d", "of": 1 })).unwrap();
        want.insert(n, (kind.clone(), json!({})));
    }
    (l, want)
}

// shows: ledger:keeps-every-entry
#[test]
fn every_kind_in_names_is_in_the_made_record() {
    let kinds_found = all_kinds();
    assert!(kinds_found.len() > 50, "{kinds_found:?}");
    for k in [kinds::CALL, kinds::TOKEN, kinds::SEAL, kinds::HANDLED, kinds::MAP_BROUGHT_IN] {
        assert!(kinds_found.iter().any(|f| f == k), "{k}");
    }
}

// shows: ledger:keeps-every-entry
#[test]
fn each_index_view_holds_the_entrys_number_time_session_kind_and_the_fields_readers_filter_on_and_no_other() {
    let d = dir("views");
    let (l, want) = made(&d);
    let entries = l.entries();
    assert_eq!(entries.len(), want.len());
    for (n, (kind, view)) in &want {
        let e = entries.iter().find(|e| e["n"] == *n).unwrap();
        let got = l.index_view(*n).unwrap_or_else(|| panic!("no view of {n}"));
        assert_eq!(got["n"], e["n"], "{kind}");
        assert_eq!(got["when"], e["when"], "{kind}");
        assert_eq!(got["session"], e["session"], "{kind}");
        assert_eq!(got["kind"], e["kind"], "{kind}");
        assert_eq!(got["body"], *view, "the view of a {kind} (entry {n})");
        assert_eq!(got.as_object().unwrap().len(), 5, "{kind}: n, when, session, kind, body and nothing else");
    }
    assert!(l.index_view(want.len() as u64 + 99).is_none());
}

// shows: ledger:keeps-every-entry
#[test]
fn a_field_a_view_holds_is_the_entrys_own_at_the_same_key_path() {
    let d = dir("paths");
    let (l, _) = made(&d);
    let entries = l.entries();
    let derived = ["writes", "has_output", "of"];
    fn leaves(v: &Value, path: &mut Vec<String>, out: &mut Vec<(Vec<String>, Value)>) {
        match v.as_object() {
            Some(o) if !o.is_empty() => o.iter().for_each(|(k, x)| {
                path.push(k.clone());
                leaves(x, path, out);
                path.pop();
            }),
            _ => out.push((path.clone(), v.clone())),
        }
    }
    for e in &entries {
        let view = l.index_view(e["n"].as_u64().unwrap()).unwrap();
        let mut found = Vec::new();
        leaves(&view["body"], &mut Vec::new(), &mut found);
        for (path, value) in found {
            if path.is_empty() {
                continue;
            }
            if derived.contains(&path[0].as_str()) && path.len() == 1 && !(path[0] == "of" && e["body"]["of"].is_u64()) {
                continue;
            }
            let mut at = &e["body"];
            for k in &path {
                at = &at[k.as_str()];
            }
            assert_eq!(*at, value, "{} {:?}", e["kind"], path);
        }
    }
}

// shows: ledger:keeps-every-entry
#[test]
fn results_and_refusals_that_name_no_call_are_paired_by_order_as_all_calls_pairs_them() {
    let d = dir("pairs");
    let mut l = Ledger::open(&d).unwrap();
    let c1 = l.add("a", kinds::CALL, json!({ "tool": "read", "args": {} })).unwrap();
    let c2 = l.add("b", kinds::CALL, json!({ "tool": "read", "args": {} })).unwrap();
    let c3 = l.add("a", kinds::CALL, json!({ "tool": "run", "args": { "program": "p", "args": [] } })).unwrap();
    let r_b = l.add("b", kinds::RESULT, json!({ "content": "x" })).unwrap();
    let r_a3 = l.add("a", kinds::REFUSAL, json!({ "rule": "r" })).unwrap();
    let c4 = l.add("a", kinds::CALL, json!({ "tool": "read", "args": {} })).unwrap();
    let r_a4 = l.add("a", kinds::RESULT, json!({ "of": c4, "content": "y" })).unwrap();
    let r_stray = l.add("c", kinds::RESULT, json!({ "content": "no call at all" })).unwrap();
    let entries = l.entries();
    let carried = ledger::all_calls(&entries);
    // The pairing all_calls makes, from the calls' side.
    let of_in_all_calls = |call: u64| carried.iter().find(|c| c.n == call).unwrap();
    assert_eq!(of_in_all_calls(c2).ended_by, Some(r_b));
    assert_eq!(of_in_all_calls(c3).ended_by, Some(r_a3));
    assert_eq!(of_in_all_calls(c4).ended_by, Some(r_a4));
    assert_eq!(of_in_all_calls(c1).ended_by, None);
    for (result, call) in [(r_b, c2), (r_a3, c3), (r_a4, c4)] {
        assert_eq!(l.index_view(result).unwrap()["body"]["of"], call, "entry {result}");
    }
    // One that no call can be paired to holds no call number.
    assert!(l.index_view(r_stray).unwrap()["body"].get("of").is_none());
    // The views of a whole record, as one pass gives them, are the views one at a time give.
    let all = ledger::index_views(&entries);
    assert_eq!(all.len(), entries.len());
    for v in &all {
        assert_eq!(*v, l.index_view(v["n"].as_u64().unwrap()).unwrap());
    }
}

// shows: ledger:keeps-every-entry
#[test]
fn the_view_of_a_token_holds_every_field_of_its_body_but_details_and_not_details() {
    let d = dir("token");
    let mut l = Ledger::open(&d).unwrap();
    let body = json!({ "pattern": "p", "pattern_hash": "h", "ticket": null, "from": 4, "sessions": [], "rounds_left": {}, "then": "t", "why": "w", "engine_adds": { "k": 1 }, "details": { "s": 1 } });
    let n = l.add("run-1", kinds::TOKEN, body.clone()).unwrap();
    let got = l.index_view(n).unwrap()["body"].clone();
    let mut expect = body.as_object().unwrap().clone();
    expect.remove("details");
    assert_eq!(got, Value::Object(expect));
    assert!(got.get("details").is_none());
}
