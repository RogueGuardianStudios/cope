//! The engine: moves one piece of work through an agent pattern.
//!
//! An agent pattern is data, kept in a PlayBook: slots, and for what comes back from them, what happens next.
//! Agents fill the slots and make every judgement inside them. This moves the work from slot to slot, and decides
//! nothing about the work: it reads the outcome a slot returned, which is one word, and a count of the rounds
//! left, and follows what the pattern says for those. No agent starts another, and none decides when a cycle is over.
//!
//! Each move is written to the log as a token: where the work now is, what came of the slots that just finished,
//! and the token it came from. A task's tokens are its trail.

use crate::dispatch::{self, Ask};
use crate::gate::{lock, strings, Run, Shared};
use crate::names::{kinds, senders, COULD_NOT_START, DROPPED, DROP_THE_STEP, RUN_THE_CHECKS_AGAIN, START_IT_AGAIN, STEP_WAITS};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::ledger::{Ledger, Query};

/// The bytes of parts and side files the engine's own readers have read since the count was last reset, in this
/// process. They are counted under the Gate's holding, where the Ledger's count moves for no other reader.
static READ_BY_THE_ENGINE: AtomicU64 = AtomicU64::new(0);

/// For tests: the bytes the engine's readers have read of the record since `reset_bytes_read`.
pub fn bytes_read() -> u64 {
    READ_BY_THE_ENGINE.load(Ordering::SeqCst)
}

/// For tests: start the count of the engine's reads again from nothing.
pub fn reset_bytes_read() {
    READ_BY_THE_ENGINE.store(0, Ordering::SeqCst);
}

/// The whole entries a query asks for, with the bytes read for them added to the engine's count.
fn entries_of(ledger: &Ledger, q: &Query) -> Vec<Value> {
    let before = crate::ledger::bytes_read();
    let out = ledger.select_entries(q);
    READ_BY_THE_ENGINE.fetch_add(crate::ledger::bytes_read().saturating_sub(before), Ordering::SeqCst);
    out
}

/// The index views of every task entry: what each session was started with, as far as the index holds it. No byte of
/// the record is read.
fn task_views(ledger: &Ledger) -> Vec<Value> {
    ledger.select_views(&Query::all().kind(kinds::TASK))
}

/// The whole task entries of the sessions given, in order of their numbers, and no other entry.
fn tasks_of(ledger: &Ledger, sessions: &[&str]) -> Vec<Value> {
    let mut seen = BTreeSet::new();
    let mut out: Vec<Value> = sessions.iter().filter(|s| seen.insert(**s)).flat_map(|s| entries_of(ledger, &Query::all().session(s).kind(kinds::TASK))).collect();
    out.sort_by_key(|e| e["n"].as_u64().unwrap_or(0));
    out
}

/// How many times a way back may be taken where the settings do not say.
const ROUNDS: u64 = 2;

fn set(v: &Value) -> BTreeSet<String> {
    strings(v).into_iter().collect()
}

/// What is wrong with a pattern as it is written, if anything. This is the least a pattern must be to be run at
/// all. Whether it can always finish is a larger question, for a tool that reads it as a net.
pub fn check(def: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let slots: Vec<String> = def["slots"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    if slots.is_empty() {
        problems.push("it has no slots".to_string());
    }
    let known = |s: &String| slots.contains(s);
    for (name, slot) in def["slots"].as_object().into_iter().flatten() {
        if slot["role"].is_string() == slot["action"].is_string() {
            problems.push(format!("the slot {name} must be filled by a role or be an action of the Gate, and not both"));
        }
        if let Some(other) = strings(&slot["given"]).iter().find(|g| !slots.contains(g)) {
            problems.push(format!("the slot {name} is given what {other} returned, and {other} is not a slot"));
        }
        if let Some(of) = slot["in_worktree_of"].as_str() {
            if !slots.iter().any(|s| s == of) {
                problems.push(format!("the slot {name} works in the worktree of {of}, which is not a slot"));
            }
        }
    }
    let start = strings(&def["start"]);
    if start.is_empty() || !start.iter().all(known) {
        problems.push("it does not say which of its slots it starts with".to_string());
    }
    let counts: Vec<String> = def["counts"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let moves = def["moves"].as_array().cloned().unwrap_or_default();
    let mut last_for: HashMap<BTreeSet<String>, bool> = HashMap::new();
    for (i, m) in moves.iter().enumerate() {
        let at = format!("move {}", i + 1);
        let after = strings(&m["after"]);
        if after.is_empty() || !after.iter().all(known) {
            problems.push(format!("{at} does not say which slots it comes after"));
        }
        let ways = ["start", "end", "end_as", "resume"].iter().filter(|k| !m[**k].is_null()).count();
        if ways != 1 {
            problems.push(format!("{at} must do one thing: start slots, resume one, or end"));
        }
        if !strings(&m["start"]).iter().all(known) || m["resume"].as_str().is_some_and(|s| !known(&s.to_string())) || m["end_as"].as_str().is_some_and(|s| !after.iter().any(|a| a == s)) {
            problems.push(format!("{at} names a slot that is not there, or not one it comes after"));
        }
        if let Some(c) = m["taking"].as_str() {
            if !counts.iter().any(|k| k == c) {
                problems.push(format!("{at} takes from the count {c:?}, which the pattern does not give"));
            }
        }
        if !m["telling"].is_null() && m["telling"] != "raw results" {
            problems.push(format!("{at} tells the resumed slot something the Gate does not know how to say"));
        }
        if m["if"].as_object().is_some_and(|o| o.keys().any(|k| !after.contains(k))) {
            problems.push(format!("{at} looks at the outcome of a slot it does not come after"));
        }
        // The last move for a set of slots is the one that is left when no other fits.
        last_for.insert(after.into_iter().collect(), m["if"].is_null() && m["taking"].is_null());
    }
    for (after, open) in last_for {
        if !open {
            problems.push(format!("what comes back from {} may have no way on: the last move for it has a condition", after.into_iter().collect::<Vec<_>>().join(" and ")));
        }
    }
    problems
}

/// The names of a PlayBook's patterns.
pub fn names(playbook: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(playbook.join("patterns")).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".md").map(String::from))
        .filter(|n| n != "index")
        .collect();
    found.sort();
    found
}

/// What reading one of a PlayBook's patterns as a net says of it: that it is sound and how large, or what is wrong.
pub fn said_of(playbook: &Path, name: &str) -> Result<String, String> {
    read_file(playbook, name).and_then(|def| shut_in(playbook, name, &def).and_then(|_| judge(name, &def)))
}

/// What is wrong with a pattern for the roles its PlayBook's cards now give its slots, said as a pattern that cannot
/// be run. Not kept with the reading, since a card may change while the pattern does not.
///
/// Beside what the net's reading finds: a slot filled by a role whose card names a tool of the Claude program's own
/// must be screened, by a slot given what it returns and filled by a role with no tool but the one that hands in its
/// report (spec 07, B6).
fn shut_in(playbook: &Path, name: &str, def: &Value) -> Result<(), String> {
    let mut problems = crate::net::shut_in(playbook, def);
    // Each slot to be screened, with the slots that screen it.
    let mut screened: std::collections::BTreeMap<String, BTreeSet<String>> = std::collections::BTreeMap::new();
    for (slot, d) in def["slots"].as_object().into_iter().flatten() {
        let Some(card) = d["role"].as_str().and_then(|role| crate::playbook::load(playbook, role).ok()) else { continue };
        if card.program_tools.is_empty() {
            continue;
        }
        let screeners = dispatch::screeners_of(playbook, def, slot);
        if !screeners.is_empty() {
            screened.insert(slot.clone(), screeners.iter().cloned().collect());
        }
        if screeners.is_empty() {
            problems.push(dispatch::no_screener(slot, &card.name, &card.program_tools));
        }
        // What it returns is handed only to the slots that screen it: no other slot is given it, and no move
        // resumes another slot with it.
        let only = dispatch::only_screened(slot, &card.name, &card.program_tools, &screeners);
        for (other, o) in def["slots"].as_object().into_iter().flatten() {
            if other != slot && !screeners.contains(other) && strings(&o["given"]).iter().any(|g| g == slot) {
                problems.push(format!("the slot {other} is given what {slot} returned, and is not a slot that screens it. {only}"));
            }
        }
        // And no action of the Gate's acts on it, since what it finds in it is handed on as the action's own.
        for (other, o) in def["slots"].as_object().into_iter().flatten() {
            if o["action"].is_string() && acted_on(def, other).iter().any(|a| a == slot) {
                problems.push(format!("the slot {other} is an action of the Gate that acts on what {slot} returned, and an action is not a slot that screens it. {only}"));
            }
        }
        for (i, m) in def["moves"].as_array().into_iter().flatten().enumerate() {
            let Some(resumed) = m["resume"].as_str() else { continue };
            if resumed != slot && !screeners.iter().any(|s| s == resumed) && strings(&m["with"]).iter().any(|w| w == slot) {
                problems.push(format!("move {} resumes {resumed} with what {slot} returned, and {resumed} is not a slot that screens it. {only}", i + 1));
            }
        }
    }
    // And on every way through it, what such a slot returned is screened before anything else is done with the step.
    // Only a pattern that is well formed can be walked; one that is not is refused by its judging.
    if !screened.is_empty() && check(def).is_empty() {
        problems.extend(crate::net::unscreened_ways(def, &screened));
    }
    if problems.is_empty() { Ok(()) } else { Err(format!("the agent pattern {name} cannot be run: {}", problems.join("; "))) }
}

/// The slots an action of the Gate's acts on: each its slot names, by any key but the action's own and its outcomes, as
/// the net reads them.
fn acted_on(def: &Value, slot: &str) -> Vec<String> {
    let d = &def["slots"][slot];
    d.as_object().into_iter().flatten()
        .filter(|(k, _)| !["action", "outcomes"].contains(&k.as_str()))
        .filter_map(|(_, v)| v.as_str().map(String::from))
        .filter(|s| def["slots"].get(s).is_some())
        .collect()
}

/// A pattern as it is written in a PlayBook: the one block of JSON in `patterns/<name>.md`. Nothing is judged here.
pub fn read_file(playbook: &Path, name: &str) -> Result<Value, String> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return Err(format!("{name:?} is not the name of a pattern"));
    }
    let text = std::fs::read_to_string(playbook.join("patterns").join(format!("{name}.md"))).map_err(|_| format!("the PlayBook has no agent pattern called {name}"))?;
    let text = text.replace("\r\n", "\n");
    let block = text.split_once("```json\n").and_then(|(_, rest)| rest.split_once("\n```")).map(|(b, _)| b).ok_or_else(|| format!("the agent pattern {name} holds no pattern"))?;
    let def: Value = serde_json::from_str(block).map_err(|e| format!("the agent pattern {name} cannot be read: {e}"))?;
    Ok(def)
}

/// The hash a pattern is known by: of its contents, and of nothing else. The words around the block on its card,
/// the spacing of the block and the order its keys are written in do not change it. Anything the Gate would act
/// on does.
pub fn hash_of(def: &Value) -> String {
    crate::secret::hex(&Sha256::digest(def.to_string().as_bytes()))
}

/// Whether a pattern may be run: that it is well formed, and then, with every way through it tried, that work can
/// never be stuck in it. Ok is what the reading found, in a line; Err is what is wrong.
pub fn judge(name: &str, def: &Value) -> Result<String, String> {
    let mut problems = check(def);
    if problems.is_empty() {
        let reading = crate::net::read(def);
        if reading.problems.is_empty() {
            return Ok(reading.said());
        }
        problems = reading.problems;
    }
    Err(format!("the agent pattern {name} cannot be run: {}", problems.join("; ")))
}

/// Read a pattern from a PlayBook and judge it, with nothing kept. For the command line.
pub fn load(playbook: &Path, name: &str) -> Result<Value, String> {
    let def = read_file(playbook, name)?;
    shut_in(playbook, name, &def)?;
    judge(name, &def).map(|_| def)
}

/// A pattern for the Gate to run, and its hash. The file is read every time, since it may have changed. It is
/// judged only the first time its contents are seen: what was found is kept by the hash, and written to the log
/// once. It is never kept by the pattern's name, so a pattern that was sound and has been changed is read again.
pub fn pattern(shared: &Shared, playbook: &Path, name: &str) -> Result<(Value, String), String> {
    let def = read_file(playbook, name)?;
    shut_in(playbook, name, &def)?;
    let hash = hash_of(&def);
    if let Some(found) = lock(shared).readings.get(&hash) {
        return found.clone().map(|_| (def, hash));
    }
    let found = judge(name, &def);
    let mut g = lock(shared);
    // Another step may have read the same contents in the meantime. Then it is already written down.
    if !g.readings.contains_key(&hash) {
        let (version, stamp) = crate::identity();
        let said = match &found { Ok(said) => said, Err(why) => why };
        let _ = g.ledger.add(senders::GATE, kinds::PATTERN_READ, json!({ "pattern": name, "hash": hash, "verdict": if found.is_ok() { "sound" } else { "refused" }, "said": said, "version": version, "stamp": stamp }));
        g.readings.insert(hash.clone(), found.clone());
    }
    found.map(|_| (def, hash))
}

/// At a start, take from the log what earlier runs found sound, so that it is not read again. Only what the same
/// build of the Gate found is taken: the reading is code, and a later Gate may be stricter. What was refused is
/// never taken, so it is read again.
pub fn recall(gate: &mut crate::gate::Gate, version: &str, stamp: &str) {
    for e in entries_of(&gate.ledger, &Query::all().kind(kinds::PATTERN_READ)).iter() {
        let b = &e["body"];
        if b["verdict"] == "sound" && b["version"] == version && b["stamp"] == stamp {
            if let (Some(hash), Some(said)) = (b["hash"].as_str(), b["said"].as_str()) {
                gate.readings.insert(hash.to_string(), Ok(said.to_string()));
            }
        }
    }
}

// carries out: return:one-word-outcome
/// What a slot's Runner returned, as the one word the pattern routes on. A session that handed in a report never routes
/// as having none, whatever its report says: where its outcome is no word it may route on, not a string or the word for
/// no report, the engine gives it its own word (spec 07, B6).
fn outcome_of(gate: &crate::gate::Gate, session: &str) -> String {
    match gate.session(session) {
        Ok(s) if s.marked => "marked".to_string(),
        Ok(s) => match &s.report {
            Some(report) => report["outcome"].as_str().filter(|word| *word != crate::net::NO_REPORT).unwrap_or(crate::names::REPORTED_WITH_NO_OUTCOME).to_string(),
            None => crate::net::NO_REPORT.to_string(),
        },
        Err(_) => crate::net::NO_REPORT.to_string(),
    }
}

/// Write a token: the work has moved. Returns its number.
fn token(gate: &mut crate::gate::Gate, run_id: &str, more: Value) -> u64 {
    let run = &gate.runs[run_id];
    let mut body = json!({
        "pattern": run.pattern, "pattern_hash": run.pattern_hash, "ticket": run.ticket, "from": if run.token == 0 { Value::Null } else { json!(run.token) },
        "sessions": run.sessions, "rounds_left": run.counts,
    });
    for (k, v) in more.as_object().into_iter().flatten() {
        body[k] = v.clone();
    }
    let n = gate.ledger.add(run_id, kinds::TOKEN, body).unwrap_or(0);
    gate.runs.get_mut(run_id).unwrap().token = n;
    n
}

// carries out: tracker:decision-tickets
/// Put a task through an agent pattern. Nothing is built from a decision ticket, so a step on one is refused
/// here, before a step is kept or a token written, whatever the pattern. Any other ticket is left to the start of
/// each Runner the step asks for.
pub fn start(shared: &Shared, pattern: &str, ticket: Option<&str>, question: Option<&str>, notes: &Value, pointers: &[String]) -> Result<Value, String> {
    let (project, settings, store) = {
        let g = lock(shared);
        (g.project.clone(), g.settings.clone(), g.tickets.clone())
    };
    // The Gate is not held while the Tracker is asked.
    if let Some((name, found)) = ticket.and_then(|name| store.get(name).ok().map(|found| (name, found))) {
        if crate::tracker::is_decision(&found) {
            return Err(format!("the ticket {name}, {}, is a decision ticket, and nothing is built from one: no step is started on it", found["name"]));
        }
    }
    let (book, _) = crate::playbook::in_force(&project, &settings)?;
    let (def, hash) = self::pattern(shared, &book, pattern)?;
    let counts: HashMap<String, u64> = def["counts"].as_object().into_iter().flatten().map(|(name, key)| (name.clone(), key.as_str().and_then(|k| settings[k].as_u64()).unwrap_or(ROUNDS))).collect();
    let first = strings(&def["start"]);
    let id = {
        let mut g = lock(shared);
        let id = format!("step-{}", g.ledger.number + 1);
        g.runs.insert(id.clone(), Run {
            id: id.clone(), pattern: pattern.to_string(), pattern_hash: hash, def, ticket: ticket.map(String::from), question: question.map(String::from), notes: notes.clone(), pointers: pointers.to_vec(),
            sessions: HashMap::new(), outcomes: HashMap::new(), details: HashMap::new(), waiting: Vec::new(), finished: Vec::new(), counts, ended: None, why: None, token: 0, firing: false,
            could_not_start: Vec::new(), waits: None,
        });
        token(&mut g, &id, json!({ "then": { "start": first } }));
        id
    };
    go(shared, &id, Next::Start(first.clone()));
    Ok(json!({ "step": id, "pattern": pattern, "started": first }))
}

enum Next {
    Start(Vec<String>),
    /// The slot to resume, the slots whose word it is given, and whether that word is the raw results of checks.
    Resume(String, Vec<String>, bool),
    /// The outcome, why, and whether the token for it is already written.
    End(String, Option<String>, bool),
}

/// Carry out what a move says, and every move that follows at once from it.
fn go(shared: &Shared, id: &str, mut next: Next) {
    loop {
        match next {
            Next::End(outcome, why, written) => {
                let mut g = lock(shared);
                if !written {
                    token(&mut g, id, json!({ "then": { "end": outcome }, "why": why }));
                }
                let run = g.runs.get_mut(id).unwrap();
                run.ended = Some(outcome.clone());
                run.why = why.clone();
                let (pattern, ticket) = (run.pattern.clone(), run.ticket.clone());
                g.event(id, "a step has ended", json!({ "pattern": pattern, "ticket": ticket, "outcome": outcome, "why": why }));
                drop(g);
                shared.1.notify_all();
                return;
            }
            Next::Start(slots) => {
                lock(shared).runs.get_mut(id).unwrap().firing = true;
                if let Err(why) = fire(shared, id, &slots) {
                    next = Next::End("failed".into(), Some(why), false);
                    continue;
                }
            }
            Next::Resume(slot, with, raw) => {
                lock(shared).runs.get_mut(id).unwrap().firing = true;
                let of = |s: Option<&String>| s.and_then(|s| lock(shared).runs[id].sessions.get(s).cloned());
                let maker = of(Some(&slot)).unwrap_or_default();
                // A session given a tool of the Claude program's is handed no other slot's report (decision 50).
                let given_tools = !dispatch::program_tools_of(&task_views(&lock(shared).ledger), &maker).is_empty();
                // Spec 07, B6: what each slot it is resumed with returned goes through the one check, judged on the
                // record as it is now: the tools each session was started with, and not the cards as they are.
                let (handed, screens) = {
                    let g = lock(shared);
                    let sessions: Vec<(String, String)> = with.iter().filter_map(|w| g.runs[id].sessions.get(w).map(|s| (w.clone(), s.clone()))).collect();
                    let involved: Vec<&str> = sessions.iter().map(|(_, s)| s.as_str()).chain(std::iter::once(maker.as_str())).collect();
                    let entries = tasks_of(&g.ledger, &involved);
                    let handed = sessions.iter().try_for_each(|(w, s)| crate::research::may_hand(&entries, s, w, crate::research::To::Resumed(&maker)));
                    let unscreened = crate::research::unscreened_sessions(&task_views(&g.ledger));
                    (handed, sessions.into_iter().filter(|(_, s)| unscreened.contains(s)).map(|(_, s)| s).collect::<Vec<_>>())
                };
                let resumed = if let Err(why) = handed {
                    Err(why)
                } else if given_tools {
                    Err(format!("the slot {slot} was given tools of the Claude program's own, and is not resumed with what other slots returned"))
                } else if raw {
                    // What a check showed is given as the Gate captured it, and never as anyone's account of it.
                    dispatch::fix_round(shared, &maker, &of(with.first()).unwrap_or_default(), of(with.get(1)).as_deref())
                } else {
                    dispatch::resume_screening(shared, &maker, &said_by(shared, id, &with), &screens)
                };
                match resumed {
                    Ok(v) => {
                        let mut g = lock(shared);
                        let run = g.runs.get_mut(id).unwrap();
                        run.sessions.insert(slot.clone(), v["session"].as_str().unwrap_or("").to_string());
                        run.waiting.push(slot);
                    }
                    Err(why) => {
                        next = Next::End("failed".into(), Some(why), false);
                        continue;
                    }
                }
            }
        }
        // A Runner may have ended before it was written down as started. It is settled here, so nothing is missed.
        let stragglers: Vec<String> = {
            let g = lock(shared);
            let run = &g.runs[id];
            run.waiting.iter().filter(|slot| run.sessions.get(*slot).is_some_and(|s| g.session(s).is_ok_and(|s| s.closed))).cloned().collect()
        };
        for slot in stragglers {
            let session = lock(shared).runs[id].sessions.get(&slot).cloned().unwrap_or_default();
            if let Some(why) = ended_on_a_local_address(shared, &session) {
                lock(shared).runs.get_mut(id).unwrap().firing = false;
                return fail_on(shared, id, &slot, &session, why);
            }
            settle(shared, id, &slot);
        }
        // Only now may what has finished be acted on. A Runner that ended while others of its move were still
        // being started must not be taken for the whole of that move.
        lock(shared).runs.get_mut(id).unwrap().firing = false;
        match decide(shared, id) {
            Some(n) => next = n,
            None => return,
        }
    }
}

/// What some slots returned, set out for another to read: each one's report, whole.
fn returned(shared: &Shared, id: &str, slots: &[String]) -> String {
    let g = lock(shared);
    let run = &g.runs[id];
    slots.iter().filter_map(|slot| {
        // A slot that is an action of the Gate has no report. What the Gate found in carrying it out is given.
        if run.def["slots"][slot]["action"].is_string() {
            let found = run.details.get(slot)?;
            return Some(format!("## What the Gate found\n\n```json\n{}\n```", serde_json::to_string_pretty(found).unwrap_or_default()));
        }
        let report = run.sessions.get(slot).and_then(|s| g.session(s).ok()).and_then(|s| s.report.clone())?;
        Some(format!("## What the {slot} returned\n\n```json\n{}\n```", serde_json::to_string_pretty(&report).unwrap_or_default()))
    }).collect::<Vec<_>>().join("\n\n")
}

/// What a resumed slot is told: what the slots that looked at its work returned.
fn said_by(shared: &Shared, id: &str, with: &[String]) -> String {
    format!("What you handed in was looked at.\n\n{}\n\nTake it into account, and hand in your report again, in the same shape.", returned(shared, id, with))
}

/// Start each slot: a Runner in its role, or an action of the Gate, which is carried out at once.
fn fire(shared: &Shared, id: &str, slots: &[String]) -> Result<(), String> {
    for slot in slots {
        let (def, ticket, note, snapshot) = {
            let g = lock(shared);
            let run = &g.runs[id];
            let note = run.notes[slot].as_str().map(String::from).or_else(|| run.question.clone());
            (run.def["slots"][slot].clone(), run.ticket.clone(), note, json!({ "step": id, "ticket": run.ticket, "sessions": run.sessions }))
        };
        if let Some(action) = def["action"].as_str() {
            let act = lock(shared).actions.get(action).copied().ok_or_else(|| format!("the Gate has no action called {action}"))?;
            // Spec 07, B6: an action acts on no slot's report that is held as unscreened, by the record. What it found
            // would be handed on as its own.
            {
                let g = lock(shared);
                let whole = &g.runs[id].def;
                let acted: Vec<String> = acted_on(whole, slot).into_iter().filter_map(|other| g.runs[id].sessions.get(&other).cloned()).collect();
                let entries = tasks_of(&g.ledger, &acted.iter().map(String::as_str).collect::<Vec<_>>());
                for other in acted_on(whole, slot) {
                    if let Some(session) = g.runs[id].sessions.get(&other) {
                        crate::research::may_hand(&entries, session, &other, crate::research::To::Other(&format!("the action {action} of the slot {slot}")))?;
                    }
                }
            }
            let (outcome, detail) = act(shared, &snapshot, &def);
            let mut g = lock(shared);
            let run = g.runs.get_mut(id).unwrap();
            run.outcomes.insert(slot.clone(), outcome);
            run.details.insert(slot.clone(), detail);
            run.finished.push(slot.clone());
            continue;
        }
        let of = match def["in_worktree_of"].as_str() {
            Some(other) => Some(snapshot["sessions"][other].as_str().ok_or_else(|| format!("the slot {slot} works in the worktree of {other}, which has not been started"))?.to_string()),
            None => None,
        };
        // A slot may be given what another returned, and is given nothing else of it: not its reasoning, and not
        // what it did on the way.
        // It is handed under the slot's note, and not to a role whose card names a tool of the Claude program's
        // (decision 50), though the pattern was sound when the step began: that is judged on the one reading of the
        // card the start is made from.
        let given = returned(shared, id, &strings(&def["given"]));
        // Each slot it is given whose report is held as unscreened, by the record (spec 07, B6): the start puts each to
        // the one check.
        let (pointers, whole, screens) = {
            let g = lock(shared);
            let unscreened = crate::research::unscreened_sessions(&task_views(&g.ledger));
            let screens: Vec<(String, String)> = strings(&def["given"]).into_iter().filter_map(|other| g.runs[id].sessions.get(&other).filter(|s| unscreened.contains(*s)).map(|s| (other.clone(), s.clone()))).collect();
            (g.runs[id].pointers.clone(), g.runs[id].def.clone(), screens)
        };
        // Started as a slot of this pattern, which is how a role whose card names a tool of the Claude program's is
        // started, and then only beside a reader that screens its report (spec 07, B6).
        let started = dispatch::start_in_slot(shared, &Ask { role: def["role"].as_str().unwrap_or(""), ticket: ticket.as_deref(), question: note.as_deref(), worktree_of: of.as_deref(), pointers: if pointers.is_empty() { None } else { Some(&pointers) }, hand_in: None, one_tier_up: false }, &given, &whole, slot, &screens)?;
        let mut g = lock(shared);
        let run = g.runs.get_mut(id).unwrap();
        run.sessions.insert(slot.clone(), started["session"].as_str().unwrap_or("").to_string());
        run.waiting.push(slot.clone());
    }
    Ok(())
}

/// What each check of a session's ticket that it asked for and that could not start was told, in plain words: the
/// check, and the cause recorded against it. Such a result is found by its ending (spec 07, A4).
fn checks_that_could_not_start(g: &crate::gate::Gate, session: &str) -> Vec<String> {
    entries_of(&g.ledger, &Query::all().session(session).kind(kinds::RESULT)).iter().filter(|e| e["body"]["ending"] == COULD_NOT_START).map(|e| {
        let b = &e["body"];
        let args = strings(&b["check"]["args"]).iter().map(|a| format!("{a:?}")).collect::<Vec<_>>().join(" ");
        format!("the check {} {args} {COULD_NOT_START}: {}", b["check"]["program"].as_str().unwrap_or(""), b["could_not_start"]["windows_said"].as_str().unwrap_or(""))
    }).collect()
}

/// The word that starts a held slot again: 'start it again' where its Runner could not start, and 'run the checks
/// again' where a check it ran could not.
fn word_for(g: &crate::gate::Gate, session: &str) -> &'static str {
    if g.session(session).is_ok_and(|s| s.could_not_start.is_some()) { START_IT_AGAIN } else { RUN_THE_CHECKS_AGAIN }
}

/// The words a waiting step can be given back: its own, by what it holds, and 'drop the step'.
fn words_of(g: &crate::gate::Gate, run: &Run) -> Vec<&'static str> {
    let mut words: Vec<&'static str> = Vec::new();
    for (_, session) in &run.could_not_start {
        let word = word_for(g, session);
        if !words.contains(&word) {
            words.push(word);
        }
    }
    words.push(DROP_THE_STEP);
    words
}

/// A slot's Runner has ended: its outcome is taken down, and it is no longer waited for. A Runner that could not
/// start returned nothing the pattern can route on: its slot is held for the user's word instead, whatever the
/// pattern, and the step goes no further on it. So is a slot that works in another's worktree, where a check of the
/// step's ticket it ran could not start: its slot can be filled afresh on the same work, and nothing that came of it
/// is counted, so no fix round is spent on it (spec 07, A4).
fn settle(shared: &Shared, id: &str, slot: &str) {
    let mut g = lock(shared);
    let Some(session) = g.runs[id].sessions.get(slot).cloned() else { return };
    let outcome = outcome_of(&g, &session);
    let on_the_same_work = g.runs[id].ticket.is_some() && g.runs[id].def["slots"][slot]["in_worktree_of"].is_string();
    // Spec 07, B11: a session taken up at the stop of a research Runner that could not start is no slot to start again:
    // there is no report, and the step goes on as on any slot that returned none.
    let taken_up = crate::research::taken_up_from(&g.ledger.select_views(&Query::all().session(&session).kind(kinds::TASK)), &session).is_some();
    let could_not = !taken_up && (g.session(&session).is_ok_and(|s| s.could_not_start.is_some()) || (on_the_same_work && !checks_that_could_not_start(&g, &session).is_empty()));
    let run = g.runs.get_mut(id).unwrap();
    if let Some(at) = run.waiting.iter().position(|s| s == slot) {
        run.waiting.remove(at);
        if could_not {
            run.could_not_start.push((slot.to_string(), session));
            return;
        }
        run.outcomes.insert(slot.to_string(), outcome);
        run.finished.push(slot.to_string());
    }
}

// carries out: dispatcher:starts-the-playbooks-runners
/// Once nothing else of a move is waited for, a step one of whose Runners could not start ends on the words, with
/// the cause, and waits for the user's word. It has not ended: nothing of it is closed for good, and no count of it
/// is taken from. Written down as a token, and told to the Orc.
fn wait_for_the_user(shared: &Shared, id: &str) {
    let mut g = lock(shared);
    let run = &g.runs[id];
    // Two Runners ending at once may both find the step with nothing left to wait for. It waits once.
    if run.waits.is_some() || run.ended.is_some() || run.could_not_start.is_empty() {
        return;
    }
    let held = run.could_not_start.clone();
    let words = words_of(&g, run);
    let cause = |session: &str| match g.session(session) {
        Ok(s) if s.could_not_start.is_some() => s.cause.clone().unwrap_or_else(|| COULD_NOT_START.to_string()),
        _ => checks_that_could_not_start(&g, session).join("; "),
    };
    let why = match held.as_slice() {
        [(_, session)] => cause(session),
        many => many.iter().map(|(slot, session)| format!("the {slot}: {}", cause(session))).collect::<Vec<_>>().join("; "),
    };
    let slots: Vec<String> = held.iter().map(|(slot, _)| slot.clone()).collect();
    token(&mut g, id, json!({ "then": { "wait": COULD_NOT_START }, "why": why, "could_not_start": slots }));
    let run = g.runs.get_mut(id).unwrap();
    run.waits = Some(why.clone());
    let (pattern, ticket) = (run.pattern.clone(), run.ticket.clone());
    g.event(id, STEP_WAITS, json!({ "pattern": pattern, "ticket": ticket, "outcome": COULD_NOT_START, "why": why, "slots": slots, "words": words }));
    drop(g);
    shared.1.notify_all();
}

// carries out: dispatcher:starts-the-playbooks-runners
/// The user's word for a step that waits on 'could not start', given by the Orc with the user's own words, which the
/// record keeps. 'Start it again' starts each slot whose Runner could not start afresh, as a new Runner, and the step
/// goes on from there as its pattern says. No count is taken from.
pub fn answer(shared: &Shared, id: &str, word: &str, users_words: &str) -> Result<Value, String> {
    if users_words.trim().is_empty() {
        return Err("a step is given the user's word only with the user's own words, and none were given. Nothing was done".into());
    }
    let slots = {
        let mut g = lock(shared);
        let run = g.runs.get(id).ok_or_else(|| format!("there is no step called {id}"))?;
        if run.waits.is_none() {
            return Err(format!("the step {id} is not waiting for the user's word. Nothing was done"));
        }
        if word == DROP_THE_STEP {
            drop(g);
            return drop_the_step(shared, id, users_words);
        }
        // The words are the step's own: 'start it again' for a Runner that could not start, 'run the checks again'
        // for a check that could not, and either starts the held slots afresh.
        let words = words_of(&g, run);
        if word == DROP_THE_STEP || !words.contains(&word) {
            return Err(format!("{word:?} is not a word the Gate can carry out for this step: say {}. Nothing was done", words.iter().map(|w| format!("{w:?}")).collect::<Vec<_>>().join(" or ")));
        }
        let slots: Vec<String> = run.could_not_start.iter().map(|(slot, _)| slot.clone()).collect();
        token(&mut g, id, json!({ "then": { "start": slots }, "answer": { "word": word, "users_words": users_words } }));
        let run = g.runs.get_mut(id).unwrap();
        run.could_not_start.clear();
        run.waits = None;
        slots
    };
    go(shared, id, Next::Start(slots.clone()));
    Ok(json!({ "step": id, "word": word, "started": slots }))
}

// carries out: dispatcher:starts-the-playbooks-runners
/// 'Drop the step': the step ends on the words 'dropped', with the user's word kept on the token that ends it. Every
/// Runner it had is ended and closed for good. A worktree is left where it is, as for any step that is stopped.
fn drop_the_step(shared: &Shared, id: &str, users_words: &str) -> Result<Value, String> {
    let why = format!("dropped on the user's word: {users_words}");
    {
        let mut g = lock(shared);
        let run = &g.runs[id];
        // Two answers at once: the second finds the step no longer waiting.
        if run.waits.is_none() {
            return Err(format!("the step {id} is not waiting for the user's word. Nothing was done"));
        }
        let sessions: Vec<String> = run.sessions.values().cloned().collect();
        for session in &sessions {
            dispatch::stop(&mut g, session, &why);
        }
        token(&mut g, id, json!({ "then": { "end": DROPPED }, "why": why, "answer": { "word": DROP_THE_STEP, "users_words": users_words } }));
        let run = g.runs.get_mut(id).unwrap();
        run.could_not_start.clear();
        run.waits = None;
    }
    go(shared, id, Next::End(DROPPED.to_string(), Some(why), true));
    dispatch::closed_for_good(shared);
    let mut said = json!({ "step": id, "word": DROP_THE_STEP, "ended": DROPPED });
    // The step's ticket, if it has one, is put back to ready with the store's act, so it can be started again
    // without a new plan. Only one that is building is put back; the store refuses any other, and nothing is
    // closed by force. The Gate is not held while the Tracker is asked.
    let (ticket, store) = {
        let g = lock(shared);
        (g.runs[id].ticket.clone(), g.tickets.clone())
    };
    if let Some(ticket) = ticket {
        match store.back_to_ready(&ticket) {
            Ok(()) => said["ticket"] = json!({ "ticket": ticket, "state": crate::names::states::READY }),
            Err(e) => {
                lock(shared).event(id, "a dropped step's ticket was not put back to ready", json!({ "ticket": ticket, "why": e }));
                said["ticket"] = json!({ "ticket": ticket, "not_put_back": e });
            }
        }
    }
    Ok(said)
}

/// A ticket has been withdrawn while a step was under way on it (spec 07, E1): each such step ends on the words
/// 'withdrawn', with the user's words kept on the token that ends it, and every Runner it has is stopped. One that
/// waits for the user's word ends too. Done in one holding of the Gate, so nothing of the step moves on in between.
/// Nothing is said to the store here: the ticket is withdrawn by the act that asked, and never closed by force.
/// Returns the steps that ended.
pub fn end_on_withdrawal(g: &mut crate::gate::Gate, ticket: &str, users_words: &str) -> Vec<String> {
    let why = format!("its ticket {ticket} was withdrawn on the user's words: {users_words}");
    let mut on: Vec<String> = g.runs.values().filter(|r| r.ended.is_none() && r.ticket.as_deref() == Some(ticket)).map(|r| r.id.clone()).collect();
    on.sort();
    for id in &on {
        let sessions: Vec<String> = g.runs[id].sessions.values().cloned().collect();
        for session in &sessions {
            dispatch::stop(g, session, &why);
        }
        let outcome = crate::names::states::WITHDRAWN.to_string();
        token(g, id, json!({ "then": { "end": outcome }, "why": why, "withdrawn": { "ticket": ticket, "users_words": users_words } }));
        let run = g.runs.get_mut(id).unwrap();
        run.ended = Some(outcome.clone());
        run.why = Some(why.clone());
        run.could_not_start.clear();
        run.waits = None;
        let pattern = run.pattern.clone();
        g.event(id, "a step has ended", json!({ "pattern": pattern, "ticket": ticket, "outcome": outcome, "why": why }));
    }
    on
}

/// When nothing is waited for: the first move the pattern gives for what has just finished. The move is written
/// down as a token before it is carried out.
fn decide(shared: &Shared, id: &str) -> Option<Next> {
    let mut g = lock(shared);
    let run = &g.runs[id];
    if run.ended.is_some() || run.waits.is_some() || run.firing || !run.waiting.is_empty() {
        return None;
    }
    if !run.could_not_start.is_empty() {
        drop(g);
        wait_for_the_user(shared, id);
        return None;
    }
    if run.finished.is_empty() {
        return None;
    }
    let done: BTreeSet<String> = run.finished.iter().cloned().collect();
    let moves = run.def["moves"].as_array().cloned().unwrap_or_default();
    let fits = |m: &Value| {
        set(&m["after"]) == done
            && m["if"].as_object().is_none_or(|o| o.iter().all(|(slot, want)| run.outcomes.get(slot).map(String::as_str) == want.as_str()))
            && m["taking"].as_str().is_none_or(|c| run.counts.get(c).copied().unwrap_or(0) > 0)
    };
    let Some((at, m)) = moves.iter().enumerate().find(|(_, m)| fits(m)) else {
        let why = format!("the pattern {} gives no move for what came back from {}", run.pattern, done.iter().cloned().collect::<Vec<_>>().join(" and "));
        drop(g);
        return Some(Next::End("failed".into(), Some(why), false));
    };
    // Spec 07, B6: the word a slot held as unscreened returned is its Runner's to choose. The trail writes it only where
    // the pattern names it for that slot, or it is one of the engine's own; any other is written as anything else.
    let unscreened = crate::research::unscreened_sessions(&task_views(&g.ledger));
    let is_unscreened = |slot: &String| run.sessions.get(slot).is_some_and(|s| unscreened.contains(s));
    let named = |slot: &String, word: &String| [crate::net::NO_REPORT, crate::names::REPORTED_WITH_NO_OUTCOME, "marked", "failed"].contains(&word.as_str()) || moves.iter().any(|m| m["if"][slot.as_str()] == word.as_str());
    let outcomes: HashMap<&String, String> = run.outcomes.iter().filter(|(slot, _)| done.contains(*slot)).map(|(slot, word)| (slot, if is_unscreened(slot) && !named(slot, word) { crate::net::OTHER.to_string() } else { word.clone() })).collect();
    // Nor is the step ended on it: the word a step ends on goes to the Orc.
    if let Some(slot) = m["end_as"].as_str().filter(|slot| is_unscreened(&slot.to_string())) {
        let why = crate::research::withheld(&run.sessions[slot], slot, "the Orc, as the word the step ends on");
        drop(g);
        return Some(Next::End("failed".into(), Some(why), false));
    }
    let mut more = json!({ "move": at + 1, "after": done, "outcomes": outcomes, "details": run.details.iter().filter(|(slot, _)| done.contains(*slot)).collect::<HashMap<_, _>>() });
    let next = if let Some(slot) = m["resume"].as_str() {
        more["then"] = json!({ "resume": slot });
        Next::Resume(slot.to_string(), strings(&m["with"]), m["telling"] == "raw results")
    } else if !m["start"].is_null() {
        more["then"] = json!({ "start": m["start"] });
        Next::Start(strings(&m["start"]))
    } else {
        let outcome = m["end"].as_str().map(String::from).or_else(|| m["end_as"].as_str().and_then(|slot| run.outcomes.get(slot).cloned())).unwrap_or_else(|| "ended".into());
        let why = done.iter().find_map(|slot| run.details.get(slot).and_then(|d| d["why"].as_str()).map(String::from));
        more["then"] = json!({ "end": outcome });
        more["why"] = json!(why);
        g.runs.get_mut(id).unwrap().finished.clear();
        token(&mut g, id, more);
        return Some(Next::End(outcome, why, true));
    };
    let taking = m["taking"].as_str().map(String::from);
    let run = g.runs.get_mut(id).unwrap();
    if let Some(c) = &taking {
        *run.counts.get_mut(c).unwrap() -= 1;
        more["taking"] = json!(c);
    }
    run.finished.clear();
    token(&mut g, id, more);
    Some(next)
}

/// The cause of a session's end, where the Gate ended it for reading a page on the machine or the local network
/// (spec 07, B4), as its end entry on the record says.
fn ended_on_a_local_address(shared: &Shared, session: &str) -> Option<String> {
    let g = lock(shared);
    g.ledger.select_views(&Query::all().session(session).kind(kinds::END)).iter().rev()
        .find(|e| e["body"]["ending"] == crate::research::ENDED_ON_A_LOCAL_ADDRESS)
        .map(|e| e["body"]["cause"].as_str().unwrap_or(crate::research::ENDED_ON_A_LOCAL_ADDRESS).to_string())
}

/// A slot's Runner was ended by the Gate for what it did, with no report: the step ends as failed on it, whatever its
/// pattern says, with the cause in plain words, and every other Runner it has is stopped. The token that ends it and
/// the word to the Orc carry the cause, as for any step that ends.
fn fail_on(shared: &Shared, id: &str, slot: &str, session: &str, why: String) {
    {
        let mut g = lock(shared);
        let run = &g.runs[id];
        if run.ended.is_some() {
            return;
        }
        let others: Vec<String> = run.sessions.values().filter(|s| s.as_str() != session).cloned().collect();
        for other in &others {
            dispatch::stop(&mut g, other, &why);
        }
        // Ended and written down under the one holding of the Gate, so it ends once however it is found.
        token(&mut g, id, json!({ "then": { "end": "failed" }, "why": why }));
        let run = g.runs.get_mut(id).unwrap();
        run.ended = Some("failed".into());
        run.waiting.clear();
        run.finished.clear();
        run.outcomes.insert(slot.to_string(), "failed".into());
    }
    go(shared, id, Next::End("failed".into(), Some(why), true));
}

/// A Runner's session has closed. If a step was waiting for it, the step moves on.
pub fn closed(shared: &Shared, session: &str) {
    let found = {
        let g = lock(shared);
        g.runs.values().find_map(|run| run.waiting.iter().find(|slot| run.sessions.get(*slot).map(String::as_str) == Some(session)).map(|slot| (run.id.clone(), slot.clone())))
    };
    let Some((id, slot)) = found else { return };
    // Spec 07, B11: a research Runner ended on the user's stop and taken up once more stays in its slot as the session
    // taken up, which the step waits for in its place. What it hands in goes on as the slot's report, so a pattern that
    // screens the slot starts its screener on it. One taken up that has already closed is settled now.
    // The record is read under a holding of its own that ends here, before the slot is changed under another.
    let taken_up = crate::research::taken_up_as(&task_views(&lock(shared).ledger), session);
    if let Some(again) = taken_up {
        let closed_already = {
            let mut g = lock(shared);
            g.runs.get_mut(&id).unwrap().sessions.insert(slot.clone(), again.clone());
            g.session(&again).is_ok_and(|s| s.closed)
        };
        if closed_already {
            closed(shared, &again);
        }
        return;
    }
    if let Some(why) = ended_on_a_local_address(shared, session) {
        return fail_on(shared, &id, &slot, session, why);
    }
    settle(shared, &id, &slot);
    if let Some(next) = decide(shared, &id) {
        go(shared, &id, next);
    }
}

/// Where a step stands. One that waits for the user's word stands on the words it waits on, with the cause, and the
/// words it can be given back.
pub fn standing(g: &crate::gate::Gate, run: &Run) -> Value {
    let (outcome, why) = match &run.waits {
        Some(why) => (Some(COULD_NOT_START.to_string()), Some(why.clone())),
        None => (run.ended.clone(), run.why.clone()),
    };
    let mut v = json!({ "step": run.id, "pattern": run.pattern, "pattern_hash": run.pattern_hash, "ticket": run.ticket, "waiting_for": run.waiting, "sessions": run.sessions, "rounds_left": run.counts, "outcome": outcome, "why": why });
    if run.waits.is_some() {
        v["waits_for_the_user"] = json!(true);
        v["could_not_start"] = json!(run.could_not_start.iter().map(|(slot, session)| json!({ "slot": slot, "session": session })).collect::<Vec<_>>());
        v["words"] = json!(words_of(g, run));
    }
    v
}

/// Wait until a step has ended, or waits for the user's word, then say how.
pub fn wait(shared: &Shared, id: &str) -> Result<Value, String> {
    let mut g = lock(shared);
    loop {
        let run = g.runs.get(id).ok_or_else(|| format!("there is no step called {id}"))?;
        if run.ended.is_some() || run.waits.is_some() {
            let mut v = standing(&g, run);
            // Spec 07, B11: for each of its research Runners ended on the user's stop that left no report, the list from
            // the record and the words that there is no report.
            let mut sessions: Vec<&String> = run.sessions.values().collect();
            sessions.sort();
            let none: Vec<Value> = sessions.into_iter().filter_map(|s| crate::research::no_report(&g, s)).collect();
            if !none.is_empty() {
                v["stopped_with_no_report"] = json!(none);
            }
            return Ok(v);
        }
        // Nothing here is ended for how long it takes. Spec 07, B11: where a Runner of the step is at its research
        // limit, the wait comes back with the step as it stands and, for each such Runner, what the Orc's wait for it
        // comes back with at the limit; the step and its Runners go on.
        let mut sessions: Vec<String> = run.sessions.values().cloned().collect();
        sessions.sort();
        let left: Vec<(String, std::time::Duration)> = sessions.into_iter().filter_map(|s| crate::research::until_limit(&g, &s).map(|left| (s, left))).collect();
        let due: Vec<String> = left.iter().filter(|(_, left)| left.is_zero()).map(|(s, _)| s.clone()).collect();
        if !due.is_empty() {
            let mut v = standing(&g, &g.runs[id]);
            v["at_the_research_limit"] = json!(due.iter().map(|s| crate::research::at_limit(&mut g, s)).collect::<Vec<_>>());
            return Ok(v);
        }
        g = match left.iter().map(|(_, left)| *left).min() {
            Some(left) => shared.1.wait_timeout(g, left).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0),
            None => shared.1.wait(g).unwrap_or_else(|e| e.into_inner()),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> Value {
        json!({
            "slots": { "builder": { "role": "builder" }, "checker": { "role": "checker", "in_worktree_of": "builder" }, "land": { "action": "land" } },
            "counts": { "fix rounds": "fix_rounds" },
            "start": ["builder"],
            "moves": [
                { "after": ["builder"], "if": { "builder": "done" }, "start": ["checker"] },
                { "after": ["builder"], "end": "stopped" },
                { "after": ["checker"], "start": ["land"] },
                { "after": ["land"], "if": { "land": "landed" }, "end": "landed" },
                { "after": ["land"], "taking": "fix rounds", "resume": "builder", "with": ["checker"], "telling": "raw results" },
                { "after": ["land"], "end": "rounds used up" },
            ],
        })
    }

    #[test]
    fn a_patterns_hash_is_of_what_the_gate_would_act_on_and_of_nothing_else() {
        let written = r#"{ "slots": { "a": { "role": "x" } }, "start": ["a"], "moves": [ { "after": ["a"], "end": "done" } ] }"#;
        let respaced = "{\n  \"moves\": [{\"end\": \"done\", \"after\": [\"a\"]}],\n\n  \"start\": [\"a\"],\n  \"slots\": {\"a\": {\"role\": \"x\"}}\n}";
        let parse = |s: &str| serde_json::from_str::<Value>(s).unwrap();
        let hash = hash_of(&parse(written));
        assert_eq!(hash.len(), 64);
        assert_eq!(hash, hash_of(&parse(respaced)), "spacing and the order of keys are not the pattern");
        // Every change the Gate would act on is a different pattern.
        let changed = |f: &dyn Fn(&mut Value)| { let mut d = parse(written); f(&mut d); hash_of(&d) };
        let others = [
            changed(&|d| d["moves"][0]["end"] = json!("finished")),
            changed(&|d| d["slots"]["a"]["role"] = json!("y")),
            changed(&|d| d["counts"] = json!({ "rounds": "plan_rounds" })),
            changed(&|d| d["moves"].as_array_mut().unwrap().push(json!({ "after": ["a"], "end": "other" }))),
            changed(&|d| d["slots"]["a"]["not_given"] = json!(["anything"])),
            changed(&|d| d["start"] = json!(["a", "a"])),
        ];
        let mut all: Vec<&String> = others.iter().collect();
        all.push(&hash);
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 7, "seven patterns, seven hashes");
    }

    #[test]
    fn a_pattern_that_is_whole_has_nothing_wrong_with_it() {
        assert_eq!(check(&build()), Vec::<String>::new());
    }

    #[test]
    fn what_is_wrong_with_a_pattern_is_said_by_name() {
        let with = |f: &dyn Fn(&mut Value)| { let mut d = build(); f(&mut d); check(&d).join(" | ") };
        assert!(with(&|d| d["slots"] = json!({})).contains("it has no slots"));
        assert!(with(&|d| d["slots"]["checker"]["action"] = json!("land")).contains("a role or be an action"));
        assert!(with(&|d| d["slots"]["checker"]["in_worktree_of"] = json!("nobody")).contains("which is not a slot"));
        assert!(with(&|d| d["start"] = json!(["nobody"])).contains("which of its slots it starts with"));
        assert!(with(&|d| d["moves"][0]["start"] = json!(["nobody"])).contains("names a slot that is not there"));
        assert!(with(&|d| d["moves"][0]["end"] = json!("both")).contains("must do one thing"));
        assert!(with(&|d| d["moves"][4]["taking"] = json!("patience")).contains("which the pattern does not give"));
        assert!(with(&|d| d["moves"][0]["if"] = json!({ "land": "landed" })).contains("a slot it does not come after"));
        assert!(with(&|d| d["slots"]["checker"]["given"] = json!(["nobody"])).contains("nobody is not a slot"));
        assert!(with(&|d| d["moves"][4]["telling"] = json!("a guess")).contains("does not know how to say"));
    }

    #[test]
    fn an_outcome_that_could_have_no_way_on_is_found_before_anything_runs() {
        let mut d = build();
        d["moves"].as_array_mut().unwrap().remove(1); // builder: anything but done
        let said = check(&d).join(" | ");
        assert!(said.contains("what comes back from builder may have no way on"), "{said}");
        let mut d = build();
        d["moves"].as_array_mut().unwrap().pop(); // land refused, and no rounds left
        assert!(check(&d).join(" | ").contains("what comes back from land may have no way on"));
    }
}
