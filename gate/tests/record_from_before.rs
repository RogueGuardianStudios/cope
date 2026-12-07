//! A record written by an older Gate becomes the first closed part (spec 08, R9). The older record is laid out
//! by hand as the older Gate wrote it: no seal, no marker, no index, large texts inside the entries, results that
//! name no call, and a last line torn.

mod common;
use common::*;
use cope_gate::ledger::{self, Fault, Ledger};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-record-from-before-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn sha(bytes: &[u8]) -> String {
    cope_gate::secret::hex(&Sha256::digest(bytes))
}

fn big() -> String {
    "a large text of the older record. ".repeat(30_000)
}

/// The older record: seven whole entries and half of an eighth. Returns the whole bytes and the last link.
fn older_record(d: &Path) -> (Vec<u8>, String) {
    let entries = [
        ("s", "call", json!({ "tool": "read", "args": { "path": "a.txt" } })),
        ("t", "call", json!({ "tool": "run", "args": { "program": "git", "args": ["status"] } })),
        ("s", "result", json!({ "exit_code": 0 })),
        ("t", "result", json!({ "exit_code": 1, "failed": true })),
        ("s", "call", json!({ "tool": "write", "args": { "path": "b.txt" } })),
        ("s", "refusal", json!({ "rule": "7.4" })),
        ("s", "note", json!({ "big": big(), "short": "x" })),
    ];
    let (mut chain, mut out) = (String::new(), Vec::new());
    for (i, (session, kind, body)) in entries.iter().enumerate() {
        let e = json!({ "n": i + 1, "when": 1_700_000_000 + i, "session": session, "kind": kind, "body": body }).to_string();
        chain = sha(format!("{chain}{e}").as_bytes());
        out.extend(format!("{{\"chain\":\"{chain}\",\"e\":{e}}}\n").as_bytes());
    }
    let whole = out.clone();
    out.extend(br#"{"chain":"abc","e":{"body":{"tool":"re"#);
    fs::write(d.join(ledger::FILE), &out).unwrap();
    (whole, chain)
}

fn files(d: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<_> = fs::read_dir(d).unwrap().filter_map(|f| f.ok()).filter(|f| f.path().is_file() && f.file_name() != "lock").map(|f| (f.file_name().to_string_lossy().to_string(), fs::read(f.path()).unwrap())).collect();
    v.sort();
    v
}

fn pairs(entries: &[Value]) -> Vec<(u64, bool, Option<u64>)> {
    ledger::all_calls(entries).into_iter().map(|c| (c.n, c.refused, c.ended_by)).collect()
}

#[test]
fn an_older_record_is_kept_byte_for_byte_as_the_first_closed_part_and_the_new_part_opens_with_its_seal() {
    let d = dir("first");
    let (whole, last_link) = older_record(&d);
    let before = ledger::read_all(&d.join(ledger::FILE));
    assert_eq!(before.len(), 7);
    let l = Ledger::open(&d).unwrap();
    assert!(l.dropped, "the torn line is dropped as it is today (12.8)");
    drop(l);
    // The first closed part: its bytes are the old ones, apart from the torn line; the 1 MB text is still inside.
    assert_eq!(fs::read(d.join(ledger::FILE)).unwrap(), whole);
    assert!(whole.len() > 1_000_000);
    assert!(!d.join("texts").exists() || fs::read_dir(d.join("texts")).unwrap().count() == 0, "no text moved out");
    let parts = ledger::part_files(&d);
    assert_eq!(parts.len(), 2);
    let seal: Value = serde_json::from_str(fs::read_to_string(&parts[1]).unwrap().lines().next().unwrap()).unwrap();
    assert_eq!(seal["e"]["kind"], kinds::SEAL);
    assert_eq!(seal["e"]["n"], 8);
    assert_eq!(seal["e"]["body"]["part"], ledger::FILE);
    assert_eq!(seal["e"]["body"]["last_n"], 7);
    assert_eq!(seal["e"]["body"]["last_link"], last_link.as_str());
    assert_eq!(seal["e"]["body"]["sha256"], sha(&whole).as_str());
    assert_eq!(ledger::audit(&d), Ok((8, 2)));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn the_chain_goes_on_from_the_old_last_link_and_numbering_carries_on() {
    let d = dir("chain");
    older_record(&d);
    let mut l = Ledger::open(&d).unwrap();
    assert_eq!(l.add("s", "note", json!({ "after": 1 })).unwrap(), 9);
    drop(l);
    assert_eq!(ledger::audit(&d), Ok((9, 2)));
    assert_eq!(Ledger::open(&d).unwrap().entry(9).unwrap()["body"]["after"], 1);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn results_that_name_no_call_are_still_paired_by_order_and_past_gives_the_inline_text() {
    let d = dir("pairs");
    older_record(&d);
    let before = ledger::read_all(&d.join(ledger::FILE));
    let expected = pairs(&before);
    assert_eq!(expected, vec![(1, false, Some(3)), (2, false, Some(4)), (5, true, Some(6))]);
    let l = Ledger::open(&d).unwrap();
    let now = l.entries();
    assert_eq!(&now[..7], &before[..]);
    assert_eq!(pairs(&now)[..3], expected[..]);
    assert_eq!(l.index_view(3).unwrap()["body"]["of"], 1);
    assert_eq!(l.index_view(4).unwrap()["body"]["of"], 2);
    assert_eq!(l.index_view(6).unwrap()["body"]["of"], 5);
    let answer = cope_gate::past::asked(&now, &json!({ "entry": 7 })).unwrap();
    assert_eq!(answer, cope_gate::past::asked(&before, &json!({ "entry": 7 })).unwrap());
    assert!(answer.to_string().contains("a large text of the older record."));
    assert_eq!(l.entry(7).unwrap()["body"]["big"], big());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_second_open_changes_nothing_even_where_the_index_is_gone() {
    let d = dir("second");
    older_record(&d);
    drop(Ledger::open(&d).unwrap());
    let first = files(&d);
    drop(Ledger::open(&d).unwrap());
    assert_eq!(files(&d), first, "a second open");
    fs::remove_file(d.join(ledger::INDEX_FILE)).unwrap();
    let l = Ledger::open(&d).unwrap();
    assert!(!l.dropped);
    drop(l);
    assert_eq!(ledger::part_files(&d).len(), 2, "the index is not what tells the two apart");
    let mut after = files(&d);
    after.retain(|(n, _)| n != ledger::INDEX_FILE);
    let mut was = first.clone();
    was.retain(|(n, _)| n != ledger::INDEX_FILE);
    assert_eq!(after, was);
    assert_eq!(ledger::audit(&d), Ok((8, 2)));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_record_this_build_made_is_not_taken_for_an_older_one() {
    let d = dir("new");
    let mut l = Ledger::open(&d).unwrap();
    for i in 0..3 {
        l.add("s", "note", json!({ "i": i })).unwrap();
    }
    drop(l);
    fs::remove_file(d.join(ledger::INDEX_FILE)).unwrap();
    drop(Ledger::open(&d).unwrap());
    assert_eq!(ledger::part_files(&d), vec![d.join(ledger::FILE)]);
    assert_eq!(ledger::audit(&d), Ok((3, 1)));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_gate_refused_the_lock_leaves_an_older_record_untouched() {
    let port = free_port();
    let p = project("from-before-lock", port);
    let g = gate_dir(&p);
    fs::create_dir_all(&g).unwrap();
    older_record(&g);
    let held = cope_gate::lock::acquire(&g).ok().expect("the test holds the lock");
    let before = files(&g);
    let mut second = gate_command(&p);
    second.arg("serve").arg(&p);
    let (code, said) = to_end(second);
    assert_eq!(code, Some(3), "{said}");
    let mut after = files(&g);
    let mut was = before.clone();
    for f in [&mut after, &mut was] {
        f.retain(|(n, _)| n != "address.json");
    }
    assert_eq!(after, was, "the older record, torn line and all, is as it was");
    assert!(!g.join("ledger.2.jsonl").exists());
    drop(held);
    let _ = fs::remove_dir_all(&p);
}

#[test]
fn an_audit_of_a_sealed_older_record_still_names_a_changed_byte() {
    let d = dir("changed");
    older_record(&d);
    drop(Ledger::open(&d).unwrap());
    let mut bytes = fs::read(d.join(ledger::FILE)).unwrap();
    bytes[10] ^= 1;
    fs::write(d.join(ledger::FILE), bytes).unwrap();
    assert!(matches!(ledger::audit(&d), Err(Fault::Entry(1)) | Err(Fault::Seal { .. })));
    let _ = fs::remove_dir_all(&d);
}
