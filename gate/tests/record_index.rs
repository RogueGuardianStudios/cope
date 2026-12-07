//! An index beside the parts, caught up at every start (spec 08, R5, and R3 states (d) and (e)).

use cope_gate::ledger::{self, IndexEntry, IndexState, Ledger, RollStop};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const SIZE: u64 = 3_000;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-record-index-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

fn add_one(l: &mut Ledger, i: u64) -> std::io::Result<u64> {
    let kind = [kinds::CALL, kinds::RESULT, kinds::REFUSAL][(i % 3) as usize];
    l.add(&format!("s{}", i % 2), kind, json!({ "tool": "read", "args": { "path": format!("src/caf\u{e9}{i}.txt"), "pad": "x".repeat(200) } }))
}

/// A record of several parts, closed at SIZE, with entries of more than one kind and session. Its entry count.
fn made(d: &Path) -> u64 {
    let mut l = Ledger::open(d).unwrap();
    l.set_part_size(SIZE);
    let mut n = 0;
    for i in 0..45 {
        n = add_one(&mut l, i).unwrap();
    }
    assert!(ledger::part_files(d).len() >= 3, "several parts");
    n
}

/// What the index should hold, worked out here from the parts' bytes and not from the Ledger's code.
fn expected(d: &Path) -> Vec<IndexEntry> {
    let mut out = Vec::new();
    for (k, path) in ledger::part_files(d).iter().enumerate() {
        let all = fs::read(path).unwrap();
        let mut pos = 0u64;
        for line in all.split_inclusive(|b| *b == b'\n') {
            let v: Value = serde_json::from_slice(line).unwrap();
            let e = &v["e"];
            out.push(IndexEntry {
                n: e["n"].as_u64().unwrap(), when: e["when"].as_u64().unwrap(), session: e["session"].as_str().unwrap().to_string(),
                kind: e["kind"].as_str().unwrap().to_string(), part: k as u64 + 1, pos, len: line.len() as u64, link: v["chain"].as_str().unwrap().to_string(),
            });
            pos += line.len() as u64;
        }
    }
    out
}

fn index_lines(d: &Path) -> Vec<String> {
    fs::read_to_string(d.join(ledger::INDEX_FILE)).unwrap().split_inclusive('\n').map(String::from).collect()
}

fn state_of_open(d: &Path) -> IndexState {
    let l = Ledger::open(d).unwrap();
    l.index_state
}

// delivers: each index entry holds the entry's number, time, session and kind, and its part, position and length
#[test]
fn every_index_entry_holds_what_its_entry_says_and_points_at_its_line() {
    let d = dir("fields");
    let n = made(&d);
    let got = ledger::read_index(&d);
    assert_eq!(got.len() as u64, n);
    assert_eq!(got, expected(&d));
    assert!(got.iter().any(|e| e.kind == kinds::SEAL) && got.iter().any(|e| e.part > 2) && got.iter().any(|e| e.session == "s1"));
    // The line it points at is the entry's own.
    for e in &got {
        let all = fs::read(ledger::part_files(&d)[e.part as usize - 1].clone()).unwrap();
        let line = &all[e.pos as usize..(e.pos + e.len) as usize];
        let v: Value = serde_json::from_slice(line).unwrap();
        assert_eq!(v["e"]["n"], e.n);
    }
}

// delivers: files of its own in the Gate's folder, with no SQLite and no other new store; no short line for any entry
#[test]
fn the_index_is_one_plain_file_in_the_gates_folder_with_no_short_line() {
    let d = dir("plain");
    made(&d);
    let mut names: Vec<String> = fs::read_dir(&d).unwrap().flatten().map(|f| f.file_name().to_string_lossy().to_string()).collect();
    names.sort();
    assert!(names.contains(&ledger::INDEX_FILE.to_string()));
    assert!(names.iter().all(|n| n.starts_with("ledger.")), "{names:?}");
    assert!(!names.iter().any(|n| n.contains("sqlite") || n.ends_with(".db")));
    for line in index_lines(&d) {
        let v: Value = serde_json::from_str(&line).unwrap();
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort();
        assert_eq!(keys, ["kind", "len", "link", "n", "part", "pos", "session", "when"]);
        assert!(!line.contains("pad"), "no text of the entry is in the index");
    }
}

// delivers: the index records how far it reaches as the number and link of the last entry; brought up to date as each entry is added
#[test]
fn the_index_reaches_the_last_entry_after_each_add() {
    let d = dir("reach");
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    for i in 0..12 {
        let n = add_one(&mut l, i).unwrap();
        let idx = ledger::read_index(&d);
        let last = idx.last().unwrap();
        assert_eq!(last.n, n, "indexed before add returns");
        assert_eq!(last.link, expected(&d).last().unwrap().link);
        assert_eq!(idx.len() as u64, n);
    }
}

// delivers: the Gate can always rebuild the index from the parts; the record stays the only truth
#[test]
fn a_deleted_index_is_rebuilt_equal_to_the_one_it_replaced_and_the_parts_are_not_touched() {
    let d = dir("deleted");
    made(&d);
    let before = ledger::read_index(&d);
    let parts: Vec<Vec<u8>> = ledger::part_files(&d).iter().map(|p| fs::read(p).unwrap()).collect();
    fs::remove_file(d.join(ledger::INDEX_FILE)).unwrap();
    assert_eq!(state_of_open(&d), IndexState::Rebuilt);
    assert_eq!(ledger::read_index(&d), before);
    let after: Vec<Vec<u8>> = ledger::part_files(&d).iter().map(|p| fs::read(p).unwrap()).collect();
    assert_eq!(parts, after);
}

// delivers: an index that cannot be read is thrown away and rebuilt
#[test]
fn an_index_that_cannot_be_read_is_rebuilt() {
    for (name, junk) in [("garbage", b"not an index\nat all\n".to_vec()), ("gap", Vec::new())] {
        let d = dir(name);
        made(&d);
        let before = ledger::read_index(&d);
        if junk.is_empty() {
            // A line taken out of the middle: the numbers no longer run on.
            let mut lines = index_lines(&d);
            lines.remove(7);
            fs::write(d.join(ledger::INDEX_FILE), lines.concat()).unwrap();
        } else {
            fs::write(d.join(ledger::INDEX_FILE), junk).unwrap();
        }
        assert_eq!(state_of_open(&d), IndexState::Rebuilt, "{name}");
        assert_eq!(ledger::read_index(&d), before, "{name}");
    }
}

// delivers: at every open the Ledger compares how far the index reaches with the record and indexes again from there
#[test]
fn an_index_cut_short_is_caught_up() {
    for keep in [0usize, 1, 9, 30, 40] {
        let d = dir(&format!("short{keep}"));
        let total = made(&d);
        let before = ledger::read_index(&d);
        let lines = index_lines(&d);
        fs::write(d.join(ledger::INDEX_FILE), lines[..keep].concat()).unwrap();
        let st = state_of_open(&d);
        assert_eq!(ledger::read_index(&d), before, "keep {keep}");
        if keep == 0 {
            assert_eq!(st, IndexState::Rebuilt);
        } else {
            assert_eq!(st, IndexState::CaughtUp(total - keep as u64), "keep {keep}: only what was missing is indexed");
        }
    }
}

// delivers: a stop can leave the index behind but never wrong (a torn last line)
#[test]
fn an_index_cut_in_the_middle_of_a_line_is_caught_up_from_the_last_whole_entry() {
    let d = dir("midline");
    let total = made(&d);
    let before = ledger::read_index(&d);
    let lines = index_lines(&d);
    let mut cut = lines[..20].concat().into_bytes();
    cut.extend_from_slice(&lines[20].as_bytes()[..lines[20].len() / 2]);
    fs::write(d.join(ledger::INDEX_FILE), cut).unwrap();
    assert_eq!(state_of_open(&d), IndexState::CaughtUp(total - 20));
    assert_eq!(ledger::read_index(&d), before);
    assert_eq!(index_lines(&d).len() as u64, total, "the torn half line is gone from the file");
}

// delivers: an index that names a link the record does not hold is thrown away and rebuilt
#[test]
fn an_index_given_a_wrong_last_link_is_rebuilt() {
    for at in [usize::MAX, 20] {
        let d = dir(&format!("wrong{at}"));
        let total = made(&d) as usize;
        let at = if at == usize::MAX { total - 1 } else { at };
        let before = ledger::read_index(&d);
        let mut lines = index_lines(&d);
        lines.truncate(at + 1);
        let right = &before[at].link;
        lines[at] = lines[at].replace(right.as_str(), &"0".repeat(right.len()));
        fs::write(d.join(ledger::INDEX_FILE), lines.concat()).unwrap();
        assert_eq!(state_of_open(&d), IndexState::Rebuilt, "wrong link at {at}");
        assert_eq!(ledger::read_index(&d), before);
    }
}

// delivers: an index that reaches past what the record holds is not trusted
#[test]
fn an_index_that_reaches_past_the_record_is_rebuilt() {
    let d = dir("past");
    let total = made(&d) as usize;
    let before = ledger::read_index(&d);
    let mut lines = index_lines(&d);
    let mut extra: Value = serde_json::from_str(&lines[total - 1]).unwrap();
    extra["n"] = json!(total + 1);
    extra["pos"] = json!(extra["pos"].as_u64().unwrap() + extra["len"].as_u64().unwrap());
    lines.push(extra.to_string() + "\n");
    fs::write(d.join(ledger::INDEX_FILE), lines.concat()).unwrap();
    assert_eq!(state_of_open(&d), IndexState::Rebuilt);
    assert_eq!(ledger::read_index(&d), before);
}

// delivers: an index that is whole is left as it is, and the Ledger goes on adding to it
#[test]
fn a_whole_index_is_kept_and_added_to_after_an_open() {
    let d = dir("whole");
    made(&d);
    assert_eq!(state_of_open(&d), IndexState::Whole);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    let n = add_one(&mut l, 99).unwrap();
    drop(l);
    assert_eq!(ledger::read_index(&d).len() as u64, n);
    assert_eq!(ledger::read_index(&d), expected(&d));
}

/// What every state must come to: the same entry count, the audit passing, exactly one seal for the closed part,
/// the next add numbered right, and the index the same as one made again from the parts. `before` is how many
/// entries were whole, `sealed` whether the seal was one of them.
fn open_and_add(d: &Path, before: u64, sealed: bool, state: IndexState) {
    let mut l = Ledger::open(d).unwrap();
    l.set_part_size(SIZE);
    assert_eq!(l.index_state, state);
    assert_eq!(l.number, before, "every whole entry is counted, and no more");
    assert_eq!(ledger::read_index(d), expected(d), "the index is caught up at the open");
    let want = if sealed { before + 1 } else { before + 2 };
    assert_eq!(add_one(&mut l, 99).unwrap(), want, "the next add is numbered right");
    drop(l);
    assert_eq!(ledger::audit(d), Ok((want, 2)), "the audit passes");
    let seals: Vec<Value> = ledger::read_parts(d).into_iter().filter(|e| e["kind"] == kinds::SEAL).collect();
    assert_eq!(seals.len(), 1, "exactly one seal for the closed part");
    assert_eq!(ledger::read_parts(d).len() as u64, want, "nothing is written twice");
    assert_eq!(ledger::read_index(d), expected(d), "and the index follows the add");
}

/// A record whose first part is full, then rolled by an add stopped after the seal: whole seal, nothing after.
fn sealed_record(name: &str) -> (PathBuf, u64) {
    let d = dir(name);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    let mut i = 0;
    while fs::metadata(d.join(ledger::FILE)).map(|m| m.len()).unwrap_or(0) < SIZE {
        add_one(&mut l, i).unwrap();
        i += 1;
    }
    l.stop_roll_at(Some(RollStop::AfterSeal));
    assert!(add_one(&mut l, 50).is_err());
    let n = l.number;
    drop(l);
    assert_eq!(expected(&d).last().unwrap().kind, kinds::SEAL);
    (d, n)
}

// delivers: R3 (d), laid out by hand: a whole seal with the index not yet caught up
#[test]
fn d_a_whole_seal_with_the_index_not_yet_caught_up() {
    let (d, n) = sealed_record("d-hand");
    let lines = index_lines(&d);
    assert_eq!(lines.len() as u64, n);
    fs::write(d.join(ledger::INDEX_FILE), lines[..lines.len() - 1].concat()).unwrap();
    open_and_add(&d, n, true, IndexState::CaughtUp(1));
}

// delivers: R3 (e), laid out by hand: a stop partway through writing the index
#[test]
fn e_a_stop_partway_through_writing_the_index() {
    let (d, n) = sealed_record("e-hand");
    let lines = index_lines(&d);
    let last = lines.last().unwrap();
    let mut cut = lines[..lines.len() - 1].concat().into_bytes();
    cut.extend_from_slice(&last.as_bytes()[..last.len() / 2]);
    fs::write(d.join(ledger::INDEX_FILE), cut).unwrap();
    open_and_add(&d, n, true, IndexState::CaughtUp(1));
}

/// The record's own roll stopped at `step`, which is after the seal is whole in the part.
fn stopped_at(name: &str, step: RollStop) -> (PathBuf, u64) {
    let d = dir(name);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    let mut i = 0;
    while fs::metadata(d.join(ledger::FILE)).map(|m| m.len()).unwrap_or(0) < SIZE {
        add_one(&mut l, i).unwrap();
        i += 1;
    }
    l.stop_roll_at(Some(step));
    assert!(add_one(&mut l, 50).is_err(), "the roll stops where the hook says");
    let n = l.number;
    drop(l);
    (d, n)
}

#[test]
fn d_the_rolls_own_stop_before_the_seal_is_indexed() {
    let (d, n) = stopped_at("d-hook", RollStop::BeforeSealIndexed);
    assert_eq!(expected(&d).len() as u64, n, "the seal is in the part");
    assert_eq!(ledger::read_index(&d).len() as u64, n - 1, "and not in the index");
    open_and_add(&d, n, true, IndexState::CaughtUp(1));
}

#[test]
fn e_the_rolls_own_stop_partway_through_the_seals_index_line() {
    let (d, n) = stopped_at("e-hook", RollStop::TornSealIndexed);
    assert!(!fs::read(d.join(ledger::INDEX_FILE)).unwrap().ends_with(b"\n"), "half a line, no end of line");
    assert_eq!(ledger::read_index(&d).len() as u64, n - 1);
    open_and_add(&d, n, true, IndexState::CaughtUp(1));
}

#[test]
fn a_stop_in_the_index_does_not_let_the_same_ledger_write_a_gap() {
    // The stopped Ledger itself, kept and added to again: the index is not given a line that would leave a gap.
    let d2 = dir("gap-same");
    let mut l = Ledger::open(&d2).unwrap();
    l.set_part_size(SIZE);
    let mut i = 0;
    while fs::metadata(d2.join(ledger::FILE)).map(|m| m.len()).unwrap_or(0) < SIZE {
        add_one(&mut l, i).unwrap();
        i += 1;
    }
    l.stop_roll_at(Some(RollStop::BeforeSealIndexed));
    assert!(add_one(&mut l, 50).is_err());
    l.stop_roll_at(None);
    add_one(&mut l, 51).unwrap();
    drop(l);
    let idx = ledger::read_index(&d2);
    assert!(idx.iter().enumerate().all(|(k, e)| e.n == k as u64 + 1), "the numbers run on with no gap");
    open_and_add(&d2, expected(&d2).len() as u64, true, IndexState::CaughtUp(2));
}
