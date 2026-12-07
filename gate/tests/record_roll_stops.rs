//! A stop during a roll leaves one unbroken chain (spec 08, R3, states (a) to (c)). Each state is laid out on
//! disk by hand and the record opened, then the Ledger's own roll is stopped at each step it reaches.

use cope_gate::ledger::{self, Ledger, RollStop};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const SIZE: u64 = 3_000;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-roll-stops-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

fn add_one(l: &mut Ledger, i: u64) -> std::io::Result<u64> {
    l.add("s", kinds::CALL, json!({ "tool": "read", "args": { "path": format!("src/file{i}.txt"), "pad": "x".repeat(200) } }))
}

/// A record whose only part has reached the part size and has not rolled. Returns its entry count.
fn full_first_part(d: &Path) -> u64 {
    let mut l = Ledger::open(d).unwrap();
    l.set_part_size(SIZE);
    let mut n = 0;
    while fs::metadata(d.join(ledger::FILE)).map(|m| m.len()).unwrap_or(0) < SIZE {
        n = add_one(&mut l, n).unwrap();
    }
    n
}

fn seals(d: &Path) -> Vec<Value> {
    ledger::read_parts(d).into_iter().filter(|e| e["kind"] == kinds::SEAL).collect()
}

/// What every state must come to once the next add has been made: one unbroken chain, every whole entry, exactly
/// one seal for the closed part, and the add numbered right. `before` is how many entries were whole and `sealed`
/// whether the seal was one of them.
fn open_and_add(d: &Path, before: u64, sealed: bool) {
    let mut l = Ledger::open(d).unwrap();
    l.set_part_size(SIZE);
    assert_eq!(l.number, before, "every whole entry is counted, and no more");
    assert_eq!(l.entries().len() as u64, before);
    let expect = if sealed { before + 1 } else { before + 2 };
    assert_eq!(add_one(&mut l, 99).unwrap(), expect, "the next add is numbered right");
    drop(l);
    assert_eq!(ledger::audit(d), Ok((expect, 2)), "the audit passes over both parts");
    let s = seals(d);
    assert_eq!(s.len(), 1, "exactly one seal for the closed part");
    assert_eq!(s[0]["body"]["part"], ledger::FILE);
    assert_eq!(s[0]["body"]["last_n"], before - u64::from(sealed));
    assert_eq!(ledger::read_parts(d).len() as u64, expect, "nothing is written twice");
    // And a further open and add carry on.
    let mut l = Ledger::open(d).unwrap();
    assert_eq!(add_one(&mut l, 100).unwrap(), expect + 1);
    drop(l);
    assert_eq!(ledger::audit(d), Ok((expect + 1, 2)));
}

/// The first line of the second part of a record that rolled whole: a seal as it is written, to cut.
fn a_seal_line() -> Vec<u8> {
    let d = dir("seal-line");
    full_first_part(&d);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    add_one(&mut l, 0).unwrap();
    drop(l);
    let all = fs::read(d.join("ledger.2.jsonl")).unwrap();
    let end = all.iter().position(|b| *b == b'\n').unwrap();
    all[..end].to_vec()
}

// shows: ledger:keeps-every-entry
#[test]
fn a_the_old_part_reached_the_size_and_the_new_file_was_not_made_so_the_roll_is_done_at_the_next_add() {
    let d = dir("a");
    let n = full_first_part(&d);
    assert_eq!(ledger::part_files(&d).len(), 1);
    open_and_add(&d, n, false);
}

#[test]
fn b_the_new_part_was_made_and_is_empty_so_the_seal_is_written_at_the_next_add() {
    let d = dir("b");
    let n = full_first_part(&d);
    fs::write(d.join("ledger.2.jsonl"), b"").unwrap();
    open_and_add(&d, n, false);
}

#[test]
fn c_the_seal_was_written_torn_so_it_is_dropped_and_written_again_whole() {
    let d = dir("c");
    let n = full_first_part(&d);
    let line = a_seal_line();
    // Cut inside a character too: the line ends in half of a two-byte one.
    let mut torn = line[..line.len() / 2].to_vec();
    torn.push(0xc3);
    fs::write(d.join("ledger.2.jsonl"), torn).unwrap();
    let l = Ledger::open(&d).unwrap();
    assert!(l.dropped, "the torn seal is dropped at the start");
    drop(l);
    open_and_add(&d, n, false);
}

#[test]
fn the_hook_does_nothing_unless_it_is_set() {
    let d = dir("unset");
    let n = full_first_part(&d);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    assert_eq!(add_one(&mut l, 1).unwrap(), n + 2);
    drop(l);
    assert_eq!(ledger::audit(&d), Ok((n + 2, 2)));
    assert_eq!(seals(&d).len(), 1);
}

/// Stop the Ledger's own roll at `step`, drop it as a stop would, and see what is on disk.
fn stopped_at(name: &str, step: RollStop) -> (PathBuf, u64) {
    let d = dir(name);
    let n = full_first_part(&d);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    l.stop_roll_at(Some(step));
    assert!(add_one(&mut l, 1).is_err(), "the roll stops where the hook says");
    drop(l);
    (d, n)
}

#[test]
fn a_stop_before_the_new_part_is_made_leaves_state_a() {
    let (d, n) = stopped_at("h-before", RollStop::BeforeNewPart);
    assert_eq!(ledger::part_files(&d).len(), 1, "no new file");
    open_and_add(&d, n, false);
}

#[test]
fn a_stop_after_the_new_part_is_made_leaves_state_b() {
    let (d, n) = stopped_at("h-made", RollStop::AfterNewPart);
    assert_eq!(fs::metadata(d.join("ledger.2.jsonl")).unwrap().len(), 0, "an empty new part");
    open_and_add(&d, n, false);
}

#[test]
fn a_stop_in_the_middle_of_writing_the_seal_leaves_state_c() {
    let (d, n) = stopped_at("h-torn", RollStop::TornSeal);
    let part = fs::read(d.join("ledger.2.jsonl")).unwrap();
    assert!(!part.is_empty() && !part.ends_with(b"\n"), "half a seal, no end of line");
    open_and_add(&d, n, false);
}

#[test]
fn a_stop_after_the_seal_before_the_entry_leaves_a_whole_seal_that_is_not_written_again() {
    let (d, n) = stopped_at("h-sealed", RollStop::AfterSeal);
    assert_eq!(seals(&d).len(), 1);
    open_and_add(&d, n + 1, true);
}

#[test]
fn a_roll_stopped_without_the_process_ending_is_done_again_by_the_same_ledger() {
    for (name, step) in [("r-before", RollStop::BeforeNewPart), ("r-made", RollStop::AfterNewPart), ("r-sealed", RollStop::AfterSeal)] {
        let d = dir(name);
        let n = full_first_part(&d);
        let mut l = Ledger::open(&d).unwrap();
        l.set_part_size(SIZE);
        l.stop_roll_at(Some(step));
        assert!(add_one(&mut l, 1).is_err());
        l.stop_roll_at(None);
        let expect = n + 2;
        assert_eq!(add_one(&mut l, 2).unwrap(), expect, "{name}");
        drop(l);
        assert_eq!(ledger::audit(&d), Ok((expect, 2)), "{name}");
        assert_eq!(seals(&d).len(), 1, "{name}");
    }
}
