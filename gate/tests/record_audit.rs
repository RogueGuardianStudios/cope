//! The audit checks seals and every side file (spec 08, R8). A made-up record of three parts, with text side files
//! and command output files, is changed one way at a time, and the audit is asked what it names.

use cope_gate::ledger::{self, Fault, Ledger};
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const SIZE: u64 = 3_000;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-record-audit-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

/// A record of three parts, and what it holds: a text side file and an output file named by entries.
struct Made {
    dir: PathBuf,
    /// The entry that holds a text side file, and the file's fingerprint.
    text_entry: u64,
    text_hash: String,
    /// The entry that names an output file, and the pointer it holds.
    output_entry: u64,
    output_pointer: String,
}

fn text(i: u64) -> String {
    format!("text {i} ").repeat(1500)
}

fn made(name: &str) -> Made {
    let d = dir(name);
    let mut l = Ledger::open(&d).unwrap();
    l.set_part_size(SIZE);
    let (mut text_entry, mut text_hash, mut output_entry, mut output_pointer) = (0, String::new(), 0, String::new());
    let mut i = 0u64;
    while ledger::part_files(&d).len() < 3 || i < 4 {
        i += 1;
        let t = text(i);
        let n = l.add("s", kinds::CALL, json!({ "tool": "note", "args": { "big": t, "pad": "x".repeat(300) } })).unwrap();
        let (pointer, hash, _) = l.keep_output(format!("output {i}\n").as_bytes()).unwrap();
        let m = l.add("s", kinds::RESULT, json!({ "exit_code": 0, "output": pointer, "hash": hash })).unwrap();
        if i == 2 {
            text_entry = n;
            text_hash = fingerprint(&t);
            output_entry = m;
            output_pointer = pointer;
        }
    }
    // One more, so that the last part holds an ordinary entry after its seal.
    l.add("s", kinds::CALL, json!({ "tool": "read", "args": { "path": "a" } })).unwrap();
    assert_eq!(ledger::part_files(&d).len(), 3);
    Made { dir: d, text_entry, text_hash, output_entry, output_pointer }
}

fn fingerprint(t: &str) -> String {
    use sha2::{Digest, Sha256};
    cope_gate::secret::hex(&Sha256::digest(t.as_bytes()))
}

fn flip(path: &Path, at: usize) {
    let mut b = fs::read(path).unwrap();
    b[at] = if b[at] == b'0' { b'1' } else { b'0' };
    fs::write(path, b).unwrap();
}

fn first_line(path: &Path) -> Value {
    serde_json::from_str(fs::read_to_string(path).unwrap().lines().next().unwrap()).unwrap()
}

/// Change the first line of a file by replacing `from` with `to` in it.
fn change_first_line(path: &Path, from: &str, to: &str) {
    let all = fs::read_to_string(path).unwrap();
    let (first, rest) = all.split_once('\n').unwrap();
    assert!(first.contains(from), "the first line holds {from}");
    fs::write(path, format!("{}\n{rest}", first.replacen(from, to, 1))).unwrap();
}

fn verify_says(d: &Path) -> (i32, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_cope-gate")).arg("verify").arg(d).output().unwrap();
    (out.status.code().unwrap(), String::from_utf8_lossy(&out.stdout).to_string())
}

// shows: ledger:chain-is-over-what-was-written
#[test]
fn a_sound_record_passes_and_so_does_one_with_a_side_file_no_entry_names() {
    let m = made("sound");
    let sound = ledger::audit(&m.dir);
    assert!(matches!(sound, Ok((_, 3))), "{sound:?}");
    let (code, said) = verify_says(&m.dir);
    assert_eq!(code, 0, "{said}");
    fs::write(ledger::side_file_path(&m.dir, &"ab".repeat(32)), "left over from an entry that never reached the disk").unwrap();
    fs::write(m.dir.join("output").join("99999-abcdefabcdef.txt"), "an output nobody names").unwrap();
    assert_eq!(ledger::audit(&m.dir), sound, "a side file that no entry names is not a fault");
    assert_eq!(verify_says(&m.dir).0, 0);
}

#[test]
fn a_changed_byte_of_a_closed_part_is_named_at_the_seal_that_covers_it() {
    let m = made("closed");
    let parts = ledger::part_files(&m.dir);
    let seal = first_line(&parts[1])["e"].clone();
    assert_eq!(seal["kind"], kinds::SEAL);
    flip(&parts[0], 40);
    let wrong = Fault::Seal { entry: seal["n"].as_u64().unwrap(), part: "ledger.jsonl".into() };
    assert_eq!(ledger::audit(&m.dir), Err(wrong));
    let (code, said) = verify_says(&m.dir);
    assert_eq!(code, 1);
    assert!(said.contains(&format!("the seal at entry {}", seal["n"])), "{said}");
}

#[test]
fn a_changed_byte_of_the_open_part_names_the_entry() {
    let m = made("open");
    let parts = ledger::part_files(&m.dir);
    let last = &parts[2];
    // A byte inside the third entry of the open part, which is no seal and has no closing seal after it.
    let before: usize = fs::read_to_string(last).unwrap().lines().take(2).map(|l| l.len() + 1).sum();
    let first_n = first_line(last)["e"]["n"].as_u64().unwrap();
    flip(last, before + 30);
    assert_eq!(ledger::audit(&m.dir), Err(Fault::Entry(first_n + 2)), "a broken link inside a part names that entry");
}

#[test]
fn a_changed_byte_of_a_seal_is_named_at_that_seal() {
    let m = made("seal");
    let parts = ledger::part_files(&m.dir);
    let seal = first_line(&parts[2])["e"].clone();
    let sha = seal["body"]["sha256"].as_str().unwrap().to_string();
    let other = format!("{}{}", if sha.starts_with('0') { '1' } else { '0' }, &sha[1..]);
    change_first_line(&parts[2], &sha, &other);
    assert_eq!(ledger::audit(&m.dir), Err(Fault::Seal { entry: seal["n"].as_u64().unwrap(), part: "ledger.2.jsonl".into() }));
}

#[test]
fn a_seal_whose_last_number_alone_is_wrong_is_named() {
    let m = made("seal-n");
    let parts = ledger::part_files(&m.dir);
    let seal = first_line(&parts[1])["e"].clone();
    let last_n = seal["body"]["last_n"].as_u64().unwrap();
    change_first_line(&parts[1], &format!("\"last_n\":{last_n}"), &format!("\"last_n\":{}", last_n + 1));
    assert_eq!(ledger::audit(&m.dir), Err(Fault::Seal { entry: seal["n"].as_u64().unwrap(), part: "ledger.jsonl".into() }));
}

#[test]
fn a_seal_whose_last_link_alone_is_wrong_is_named() {
    let m = made("seal-link");
    let parts = ledger::part_files(&m.dir);
    let seal = first_line(&parts[1])["e"].clone();
    let link = seal["body"]["last_link"].as_str().unwrap().to_string();
    let other = format!("{}{}", if link.starts_with('0') { '1' } else { '0' }, &link[1..]);
    change_first_line(&parts[1], &link, &other);
    assert_eq!(ledger::audit(&m.dir), Err(Fault::Seal { entry: seal["n"].as_u64().unwrap(), part: "ledger.jsonl".into() }));
}

#[test]
fn a_changed_byte_of_a_text_side_file_names_the_entry_and_the_file() {
    let m = made("text-byte");
    flip(&ledger::side_file_path(&m.dir, &m.text_hash), 10);
    let wrong = Fault::SideFile { entry: m.text_entry, file: m.text_hash.clone() };
    assert_eq!(ledger::audit(&m.dir), Err(wrong));
    let (code, said) = verify_says(&m.dir);
    assert_eq!(code, 1);
    assert!(said.contains(&m.text_hash) && said.contains(&m.text_entry.to_string()), "{said}");
}

#[test]
fn a_changed_byte_of_an_output_file_names_the_entry_and_the_file() {
    let m = made("output-byte");
    flip(&m.dir.join(&m.output_pointer), 2);
    let wrong = Fault::SideFile { entry: m.output_entry, file: m.output_pointer.clone() };
    assert_eq!(ledger::audit(&m.dir), Err(wrong));
    assert_eq!(verify_says(&m.dir).0, 1);
}

#[test]
fn a_missing_side_file_is_wrong_whether_text_or_output() {
    let m = made("missing-text");
    fs::remove_file(ledger::side_file_path(&m.dir, &m.text_hash)).unwrap();
    assert_eq!(ledger::audit(&m.dir), Err(Fault::SideFile { entry: m.text_entry, file: m.text_hash.clone() }));
    assert_eq!(verify_says(&m.dir).0, 1);
    let m = made("missing-output");
    fs::remove_file(m.dir.join(&m.output_pointer)).unwrap();
    assert_eq!(ledger::audit(&m.dir), Err(Fault::SideFile { entry: m.output_entry, file: m.output_pointer.clone() }));
}

#[test]
fn the_first_wrong_thing_is_named_where_two_are_wrong() {
    let m = made("first");
    fs::remove_file(m.dir.join(&m.output_pointer)).unwrap();
    fs::remove_file(ledger::side_file_path(&m.dir, &m.text_hash)).unwrap();
    // The text's entry comes before the output's.
    assert_eq!(ledger::audit(&m.dir), Err(Fault::SideFile { entry: m.text_entry, file: m.text_hash.clone() }));
}
