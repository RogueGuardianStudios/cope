//! The record split into parts by size, with one chain and a seal (spec 08, R1 and R2). The part size is set to a
//! few KB on the Ledger, and the parts are looked at as files, as a reader of the folder would see them.

use cope_gate::ledger::{self, Fault, Ledger};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

const SIZE: u64 = 3_000;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-record-parts-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

fn add_one(l: &mut Ledger, i: u64) -> u64 {
    l.add("s", kinds::CALL, json!({ "tool": "read", "args": { "path": format!("src/file{i}.txt"), "pad": "x".repeat(200) } })).unwrap()
}

/// A record of at least four parts, and how many entries went into it.
fn four_parts(name: &str) -> (PathBuf, u64) {
    let d = dir(name);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    let mut n = 0;
    while ledger::part_files(&d).len() < 4 {
        n = add_one(&mut l, n);
    }
    // One more, so that the fourth part holds an ordinary entry after its seal.
    n = add_one(&mut l, n);
    (d, n)
}

fn lines(p: &Path) -> Vec<Value> {
    fs::read_to_string(p).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn fingerprint(p: &Path) -> String {
    cope_gate::secret::hex(&Sha256::digest(fs::read(p).unwrap()))
}

// shows: ledger:keeps-every-entry
#[test]
fn a_record_that_has_not_rolled_keeps_its_one_part_at_the_old_file() {
    let d = dir("one");
    let mut l = Ledger::open(&d).unwrap();
    for i in 0..5 {
        add_one(&mut l, i);
    }
    assert_eq!(ledger::part_files(&d), vec![d.join(ledger::FILE)]);
    assert_eq!(ledger::verify(&d.join(ledger::FILE)).map(|(n, _, _)| n), Ok(5));
}

#[test]
fn four_parts_each_closed_part_no_larger_than_the_size_plus_one_entry_and_numbers_unbroken_from_one() {
    let (d, total) = four_parts("four");
    let parts = ledger::part_files(&d);
    assert_eq!(parts.len(), 4);
    let mut expect = 1;
    for (i, p) in parts.iter().enumerate() {
        let ls = lines(p);
        for l in &ls {
            assert_eq!(l["e"]["n"], expect, "numbers run on unbroken across parts");
            expect += 1;
        }
        if i + 1 < parts.len() {
            let size = fs::metadata(p).unwrap().len();
            let last = fs::read_to_string(p).unwrap().lines().last().unwrap().len() as u64 + 1;
            assert!(size >= SIZE, "a closed part has reached the size");
            assert!(size - last < SIZE, "a closed part runs over by at most the one entry that took it past");
        }
    }
    assert_eq!(expect - 1, total);
    assert_eq!(Ledger::open(&d).unwrap().entries().len() as u64, total, "entries() gives every entry of every part");
    assert_eq!(Ledger::open(&d).unwrap().entries().iter().map(|e| e["n"].as_u64().unwrap()).collect::<Vec<_>>(), (1..=total).collect::<Vec<_>>());
}

#[test]
fn a_further_add_changes_only_the_newest_parts_file() {
    let (d, total) = four_parts("newest");
    let before: Vec<Vec<u8>> = ledger::part_files(&d).iter().map(|p| fs::read(p).unwrap()).collect();
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    assert_eq!(add_one(&mut l, total), total + 1);
    let parts = ledger::part_files(&d);
    assert_eq!(parts.len(), before.len(), "it did not roll");
    for (i, p) in parts.iter().enumerate() {
        if i + 1 < parts.len() {
            assert_eq!(fs::read(p).unwrap(), before[i]);
        } else {
            assert_ne!(fs::read(p).unwrap(), before[i]);
        }
    }
}

#[test]
fn a_torn_last_line_in_the_open_part_is_dropped_at_start() {
    let (d, total) = four_parts("torn-open");
    let open = ledger::part_files(&d).pop().unwrap();
    let mut text = fs::read_to_string(&open).unwrap();
    text.push_str("{\"e\":{\"n\":99,\"when\":0,\"sess");
    fs::write(&open, text).unwrap();
    let mut l = Ledger::open(&d).unwrap();
    assert!(l.dropped);
    assert_eq!(l.number, total);
    assert_eq!(l.add("s", kinds::CALL, json!({})).unwrap(), total + 1);
}

#[test]
fn a_torn_line_in_a_closed_part_refuses_the_start_and_names_the_entry() {
    let (d, _) = four_parts("torn-closed");
    let second = ledger::part_files(&d)[1].clone();
    let ls = lines(&second);
    let broken = ls[1]["e"]["n"].as_u64().unwrap();
    let text = fs::read_to_string(&second).unwrap();
    let cut: String = text.lines().enumerate().map(|(i, l)| if i == 1 { format!("{}\n", &l[..l.len() / 2]) } else { format!("{l}\n") }).collect();
    fs::write(&second, cut).unwrap();
    let err = match Ledger::open(&d) {
        Ok(_) => panic!("the start is refused"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains(&format!("entry {broken} ")), "{err}");
    // A torn LAST line of a closed part is not dropped either.
    let (d, _) = four_parts("torn-closed-last");
    let first = ledger::part_files(&d)[0].clone();
    let mut text = fs::read_to_string(&first).unwrap();
    text.pop();
    text.truncate(text.len() - 5);
    fs::write(&first, text).unwrap();
    assert!(Ledger::open(&d).is_err());
}

#[test]
fn each_closed_part_ends_on_an_ordinary_entry_and_each_later_part_begins_with_its_seal() {
    let (d, _) = four_parts("seals");
    let parts = ledger::part_files(&d);
    for (i, p) in parts.iter().enumerate() {
        let ls = lines(p);
        if i > 0 {
            assert_eq!(ls[0]["e"]["kind"], kinds::SEAL, "part {i} begins with its seal");
        }
        if i + 1 < parts.len() {
            assert_ne!(ls.last().unwrap()["e"]["kind"], kinds::SEAL);
        }
        assert!(ls.iter().skip(1).all(|l| l["e"]["kind"] != kinds::SEAL), "a seal is only ever first in its part");
    }
}

#[test]
fn each_seal_matches_its_parts_recomputed_fingerprint_and_last_link() {
    let (d, _) = four_parts("seal-match");
    let parts = ledger::part_files(&d);
    for i in 1..parts.len() {
        let closed = &parts[i - 1];
        let body = lines(&parts[i])[0]["e"]["body"].clone();
        let last = lines(closed).pop().unwrap();
        assert_eq!(body["part"], closed.file_name().unwrap().to_str().unwrap());
        assert_eq!(body["last_n"], last["e"]["n"]);
        assert_eq!(body["last_link"], last["chain"]);
        assert_eq!(body["sha256"], fingerprint(closed).as_str());
    }
    // The chain runs on across the parts: the seal's link is made from the closed part's last link.
    let seal = &lines(&parts[1])[0];
    let mut h = Sha256::new();
    h.update(lines(&parts[0]).pop().unwrap()["chain"].as_str().unwrap().as_bytes());
    h.update(seal["e"].to_string().as_bytes());
    assert_eq!(seal["chain"], cope_gate::secret::hex(&h.finalize()).as_str());
    assert_eq!(ledger::audit(&d), Ok((Ledger::open(&d).unwrap().number, 4)));
}

#[test]
fn one_byte_changed_in_a_closed_part_makes_the_audit_name_that_parts_seal() {
    let (d, _) = four_parts("audit-byte");
    let parts = ledger::part_files(&d);
    let seal_entry = lines(&parts[2])[0]["e"]["n"].as_u64().unwrap();
    let mut bytes = fs::read(&parts[1]).unwrap();
    let at = bytes.len() / 2;
    bytes[at] = if bytes[at] == b'a' { b'b' } else { b'a' };
    fs::write(&parts[1], bytes).unwrap();
    match ledger::audit(&d) {
        Err(Fault::Seal { entry, part }) => {
            assert_eq!(entry, seal_entry);
            assert_eq!(part, parts[1].file_name().unwrap().to_str().unwrap());
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_gate_sets_the_part_size_on_its_ledger_from_the_setting() {
    let d = dir("from-setting");
    let mut gate = cope_gate::gate::Gate::new(Ledger::open(&d).unwrap(), d.clone(), json!({ "part_size_bytes": SIZE }));
    for i in 0..40 {
        add_one(&mut gate.ledger, i);
    }
    assert!(ledger::part_files(&d).len() >= 3, "the record rolled at the size the setting names");
    // With no setting the first value, 32 MB, holds: nothing rolls.
    let e = dir("from-first-value");
    let mut gate = cope_gate::gate::Gate::new(Ledger::open(&e).unwrap(), e.clone(), json!({}));
    for i in 0..40 {
        add_one(&mut gate.ledger, i);
    }
    assert_eq!(ledger::part_files(&e).len(), 1);
}

#[test]
fn cope_gate_verify_uses_the_audit_across_the_parts() {
    let (d, total) = four_parts("verify-command");
    let run = || std::process::Command::new(env!("CARGO_BIN_EXE_cope-gate")).arg("verify").arg(&d).output().unwrap();
    let ok = run();
    assert!(ok.status.success());
    assert!(String::from_utf8_lossy(&ok.stdout).contains(&format!("{total} entries in 4 part(s)")), "{}", String::from_utf8_lossy(&ok.stdout));
    let second = ledger::part_files(&d)[1].clone();
    let mut bytes = fs::read(&second).unwrap();
    let at = bytes.len() / 2;
    bytes[at] = if bytes[at] == b'a' { b'b' } else { b'a' };
    fs::write(&second, bytes).unwrap();
    let bad = run();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stdout).contains("the seal at entry"), "{}", String::from_utf8_lossy(&bad.stdout));
}
