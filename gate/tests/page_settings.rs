//! The page's read carries every setting the Gate holds for the project, each key with its value, beside the old
//! `guidance` part and never in place of it (spec 09, G5, first stage; spec 08 R6 and R7).
//!
//! The count of bytes read is the whole process's, so the tests here take turns.

mod common;
use common::world::{world_with, World};
use cope_gate::gate::lock;
use cope_gate::ledger;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::io::Write;
use std::sync::{Mutex, MutexGuard};

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Where the page's read holds the whole of the project's settings.
const SETTINGS: &str = "settings";

/// The size of the one large entry put in the record, which no reader of the page asks for.
const PAD: usize = 2_000_000;

/// A test project. On top of the test world's own settings (the test PlayBook, a host, `tiers`, `grants`,
/// `command_environment`, `refusals`, `fix_rounds`, `plan_rounds` and `machine_settings`) its settings file holds a
/// goal, `internet` (false), two grants (programs with arguments), `never_read`, `workbooks`, a `page` object, and
/// one `map_checks` and one `after_map_change` entry, each with a name. It does not hold `command_limit`,
/// `research_limit`, `source_folder`, `while_the_answer_is_awaited`, `host_environment` or `ontology_check`.
fn project(name: &str) -> World {
    world_with(
        name,
        json!({
            "goal": "A goal in words",
            "internet": false,
            "grants": [{ "program": "cargo", "args": ["test", "--lib"] }, { "program": "python", "args": [] }],
            "never_read": ["**/secrets.txt"],
            "workbooks": ["one", "two"],
            "page": { "program": "a-program", "args": ["{bundle}"] },
            "map_checks": [{ "name": "the cards are fine", "program": "checker", "args": ["{bundle}"] }],
            "after_map_change": [{ "name": "write the indexes", "program": "indexer", "args": [] }],
        }),
    )
}

/// Puts twenty small entries and one large one in the record, so that it holds entries no reader of the page asks for.
fn pad_the_record(w: &World) -> u64 {
    let mut g = lock(&w.shared);
    for i in 0..20 {
        g.ledger.add("orc", kinds::EVENT_FOR_THE_ORC, json!({ "why": format!("note {i}"), "more": "m" })).unwrap();
    }
    g.ledger.add("orc", kinds::EVENT_FOR_THE_ORC, json!({ "why": "a large note", "more": "z".repeat(PAD) })).unwrap()
}

fn page_reads(w: &World) -> Value {
    cope_gate::api::state(&lock(&w.shared))
}

fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

// shows: G5. Every key of the project's settings is in the read with its value, by direct call and over the listener.
#[test]
fn the_pages_read_holds_every_key_of_the_projects_settings_with_its_value() {
    let _t = turn();
    let w = project("page-settings-every-key");
    let held = lock(&w.shared).settings.clone();
    assert!(held.as_object().unwrap().len() >= 10, "the test project holds many settings: {held}");
    let read = page_reads(&w);
    for (key, value) in held.as_object().unwrap() {
        assert_eq!(read[SETTINGS][key], *value, "setting {key}");
    }
    assert_eq!(read[SETTINGS].as_object().unwrap().len(), held.as_object().unwrap().len(), "and nothing besides");
    let (code, text) = get(&w, "/api/state");
    assert_eq!(code, 200, "{text}");
    let over: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(over[SETTINGS], held);
    // And some keys by the literal values the test wrote into the settings, so that the comparison above cannot pass
    // with both sides wrong the same way: a text, a false, a list, a nested object and a tier's model.
    assert_eq!(over[SETTINGS]["goal"], "A goal in words");
    assert_eq!(over[SETTINGS]["internet"], false);
    assert_eq!(over[SETTINGS]["workbooks"], json!(["one", "two"]));
    assert_eq!(over[SETTINGS]["page"], json!({ "program": "a-program", "args": ["{bundle}"] }));
    assert_eq!(over[SETTINGS]["tiers"]["middle"]["model"], "none");
    assert_eq!(over[SETTINGS]["tiers"]["high"]["effort"], "high");
    assert_eq!(read[SETTINGS]["map_checks"][0]["name"], "the cards are fine");
}

// shows: G5. Grants are the commands themselves, each program with its arguments, and not a count.
#[test]
fn grants_are_the_commands_themselves_and_not_a_count() {
    let _t = turn();
    let w = project("page-settings-grants");
    let read = page_reads(&w);
    assert_eq!(read[SETTINGS]["grants"], json!([{ "program": "cargo", "args": ["test", "--lib"] }, { "program": "python", "args": [] }]));
    assert_eq!(read[SETTINGS]["page"], json!({ "program": "a-program", "args": ["{bundle}"] }));
}

// shows: G5. A setting the file does not hold is not in the read: no first value of the Gate is filled in.
#[test]
fn a_setting_the_project_does_not_hold_is_not_in_the_read() {
    let _t = turn();
    let w = project("page-settings-absent");
    let read = page_reads(&w);
    let held = read[SETTINGS].as_object().unwrap();
    for absent in ["command_limit", "research_limit", "source_folder", "while_the_answer_is_awaited", "host_environment", "ontology_check"] {
        assert!(!held.contains_key(absent), "{absent} is not held by the project and must not be in the read: {held:?}");
    }
    // A Gate that holds no settings at all gives an empty object, not a null and not the Gate's first values.
    lock(&w.shared).settings = Value::Null;
    assert_eq!(page_reads(&w)[SETTINGS], json!({}));
}

// shows: G5, last stage. What stays of the state's guidance part: exactly the PlayBook's name, version and roles.
#[test]
fn the_guidance_part_holds_only_the_playbook_that_the_page_reads() {
    let _t = turn();
    let w = project("page-settings-old-part");
    let read = page_reads(&w);
    let guidance = read["guidance"].as_object().unwrap_or_else(|| panic!("guidance is not an object: {}", read["guidance"]));
    let mut keys: Vec<&str> = guidance.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["playbook"]);
    // The PlayBook as the test world's folder gives it: its name and version, and each role with exactly these keys.
    let book = guidance["playbook"].as_object().unwrap();
    let mut book_keys: Vec<&str> = book.keys().map(String::as_str).collect();
    book_keys.sort();
    assert_eq!(book_keys, ["name", "roles", "version"]);
    assert_eq!(book["name"], "test");
    assert_eq!(book["version"], "0.1.0");
    let roles = book["roles"].as_array().unwrap();
    assert!(roles.len() >= 20, "the test PlayBook holds many roles: {}", roles.len());
    for role in roles {
        let mut k: Vec<&str> = role.as_object().unwrap().keys().map(String::as_str).collect();
        k.sort();
        assert_eq!(k, ["branch", "role", "tier", "worktree", "writing"], "{role}");
    }
    let find = |name: &str| roles.iter().find(|r| r["role"] == name).unwrap_or_else(|| panic!("no role {name}"));
    assert_eq!(*find("builder"), json!({ "role": "builder", "branch": "work", "tier": "low", "writing": "ticket", "worktree": "own" }));
    assert_eq!(*find("checker"), json!({ "role": "checker", "branch": "work", "tier": "low", "writing": "none", "worktree": "shared" }));
    assert_eq!(*find("far-writer"), json!({ "role": "far-writer", "branch": "refused", "tier": "low", "writing": "ticket", "worktree": "own" }));
    assert!(read["situation"].is_object());
}

// shows: R6, R7. Over ten reads of the state, no byte of the record is read, though the record holds a large entry.
#[test]
fn ten_reads_of_the_state_read_no_byte_of_the_record() {
    let _t = turn();
    let w = project("page-settings-bytes");
    let big = pad_the_record(&w);
    ledger::reset_read_count();
    for _ in 0..10 {
        assert_eq!(page_reads(&w)[SETTINGS]["goal"], "A goal in words");
    }
    // (the sabotage that showed this test can fail was one line here: lock(&w.shared).ledger.entry(big);)
    let _ = big;
    assert_eq!(ledger::bytes_read(), 0, "ten reads read no byte of the record");
    assert_eq!(ledger::largest_read(), 0);
}

/// The four keys the state's guidance part held before this ticket.
const GONE: [&str; 4] = ["tiers", "tools", "grants", "command_environment"];

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// A line of the page's script without its `//` comment.
fn code_of(line: &str) -> &str {
    let (mut quote, mut prev) = (None::<char>, ' ');
    for (i, ch) in line.char_indices() {
        match quote {
            Some(q) => { if ch == q && prev != '\\' { quote = None; } }
            None => {
                if matches!(ch, '\'' | '"' | '`') { quote = Some(ch); }
                else if ch == '/' && line[i + 1..].starts_with('/') && (prev.is_whitespace() || i == 0) { return &line[..i]; }
            }
        }
        prev = ch;
    }
    line
}

/// The key that `after` (the text just after a name) reads, if it is one of the four: `.k`, `?.k`, `["k"]`, `['k']`, `?.["k"]`.
fn key_read(after: &str) -> Option<&'static str> {
    let rest = after.strip_prefix("?.").or_else(|| after.strip_prefix('.'));
    for k in GONE {
        if let Some(r) = rest {
            if let Some(t) = r.strip_prefix(k) { if !t.starts_with(is_word) { return Some(k); } }
        }
        let bracket = after.strip_prefix("?.").unwrap_or(after);
        for q in ["\"", "'", "`"] {
            if bracket.starts_with(&format!("[{q}{k}{q}]")) { return Some(k); }
        }
    }
    None
}

/// The four keys named as words inside the braces that end `lhs` (a destructuring: `const { tiers } `, `{ tiers: t }`).
fn destructured(lhs: &str) -> Vec<&'static str> {
    let Some(close) = lhs.trim_end().strip_suffix('}') else { return vec![] };
    let Some(open) = close.rfind('{') else { return vec![] };
    close[open + 1..].split(|c: char| !is_word(c)).filter_map(|w| GONE.into_iter().find(|k| *k == w)).collect()
}

/// Every read the page's script (comments out) makes of one of the four keys through its guidance part: after
/// `S.guidance` or `S?.guidance`, after any name bound to it (`const g = S.guidance || {}`, `= S && S.guidance`), in a
/// destructuring of it (`const { tiers } = S.guidance`, `const { tiers: t } = S.guidance || {}`) and in a destructuring of
/// `guidance` out of `S`. The bare words are never looked for: the Settings view reads them from the whole settings.
fn guidance_reads(source: &str) -> Vec<String> {
    let code = source.lines().map(code_of).collect::<Vec<_>>().join("\n");
    let mut found: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for dot in ["S.guidance", "S?.guidance"] {
        for (at, _) in code.match_indices(dot) {
            if code[..at].ends_with(|c: char| is_word(c) || c == '.') { continue; }
            if let Some(k) = key_read(&code[at + dot.len()..]) { found.push(format!("{dot} then {k}")); }
            // What stands between an `=` and this read is only `(`, spaces, `S &&`, `S ||`: the name before the `=` is bound to it.
            let line_start = code[..at].rfind(|c| c == '\n' || c == ';').map_or(0, |i| i + 1);
            let before = &code[line_start..at];
            if let Some(eq) = before.rfind('=') {
                let between = &before[eq + 1..];
                let plain = between.chars().all(|c| matches!(c, ' ' | '(' | '&' | '|' | 'S' | '?' | '!'));
                let arrow_or_cmp = before[..eq].ends_with(|c| matches!(c, '=' | '!' | '<' | '>')) || between.starts_with('>');
                if plain && !arrow_or_cmp {
                    let lhs = before[..eq].trim_end();
                    for k in destructured(lhs) { found.push(format!("a destructuring of S.guidance takes {k}")); }
                    let name: String = lhs.chars().rev().take_while(|c| is_word(*c)).collect::<Vec<_>>().into_iter().rev().collect();
                    if !name.is_empty() && !lhs.ends_with('}') && !names.contains(&name) { names.push(name); }
                }
            }
        }
    }
    for (at, _) in code.match_indices("guidance") {
        let rest = code[at + "guidance".len()..].trim_start();
        if let Some(inner) = rest.strip_prefix(':').map(str::trim_start).filter(|r| r.starts_with('{')) {
            let end = inner.find('}').unwrap_or(inner.len());
            for k in destructured(&format!("{}}}", &inner[..end])) { found.push(format!("a destructuring of guidance out of S takes {k}")); }
        }
    }
    for n in &names {
        for (at, _) in code.match_indices(n.as_str()) {
            if code[..at].ends_with(|c: char| is_word(c) || c == '.') { continue; }
            if let Some(k) = key_read(&code[at + n.len()..]) { found.push(format!("{n} (bound to S.guidance) then {k}")); }
        }
    }
    found
}

// shows: G5, last stage. Three parts. (1) The state's guidance part holds no tiers, tools, grants or command_environment,
// by direct call and over the listener. (2) The page, asked for over the Gate's listener, reads none of the four keys
// through the guidance part. (3) The count of bytes read over ten reads stays at 0, on a record that holds entries.
#[test]
fn the_guidance_part_holds_none_of_the_four_keys_and_the_page_reads_none_and_no_byte_is_read() {
    let _t = turn();
    let w = project("page-settings-last-stage");

    // First part.
    let read = page_reads(&w);
    for k in GONE {
        assert!(read["guidance"].get(k).is_none(), "the guidance part still holds {k}: {}", read["guidance"]);
    }
    let (code, text) = get(&w, "/api/state");
    assert_eq!(code, 200, "{text}");
    let over: Value = serde_json::from_str(&text).unwrap();
    for k in GONE {
        assert!(over["guidance"].get(k).is_none(), "over the listener the guidance part still holds {k}");
    }
    assert!(over["guidance"]["playbook"]["roles"].is_array(), "the PlayBook's roles stay: {}", over["guidance"]);
    assert_eq!(over[SETTINGS]["tiers"]["middle"]["model"], "none", "the whole settings hold what the part no longer does");

    // Second part: the page's own source, as the Gate serves it.
    let (code, page) = get(&w, "/");
    assert_eq!(code, 200);
    assert!(page.contains("S.guidance"), "the page is the page, and reads the PlayBook from the guidance part");
    let reads = guidance_reads(&page);
    assert!(reads.is_empty(), "the page reads keys the guidance part no longer holds: {reads:?}");

    // Third part.
    let _big = pad_the_record(&w);
    ledger::reset_read_count();
    for _ in 0..10 {
        let r = page_reads(&w);
        assert!(r["guidance"]["playbook"]["name"].is_string());
    }
    assert_eq!(ledger::bytes_read(), 0, "ten reads read no byte of the record");
    assert_eq!(ledger::largest_read(), 0);
}

// shows: the second part above can fail: each read of the four keys through the guidance part is found, and the reads
// the Settings view makes from the whole settings are not.
#[test]
fn the_search_for_reads_of_the_guidance_part_finds_each_kind_of_read() {
    for bad in [
        "x(S.guidance.tiers);", "x(S.guidance?.grants);", "x(S?.guidance.tools);", "x(S.guidance[\"command_environment\"]);",
        "const g = S.guidance || {}; x(g.tiers);", "const g = S && S.guidance; x(g?.tools);", "let gg = (S.guidance); x(gg['grants']);",
        "const { tiers } = S.guidance;", "const { tiers: t } = S.guidance || {};", "const { playbook, grants } = S?.guidance;",
        "const { guidance: { command_environment } } = S;",
    ] {
        assert!(!guidance_reads(bad).is_empty(), "not found: {bad}");
    }
    for fine in [
        "x(S.guidance.playbook.roles);", "const g = S.guidance || {}; x(g.playbook);", "const { playbook } = S.guidance;",
        "x(settings.tiers, S.settings.grants);", "// S.guidance.tiers", "const { tiers } = settingsNow();", "x(S.guidance.playbook); y(h.tiers);",
    ] {
        assert!(guidance_reads(fine).is_empty(), "wrongly found: {fine}: {:?}", guidance_reads(fine));
    }
}
