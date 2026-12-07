//! Reading the record through the index, with a count of the bytes read (spec 08, R6).
//!
//! The count of bytes read is the Gate's own, for its tests, and is shared by the whole process, so the tests here
//! take turns.

use cope_gate::ledger::{self, Ledger, Query};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-record-reads-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

/// A record of mixed kinds, sessions and sizes of text, and the Ledger that wrote it.
fn mixed(name: &str, count: u64) -> (PathBuf, Ledger) {
    let d = dir(name);
    let mut l = Ledger::open(&d).unwrap();
    for i in 1..=count {
        let session = format!("s{}", i % 3);
        match i % 4 {
            0 => l.add(&session, kinds::CALL, json!({ "tool": "read", "args": { "path": format!("a{i}.txt") } })).unwrap(),
            1 => l.add(&session, kinds::RESULT, json!({ "content": "x".repeat(50 * i as usize) })).unwrap(),
            2 => l.add(&session, kinds::REFUSAL, json!({ "rule": "r", "why": "w" })).unwrap(),
            _ => l.add(&session, kinds::HANDLED, json!({ "event": i })).unwrap(),
        };
    }
    (d, l)
}

fn size_of_line(d: &Path, n: u64) -> u64 {
    ledger::read_index(d).iter().find(|e| e.n == n).unwrap().len
}

// shows: ledger:keeps-every-entry
#[test]
fn reading_one_entry_by_number_counts_only_that_entrys_line() {
    let _t = turn();
    let (d, l) = mixed("one", 40);
    drop(l);
    let l = Ledger::open(&d).unwrap();
    for n in [1, 17, 40] {
        let line = size_of_line(&d, n);
        ledger::reset_read_count();
        let e = l.entry(n).expect("the entry is there");
        assert_eq!(e["n"], n);
        assert_eq!(ledger::bytes_read(), line, "entry {n}");
        assert_eq!(ledger::largest_read(), line);
    }
    // The entry read is the entry written.
    let all = ledger::read_parts(&d);
    assert_eq!(l.entry(17).unwrap(), all[16]);
    assert!(l.entry(41).is_none() && l.entry(0).is_none());
    // Several entries: only their lines.
    let want: Vec<u64> = all.iter().filter(|e| e["kind"] == kinds::HANDLED && e["session"] == "s0").map(|e| e["n"].as_u64().unwrap()).collect();
    let lines: u64 = want.iter().map(|n| size_of_line(&d, *n)).sum();
    ledger::reset_read_count();
    let some = l.select_entries(&Query::all().kind(kinds::HANDLED).session("s0"));
    assert_eq!(ledger::bytes_read(), lines);
    assert_eq!(some.iter().map(|e| e["n"].as_u64().unwrap()).collect::<Vec<_>>(), want);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn queries_for_index_views_count_no_bytes_and_agree_with_the_views_of_the_record() {
    let _t = turn();
    let (d, mut l) = mixed("views", 40);
    l.add("s1", kinds::TASK, json!({ "role": { "name": "builder" }, "root": "w/sp-1", "write_set": ["w/sp-1"] })).unwrap();
    l.add("s1", kinds::CALL, json!({ "tool": "run", "args": { "program": "git", "args": ["status"] } })).unwrap();
    l.add("s1", kinds::RESULT, json!({ "exit_code": 0, "output": "output/1-a.txt" })).unwrap();
    drop(l);
    let l = Ledger::open(&d).unwrap();
    ledger::reset_read_count();
    let by_kind = l.select_views(&Query::all().kind(kinds::CALL));
    let by_kinds = l.select_views(&Query::all().kinds(&[kinds::CALL, kinds::REFUSAL]));
    let by_session = l.select_views(&Query::all().session("s2"));
    let by_number = l.select_views(&Query::all().number(41));
    let newest = l.select_views(&Query::all().newest(5));
    let counted_kind = l.select_count(&Query::all().kind(kinds::RESULT));
    let counted_all = l.select_count(&Query::all());
    let one = l.index_view(43);
    assert_eq!(ledger::bytes_read(), 0, "no byte of any part or side file");
    assert_eq!(ledger::largest_read(), 0);

    let views = ledger::index_views(&l.entries());
    let pick = |f: &dyn Fn(&Value) -> bool| views.iter().filter(|v| f(v)).cloned().collect::<Vec<_>>();
    assert_eq!(by_kind, pick(&|v| v["kind"] == kinds::CALL));
    assert_eq!(by_kinds, pick(&|v| v["kind"] == kinds::CALL || v["kind"] == kinds::REFUSAL));
    assert_eq!(by_session, pick(&|v| v["session"] == "s2"));
    assert_eq!(by_number, pick(&|v| v["n"] == 41));
    assert_eq!(newest, views[views.len() - 5..].to_vec());
    assert_eq!(counted_kind, views.iter().filter(|v| v["kind"] == kinds::RESULT).count() as u64);
    assert_eq!(counted_all, views.len() as u64);
    assert_eq!(one, Some(views[42].clone()));
    assert_eq!(one.unwrap()["body"]["of"], 42, "the result is paired with its call");
    let _ = fs::remove_dir_all(&d);
}

/// A record of 1,000 entries of the same small fields, whose texts are `text` bytes long, and the size of its index.
fn index_size_with_texts(name: &str, text: usize) -> (u64, u64) {
    let d = dir(name);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(u64::MAX); // one part: a seal is an entry of its own, and the two records are to have the same entries
    let pad = "y".repeat(text);
    for i in 0..1_000u64 {
        match i % 3 {
            0 => l.add("s", kinds::CALL, json!({ "tool": "write", "args": { "path": "a.txt", "content": pad } })),
            1 => l.add("s", kinds::RESULT, json!({ "of": i, "exit_code": 0, "output": pad })),
            _ => l.add("s", kinds::EVENT_FOR_THE_ORC, json!({ "why": "w", "more": "m", "report": pad })),
        }
        .unwrap();
    }
    let size = l.index_size();
    let count = l.select_count(&Query::all());
    drop(l);
    let _ = fs::remove_dir_all(&d);
    (size, count)
}

#[test]
fn two_records_of_a_thousand_entries_give_indexes_of_the_same_size_whatever_the_texts() {
    let _t = turn();
    let (small, n1) = index_size_with_texts("small-texts", 100);
    let (large, n2) = index_size_with_texts("large-texts", 1_000_000);
    assert_eq!((n1, n2), (1_000, 1_000));
    assert!(small > 0);
    let apart = small.abs_diff(large);
    // The fields have the same lengths, and the numbers (the time, the position) are of one size each.
    assert!(apart * 100 <= small, "index of {small} bytes against {large}");
    assert!(large < 2_000_000, "the index is not the size of the texts");
}

/// The brief the page gave of an entry before the change, as `api::record` made it: the rules, copied here.
fn brief_of(e: &Value) -> String {
    let b = &e["body"];
    match e["kind"].as_str().unwrap_or("") {
        kinds::CALL => format!("{} {}", b["tool"].as_str().unwrap_or(""), b["args"].to_string().chars().take(140).collect::<String>()),
        kinds::REFUSAL => format!("{}: {}", b["rule"].as_str().unwrap_or(""), b["why"].as_str().unwrap_or("")),
        kinds::END => b["cause"].as_str().unwrap_or("").to_string(),
        kinds::EVENT_FOR_THE_ORC => b["why"].as_str().unwrap_or("").to_string(),
        _ => b.to_string().chars().take(160).collect(),
    }
}

fn four_hundred(name: &str) -> (PathBuf, Ledger) {
    let d = dir(name);
    let mut l = Ledger::open(&d).unwrap();
    for i in 1..=400u64 {
        let word = "ü".repeat((i % 7 * 40) as usize);
        match i % 5 {
            0 => l.add("s", kinds::CALL, json!({ "tool": "search", "args": { "text": word, "n": i } })),
            1 => l.add("s", kinds::REFUSAL, json!({ "rule": "7.4", "why": word })),
            2 => l.add("s", kinds::END, json!({ "cause": word })),
            3 => l.add("orc", kinds::EVENT_FOR_THE_ORC, json!({ "why": word, "more": "m" })),
            _ => l.add("s", kinds::RESULT, json!({ "content": word, "exit_code": 0 })),
        }
        .unwrap();
    }
    (d, l)
}

fn check_shorts(l: &Ledger, all: &[Value]) {
    let held = l.short_lines();
    assert_eq!(held.len(), 300);
    let newest: Vec<&Value> = all.iter().rev().take(300).collect();
    for (h, e) in held.iter().zip(newest) {
        assert_eq!(h.n, e["n"].as_u64().unwrap());
        assert_eq!(h.brief, brief_of(e), "entry {}", h.n);
    }
    assert_eq!(held[0].n, 400, "the newest first");
}

#[test]
fn after_four_hundred_adds_three_hundred_short_lines_are_held_each_the_brief_the_page_gave() {
    let _t = turn();
    let (d, l) = four_hundred("short");
    let all = ledger::read_parts(&d);
    assert_eq!(all.len(), 400);
    check_shorts(&l, &all);
    // Made again at the start, for the newest 300.
    drop(l);
    let l = Ledger::open(&d).unwrap();
    check_shorts(&l, &all);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn opening_rebuilding_and_auditing_a_record_of_several_mb_never_read_more_than_one_mb_in_one_go() {
    let _t = turn();
    let d = dir("stream");
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(2_000_000);
    for i in 0..3_000u64 {
        l.add("s", kinds::RESULT, json!({ "content": format!("{i} {}", "z".repeat(2_000)) })).unwrap();
    }
    drop(l);
    let parts = ledger::part_files(&d);
    let total: u64 = parts.iter().map(|p| fs::metadata(p).unwrap().len()).sum();
    assert!(total > 6_000_000 && parts.len() >= 3, "{total} bytes in {} parts", parts.len());

    ledger::reset_read_count();
    let l = Ledger::open(&d).unwrap();
    assert_eq!(l.number, 3_000 + (parts.len() as u64 - 1), "every entry and every seal is counted");
    assert!(ledger::bytes_read() >= total, "the open reads the parts");
    assert!(ledger::largest_read() <= 1_000_000, "open read {} in one go", ledger::largest_read());
    drop(l);

    fs::remove_file(d.join(ledger::INDEX_FILE)).unwrap();
    ledger::reset_read_count();
    let l = Ledger::open(&d).unwrap();
    assert_eq!(l.index_state, ledger::IndexState::Rebuilt);
    assert!(ledger::bytes_read() >= total);
    assert!(ledger::largest_read() <= 1_000_000, "rebuild read {} in one go", ledger::largest_read());
    drop(l);

    ledger::reset_read_count();
    assert!(ledger::audit(&d).is_ok());
    assert!(ledger::bytes_read() >= total);
    assert!(ledger::largest_read() <= 1_000_000, "audit read {} in one go", ledger::largest_read());
    let _ = fs::remove_dir_all(&d);
}
