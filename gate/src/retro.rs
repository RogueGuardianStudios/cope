//! The Retro's proposals: kept, counted, put to the user, and adopted only on the user's word.
//!
//! A Retro is a Runner that reads the record of work that has been done and proposes what would make the next
//! piece of work go better: an entry for a WorkBook, a change to the PlayBook, a setting, a check. What to propose is
//! its judgement. This file is the Gate's side, and it decides nothing about what is worth changing:
//!
//!   - a proposal is kept only with evidence, and its evidence is entries of the record that are there;
//!   - a proposal is known by its name, so the same proposal made again is counted and not kept twice;
//!   - one that has been seen once, in one session's evidence, is held back until it is seen again;
//!   - nothing is adopted without the user's own words, and what is adopted is written down with them.
//!
//! An adopted WorkBook entry is written into a layer of guidance: the project's own, kept in the Gate's folder,
//! or, where the user says so, what COPE ships, which changes it for every project.
//!
//! A role belongs to the PlayBook that defines it, and there is no list of roles here. So a change to a role is
//! a change to a card of the PlayBook, and it is made the same way: as a card of the project's own that stands
//! in place of the PlayBook's, or, where the user says so, in the PlayBook itself.

use crate::gate::{lock, strings, Gate, Shared};
use crate::names::{kinds, senders};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The kinds of change a proposal can be.
pub const KINDS: [&str; 4] = ["workbook entry", "playbook change", "setting", "check"];
/// How widely a proposal is true, which says where its change belongs.
pub const TRUE_OF: [&str; 3] = ["every project", "this kind of work", "this project"];

fn store(dir: &Path) -> PathBuf {
    dir.join("proposals.json")
}

/// The proposals kept so far.
pub fn kept(dir: &Path) -> Vec<Value> {
    fs::read_to_string(store(dir)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["proposals"].as_array().cloned()).unwrap_or_default()
}

fn keep_all(dir: &Path, all: &[Value]) -> Result<(), String> {
    fs::write(store(dir), serde_json::to_string_pretty(&json!({ "proposals": all })).unwrap_or_default()).map_err(|e| format!("the proposals could not be kept: {e}"))
}

fn plain_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 60 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !s.starts_with('-')
}

fn one_line(v: &Value) -> Option<String> {
    v.as_str().map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty())
}

/// The session an entry is about: the one that made it, or, where the Gate made it about a session, that one.
fn session_of(e: &Value) -> String {
    let by = e["session"].as_str().unwrap_or("");
    if [senders::GATE, senders::ORC, senders::LANDING, senders::TRACKER, senders::LIBRARY].contains(&by) || by.starts_with("step-") {
        e["body"]["session"].as_str().unwrap_or(by).to_string()
    } else {
        by.to_string()
    }
}

// carries out: librarian:a-proposal-points-to-the-record
/// Hold a Retro's report against the record. Returns the proposals that hold, each in the form it is kept in,
/// and what is wrong with the rest. `workbooks` are the names of the WorkBooks there are, and `book` is the folder
/// the PlayBook in force is read from.
pub fn weigh(report: &Value, entries: &[Value], workbooks: &[String], book: Option<&Path>) -> (Vec<Value>, Vec<String>) {
    let (mut good, mut problems) = (Vec::new(), Vec::new());
    let mut names = BTreeSet::new();
    for (i, p) in report["proposals"].as_array().cloned().unwrap_or_default().iter().enumerate() {
        let at = format!("Proposal {}", i + 1);
        let Some(name) = p["name"].as_str().map(str::trim).filter(|n| plain_name(n)) else {
            problems.push(format!("{at} has no name the Gate can keep it by. A name is small letters, digits and hyphens, at most 60, and is the same each time the same change is proposed."));
            continue;
        };
        let at = format!("The proposal {name}");
        if !names.insert(name.to_string()) {
            problems.push(format!("{at} is in the report twice."));
            continue;
        }
        let Some(kind) = p["kind"].as_str().map(str::trim).filter(|k| KINDS.contains(k)) else {
            problems.push(format!("{at} does not say what kind of change it is. The kinds are: {}.", KINDS.join(", ")));
            continue;
        };
        let (Some(about), Some(because)) = (one_line(&p["about"]), one_line(&p["because"])) else {
            problems.push(format!("{at} does not say what it is about and why, each on one line."));
            continue;
        };
        let Some(change) = p["change"].as_str().map(str::trim).filter(|c| !c.is_empty() && c.len() <= 6000) else {
            problems.push(format!("{at} does not give the change itself: the words to add or the value to set."));
            continue;
        };
        let true_of = p["true_of"].as_str().map(str::trim).filter(|t| TRUE_OF.contains(t)).unwrap_or("this project");
        let mut kept = json!({ "name": name, "kind": kind, "about": about, "change": change, "because": because, "true_of": true_of });
        if kind == "workbook entry" {
            if !workbooks.iter().any(|w| w == &about) {
                problems.push(format!("{at} is an entry for a WorkBook called {about}, and there is none of that name. Those there are: {}.", workbooks.join(", ")));
                continue;
            }
            let (Some(entry_kind), Some(title), Some(use_when)) = (p["entry_kind"].as_str().map(str::trim).filter(|k| plain_name(k)), one_line(&p["title"]), one_line(&p["use_when"])) else {
                problems.push(format!("{at} is a WorkBook entry and does not give its `entry_kind` (such as standards, skills, gotchas or mapping), its `title` and its `use_when`."));
                continue;
            };
            if true_of == "every project" {
                problems.push(format!("{at} is said to be true of every project and is put in a WorkBook. A WorkBook holds what is true of one kind of work. What is true of every project is a change to the PlayBook."));
                continue;
            }
            kept["entry_kind"] = json!(entry_kind);
            kept["title"] = json!(title);
            kept["use_when"] = json!(use_when.trim_end_matches('.'));
        }
        if kind == "playbook change" {
            if true_of == "this kind of work" {
                problems.push(format!("{at} changes the PlayBook and is said to be true of one kind of work. A PlayBook says how work is done, whatever it is done in. What is true of one kind of work, such as a language, is an entry in that work's WorkBook."));
                continue;
            }
            let Some(book) = book else {
                problems.push(format!("{at} changes a PlayBook, and the settings name none."));
                continue;
            };
            let name = crate::playbook::name_of(book);
            if about != name {
                problems.push(format!("{at} changes a PlayBook called {about}. The PlayBook this project works by is called {name}."));
                continue;
            }
            let rel = match crate::playbook::card_of(book, p["card"].as_str().unwrap_or("")) {
                Ok(rel) => rel,
                Err(why) => {
                    problems.push(format!("{at} does not say which card of the PlayBook it changes: {why}. Give `card`: the name of the role, the pattern or the procedure."));
                    continue;
                }
            };
            let now = fs::read_to_string(book.join(&rel)).unwrap_or_default().replace("\r\n", "\n");
            let find = p["find"].as_str().unwrap_or("").replace("\r\n", "\n");
            let times = if find.trim().is_empty() { 0 } else { now.matches(find.as_str()).count() };
            if times != 1 {
                problems.push(format!("{at} must give `find`: words that are on the card {rel} now, exactly as they are there and found there once, which `change` is to stand in place of. To add a line, give the line it follows as `find`, and that line with the new one after it as `change`. What was given is on the card {times} times."));
                continue;
            }
            kept["card"] = json!(rel);
            kept["find"] = json!(find);
        }
        // Its evidence: entries of the record, by number, that are there.
        let numbers: Vec<u64> = p["evidence"].as_array().cloned().unwrap_or_default().iter().filter_map(Value::as_u64).collect();
        let missing: Vec<String> = numbers.iter().filter(|n| !entries.iter().any(|e| e["n"].as_u64() == Some(**n))).map(u64::to_string).collect();
        if numbers.is_empty() {
            problems.push(format!("{at} has no evidence. Evidence is a list of the numbers of the record's entries that show the need for it."));
            continue;
        }
        if !missing.is_empty() {
            problems.push(format!("{at} names entries the record does not have: {}. The record has {} entries.", missing.join(", "), entries.len()));
            continue;
        }
        let sessions: BTreeSet<String> = entries.iter().filter(|e| numbers.contains(&e["n"].as_u64().unwrap_or(0))).map(session_of).filter(|s| !s.is_empty()).collect();
        kept["evidence"] = json!(numbers);
        kept["sessions"] = json!(sessions);
        good.push(kept);
    }
    (good, problems)
}

/// How many times a proposal has been seen: by how many Retros, or in how many sessions' evidence, whichever is more.
fn times_seen(p: &Value) -> usize {
    p["seen"].as_array().map(Vec::len).unwrap_or(0).max(p["sessions"].as_array().map(Vec::len).unwrap_or(0))
}

/// Where a proposal stands: decided, waiting for the user, or held back until it is seen again.
fn standing(p: &Value) -> &'static str {
    match p["decided"]["decision"].as_str() {
        Some("adopt") => "adopted",
        Some(_) => "declined",
        None if times_seen(p) >= 2 => "waiting for the user",
        None => "held back until it is seen again",
    }
}

/// The record as anyone but a screener may read it, from the index: every entry's view, those that hold a report not
/// yet screened left out, and the entries the report's proposals name as evidence whole, each read from its own line.
fn visible_with_evidence(gate: &Gate, report: &Value) -> Vec<Value> {
    let named: BTreeSet<u64> = report["proposals"].as_array().into_iter().flatten().flat_map(|p| p["evidence"].as_array().cloned().unwrap_or_default()).filter_map(|n| n.as_u64()).collect();
    crate::research::without_unscreened(&gate.ledger.select_views(&crate::ledger::Query::all()))
        .into_iter()
        .map(|v| match v["n"].as_u64().filter(|n| named.contains(n)).and_then(|n| gate.ledger.entry(n)) {
            Some(whole) => whole,
            None => v,
        })
        .collect()
}

// carries out: librarian:keeps-proposals-and-counts
/// Keep what a Retro proposed. Each proposal that holds against the record is kept by its name: a new one is
/// added, and one made before is counted again, once for each Retro that made it. Ok is what was kept; Err is
/// what did not hold, for the Retro to be told.
pub fn keep(shared: &Shared, session: &str, step: &str) -> Result<Value, Value> {
    let mut gate = lock(shared);
    // Spec 07, B6: a report held as unscreened goes through the one check, and is not kept from.
    crate::research::may_hand(&gate.ledger.select_views(&crate::ledger::Query::all().kind(crate::names::kinds::TASK)), session, session, crate::research::To::Other("keeping proposals")).map_err(|why| json!({ "why": why }))?;
    let report = crate::plan::report(&gate, session, "proposals").map_err(|why| json!({ "why": why }))?;
    let (project, settings, dir) = (gate.project.clone(), gate.settings.clone(), gate.ledger.dir.clone());
    let workbooks: Vec<String> = crate::guidance::units(&project, &settings).map(|(u, _)| u.iter().map(|u| u.name.clone()).collect()).unwrap_or_default();
    // Evidence is the record as anyone but a screener may read it: an entry that holds a report not yet screened is not
    // there to be named.
    let entries = visible_with_evidence(&gate, &report);
    let book = crate::playbook::in_force(&project, &settings).ok().map(|(book, _)| book);
    let (good, mut problems) = weigh(&report, &entries, &workbooks, book.as_deref());
    if good.is_empty() && problems.is_empty() {
        problems.push("The report holds no proposals. Where there is nothing to propose, the outcome is `nothing to propose`.".to_string());
    }
    let mut all = kept(&dir);
    let when = crate::clock::iso_now();
    for p in &good {
        let seen = json!({ "step": step, "session": session, "when": when });
        match all.iter_mut().find(|k| k["name"] == p["name"]) {
            Some(k) => {
                // A proposal that has been decided is not opened again by being made again. It is counted.
                let mut evidence: BTreeSet<u64> = k["evidence"].as_array().cloned().unwrap_or_default().iter().filter_map(Value::as_u64).collect();
                evidence.extend(p["evidence"].as_array().cloned().unwrap_or_default().iter().filter_map(Value::as_u64));
                let mut sessions: BTreeSet<String> = strings(&k["sessions"]).into_iter().collect();
                sessions.extend(strings(&p["sessions"]));
                k["evidence"] = json!(evidence);
                k["sessions"] = json!(sessions);
                if k["decided"].is_null() {
                    for key in ["kind", "about", "change", "because", "true_of", "entry_kind", "title", "use_when", "card", "find"] {
                        if !p[key].is_null() {
                            k[key] = p[key].clone();
                        }
                    }
                }
                // One Retro counts once, however many times it is asked again in the one step.
                let list = k["seen"].as_array_mut().unwrap();
                if !list.iter().any(|s| s["step"] == step) {
                    list.push(seen);
                }
            }
            None => {
                let mut k = p.clone();
                k["seen"] = json!([seen]);
                all.push(k);
            }
        }
    }
    keep_all(&dir, &all).map_err(|why| json!({ "why": why }))?;
    let names: Vec<&Value> = good.iter().map(|p| &p["name"]).collect();
    let _ = gate.ledger.add(senders::LIBRARY, kinds::PROPOSALS_KEPT, json!({ "session": session, "step": step, "kept": names, "not_kept": problems }));
    if !problems.is_empty() {
        return Err(json!({ "why": "Some of what was proposed does not hold against the record, and was not kept.", "problems": problems, "kept": names }));
    }
    let waiting = all.iter().filter(|p| standing(p) == "waiting for the user").count();
    if waiting > 0 {
        gate.event(session, "a Retro's proposals are waiting for the user", json!({ "waiting": waiting }));
    }
    Ok(json!({ "kept": names, "waiting_for_the_user": waiting }))
}

/// Keeping a Retro's proposals, as a slot of an agent pattern. `of` names the slot whose report is kept.
pub fn as_action(shared: &Shared, step: &Value, slot: &Value) -> (String, Value) {
    let session = step["sessions"][slot["of"].as_str().unwrap_or("retro")].as_str().unwrap_or("").to_string();
    match keep(shared, &session, step["step"].as_str().unwrap_or("")) {
        Ok(v) => ("kept".into(), v),
        Err(v) => ("refused".into(), v),
    }
}

/// The proposals there are, for the Orc to put to the user: those waiting first, the most often seen first, each
/// with the entries of the record it rests on.
pub fn list(shared: &Shared) -> Value {
    let gate = lock(shared);
    let entries = gate.ledger.select_views(&crate::ledger::Query::all());
    let mut all = kept(&gate.ledger.dir);
    let book = crate::playbook::in_force(&gate.project, &gate.settings).ok().map(|(b, _)| b);
    let order = |p: &Value| match standing(p) {
        "waiting for the user" => 0,
        "held back until it is seen again" => 1,
        _ => 2,
    };
    all.sort_by(|a, b| order(a).cmp(&order(b)).then(times_seen(b).cmp(&times_seen(a))).then(a["name"].as_str().cmp(&b["name"].as_str())));
    let shown: Vec<Value> = all
        .iter()
        .map(|p| {
            let evidence: Vec<Value> = p["evidence"].as_array().cloned().unwrap_or_default().iter().filter_map(Value::as_u64).take(12)
                .filter_map(|n| gate.ledger.entry(n))
                // Spec 07, B6: an entry that holds a report not yet screened is named as withheld, with nothing of it.
                .map(|e| {
                    let e = &e;
                    let mut said = json!({ "entry": e["n"], "session": session_of(e), "kind": e["kind"], "said": if crate::research::holds_unscreened(&entries, e) { crate::names::WITHHELD_UNSCREENED.to_string() } else { e["body"].to_string().chars().take(400).collect::<String>() } });
                    // Spec 07, B6: an entry that holds a research report is quoted marked as outside text.
                    if let Some(mark) = crate::research::entry_mark(&entries, e, book.as_deref()) {
                        said[crate::research::OUTSIDE_TEXT] = json!(mark);
                    }
                    said
                })
                .collect();
            let mut out = p.clone();
            out["stands"] = json!(standing(p));
            out["times_seen"] = json!(times_seen(p));
            out["evidence_said"] = json!(evidence);
            out
        })
        .collect();
    json!({
        "proposals": shown,
        "waiting_for_the_user": all.iter().filter(|p| standing(p) == "waiting for the user").count(),
        "held_back": all.iter().filter(|p| standing(p) == "held back until it is seen again").count(),
        "note": "What to adopt is the user's to say. Put those waiting to them, most often seen first, each with its change, its reason and its evidence. One that is held back has been seen once: it waits to be seen again, and is shown if the user asks. Adopt or decline with decide_proposal, with the user's words.",
    })
}

/// Write an adopted WorkBook entry into a layer of guidance. Returns the files written.
fn write_entry(project: &Path, settings: &mut Value, dir: &Path, p: &Value, layer: &str) -> Result<Vec<String>, String> {
    let (units, _) = crate::guidance::units(project, settings)?;
    let about = p["about"].as_str().unwrap_or("");
    let unit = units.iter().find(|u| u.name == about).ok_or_else(|| format!("there is no WorkBook called {about} now, so the entry has nowhere to go"))?;
    let (name, entry_kind, title, use_when) = (p["name"].as_str().unwrap_or(""), p["entry_kind"].as_str().unwrap_or(""), p["title"].as_str().unwrap_or(""), p["use_when"].as_str().unwrap_or(""));
    if !plain_name(name) || !plain_name(entry_kind) {
        return Err("the proposal's name and its kind of entry must each be small letters, digits and hyphens".into());
    }
    let book: PathBuf = match layer {
        // What COPE ships: the WorkBook itself. This changes it for every project.
        "shipped" => {
            if unit.layer != "shipped" {
                return Err(format!("the WorkBook {about} is not one COPE ships, so there is no shipped copy of it to change"));
            }
            unit.dir.clone()
        }
        // The project's own layer: a WorkBook of the project's, beside the one it adds to and fitting the same files.
        _ => {
            let folder = dir.join("guidance");
            let book = folder.join(format!("{about}-here"));
            if !book.join("WORKBOOK.md").is_file() {
                fs::create_dir_all(&book).map_err(|e| e.to_string())?;
                let list = |v: &[String]| v.join(", ");
                fs::write(book.join("WORKBOOK.md"), format!(
                    "---\nname: {about}-here\nkind: workbook\nsubject: \"What this project has learned about its {about} work, adopted from Retros on the user's word\"\npurpose: \"Adding to the {about} WorkBook for this project alone\"\napplies_to_files: [{}]\napplies_to_files_where_the_project_has_those: [{}]\nversion: 0.1.0\n---\n\n",
                    list(&unit.applies_to), list(&unit.applies_to_too)
                )).map_err(|e| e.to_string())?;
            }
            let said = folder.to_string_lossy().replace('\\', "/");
            let named = settings["guidance"].as_array().is_some_and(|g| g.iter().any(|s| s["folder"].as_str() == Some(said.as_str())));
            if !named {
                let mut list = settings["guidance"].as_array().cloned().unwrap_or_default();
                list.push(json!({ "layer": "project", "folder": said }));
                settings["guidance"] = json!(list);
            }
            book
        }
    };
    let at = book.join("entries").join(entry_kind).join(format!("{name}.md"));
    if at.exists() {
        return Err(format!("the WorkBook already has an entry called {name}"));
    }
    fs::create_dir_all(at.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&at, format!("# {title}\n\nUse when: {use_when}.\n\n{}\n", p["change"].as_str().unwrap_or("").trim())).map_err(|e| e.to_string())?;
    // The index names it, under a heading for its kind, so that it is found and its use is said.
    let index_at = book.join("WORKBOOK.md");
    let index = fs::read_to_string(&index_at).map_err(|e| e.to_string())?.replace("\r\n", "\n");
    let heading = format!("# {}{}", entry_kind[..1].to_uppercase(), &entry_kind[1..]);
    let line = format!("- {name}: {title} — Use when: {use_when}.");
    let mut lines: Vec<String> = index.trim_end().lines().map(String::from).collect();
    match lines.iter().position(|l| l.trim().eq_ignore_ascii_case(&heading)) {
        Some(h) => {
            let end = lines[h + 1..].iter().position(|l| l.starts_with("# ")).map(|p| h + 1 + p).unwrap_or(lines.len());
            let after = lines[h + 1..end].iter().rposition(|l| l.starts_with("- ")).map(|p| h + 2 + p).unwrap_or(h + 1);
            lines.insert(after, line);
        }
        None => lines.extend(["".to_string(), heading, "".to_string(), line]),
    }
    fs::write(&index_at, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
    // It is adopted only if the guidance still reads, with the entry in it.
    let reads = crate::guidance::units(project, settings).ok().is_some_and(|(units, _)| units.iter().any(|u| u.entries.iter().any(|e| e.id == name && e.kind == entry_kind)));
    if !reads {
        let _ = fs::remove_file(&at);
        let _ = fs::write(&index_at, index);
        return Err("the entry was written and the guidance did not read with it in, so it was taken out again".into());
    }
    Ok(vec![at.to_string_lossy().replace('\\', "/"), index_at.to_string_lossy().replace('\\', "/")])
}

/// Whether a card of a PlayBook can still be read for what it is: a role that may be started, or an agent
/// pattern that is sound.
fn card_reads(book: &Path, rel: &str) -> Result<(), String> {
    let name = rel.rsplit('/').next().unwrap_or(rel).trim_end_matches(".md");
    if rel.starts_with("patterns/") {
        return crate::engine::load(book, name).map(|_| ());
    }
    let text = fs::read_to_string(book.join(rel)).map_err(|e| e.to_string())?.replace("\r\n", "\n");
    if text.split("\n---").next().is_some_and(|front| front.lines().any(|l| l.trim() == "type: Role")) {
        let role = crate::playbook::load(book, name)?;
        if let Some((rule, why)) = crate::playbook::refused(&role) {
            return Err(format!("the role {name} would not be started, under {rule}: {why}"));
        }
    }
    Ok(())
}

// carries out: librarian:a-playbook-change-is-an-override
/// Make an adopted change to a card of the PlayBook. For the project, the changed card is written into the
/// project's own layer, where it stands in place of the PlayBook's for this project alone. For everyone who
/// works by the PlayBook, its own card is changed, unless the PlayBook is pinned: one kept in a repository of its
/// own is never changed in place. Returns the file written.
fn change_card(project: &Path, settings: &Value, p: &Value, layer: &str) -> Result<Vec<String>, String> {
    let own = crate::playbook::own(project, settings)?;
    let name = crate::playbook::name_of(&own);
    let (about, rel, find, change) = (p["about"].as_str().unwrap_or(""), p["card"].as_str().unwrap_or(""), p["find"].as_str().unwrap_or(""), p["change"].as_str().unwrap_or(""));
    if about != name {
        return Err(format!("the proposal changes a PlayBook called {about}, and the PlayBook this project works by now is called {name}"));
    }
    if rel.is_empty() || rel.contains("..") || find.is_empty() {
        return Err("the proposal does not say which card it changes and which words on it".into());
    }
    // What the change is made to: for the project, the card as it is in force now; for everyone, the PlayBook's own.
    let (from, at) = match layer {
        "shipped" => {
            if crate::guidance::pinned(&own)["by"] == "git" {
                return Err(format!("the PlayBook {name} is pinned: it is kept in a repository of its own, at a commit, and is never changed in place. Adopt the change for this project, and send it to the PlayBook's author"));
            }
            (own.join(rel), own.join(rel))
        }
        _ => (crate::playbook::in_force(project, settings)?.0.join(rel), crate::playbook::project_layer(project, &name).join(rel)),
    };
    let as_it_was = fs::read_to_string(&from).map_err(|_| format!("the PlayBook has no card at {rel} now"))?;
    let now = as_it_was.replace("\r\n", "\n");
    if now.matches(find).count() != 1 {
        return Err(format!("the words the proposal says are on the card {rel} are not there now, or are there more than once. The card has changed since the change was proposed"));
    }
    let mut next = now.replacen(find, change, 1);
    if as_it_was.contains("\r\n") {
        next = next.replace('\n', "\r\n");
    }
    let before = fs::read(&at).ok();
    if let Some(parent) = at.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&at, next).map_err(|e| e.to_string())?;
    // It is adopted only if the PlayBook still reads with it in.
    if let Err(why) = crate::playbook::in_force(project, settings).and_then(|(book, _)| card_reads(&book, rel)) {
        match before {
            Some(b) => drop(fs::write(&at, b)),
            None => drop(fs::remove_file(&at)),
        }
        return Err(format!("the card was changed and the PlayBook did not read with it in, so it was put back as it was: {why}"));
    }
    Ok(vec![at.to_string_lossy().replace('\\', "/")])
}

// carries out: librarian:adopts-only-on-the-users-word
/// Adopt or decline a proposal, on the user's own words. An adopted WorkBook entry is written into the layer the
/// user named: the project's own, or what COPE ships. Any other kind of change is recorded as adopted and is not
/// made by the Gate, which says so.
pub fn decide(shared: &Shared, name: &str, decision: &str, words: &str, layer: Option<&str>) -> Result<Value, String> {
    if words.trim().is_empty() {
        return Err("a proposal is adopted or declined on the user's own words, and none was given. The Orc does not decide one on its own account".into());
    }
    if !["adopt", "decline"].contains(&decision) {
        return Err("the decision is `adopt` or `decline`".into());
    }
    let layer = layer.unwrap_or("project");
    if !["project", "shipped"].contains(&layer) {
        return Err("the layer is `project`, for this project alone, or `shipped`, which changes what COPE ships for every project".into());
    }
    let mut gate = lock(shared);
    let (project, dir) = (gate.project.clone(), gate.ledger.dir.clone());
    let mut all = kept(&dir);
    let at = all.iter().position(|p| p["name"] == name).ok_or_else(|| format!("there is no proposal called {name}"))?;
    if !all[at]["decided"].is_null() {
        return Err(format!("the proposal {name} was already decided: {}", all[at]["decided"]["decision"].as_str().unwrap_or("")));
    }
    let (mut applied, mut files, mut note) = (false, Vec::new(), String::new());
    if decision == "adopt" {
        if all[at]["kind"] == "workbook entry" {
            let mut settings = gate.settings.clone();
            files = write_entry(&project, &mut settings, &dir, &all[at], layer)?;
            if settings != gate.settings {
                fs::write(project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&settings).unwrap_or_default()).map_err(|e| format!("the settings could not be written: {e}"))?;
                gate.settings = settings;
            }
            applied = true;
            note = match layer {
                "shipped" => "The entry is in the WorkBook COPE ships. Every project is given it from now on.".to_string(),
                _ => "The entry is in this project's own layer of guidance, kept in the Gate's folder. Only this project is given it.".to_string(),
            };
        } else if all[at]["kind"] == "playbook change" {
            files = change_card(&project, &gate.settings, &all[at], layer)?;
            applied = true;
            note = match layer {
                "shipped" => "The PlayBook's own card was changed. Everyone who works by this PlayBook is given it from now on.".to_string(),
                _ => "The changed card is in this project's own layer of the PlayBook, kept in the Gate's folder. It stands in place of the PlayBook's own card for this project alone.".to_string(),
            };
        } else {
            note = format!("The Gate cannot make a {} itself yet. It is recorded as adopted, and is to be made by hand.", all[at]["kind"].as_str().unwrap_or("change of this kind"));
        }
    }
    all[at]["decided"] = json!({ "decision": decision, "users_words": words, "when": crate::clock::iso_now(), "layer": if decision == "adopt" && applied { json!(layer) } else { Value::Null }, "made_by_the_gate": applied, "files": files });
    keep_all(&dir, &all)?;
    let _ = gate.ledger.add(senders::LIBRARY, kinds::PROPOSAL_DECIDED, json!({ "name": name, "decision": decision, "users_words": words, "made_by_the_gate": applied, "files": files }));
    Ok(json!({ "proposal": name, "decision": decision, "made_by_the_gate": applied, "files": files, "note": note }))
}

#[cfg(test)]
mod tests {
    use super::*;

    // shows: librarian:a-playbook-change-is-an-override
    #[test]
    fn a_change_to_the_playbook_is_the_projects_own_and_a_pinned_playbook_is_never_changed_in_place() {
        let home = std::env::temp_dir().join(format!("cope-playbook-change-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let (project, book) = (home.join("project"), home.join("book"));
        fs::create_dir_all(book.join("work")).unwrap();
        fs::create_dir_all(&project).unwrap();
        fs::write(book.join("PLAYBOOK.md"), "---\ntype: PlayBook\nname: ours\nversion: 1.0.0\n---\n\n# What every role holds to\n\nBe plain.\n").unwrap();
        let card = book.join("work").join("reader.md");
        fs::write(&card, "---\ntype: Role\nrole: reader\nwriting: none\nworktree: none\ntools: [report]\nsession: fresh\nneeds: [question]\ntier: low\nreturns: [outcome]\n---\n\n# Reader\n\nReads one file.\n").unwrap();
        let settings = json!({ "playbook": book });
        let change = |find: &str, to: &str| json!({ "about": "ours", "card": "work/reader.md", "find": find, "change": to });
        let in_force = || crate::playbook::load(&crate::playbook::in_force(&project, &settings).unwrap().0, "reader").unwrap().guidance;

        // For this project: the changed card is the project's own, and the PlayBook's is as it was.
        let files = change_card(&project, &settings, &change("Reads one file.", "Reads one file, and says which."), "project").unwrap();
        assert!(files[0].ends_with(".cope/gate/playbooks/ours/work/reader.md"), "{files:?}");
        assert!(fs::read_to_string(&card).unwrap().ends_with("Reads one file.\n"));
        assert!(in_force().contains("Reads one file, and says which."));
        // A second change is made to the card as it is in force here, so the first is kept.
        change_card(&project, &settings, &change("and says which.", "and says which and why."), "project").unwrap();
        assert!(in_force().contains("Reads one file, and says which and why."));
        // Words that are no longer on the card are not changed, and that is said.
        assert!(change_card(&project, &settings, &change("Reads one file.", "Other."), "project").unwrap_err().contains("are not there now"));
        // A change that would leave a role the Gate would not start is put back as it was.
        let broken = change_card(&project, &settings, &change("tools: [report]", "tools: [report, write]"), "project").unwrap_err();
        assert!(broken.contains("did not read with it in") && broken.contains("R2"), "{broken}");
        assert!(in_force().contains("Reads one file, and says which and why."));

        // For everyone who works by the PlayBook: its own card is changed, where the PlayBook is not pinned.
        change_card(&project, &settings, &change("Reads one file.", "Reads one file at a time."), "shipped").unwrap();
        assert!(fs::read_to_string(&card).unwrap().ends_with("Reads one file at a time.\n"));
        // A PlayBook kept in a repository of its own is pinned. It is never changed in place.
        crate::git::run(&book, &["init", "-q"]).unwrap();
        let no = change_card(&project, &settings, &change("Reads one file at a time.", "Other."), "shipped").unwrap_err();
        assert!(no.contains("is pinned") && no.contains("send it to the PlayBook's author"), "{no}");
        assert!(fs::read_to_string(&card).unwrap().ends_with("Reads one file at a time.\n"));
        let _ = fs::remove_dir_all(&home);
    }
}
