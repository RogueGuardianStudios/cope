//! Large texts kept in side files (spec 08, R4).

use cope_gate::ledger::{self, Ledger};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cope-record-side-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

fn fingerprint(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn side_files(d: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(d.join(ledger::TEXT_DIR)).map(|r| r.flatten().map(|f| f.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    names.sort();
    names
}

/// The lines of the first part, as written to the disk.
fn lines(d: &std::path::Path) -> Vec<Value> {
    fs::read_to_string(d.join(ledger::FILE)).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn nine() -> String {
    "nine ".repeat(1800)
}
fn seven() -> String {
    "seven".repeat(1400)
}

// shows: ledger:keeps-every-entry
#[test]
fn only_the_text_over_8_kb_goes_to_a_side_file_named_by_its_fingerprint() {
    let d = dir("only");
    let mut l = Ledger::open(&d).unwrap();
    assert_eq!(nine().len(), 9000);
    assert_eq!(seven().len(), 7000);
    l.add("s", "note", json!({ "big": nine(), "short": "stays here" })).unwrap();
    l.add("s", "note", json!({ "small": seven() })).unwrap();
    assert_eq!(side_files(&d), vec![fingerprint(&nine())], "only the 9 KB text is in a side file, named by its fingerprint");
    assert_eq!(fs::read_to_string(d.join(ledger::TEXT_DIR).join(fingerprint(&nine()))).unwrap(), nine());
    let written = lines(&d);
    let first = &written[0]["e"]["body"];
    assert_eq!(first["short"], "stays here", "the short field is still in the entry");
    assert!(!written[0].to_string().contains(&nine()), "the 9 KB text is not in the entry");
    assert!(written[0].to_string().contains(&fingerprint(&nine())), "the entry keeps the fingerprint");
    assert!(written[0].to_string().contains("9000"), "and the text's length");
    assert_eq!(written[1]["e"]["body"]["small"], seven(), "the 7 KB text is inline");
    // The chain covers the text: the audit passes, and a changed side file does not alter the entry's own link.
    assert_eq!(ledger::audit(&d).map(|(n, _)| n), Ok(2));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn the_same_text_again_is_one_side_file_and_the_entry_points_at_it() {
    let d = dir("again");
    let mut l = Ledger::open(&d).unwrap();
    l.add("s", "note", json!({ "big": nine() })).unwrap();
    l.add("s", "note", json!({ "other": { "deep": [nine()] } })).unwrap();
    assert_eq!(side_files(&d), vec![fingerprint(&nine())]);
    let written = lines(&d);
    assert!(written[1].to_string().contains(&fingerprint(&nine())));
    assert!(!written[1].to_string().contains(&nine()));
    let e = l.entry(2).unwrap();
    assert_eq!(e["body"]["other"]["deep"][0], nine(), "the text is put back, even deep inside");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn whole_entry_reads_put_the_text_back_and_past_answers_as_from_an_inline_record() {
    let d = dir("past");
    let mut l = Ledger::open(&d).unwrap();
    l.add("s", "note", json!({ "big": nine(), "short": "x" })).unwrap();
    l.add("s", "note", json!({ "small": seven() })).unwrap();
    let whole = vec![
        json!({ "n": 1, "when": ledger::read_parts(&d)[0]["when"], "session": "s", "kind": "note", "body": { "big": nine(), "short": "x" } }),
        json!({ "n": 2, "when": ledger::read_parts(&d)[1]["when"], "session": "s", "kind": "note", "body": { "small": seven() } }),
    ];
    assert_eq!(ledger::read_parts(&d), whole, "read_parts");
    assert_eq!(ledger::read_all(&d.join(ledger::FILE)), whole, "read_all");
    assert_eq!(l.entries(), whole, "entries");
    assert_eq!(l.entry(1).unwrap(), whole[0], "entry");
    assert_eq!(l.select_entries(&ledger::Query::all()), whole, "select_entries");
    for n in [1, 2] {
        let from_side = cope_gate::past::asked(&l.entries(), &json!({ "entry": n })).unwrap();
        let inline = cope_gate::past::asked(&whole, &json!({ "entry": n })).unwrap();
        assert_eq!(from_side, inline, "past, entry {n}");
    }
    let kind = json!({ "kind": "note" });
    assert_eq!(cope_gate::past::asked(&l.entries(), &kind).unwrap(), cope_gate::past::asked(&whole, &kind).unwrap());
    // A record opened again gives the same.
    drop(l);
    let l = Ledger::open(&d).unwrap();
    assert_eq!(l.entries(), whole);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn an_event_whose_more_is_over_8_kb_shows_it_whole_in_its_index_view() {
    let d = dir("more");
    let mut l = Ledger::open(&d).unwrap();
    l.add("s", "event for the Orc", json!({ "why": "a reason", "more": nine() })).unwrap();
    let view = l.index_view(1).unwrap();
    assert_eq!(view["body"]["more"], nine(), "when added");
    assert_eq!(view["body"]["why"], "a reason");
    assert!(!lines(&d)[0].to_string().contains(&nine()));
    drop(l);
    let l = Ledger::open(&d).unwrap();
    assert_eq!(l.index_view(1).unwrap()["body"]["more"], nine(), "after the record is opened again");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_short_line_never_shows_a_pointer_and_is_the_same_after_open() {
    let d = dir("short");
    let mut l = Ledger::open(&d).unwrap();
    l.add("s", "note", json!({ "short": "x", "text": nine() })).unwrap();
    l.add("s", "call", json!({ "tool": "write", "args": { "content": nine(), "path": "p" } })).unwrap();
    // What api::record made of the entry from before the change, with the text inline: the first 160 characters of
    // the body (keys in order), and for a call its tool and the first 140 characters of its arguments.
    let note = format!("{{\"short\":\"x\",\"text\":\"{}", "nine ".repeat(40)).chars().take(160).collect::<String>();
    let call = format!("write {{\"content\":\"{}", "nine ".repeat(40)).chars().take(6 + 140).collect::<String>();
    let added = l.short_lines();
    assert_eq!(added.iter().map(|s| s.brief.clone()).collect::<Vec<_>>(), vec![call.clone(), note.clone()], "when added");
    drop(l);
    let l = Ledger::open(&d).unwrap();
    assert_eq!(l.short_lines(), added, "after open");
    assert!(!l.short_lines().iter().any(|s| s.brief.contains(&fingerprint(&nine()))), "no pointer");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_side_file_whose_entry_was_never_written_does_no_harm() {
    let d = dir("left");
    {
        let mut l = Ledger::open(&d).unwrap();
        l.add("s", "note", json!({ "short": "x" })).unwrap();
    }
    let left = "left over ".repeat(1000);
    fs::create_dir_all(d.join(ledger::TEXT_DIR)).unwrap();
    fs::write(d.join(ledger::TEXT_DIR).join(fingerprint(&left)), &left).unwrap();
    let mut l = Ledger::open(&d).expect("the open passes");
    assert_eq!(l.add("s", "note", json!({ "big": nine() })).unwrap(), 2);
    assert_eq!(ledger::audit(&d).map(|(n, _)| n), Ok(2), "the audit passes");
    assert_eq!(side_files(&d).len(), 2, "nothing removes a side file");
    let _ = fs::remove_dir_all(&d);
}
