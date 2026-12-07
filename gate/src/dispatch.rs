//! The Dispatcher: assembling a scoped task from a role and what the stand-ins supply, arming the Guard,
//! starting the session, and ending it (spec 01, sections 3, 4, 5 and 11).
//!
//! Three parts are stand-ins here, as the spec allows (1.3). The Tracker is a file for each ticket in
//! `.cope/tickets`. The Librarian is the paths and pointers written in that file. The Rules are
//! `.cope/settings.json`.

use crate::names::{kinds};
use crate::command::end_tree;
use crate::gate::{strings, Gate, Session, Shared};
use crate::guard::{Grant, Limits};
use crate::ledger::{Ledger, Query};
use crate::playbook::{self, Role, BUILT};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::secret::fresh as secret;

/// The commands a Runner may run. 8.1: a grant names its program by its full path. One given by a name is named by
/// the file the one finder of programs names for it, looking with the machine's settings as they are now (A3, A6).
/// A grant is settled once, here, as the Runner starts (8.1): one the finder names is held by that file for the whole
/// session, and nothing is searched for under it again. One the finder finds nothing for keeps its name and is held
/// as not found, with the finder's words, which name the folders looked in now: a command asked for under it is
/// answered with those words, and nothing is started.
///
/// A grant made from a check of the ticket carries the longer limit the check names for itself (spec 07, A5); a grant
/// of the settings carries none.
fn grants(settings: &Value, v: &Value, from_checks: bool) -> Vec<(Grant, Option<String>)> {
    let mut out = Vec::new();
    for g in v.as_array().cloned().unwrap_or_default() {
        let named = g["program"].as_str().unwrap_or("");
        let (program, not_found) = match crate::command::find(settings, named) {
            Ok(file) => (file.to_string_lossy().into_owned(), None),
            Err(words) => (named.to_string(), Some(words)),
        };
        let limit_secs = if from_checks { g[crate::plan::CHECK_LIMIT].as_u64().filter(|s| *s > 0) } else { None };
        out.push((Grant { program, args: strings(&g["args"]), limit_secs }, not_found));
    }
    out
}

/// The words a grant held as not found was settled with when the session started: from the session's task as the
/// record holds it, followed back through the sessions it was resumed from.
pub fn not_found(entries: &[Value], session: &str, grant: &Grant) -> Option<String> {
    let mut at = session.to_string();
    for _ in 0..64 {
        let task = entries.iter().rev().find(|e| e["session"] == at.as_str() && e["kind"] == kinds::TASK)?;
        if let Some(list) = task["body"]["grants"].as_array() {
            return list.iter().find(|g| g["program"] == grant.program.as_str() && strings(&g["args"]) == grant.args).and_then(|g| g["not_found"].as_str().map(String::from));
        }
        at = task["body"]["resumed_from"].as_str()?.to_string();
    }
    None
}

/// The key of a Runner's task that holds the reference tie of each part its ticket concerns that has one (spec 07,
/// C4): the part, and its files in the original, by their names relative to the original's folder.
pub const REFERENCE_TIES: &str = "reference_ties";

// carries out: dispatcher:assembles-the-task
/// What a Runner is handed as its first message: every field of its scoped task (4.11).
fn brief(task: &Value) -> String {
    let lines = |v: &Value| strings(v).iter().map(|s| format!("- `{s}`")).collect::<Vec<_>>().join("\n");
    let commands = |v: &Value| v.as_array().map(|a| a.iter().map(|g| format!("- program `{}` with args `{}`", g["program"].as_str().unwrap_or(""), g["args"])).collect::<Vec<_>>().join("\n")).unwrap_or_default();
    let or_none = |s: String| if s.is_empty() { "None.".to_string() } else { s };
    // Spec 07, B9: the places of the machine it may read and never write, named only to a role given them.
    let elsewhere = match lines(&task[crate::guard::READ_ONLY]) {
        none if none.is_empty() => String::new(),
        places => format!("\n\nYou may also read, and never write, anywhere in these places of the machine, by a whole path from the drive, such as `C:/folder/file.txt`. The places on the never-read list are refused wherever they are:\n{places}"),
    };
    // Spec 07, C4: the reference tie of each part the ticket concerns, by the files' names, and where they are read.
    let reference = match task[REFERENCE_TIES].as_array() {
        Some(ties) if !ties.is_empty() => {
            let folder = (task[crate::guard::READ_ONLY_KIND] == crate::guard::THE_SOURCE_FOLDER).then(|| strings(&task[crate::guard::READ_ONLY]).into_iter().next()).flatten();
            let place = match folder {
                Some(f) => format!("Read them in the source folder `{f}`, by a whole path from it, read only."),
                None => "You were given no source folder, so you cannot read them; they say only where each part lives in the original.".to_string(),
            };
            let each = ties.iter().map(|t| format!("- {}: {}", t["part"].as_str().unwrap_or(""), strings(&t["files"]).iter().map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("\n");
            format!("\n\n## The reference tie of each part\n\nWhere each part this ticket concerns lives in the original this project is made from: files of the original, relative to the original's folder, and not files of this project. {place}\n\n{each}")
        }
        _ => String::new(),
    };
    format!(
        "# Your task\n\n{}\n\n## What says it is done\n\n{}\n\n## Your limits\n\nPaths are relative to the root of your task.\n\nYou may read:\n{}{elsewhere}\n\nYou may write:\n{}\n\nYou may run these commands, exactly as written, and no others:\n{}\n\n## Cards you are pointed to\n\nThese are cards of the project's map, not files. Read each with the `card` tool, giving its path as it is written here. The `read` tool will refuse them.\n\n{}{reference}\n\n## What was written in this worktree\n\nFrom the record of the Gate, not from anyone's account:\n\n{}\n\n## Your report\n\nIt must have these keys: {}.",
        task["task"].as_str().unwrap_or(""),
        or_none(commands(&task["done"])),
        or_none(lines(&task["read_set"])),
        or_none(lines(&task["write_set"])),
        or_none(commands(&task["grants"])),
        or_none(lines(&task["pointers"])),
        or_none(lines(&task["written"])),
        strings(&task["return"]).join(", "),
    )
}

// carries out: guidance:named-by-hash
/// The hash some words are known by.
pub fn words_hash(words: &str) -> String {
    use sha2::Digest;
    crate::secret::hex(&sha2::Sha256::digest(words.as_bytes()))
}

/// The hash a Runner's memory is known by: of every word in it. The memory names no Runner and no one task, so
/// two Runners that came to it by the same path have the same hash, though each has a file of its own while it works.
pub fn memory_hash(memory: &str) -> String {
    words_hash(memory)
}

/// The name of a Runner's memory file. The Runner's own name is in it, because every Runner of a project starts in
/// the one folder, and several work at once on different tasks.
pub fn memory_name(id: &str) -> String {
    format!("MEMORY_{id}.md")
}

// carries out: guidance:snapshot-kept-once
/// Keep what a memory said, once, by its hash. Returns where, and whether it was there already: a memory come to
/// by a path taken before is not kept a second time.
fn snapshot(gate_dir: &Path, memory: &str) -> Result<(String, bool), String> {
    let name = format!("memory/{}.md", memory_hash(memory));
    let at = gate_dir.join(&name);
    if at.is_file() {
        return Ok((name, true));
    }
    fs::create_dir_all(gate_dir.join("memory")).and_then(|_| fs::write(&at, memory)).map_err(|e| format!("the Runner's memory could not be kept: {e}"))?;
    Ok((name, false))
}

pub struct Ask<'a> {
    pub role: &'a str,
    pub ticket: Option<&'a str>,
    pub question: Option<&'a str>,
    pub worktree_of: Option<&'a str>,
    /// Cards the Runner is pointed to, where the ticket does not say.
    pub pointers: Option<&'a [String]>,
    /// One tier above the role's own, for a fresh builder after the fix rounds are used up.
    pub one_tier_up: bool,
    /// What the Runner's report is held against as it is handed in, where the work names a check.
    pub hand_in: Option<crate::gate::HandIn>,
}

// carries out: tracker:decision-tickets
/// The ticket an asking names, asked of the store before anything is made for the asking. Nothing is built from a
/// decision ticket, so an asking that names one is refused, and what kind the ticket is is all that is looked at:
/// not the role, and not what the role needs. Otherwise what the store gave is handed on: the ticket, which is
/// one that builds, or the store's words for an id nobody knows.
fn ticket_named(store: &crate::tracker::Store, name: &str) -> Result<Result<Value, String>, String> {
    let refused = |called: &Value| format!("the ticket {name}, {called}, is a decision ticket, and nothing is built from one: no Runner is started on it");
    match store.get(name) {
        Ok(ticket) if crate::tracker::is_decision(&ticket) => Err(refused(&ticket["name"])),
        Ok(ticket) => Ok(Ok(ticket)),
        // Where the store cannot be asked, the Gate cannot tell that the ticket is not a decision ticket, and no
        // rule covers that, so the asking is refused with the store's reason. The store answers the same way for
        // an id nobody knows and when it cannot be asked, and the two are told apart by what its reading of the
        // decision tickets returns, never by the words of an error: an error, or a list that does not hold the id.
        Err(nobody) => match store.decisions()?.iter().find(|d| d["id"] == name) {
            Some(decision) => Err(refused(&decision["name"])),
            None => Ok(Err(nobody)),
        },
    }
}

// carries out: dispatcher:assembles-the-task, dispatcher:starts-the-playbooks-runners, task:own-words, task:names-what-it-is-for, profile:where-it-writes, profile:usual-tier, limits:worked-out-by-the-gate, starting-state:anothers-worktree, starting-state:from-what-landed, guidance:memory-file
/// Start one Runner. Nothing is started unless everything the role needs is there (3.5).
pub fn start(shared: &Shared, ask: &Ask) -> Result<Value, String> {
    start_given(shared, ask, "")
}

/// Start one Runner, handing it `given` under its question: text that is not the asker's own words, such as what
/// other slots of a pattern returned, or a question the Gate built from the project. A role whose card names a
/// tool of the Claude program's own is handed no such text (the Orc's decision 50), and that is judged on the one
/// reading of the card the start is made from, so a card changed after an earlier look cannot get past it.
pub fn start_given(shared: &Shared, ask: &Ask, given: &str) -> Result<Value, String> {
    start_with(shared, ask, given, None)
}

/// Start one Runner in a slot of a step's pattern, `def`, handing it `given` as `start_given` does. Only here may a
/// role whose card names a tool of the Claude program's own be started, and only where the pattern holds a reader of
/// its report with no tool but the one that hands in a report (spec 07, B6), judged on the one reading of the cards the
/// start is made from.
///
/// `screens` names each slot of the step, with its session, whose report is in `given` and is held as unscreened. Each
/// is put to the one check (`research::may_hand`) against the card this start is made from, and the task the record
/// keeps names those sessions, as the task of their screener.
pub fn start_in_slot(shared: &Shared, ask: &Ask, given: &str, def: &Value, slot: &str, screens: &[(String, String)]) -> Result<Value, String> {
    start_with(shared, ask, given, Some((def, slot, screens)))
}

/// The one tool of the Gate's that hands in a report: the only tool a reader that screens a report may have.
pub const HANDS_IN: &str = "report";

/// Spec 07, B6: the slots of a pattern that screen what `slot` returns. Each is given what it returned, and is filled
/// by a role whose card, as it is in `book` now, names no tool of the Claude program's and no tool of the Gate's but
/// the one that hands in its report.
pub fn screeners_of(book: &Path, def: &Value, slot: &str) -> Vec<String> {
    let mut found: Vec<String> = def["slots"].as_object().into_iter().flatten()
        .filter(|(other, d)| other.as_str() != slot && strings(&d["given"]).iter().any(|g| g == slot))
        .filter(|(_, d)| d["role"].as_str().and_then(|r| playbook::load(book, r).ok()).is_some_and(|r| r.program_tools.is_empty() && r.tools == [HANDS_IN]))
        .map(|(other, _)| other.clone())
        .collect();
    found.sort();
    found
}

/// The words a pattern is refused with, for a slot filled by a role whose card names a tool of the Claude program's
/// own and no slot screens what it returns. Said by the pattern's reading and by a start alike.
pub fn no_screener(slot: &str, role: &str, program_tools: &[String]) -> String {
    format!("the slot {slot} is filled by {role}, whose card names the Claude program's own {}, and no slot given what it returns is filled by a role with no tool but the {HANDS_IN} tool, to screen it. A Runner given such a tool is started only beside such a reader of its report", program_tools.join(" and "))
}

/// The words that say to whom what a slot filled by a role whose card names a tool of the Claude program's own is
/// handed: only to the slots that screen it, `screeners` (spec 07, B6).
pub fn only_screened(slot: &str, role: &str, program_tools: &[String], screeners: &[String]) -> String {
    let which = if screeners.is_empty() { String::new() } else { format!(" (here {})", screeners.join(" and ")) };
    format!("What the slot {slot} returns, filled by {role}, whose card names the Claude program's own {}, is handed only to a slot that screens it{which}: one given it, and filled by a role with no tool but the {HANDS_IN} tool", program_tools.join(" and "))
}

/// Why a role whose card names a tool of the Claude program's own is not started, if it is not: started alone, or in a
/// slot of a pattern with no reader that screens its report (spec 07, B6). None for any other role. Whether a slot
/// given what such a role's slot returned screens it is the one check's, by the record (`research::may_hand`).
fn unscreened(role: &Role, book: &Path, through: Option<(&Value, &str)>) -> Option<String> {
    if role.program_tools.is_empty() {
        return None;
    }
    let tools = role.program_tools.join(" and ");
    match through {
        None => Some(format!("the role {} is not started alone, because its card names the Claude program's own {tools}. Such a role is started only through an agent pattern in which a role with no tool but the {HANDS_IN} tool is given its report, to screen it: put the work through such a pattern", role.name)),
        Some((def, slot)) if screeners_of(book, def, slot).is_empty() => Some(format!("the role {} is not started, because {}", role.name, no_screener(slot, &role.name, &role.program_tools))),
        Some(_) => None,
    }
}

fn start_with(shared: &Shared, ask: &Ask, given: &str, through: Option<(&Value, &str, &[(String, String)])>) -> Result<Value, String> {
    let (project, settings, port) = {
        let g = crate::gate::lock(&shared);
        (g.project.clone(), g.settings.clone(), g.port)
    };
    if settings.is_null() {
        return Err("this folder is not set up for COPE: there is no .cope/settings.json".into());
    }
    // The files of sessions closed for good since a Runner last ended, such as by a ticket landed outside a step.
    closed_for_good(shared);
    // A session's name must not repeat, in this run of the Gate or across runs, since its branch and worktree
    // outlive a run. So the asking is written to the log first, and the name is taken from that entry's number,
    // which is given to nothing else. Found by a test that started eight at once: reading the log's next number
    // and using it later gave two sessions one name, and one of them was then taken for the other.
    let number = crate::gate::lock(&shared).ledger.add(crate::names::senders::GATE, kinds::RUNNER_ASKED_FOR, json!({ "role": ask.role, "ticket": ask.ticket, "worktree_of": ask.worktree_of })).map_err(|e| format!("the asking could not be recorded, so nothing was started: {e}"))?;
    // From the asking until the session is added, the record alone says a Runner is being started on the ticket. So
    // every way the start fails after the asking writes down that this asking, by its own number and no other, was
    // not started, whoever made it: the Orc's call, a step's engine on any thread, or anything else (spec 07, E2).
    // Once the session has been added nothing fails.
    let started = started(shared, ask, given, through, number, project, settings, port);
    if let Err(why) = &started {
        let _ = crate::gate::lock(&shared).ledger.add(crate::names::senders::GATE, kinds::RUNNER_NOT_STARTED, json!({ "asked": [number], "role": ask.role, "ticket": ask.ticket, "why": why }));
    }
    started
}

/// Spec 07, B2: a role whose card names a tool of the Claude program's own reaches the Internet, which is a setting of
/// the project, off where it is absent. The settings are the running Gate's, so a value the Orc writes takes hold at
/// the next start or resume. The reply while it is off, the same for both.
fn internet_off(role: &str, program_tools: &[String], settings: &Value) -> Option<String> {
    (!program_tools.is_empty() && settings[crate::names::INTERNET] != true).then(|| format!(
        "the role {role} is not started, because it asks for the Claude program's own {} and the project's setting `{}` is off. Reaching the Internet is the user's to allow: ask them, and write the setting on their words",
        program_tools.join(" and "), crate::names::INTERNET
    ))
}

/// The Claude program's own tools a session was started with, from its task as the record holds it.
pub fn program_tools_of(entries: &[Value], session: &str) -> Vec<String> {
    strings(&entries.iter().rev().find(|e| e["session"] == session && e["kind"] == kinds::TASK).map(|e| e["body"]["program_tools"].clone()).unwrap_or(Value::Null))
}

// The Dispatcher reads the record through the Ledger's queries (spec 08, R6): index views where only indexed fields
// are read, otherwise the whole entries of only the sessions and kinds that are needed.

/// The whole entries of the given kinds that the given sessions made, in the order of the record.
fn entries_of(ledger: &Ledger, sessions: &[&str], of_kinds: &[&str]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for session in sessions {
        if out.iter().any(|e| e["session"] == *session) {
            continue;
        }
        out.extend(ledger.select_entries(&Query::all().kinds(of_kinds).session(session)));
    }
    out.sort_by_key(|e| e["n"].as_u64().unwrap_or(0));
    out
}

/// The last task entry of a session, whole, as a list of one entry or none.
fn task_of_session(ledger: &Ledger, session: &str) -> Vec<Value> {
    ledger.select_entries(&Query::all().kind(kinds::TASK).session(session).newest(1))
}

/// The Claude program's own tools a session was started with, from its index view of its last task.
fn program_tools_in_index(ledger: &Ledger, session: &str) -> Vec<String> {
    strings(&ledger.select_views(&Query::all().kind(kinds::TASK).session(session).newest(1)).pop().map(|v| v["body"]["program_tools"].clone()).unwrap_or(Value::Null))
}

/// The sessions that were given the worktree `root` as their root, with the number of their task and whether it let
/// them write, from the index.
fn on_root_in_index(ledger: &Ledger, root: &str) -> Vec<(String, u64, bool)> {
    ledger.select_views(&Query::all().kind(kinds::TASK))
        .into_iter()
        .filter(|v| v["body"]["root"].as_str().map(crate::paths::plain_str) == Some(crate::paths::plain_str(root)))
        .map(|v| (v["session"].as_str().unwrap_or("").to_string(), v["n"].as_u64().unwrap_or(0), v["body"]["writes"] == true))
        .collect()
}

/// The paths written in a worktree through the Gate's tools, as `ledger::written` has them, from the entries of the
/// sessions that wrote there only.
fn written_in(ledger: &Ledger, root: &str) -> Vec<String> {
    let writers: Vec<String> = on_root_in_index(ledger, root).into_iter().filter(|(_, _, writes)| *writes).map(|(s, _, _)| s).collect();
    let names: Vec<&str> = writers.iter().map(String::as_str).collect();
    crate::ledger::written(&entries_of(ledger, &names, &[kinds::TASK, kinds::CALL, kinds::RESULT, kinds::REFUSAL]), root)
}

/// The last session that was given leave to write in the worktree `root`.
fn last_writer_in(ledger: &Ledger, root: &str) -> Option<String> {
    on_root_in_index(ledger, root).into_iter().filter(|(_, _, writes)| *writes).max_by_key(|(_, n, _)| *n).map(|(s, _, _)| s)
}

/// The number of the last entry of a kind that a session made.
fn number_in_index(ledger: &Ledger, session: &str, kind: &str) -> Option<u64> {
    ledger.select_views(&Query::all().kind(kind).session(session).newest(1)).pop().and_then(|v| v["n"].as_u64())
}

/// The Claude program's own tool for reaching the Internet that a line of a session's output uses, if it uses one:
/// a tool use in an assistant message, as the program prints it, naming one of the program's tools a card may ask for.
fn web_tool_used(m: &Value) -> Option<String> {
    crate::research::tool_uses(m).into_iter().next().map(|(name, _)| name)
}

/// The start of one Runner after it has been asked for, in the record's entry `number`.
#[allow(clippy::too_many_arguments)]
fn started(shared: &Shared, ask: &Ask, given: &str, through: Option<(&Value, &str, &[(String, String)])>, number: u64, project: std::path::PathBuf, settings: Value, port: u16) -> Result<Value, String> {
    // The PlayBook as it is in force here: its own cards, with any the project or a studio holds in their place.
    let (book, layered) = playbook::in_force(&project, &settings)?;
    let role: Role = playbook::load(&book, ask.role)?;
    // 3.7: some combinations of what a role asks for are refused.
    if let Some((rule, why)) = playbook::refused(&role) {
        return Err(format!("refused under {rule}: the role {} is not started, because {why}", role.name));
    }
    if !given.is_empty() && !role.program_tools.is_empty() {
        return Err(format!("the role {} is not started, because its card names the Claude program's own {}, and it would be handed text that is not its asker's own words, such as what other slots returned. A role given such a tool is handed no text of a project's files", role.name, role.program_tools.join(" and ")));
    }
    // Spec 07, B6: whether it is screened is judged here, on this one reading of the cards, and said once the
    // Internet setting has been, so that a start refused for both says the setting first: while it is off nothing
    // such a role asks for is started at all.
    let unscreened = unscreened(&role, &book, through.map(|(def, slot, _)| (def, slot)));
    let screens: &[(String, String)] = through.map(|(_, _, screens)| screens).unwrap_or(&[]);
    // What it is handed: its question, with the text it is given under it.
    let question = match (ask.question, given.is_empty()) {
        (q, true) => q.map(String::from),
        (Some(q), false) => Some(format!("{q}\n\n{given}")),
        (None, false) => Some(given.to_string()),
    };
    let ask = &Ask { role: ask.role, ticket: ask.ticket, question: question.as_deref(), worktree_of: ask.worktree_of, pointers: ask.pointers, one_tier_up: ask.one_tier_up, hand_in: ask.hand_in.clone() };
    if let Some(why) = internet_off(&role.name, &role.program_tools, &settings) {
        return Err(why);
    }
    // The ticket the asking names is looked at whatever the role, and whether or not the role needs one. The Gate
    // is not held while the Tracker is asked.
    let named = match ask.ticket {
        Some(name) => {
            let store = crate::gate::lock(shared).tickets.clone();
            Some(ticket_named(&store, name)?)
        }
        None => None,
    };
    // 3.5: what the role says it needs must be there.
    let mut ticket = Value::Null;
    for need in &role.needs {
        match need.as_str() {
            "ticket" => {
                let (name, found) = ask.ticket.zip(named.clone()).ok_or_else(|| format!("the role {} needs a ticket, and none was named", role.name))?;
                ticket = found?;
                // A ticket is built only once its plan is approved and nothing it waits on is still open.
                let state = ticket["state"].as_str().unwrap_or("");
                if role.writing == "ticket" && ![crate::names::states::READY, crate::names::states::BUILDING].contains(&state) {
                    return Err(format!("the ticket {name} cannot be built now: it is {state}"));
                }
            }
            "question" => {
                ask.question.filter(|q| !q.trim().is_empty()).ok_or_else(|| format!("the role {} needs a question, and none was given", role.name))?;
            }
            other => return Err(format!("the role {} needs {other:?}, which the Gate cannot supply yet", role.name)),
        }
    }
    let id = format!("{}-{number}", role.name);
    // 5.1 step 1: the root. Set here, never by the request.
    let root = match role.worktree.as_str() {
        "own" => {
            let dir = project.join(".cope").join("worktrees").join(&id);
            // A ticket is built on what has already landed, which is on the integration branch once anything has.
            let (at, branch) = (dir.to_string_lossy().to_string(), format!("cope/{id}"));
            let mut add = vec!["worktree", "add", at.as_str(), "-b", branch.as_str()];
            if crate::git::has(&project, crate::names::INTEGRATION) {
                add.push(crate::names::INTEGRATION);
            }
            crate::git::run(&project, &add).map_err(|e| format!("no worktree could be made: {e}"))?;
            dir
        }
        "shared" => {
            let of = ask.worktree_of.ok_or_else(|| format!("the role {} reads another session's worktree, and none was named", role.name))?;
            let g = crate::gate::lock(&shared);
            g.session(of).map(|s| s.limits.root.clone())?
        }
        _ => project.clone(),
    };
    let root = fs::canonicalize(&root).map_err(|e| format!("the root is not there: {e}"))?;
    // 3.6: a role asks; the settings cap.
    let read = if ticket["read"].is_array() { strings(&ticket["read"]) } else { vec!["**".to_string()] };
    let write = if role.writing == "ticket" { strings(&ticket["paths"]) } else { Vec::new() };
    let mut settled = grants(&settings, &settings["grants"], false);
    for g in grants(&settings, &ticket["checks"], true) {
        // One grant for one command. Where the settings grant it too, the grant held is given the check's own limit.
        match settled.iter_mut().find(|(had, _)| had.program == g.0.program && had.args == g.0.args) {
            Some((had, _)) => had.limit_secs = had.limit_secs.max(g.0.limit_secs),
            None => settled.push(g),
        }
    }
    let all: Vec<Grant> = settled.iter().map(|(g, _)| g.clone()).collect();
    let tools: Vec<String> = BUILT.iter().filter(|t| role.tools.iter().any(|x| x == *t)).map(|t| t.to_string()).collect();
    // The Runner's memory. It begins with none, and this is made for it now, for this task: its role's rules, and
    // then what its role takes from each WorkBook that fits. A Runner with no ticket has nothing to fit: it takes from
    // the WorkBooks the project stands on, and is told which WorkBooks are about the project. While the Runner works it is a file where its host starts, named
    // for this Runner alone. What it said is kept once, by its hash, and outlives the file.
    // A Runner given a tool of the Claude program's own is given nothing read from the project's folders (spec 07,
    // B3; the Orc's decision 50): no WorkBook is read for it and no file of the project is looked at, so its memory
    // holds its role's card and nothing else.
    let shut_out = !role.program_tools.is_empty();
    let (units, set_aside) = if shut_out { (Vec::new(), Vec::new()) } else { crate::guidance::units(&project, &settings)? };
    let paths = strings(&ticket["paths"]);
    let files = if shut_out { Vec::new() } else { crate::guidance::files_under(&root) };
    let takes = crate::guidance::Takes { in_full: role.guidance_in_full.clone(), as_rules: role.guidance_rules.clone(), listed: role.guidance_listed.clone() };
    let can_ask = tools.iter().any(|t| t == "guidance");
    let stands_on = if ticket.is_null() { crate::taxonomy::stands_on(&units, &settings, &files) } else { Vec::new() };
    let fits = crate::guidance::taken_from(&units, (!ticket.is_null()).then_some(paths.as_slice()), &files, stands_on);
    // A WorkBook with no entries has nothing to read, so a Runner is not told to read it.
    let about: Vec<_> = if ticket.is_null() && can_ask { crate::guidance::about(&units, &files).into_iter().filter(|(u, _)| !u.entries.is_empty()).collect() } else { Vec::new() };
    let memory_file = memory_name(&id);
    let again = if tools.iter().any(|t| t == "memory") { " Read it again with the `memory` tool whenever you begin a kind of action you have not yet done in this task." } else { "" };
    // The Runner's one file: its role on top, and its memory under it.
    let mut system = format!("{}\n\n# Your memory\n\nYou began with no memory. This is your memory for this task, made for you just before you started. What it holds are rules, and not advice, the same as your role's above.{again}", role.guidance.trim_end());
    let (mut given, mut on_call) = (Vec::new(), Vec::new());
    for (unit, because) in &fits {
        let part = crate::guidance::memory_of(unit, &takes, can_ask, !ticket.is_null());
        if !part.is_empty() {
            system.push_str(&part);
            given.push(crate::guidance::named(unit, because, &takes));
            on_call.extend(crate::guidance::on_call(unit));
        }
    }
    system.push_str(&crate::guidance::memory_about(&about));
    let gate_dir = crate::gate::lock(shared).ledger.dir.clone();
    let (kept_at, reused) = snapshot(&gate_dir, &system)?;
    // The file is there before the Runner is, and not at some moment after it has been asked for.
    let seat = project.join(".cope").join("seat");
    fs::create_dir_all(&seat).and_then(|_| fs::write(seat.join(&memory_file), &system)).map_err(|e| format!("the Runner's memory file could not be written: {e}"))?;
    // One tier up is for a fresh builder after the fix rounds are used up, as the PlayBook lays down.
    let order = ["low", "middle", "high"];
    let at = order.iter().position(|t| *t == role.tier).unwrap_or(1);
    let tier_name = if ask.one_tier_up { order[(at + 1).min(2)] } else { order[at] };
    let tier = &settings["tiers"][tier_name];
    let model = tier["model"].as_str().ok_or_else(|| format!("the settings name no model for the {tier_name} tier"))?.to_string();
    let effort = tier["effort"].as_str().unwrap_or("medium").to_string();
    // A ticket's own words are always the task. What the Orc adds is a note beside them and never takes their
    // place. Found by a run: a builder given only the Orc's note built none of what its ticket asked for.
    let words = match (ticket["delivers"].as_str(), ask.question) {
        (Some(delivers), Some(note)) => format!("{}\n\n{delivers}\n\nA note from the Orc, which adds to the ticket and does not replace any of it:\n\n{note}", ticket["title"].as_str().unwrap_or("")),
        (Some(delivers), None) => format!("{}\n\n{delivers}", ticket["title"].as_str().unwrap_or("")),
        (None, Some(question)) => question.to_string(),
        (None, None) => String::new(),
    };
    // 4.1: the scoped task.
    let mut task = json!({
        "role": { "name": role.name, "playbook": role.playbook, "version": role.version },
        "session": "fresh",
        "ticket": ask.ticket,
        "tier": tier_name,
        "task": words,
        "done": ticket["checks"].as_array().cloned().unwrap_or_default(),
        "written": if role.worktree == "shared" { written_in(&crate::gate::lock(&shared).ledger, &root.to_string_lossy()) } else { Vec::new() },
        "root": root.to_string_lossy(),
        "read_set": read,
        "write_set": write,
        "grants": settled.iter().map(|(g, not_found)| {
            let mut v = json!({ "program": g.program, "args": g.args });
            if let Some(words) = not_found {
                v["not_found"] = json!(words);
            }
            if let Some(secs) = g.limit_secs {
                v[crate::plan::CHECK_LIMIT] = json!(secs);
            }
            v
        }).collect::<Vec<_>>(),
        "model": model, "effort": effort,
        // The guidance is named by the hash of all the words given, as well as by the PlayBook's version, which
        // changes only when someone remembers to change it. Each WorkBook given is named with what made it fit.
        "guidance": {
            "playbook": role.playbook, "version": role.version, "role": role.name,
            // The memory file the Runner works from, the hash of what it says, where that is kept, and whether a
            // path taken before had already come to those words. Then the path: the role, each WorkBook that fitted
            // with the file that made it fit, and each entry that went in and how.
            "memory": memory_file, "hash": memory_hash(&system), "snapshot": kept_at, "reused": reused, "role_hash": words_hash(&role.guidance),
            "units": given,
            "told_of": about.iter().map(|(unit, _)| unit.name.clone()).collect::<Vec<_>>(),
            // What the layers set aside in coming to this, so that nothing was dropped without a word.
            "set_aside": set_aside,
        },
        "pointers": ask.pointers.map(|p| p.iter().map(|x| json!(x)).collect::<Vec<_>>()).unwrap_or_else(|| ticket["pointers"].as_array().cloned().unwrap_or_default()),
        "return": role.returns,
        // Spec 07, B7: the shape its report is checked against as it is handed in, as its card gives it.
        crate::research::REPORT_SHAPE: role.report_shape,
        // The cards of the PlayBook that came from a layer laid over it, and which layer.
        "playbook_layers": layered.iter().map(|(card, layer)| json!({ "card": card, "layer": layer })).collect::<Vec<_>>(),
        "tools": tools,
        // The Claude program's own tools the card names, by the names the program writes them: switched on at the
        // start and let through by the check of what the session lists (spec 07, B2).
        "program_tools": role.program_tools,
        // Spec 07, B11: whether its card says the research limit holds for it.
        crate::research::LIMIT_HOLDS: role.research_limit,
        // Spec 07, B6: the sessions whose reports, not yet screened, it is handed as their screener.
        crate::names::SCREENS: screens.iter().map(|(_, session)| session.clone()).collect::<Vec<_>>(),
    });
    // Spec 07, C4: a role whose card says it may read the source folder is handed the reference tie of each part its
    // ticket concerns that has one, so it knows what to read there: the files' names, never their text.
    if role.reads_source && !ticket.is_null() {
        let refs = crate::bindings::references(&project.join(settings["cards"].as_str().unwrap_or("map")));
        let ties: Vec<Value> = strings(&task["pointers"]).iter().map(|p| crate::cards::name(p)).filter_map(|part| refs.get(&part).map(|files| json!({ "part": part, "files": files }))).collect();
        if !ties.is_empty() {
            task[REFERENCE_TIES] = json!(ties);
        }
    }
    let program_tools = role.program_tools.clone();
    let key = secret()?;
    let mut not_given = None;
    {
        // 5.1 steps 2 and 3: the Guard holds the limits before the session is started. The task is recorded as
        // handed over, and the secret is in neither.
        let mut g = crate::gate::lock(&shared);
        // The Internet setting judged again on the settings the Gate holds now, and not on the copy taken at the top
        // of the start: the Orc may have written it off since, and its act stops only the sessions already added.
        // Under this same holding the session is added, so no write can fall between the two (spec 07, B2).
        if let Some(why) = internet_off(&role.name, &program_tools, &g.settings) {
            let _ = fs::remove_file(seat.join(&memory_file));
            return Err(why);
        }
        // Spec 07, B6: each report it is given that is held as unscreened goes through the one check, judged on the
        // card this start is made from and on the record as it is now, under the same holding that adds the session.
        let slot = through.map(|(_, slot, _)| slot).unwrap_or("");
        let entries = if screens.is_empty() { Vec::new() } else { entries_of(&g.ledger, &screens.iter().map(|(_, session)| session.as_str()).collect::<Vec<_>>(), &[kinds::TASK]) };
        let refused = unscreened.or_else(|| screens.iter().find_map(|(from, session)| crate::research::may_hand(&entries, session, from, crate::research::To::Starting { role: &role, slot }).err()));
        if let Some(why) = refused {
            let _ = fs::remove_file(seat.join(&memory_file));
            return Err(why);
        }
        // Spec 07, B9: a role whose card says it may read the machine is given the user's PC as a place read and
        // never written: the machine's places, which no setting changes. Every role is given the never-read list, from
        // the settings the Gate holds now.
        // Spec 07, B10: a role whose card says it may read the source folder is given the one folder the project's
        // setting names, from the settings the Gate holds now, so a folder the Orc has just written holds at this
        // start, through the Guard's one door for it. A card that says both is refused when it is read (R8).
        let mut limits = Limits { root: root.clone(), read, write, grants: all, read_only: Vec::new(), never_read: crate::guard::never_read(&g.settings) };
        let kind = if role.reads_machine {
            limits.read_only = crate::guard::machine_places(&g.project);
            Some(crate::guard::THE_MACHINE)
        } else if role.reads_source {
            // Recorded as of the source folder's kind only where a folder was given: a session given none has places of
            // no recorded kind, as before. Where the folder named was not given, the task and the start say why.
            not_given = crate::guard::give_source_folder(&mut limits, crate::guard::source_places(&g.settings));
            (!limits.read_only.is_empty()).then_some(crate::guard::THE_SOURCE_FOLDER)
        } else {
            None
        };
        if let Some(why) = &not_given {
            task[crate::guard::SOURCE_FOLDER_NOT_GIVEN] = json!(why);
        }
        task[crate::guard::READ_ONLY] = json!(limits.read_only.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>());
        // Which kind of place they are, so that a resume makes that kind again and no other.
        if let Some(kind) = kind {
            task[crate::guard::READ_ONLY_KIND] = json!(kind);
        }
        // A source folder that holds the root takes the write set and the grants away: the task says what it holds.
        if limits.write.is_empty() {
            task["write_set"] = json!([]);
        }
        if limits.grants.is_empty() {
            task["grants"] = json!([]);
        }
        g.ledger.add(&id, kinds::TASK, task.clone()).map_err(|e| e.to_string())?;
        g.sessions.insert(key.clone(), Session {
            ticket: ask.ticket.map(String::from),
            tools: tools.clone(), shape: role.returns.clone(),
            pointers: strings(&task["pointers"]).iter().map(|p| crate::cards::name(p)).collect(),
            system: system.clone(), on_call, model: model.clone(), effort: effort.clone(), hand_in: ask.hand_in.clone(),
            ..Session::new(&id, &role.name, limits)
        });
    }
    if role.writing == "ticket" {
        if let Some(name) = ask.ticket {
            let store = crate::gate::lock(shared).tickets.clone();
            if let Err(e) = store.claim(name) {
                crate::gate::lock(shared).event(&id, "a builder was started and the Tracker could not be told", json!({ "ticket": name, "why": e }));
            }
        }
    }
    let (shared2, id2) = (shared.clone(), id.clone());
    let prompt = brief(&task);
    std::thread::spawn(move || run(&shared2, &key, &project, &settings, port, &prompt, &system, &model, &effort, &tools, &program_tools, None));
    let mut reply = json!({ "session": id2, "role": role.name, "tier": tier_name, "root": root.to_string_lossy() });
    if let Some(why) = not_given {
        reply[crate::guard::SOURCE_FOLDER_NOT_GIVEN] = json!(why);
    }
    Ok(reply)
}

// carries out: starting-state:resumed-session
/// A fix round: the builder's own session is resumed and given the raw results of the checks that were not met.
/// The Guard is given its limits again first; nothing is carried over from the earlier run (5.6).
pub fn fix_round(shared: &Shared, builder: &str, checker: &str, reviewer: Option<&str>) -> Result<Value, String> {
    let g = crate::gate::lock(&shared);
    let settings = g.settings.clone();
    let find = |id: &str| g.session(id);
    let (b, c) = (find(builder)?, find(checker)?);
    if b.limits.write.is_empty() || !c.limits.write.is_empty() || !b.closed || !c.closed || b.limits.root != c.limits.root {
        return Err(format!("a fix round needs a session that wrote and has ended, and one that checked its work and could not write; {builder} and {checker} are not that"));
    }
    b.host_session.clone().ok_or_else(|| format!("{builder} was not started in this sitting of the Gate, so its session cannot be resumed. Start a fresh builder"))?;
    // A session given a tool of the Claude program's is handed no check's output or reviewer's list (decision 50).
    if !program_tools_in_index(&g.ledger, builder).is_empty() {
        return Err(format!("{builder} was given tools of the Claude program's own, and no fix round gives such a session what a check showed"));
    }
    let allowed = settings["fix_rounds"].as_u64().unwrap_or(2) as u32;
    if b.round >= allowed {
        return Err(format!("the {allowed} fix rounds the settings allow are used up. Start a fresh builder on the ticket with one_tier_up"));
    }
    // The round is for the work as it stands: the builder named is the last that worked there, and the checker
    // saw what it left. Naming an earlier builder would also start the count of rounds again.
    let root = b.limits.root.to_string_lossy().to_string();
    if last_writer_in(&g.ledger, &root).as_deref() != Some(builder) {
        return Err(format!("{builder} is not the last to have written in that worktree. A fix round resumes the last one"));
    }
    if c.ticket != b.ticket || number_in_index(&g.ledger, builder, kinds::END) > number_in_index(&g.ledger, checker, kinds::TASK) {
        return Err(format!("{checker} did not check the work of {builder} as it left it"));
    }
    // What the checker's runs showed, as the Gate captured it: each command whose last run did not come back clean.
    let mut last: Vec<(Value, Value)> = Vec::new();
    for run in crate::ledger::calls(&entries_of(&g.ledger, &[checker], &[kinds::CALL, kinds::RESULT, kinds::REFUSAL]), checker).into_iter().filter(|c| c.tool == "run") {
        if let Some(result) = run.result {
            last.retain(|(args, _)| *args != run.args);
            last.push((run.args, result));
        }
    }
    let mut failed = Vec::new();
    for (cmd, result) in last.iter().filter(|(_, r)| r["exit_code"] != 0) {
        let text = result["output"].as_str().and_then(|p| fs::read_to_string(g.ledger.dir.join(p)).ok()).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let tail = lines[lines.len().saturating_sub(40)..].join("\n");
        failed.push(format!("### `{}` with args `{}`\n\nExit code {}. The end of what it printed:\n\n```\n{tail}\n```", cmd["program"].as_str().unwrap_or(""), cmd["args"], result["exit_code"]));
    }
    // What a reviewer found missing, where one read the change against the ticket.
    let mut missing = String::new();
    if let Some(id) = reviewer {
        // Spec 07, B6: what a reviewer returned goes to the builder through the one check.
        crate::research::may_hand(&entries_of(&g.ledger, &[id, builder], &[kinds::TASK]), id, id, crate::research::To::Resumed(builder))?;
        let r = find(id)?;
        if !r.limits.write.is_empty() || !r.closed || r.limits.root != b.limits.root {
            return Err(format!("{id} is not a session that has ended, could not write, and read the work of {builder}"));
        }
        let list = r.report.as_ref().map(|f| f["missing"].clone()).unwrap_or(Value::Null);
        if list.as_array().is_some_and(|a| !a.is_empty()) {
            missing = format!("A reviewer read your change against the ticket, without your report, and did not find these things the ticket delivers:\n\n{}\n\nBuild them, with tests that would fail without them.", list.as_array().unwrap().iter().map(|m| format!("- {}", m.as_str().map(String::from).unwrap_or_else(|| m.to_string()))).collect::<Vec<_>>().join("\n"));
        }
    }
    if failed.is_empty() && missing.is_empty() {
        return Err(format!("every check {checker} ran came back clean and no reviewer found anything missing, so there is nothing to fix"));
    }
    let shown = if failed.is_empty() { String::new() } else { format!("The checks were run on your work by a checker. These are the raw results, as the Gate captured them.\n\n{}\n\nFix what they show. Do not weaken a check to make it pass.\n\n", failed.join("\n\n")) };
    let prompt = format!("{shown}{missing}\n\nThen hand in your report again, in the same shape.");
    drop(g);
    let mut started = resume_session(shared, builder, &prompt)?;
    started["of"] = json!(allowed);
    Ok(started)
}

// carries out: starting-state:resumed-session
/// Start a session again where it left off, on the agent host's own session, with something new said to it. It
/// plays the role it played before, whatever that role is called, and keeps what it had learned.
/// The Guard is given its limits again first; nothing is carried over from the earlier run (5.11).
pub fn resume_session(shared: &Shared, session: &str, prompt: &str) -> Result<Value, String> {
    resume_screening(shared, session, prompt, &[])
}

/// `resume_session`, where `prompt` holds the reports, not yet screened, of `screens`: the task the record keeps for the
/// resumed session names them, as the task of their screener (spec 07, B6). Whether it may be handed them is the one
/// check's, made by whoever builds the prompt.
pub fn resume_screening(shared: &Shared, session: &str, prompt: &str, screens: &[String]) -> Result<Value, String> {
    resume_with(shared, session, prompt, screens, None)
}

/// Spec 07, B11, the stop: a research Runner ended on the user's stop is taken up once more, through the same taking
/// up as a fix round's, with the one instruction to hand in its report with what it has. The task the record keeps for
/// it names the session it was taken up from, and says nothing of the research limit, so it is taken up no more.
pub fn take_up_to_hand_in(shared: &Shared, session: &str) -> Result<Value, String> {
    resume_with(shared, session, crate::research::HAND_IN_WHAT_YOU_HAVE, &[], Some(session))
}

fn resume_with(shared: &Shared, session: &str, prompt: &str, screens: &[String], at_stop: Option<&str>) -> Result<Value, String> {
    let mut g = crate::gate::lock(shared);
    let (project, settings, port, number) = (g.project.clone(), g.settings.clone(), g.port, g.ledger.number + 1);
    let s = g.session(session)?;
    if !s.closed {
        return Err(format!("{session} has not ended, so there is nothing to resume"));
    }
    // 5.12: where the agent host cannot resume, nothing is started, and that is said. A fresh session is never
    // started in its place by the Gate's own choice.
    let host = s.host_session.clone().ok_or_else(|| format!("{session} was not started in this sitting of the Gate, so its session cannot be resumed. Start a fresh one"))?;
    let role_name = s.role.clone();
    // A session that is resumed is held against the same check at hand-in, as many times again.
    let hand_in = s.hand_in.clone().map(|h| crate::gate::HandIn { left: h.times, ..h });
    let id = format!("{role_name}-{number}");
    let (mut limits, tools, shape, pointers, ticket, round, system, model, effort) = (s.limits.clone(),s.tools.clone(), s.shape.clone(), s.pointers.clone(), s.ticket.clone(), s.round + 1, s.system.clone(), s.model.clone(), s.effort.clone());
    // The Claude program's own tools it was started with, from its task as the record holds it: the same again, and
    // only while the project allows the Internet, as at a fresh start.
    let task_entry = task_of_session(&g.ledger, session);
    let program_tools = program_tools_of(&task_entry, session);
    if let Some(why) = internet_off(&role_name, &program_tools, &settings) {
        return Err(why);
    }
    // The shape its report is checked against, the same again (spec 07, B7).
    let report_shape = crate::research::report_shape_of(&task_entry, session);
    // The places read and never written, made again by the kind its task records (spec 07, B9): a session that had
    // the machine has the machine's places again, and no other is given them; one that had the source folder has the
    // folder the settings name now (B10); places of no recorded kind are the ones it had. The never-read list from the
    // settings as they are now.
    let kind = task_entry.first().map(|e| e["body"][crate::guard::READ_ONLY_KIND].clone()).unwrap_or(Value::Null);
    if kind == crate::guard::THE_MACHINE {
        limits.read_only = crate::guard::machine_places(&project);
    } else if kind == crate::guard::THE_SOURCE_FOLDER {
        // Spec 07, B10: the source folder made again from the settings as they are now, through the Guard's one door,
        // as the machine's places and the never-read list are.
        crate::guard::give_source_folder(&mut limits, crate::guard::source_places(&settings));
    }
    limits.never_read = crate::guard::never_read(&settings);
    let key = secret()?;
    let mut task = json!({ "role": { "name": role_name }, "session": "resumed", "resumed_from": session, "round": round, "ticket": ticket, "root": limits.root.to_string_lossy(), "read_set": limits.read, "write_set": limits.write, crate::guard::READ_ONLY: limits.read_only.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>(), crate::guard::READ_ONLY_KIND: kind, "task": prompt, "tools": tools, "program_tools": program_tools, crate::names::SCREENS: screens, "return": shape, crate::research::REPORT_SHAPE: report_shape, "model": model, "effort": effort, "guidance": { "role": role_name, "hash": memory_hash(&system) } });
    if let Some(from) = at_stop {
        task[crate::research::TAKEN_UP_AT_STOP] = json!(from);
    }
    g.ledger.add(&id, kinds::TASK, task).map_err(|e| e.to_string())?;
    g.sessions.insert(key.clone(), Session {
        ticket, tools: tools.clone(), shape, pointers, round, system: system.clone(), model: model.clone(), effort: effort.clone(), hand_in,
        ..Session::new(&id, &role_name, limits)
    });
    drop(g);
    let (shared2, said) = (shared.clone(), prompt.to_string());
    std::thread::spawn(move || run(&shared2, &key, &project, &settings, port, &said, &system, &model, &effort, &tools, &program_tools, Some(host)));
    Ok(json!({ "session": id, "role": role_name, "round": round, "resumed_from": session }))
}

// carries out: starting-state:read-back-after-restart
/// At a start, the sessions of earlier sittings are read back from the log, so that what they did can still be
/// landed and looked at. One that never recorded its end is given one now, saying so.
pub fn restore(gate: &mut Gate) {
    remove_left_over(&gate.project);
    let mut order: Vec<String> = Vec::new();
    for v in gate.ledger.select_views(&Query::all().kind(kinds::TASK)) {
        let id = v["session"].as_str().unwrap_or("").to_string();
        if !order.contains(&id) {
            order.push(id);
        }
    }
    for id in order {
        // Only what a session's task, end, reports and refusals say is read back.
        let mine_entries = entries_of(&gate.ledger, &[&id], &[kinds::TASK, kinds::END, kinds::REPORT, kinds::REPORT_PASSED_ON_MARKED, kinds::REFUSAL]);
        let mine: Vec<&Value> = mine_entries.iter().collect();
        let task = &mine.iter().find(|e| e["kind"] == kinds::TASK).unwrap()["body"];
        let Some(role) = task["role"]["name"].as_str() else { continue };
        let end = mine.iter().rev().find(|e| e["kind"] == kinds::END).map(|e| e["body"].clone());
        let cause = match &end {
            Some(b) => b["cause"].as_str().unwrap_or("").to_string(),
            None => {
                let why = "the Gate stopped before this session ended";
                let _ = gate.ledger.add(&id, kinds::END, json!({ "cause": why, "tokens": Value::Null }));
                gate.event(&id, "a Runner from an earlier sitting never ended", json!({ "role": role, "cause": why }));
                why.to_string()
            }
        };
        let Ok(key) = secret() else { continue };
        let of = |kind: &str| mine.iter().rev().find(|e| e["kind"] == kind).map(|e| e["body"].clone());
        let marked = of(kinds::REPORT_PASSED_ON_MARKED);
        let count = |c: crate::guard::Count| mine.iter().filter(|e| e["kind"] == kinds::REFUSAL && e["body"]["count"] == c.name()).count() as u32;
        gate.sessions.insert(key, Session {
            ticket: task["ticket"].as_str().map(String::from),
            shape: strings(&task["return"]),
            plain: count(crate::guard::Count::Plain), probing: count(crate::guard::Count::Probing),
            ended: true, closed: true, cause: Some(cause),
            report: of(kinds::REPORT).or_else(|| marked.as_ref().map(|m| m["report"].clone())), marked: marked.is_some(),
            tokens: end.map(|b| b["tokens"].clone()),
            round: task["round"].as_u64().unwrap_or(0) as u32,
            ..Session::new(&id, role, Limits { root: PathBuf::from(task["root"].as_str().unwrap_or("")), read: strings(&task["read_set"]), write: strings(&task["write_set"]), grants: Vec::new(), read_only: strings(&task[crate::guard::READ_ONLY]).into_iter().map(PathBuf::from).collect(), never_read: crate::guard::never_read(&gate.settings) })
        });
    }
}

// carries out: guidance:memory-file
/// Remove the one file of every session closed for good: one the Gate can no longer take up. A session is closed
/// for good once it has ended and the step it belongs to has ended, or its ticket has landed or been withdrawn. One started outside a
/// step on no ticket keeps its file until the Gate starts again, when every file left over is removed. Decided by
/// the user with the plan for the first pass of fixes (its open decision 1).
///
/// Done whenever a Runner is started or ends, so a ticket landed outside a step has its sessions' files removed at
/// the next of those, or at the Gate's next start.
pub fn closed_for_good(shared: &Shared) {
    let (seat, closed, of_ended_steps, store) = {
        let g = crate::gate::lock(shared);
        let seat = g.project.join(".cope").join("seat");
        let closed: Vec<(String, Option<String>)> = g.sessions.values().filter(|s| s.closed && seat.join(memory_name(&s.id)).is_file()).map(|s| (s.id.clone(), s.ticket.clone())).collect();
        if closed.is_empty() {
            return;
        }
        // Every session a step that has ended ever had in a slot: those it has now, and those its moves wrote down,
        // since a slot started afresh or taken up again holds only its last.
        let ended: Vec<&String> = g.runs.values().filter(|r| r.ended.is_some()).map(|r| &r.id).collect();
        let mut of_ended_steps: std::collections::HashSet<String> = g.runs.values().filter(|r| r.ended.is_some()).flat_map(|r| r.sessions.values().cloned()).collect();
        if !ended.is_empty() {
            let names: Vec<&str> = ended.iter().map(|id| id.as_str()).collect();
            for e in entries_of(&g.ledger, &names, &[kinds::TOKEN]).iter() {
                of_ended_steps.extend(e["body"]["sessions"].as_object().into_iter().flatten().filter_map(|(_, s)| s.as_str().map(String::from)));
            }
        }
        (seat, closed, of_ended_steps, g.tickets.clone())
    };
    // The Gate is not held while the Tracker is asked.
    // A ticket that has landed or been withdrawn: no session on it can be taken up again.
    let mut gone: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
    for (id, ticket) in closed {
        let ticket_gone = ticket.is_some_and(|t| *gone.entry(t.clone()).or_insert_with(|| store.get(&t).is_ok_and(|v| v["state"] == crate::names::states::LANDED || v["state"] == crate::names::states::WITHDRAWN)));
        if of_ended_steps.contains(&id) || ticket_gone {
            let _ = fs::remove_file(seat.join(memory_name(&id)));
        }
    }
}

/// At a start of the Gate no session of an earlier sitting can be taken up, so every Runner's file left over goes.
fn remove_left_over(project: &Path) {
    let seat = project.join(".cope").join("seat");
    for entry in fs::read_dir(&seat).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("MEMORY_") && name.ends_with(".md") && entry.path().is_file() {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// What the agent host needs to run and nothing else (5.4): what Windows needs to start a process and find its
/// own login. No key and no token.
pub const HOST_ENVIRONMENT: &[&str] = &[
    "SystemRoot", "windir", "PATH", "PATHEXT", "COMSPEC", "TEMP", "TMP", "USERPROFILE", "HOME", "HOMEDRIVE", "HOMEPATH", "APPDATA", "LOCALAPPDATA",
];

/// The variables whose names are on the list, compared without regard to case as the Windows environment is.
pub fn allowed_environment<I: IntoIterator<Item = (String, String)>>(vars: I, allow: &[String]) -> Vec<(String, String)> {
    vars.into_iter().filter(|(k, _)| allow.iter().any(|a| a.eq_ignore_ascii_case(k))).collect()
}

/// The list the settings give as `host_environment`, or the built-in one where the setting is absent.
fn host_allow_list(settings: &Value) -> Vec<String> {
    match settings["host_environment"].as_array() {
        Some(_) => strings(&settings["host_environment"]),
        None => HOST_ENVIRONMENT.iter().map(|s| s.to_string()).collect(),
    }
}

// carries out: return:no-report-is-recorded, guidance:memory-file
/// Steps 4 and 5 of 5.1, and everything after: the session is started on the agent host, watched, and closed.
#[allow(clippy::too_many_arguments)]
fn run(shared: &Shared, key: &str, project: &Path, settings: &Value, port: u16, prompt: &str, system: &str, model: &str, effort: &str, tools: &[String], program_tools: &[String], resume: Option<String>) {
    let memory_at = project.join(".cope").join("seat").join(memory_name(&crate::gate::lock(shared).sessions[key].id));
    let close = |cause: Option<String>, tokens: Value, could_not_start: Option<Value>, ending: Option<&str>| {
        // The Runner has ended, and its file stays while the Gate can still take its session up. What it said is
        // kept by its hash, and the task names it.
        let mut g = crate::gate::lock(&shared);
        let (id, role, why, reported) = {
            let s = g.sessions.get_mut(key).unwrap();
            s.ended = true;
            s.closed = true;
            if s.cause.is_none() {
                s.cause = cause.or(Some("the session stopped without handing in a report".into()));
            }
            s.tokens = Some(tokens.clone());
            s.could_not_start = could_not_start.clone();
            (s.id.clone(), s.role.clone(), s.cause.clone().unwrap(), s.report.is_some())
        };
        // 12.3: the end entry holds the cause and the tokens the session used. One that could not start says so,
        // with which program and what Windows said, so the record keeps both.
        let mut end = json!({ "cause": why, "tokens": tokens });
        if let Some(failed) = &could_not_start {
            end["ending"] = json!(crate::names::COULD_NOT_START);
            end["could_not_start"] = failed.clone();
        }
        // One the Gate ended for what it did, such as reading a page on the local network, says so by its ending,
        // which the step it is part of goes by.
        if let Some(ending) = ending {
            end["ending"] = json!(ending);
        }
        let _ = g.ledger.add(&id, kinds::END, end);
        g.event(&id, crate::names::RUNNER_ENDED, json!({ "role": role, "cause": why }));
        drop(g);
        // Spec 07, B11: a research Runner ended on the user's stop is taken up once more, before anyone waiting on it
        // is woken, so that a step it is part of goes on with the session taken up in its slot. Where it cannot be,
        // the record says why.
        if why == crate::research::STOPPED_TO_HAND_IN && !reported {
            if let Err(e) = take_up_to_hand_in(shared, &id) {
                crate::gate::lock(&shared).event(&id, crate::research::NOT_TAKEN_UP, json!({ "role": role, "why": e }));
            }
        }
        shared.1.notify_all();
        // If a step was waiting for this session, it moves on.
        crate::engine::closed(shared, &id);
        // That may have ended the step, and with it every session the step had.
        closed_for_good(shared);
    };
    let seat = project.join(".cope").join("seat");
    let _ = fs::create_dir_all(&seat);
    // The memory file: there from before the host starts, for as long as the Runner works. A fresh Runner's was
    // written when it was started, and is left alone: writing it a second time empties it for a moment, and
    // whoever read it in that moment found nothing. Found by a test that failed one run in six. A session that
    // is resumed has none, and is given it here.
    if fs::read_to_string(&memory_at).ok().as_deref() != Some(system) {
        let _ = fs::write(&memory_at, system);
    }
    // 5.15 and 5.17: the secret goes to the agent host and nowhere else.
    let reach = json!({ "mcpServers": { "gate": { "type": "http", "url": format!("http://127.0.0.1:{port}/mcp"), "headers": { "Authorization": format!("Bearer {key}") } } } }).to_string();
    let host = settings["host"]["program"].as_str().unwrap_or("claude");
    // The one place a Runner's start line is made, for every role and every pattern. It is short, and holds
    // neither the role, the memory nor the task: the Claude program loads the Runner's one file itself, named
    // after `--system-prompt-file`, and the task goes in on its input. A start line is limited in length and a
    // plan is not, so a task carried on the line is one the host may never be started with. Found by the walk.
    let instructions = crate::paths::plain(&memory_at).to_string_lossy().to_string();
    // 5.3: only the Gate's tools, and those of the host's own the role's card names (spec 07, B2): switched on by
    // their names, and allowed beside the Gate's, since a run with nobody to approve refuses what is not allowed.
    // For a card that names none, every tool of the host's own is off.
    let switched_on = program_tools.join(",");
    let allowed = std::iter::once("mcp__gate").chain(program_tools.iter().map(String::as_str)).collect::<Vec<_>>().join(" ");
    let child = Command::new(host)
        .args(["-p", "--tools", &switched_on, "--mcp-config", &reach, "--strict-mcp-config", "--setting-sources", "", "--disable-slash-commands"])
        .args(["--allowedTools", &allowed, "--permission-prompts", "none", "--model", model, "--effort", effort])
        .args(["--output-format", "stream-json", "--verbose", "--system-prompt-file", &instructions])
        // A fix round carries on in the session the builder had, so it keeps what it had learned. It is named its
        // instructions again, the same way.
        .args(resume.iter().flat_map(|id| ["--resume", id.as_str()]))
        .current_dir(&seat)
        // 5.4: only the variables on the allow list, with the machine's settings read afresh (A6).
        .env_clear()
        .envs(crate::machine::environment(settings, &host_allow_list(settings)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // What it prints on its error output is read, so that a host that ends before its session has begun can
        // be told apart with what it said.
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        // A2: the Claude program could not be launched. The session ends on the words, with the cause in plain
        // words: which program, and what Windows said.
        Err(e) => {
            let said = e.to_string();
            let cause = format!("{}: the agent host {host} could not be launched. Windows said: {said}", crate::names::COULD_NOT_START);
            return close(Some(cause), Value::Null, Some(json!({ "program": host, "windows_said": said })), None);
        }
    };
    // The task, handed in on the input and then closed, so the host knows it has all of it. It is written beside
    // the reading of what the host says, so that neither waits on the other.
    if let Some(mut input) = child.stdin.take() {
        let task = prompt.to_string();
        std::thread::spawn(move || {
            use std::io::Write;
            let _ = input.write_all(task.as_bytes());
        });
    }
    // Its error output is read beside everything else, so that it never fills and holds the host up. Only the
    // last of it is kept.
    let error_output = child.stderr.take().map(|err| {
        std::thread::spawn(move || {
            let mut kept = String::new();
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                kept.push_str(&line);
                kept.push('\n');
                if kept.len() > 8_000 {
                    let cut = kept.len() - 4_000;
                    let cut = (cut..kept.len()).find(|i| kept.is_char_boundary(*i)).unwrap_or(kept.len());
                    kept.drain(..cut);
                }
            }
            kept.trim().to_string()
        })
    });
    {
        // A Runner stopped before its host's process was known is not left to work on: under the same holding of
        // the Gate that makes the process known, one already ended has its host ended at once.
        let mut g = crate::gate::lock(&shared);
        let s = g.sessions.get_mut(key).unwrap();
        s.host = Some(child.id());
        if s.ended {
            end_tree(child.id());
        }
    }
    // What it was offered: the Gate's tools, and the host's own the card named, as the host writes them.
    let mut offered: Vec<String> = tools.iter().map(|t| format!("mcp__gate__{t}")).chain(program_tools.iter().cloned()).collect();
    offered.sort();
    let mut tokens = Value::Null;
    let mut cause = None;
    // Whether the host has said its session began. One that ends before it does could not start.
    let mut begun = false;
    // How the Gate ended it, where it ended it for what it did and the step it is part of is to end on that.
    let mut ended_on: Option<&str> = None;
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let Ok(m) = serde_json::from_str::<Value>(&line) else { continue };
            if m["type"] == "system" && m["subtype"] == "init" {
                begun = true;
                // The agent host's own name for the session, kept so a fix round can resume it (11.6).
                if let Some(host_id) = m["session_id"].as_str() {
                    crate::gate::lock(&shared).sessions.get_mut(key).unwrap().host_session = Some(host_id.to_string());
                }
                // 5.2: a session that does not list exactly the tools it was offered is ended at once.
                let mut listed = strings(&m["tools"]);
                listed.sort();
                if listed != offered {
                    cause = Some(format!("it did not list exactly the tools it was offered: it listed {listed:?}"));
                    crate::gate::lock(&shared).sessions.get_mut(key).unwrap().ended = true;
                    end_tree(child.id());
                    break;
                }
            }
            // Spec 07, B5: for a Runner given a tool of the Claude program, each search with its words and each page
            // read with its address goes to the record as it is read here, so in the order they happened. Written
            // before the backstop below, so a use that ends the session is on the record too.
            if !program_tools.is_empty() {
                let found = crate::research::read(&m);
                let local = crate::research::local_page_read(&found);
                if !found.is_empty() {
                    let mut g = crate::gate::lock(&shared);
                    let id = g.sessions[key].id.clone();
                    for one in found {
                        let _ = g.ledger.add(&id, crate::research::kind_of(&one), one);
                    }
                }
                // Spec 07, B4: a page read on the machine or the local network, by its address as written, ends the
                // session at once. Nothing more of it is read, and no report is taken from it.
                if let Some(address) = local {
                    let mut g = crate::gate::lock(&shared);
                    let s = g.sessions.get_mut(key).unwrap();
                    if !s.ended {
                        s.ended = true;
                        s.cause = Some(format!("it was ended because it read the page at {address}, an address on this machine or on the local network, and no Runner reads one"));
                        ended_on = Some(crate::research::ENDED_ON_A_LOCAL_ADDRESS);
                    }
                    drop(g);
                    end_tree(child.id());
                    break;
                }
            }
            // A backstop to the stop when the Internet is turned off (spec 07, B2): a session that uses the Claude
            // program's search or page-reading tool while the project's setting is not on is ended at once.
            if let Some(used) = web_tool_used(&m) {
                let mut g = crate::gate::lock(&shared);
                if g.settings[crate::names::INTERNET] != true {
                    let s = g.sessions.get_mut(key).unwrap();
                    if !s.ended {
                        s.ended = true;
                        s.cause = Some(format!("it was ended because it used the Claude program's own {used} while the project's setting `{}` is not on, so the Internet is turned off", crate::names::INTERNET));
                    }
                    drop(g);
                    end_tree(child.id());
                    break;
                }
            }
            if m["type"] == "result" {
                tokens = json!({ "usage": m["usage"], "cost_usd": m["total_cost_usd"], "turns": m["num_turns"], "ms": m["duration_ms"] });
            }
        }
    }
    let status = child.wait();
    let printed = error_output.and_then(|t| t.join().ok()).unwrap_or_default();
    // A2: it ended before its session began, and nothing of the Gate's ended it: not a stop, and not the tools it
    // listed, since a session that listed tools had begun.
    let ended_by_the_gate = crate::gate::lock(shared).sessions.get(key).is_some_and(|s| s.ended || s.cause.is_some());
    if !begun && cause.is_none() && !ended_by_the_gate {
        let said = match status {
            Ok(st) => match st.code() {
                Some(code) => format!("it ended with exit code {code}"),
                None => "it ended with no exit code".to_string(),
            },
            Err(e) => format!("how it ended could not be read: {e}"),
        };
        let printed_words = if printed.is_empty() { "It printed nothing on its error output.".to_string() } else { format!("On its error output it printed: {printed}") };
        let why = format!("{}: the agent host {host} ended before its session began. Windows said: {said}. {printed_words}", crate::names::COULD_NOT_START);
        return close(Some(why), tokens, Some(json!({ "program": host, "windows_said": said, "error_output": printed })), None);
    }
    close(cause, tokens, None, ended_on);
}

#[cfg(test)]
mod host_environment_tests {
    use super::*;

    fn vars() -> Vec<(String, String)> {
        vec![("COPE_MARKER_OUT".into(), "a".into()), ("COPE_MARKER_IN".into(), "b".into())]
    }

    #[test]
    fn host_environment_keeps_only_what_is_on_the_list() {
        let got = allowed_environment(vars(), &["COPE_MARKER_IN".to_string()]);
        assert_eq!(got, vec![("COPE_MARKER_IN".to_string(), "b".to_string())]);
    }

    #[test]
    fn host_environment_match_ignores_case() {
        let got = allowed_environment(vars(), &["cope_marker_in".to_string()]);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, "COPE_MARKER_IN");
    }

    #[test]
    fn host_environment_default_holds_no_credential() {
        for n in HOST_ENVIRONMENT {
            let up = n.to_uppercase();
            for bad in ["KEY", "TOKEN", "SECRET", "PASSWORD"] {
                assert!(!up.contains(bad), "{n} looks like a credential");
            }
        }
        assert!(!HOST_ENVIRONMENT.is_empty());
    }

    #[test]
    fn host_environment_setting_replaces_the_default() {
        let set = json!({ "host_environment": ["ONLY_THIS"] });
        assert_eq!(host_allow_list(&set), vec!["ONLY_THIS".to_string()]);
        let none = json!({});
        assert!(host_allow_list(&none).iter().any(|s| s == "PATH"));
    }
}

// carries out: dispatcher:checks-the-reports-shape, return:shape-is-checked, dispatcher:holds-a-report-as-it-is-handed-in
/// A Runner hands in its report. One in the shape it was asked for is accepted and ends the session. One that is
/// not is sent back once, saying what is missing; a second is kept as it is, marked, and passed on (10.4).
///
/// Where the work the session is part of names a check, a report in the right shape is held against it first. One
/// that does not hold is given back in this same call with what did not hold, and the session goes on. That is
/// done as many times as the work allows, and after that the report is taken as it is.
pub fn take_report(gate: &mut Gate, secret: &str, a: &Value) -> Result<Value, String> {
    let s = gate.sessions.get_mut(secret).unwrap();
    let id = s.id.clone();
    let missing: Vec<String> = s.shape.iter().filter(|k| a["report"].get(k.as_str()).is_none()).cloned().collect();
    // Spec 07, B7: where its card gives the research shape, the report is checked against it here, drawn from pages
    // where the session was given a tool of the Claude program's own and from the machine's files where not.
    let problems = if missing.is_empty() {
        let entries = task_of_session(&gate.ledger, &id);
        if crate::research::report_shape_of(&entries, &id) == crate::playbook::DEFAULT_REPORT_SHAPE {
            Vec::new()
        } else {
            crate::research::shape_problems(&a["report"], !program_tools_of(&entries, &id).is_empty())
        }
    } else {
        Vec::new()
    };
    let s = gate.sessions.get_mut(secret).unwrap();
    if missing.is_empty() && problems.is_empty() {
        if let Some(h) = s.hand_in.clone().filter(|h| h.left > 0) {
            let problems = (h.check)(&id, &a["report"]);
            if !problems.is_empty() {
                if let Some(mine) = gate.sessions.get_mut(secret).and_then(|s| s.hand_in.as_mut()) {
                    mine.left -= 1;
                }
                let _ = gate.ledger.add(&id, kinds::REPORT_GIVEN_BACK, json!({ "problems": problems, "times_left": h.left - 1, "report": a["report"] }));
                return Err(format!(
                    "your report was read against the files and the map as you handed it in, and it does not hold yet.\n\n{}\n\nPut those right and hand in your report again, in the same shape and whole. Change nothing that was not named.",
                    problems.iter().map(|p| format!("- {p}")).collect::<Vec<_>>().join("\n")
                ));
            }
        }
        let s = gate.sessions.get_mut(secret).unwrap();
        s.ended = true;
        s.report = Some(a["report"].clone());
        s.cause = Some("the report was accepted".into());
        let _ = gate.ledger.add(&id, kinds::REPORT, a["report"].clone());
        // Spec 07, B8: a research report is kept as a card, whichever way its Runner was started; for the Internet,
        // only once its screener has returned, from that return.
        // Only a report that keeps a card is looked at again: one handed to a screener, or one with a research shape
        // and no tool of the Claude program's own. Any other keeps none, and nothing of the record is read for it.
        let task = task_of_session(&gate.ledger, &id);
        let screening = task.first().is_some_and(|t| crate::research::screens(&t["body"]).next().is_some());
        if screening || (program_tools_of(&task, &id).is_empty() && crate::research::report_shape_of(&task, &id) != crate::playbook::DEFAULT_REPORT_SHAPE) {
            crate::research::keep_records(gate, &id);
        }
        return Ok(json!({ "accepted": true }));
    }
    s.bad_reports += 1;
    if s.bad_reports == 1 {
        // 10.4: refused once, with what was wrong.
        let _ = gate.ledger.add(&id, kinds::REPORT_REFUSED, json!({ "missing": missing, "problems": problems, "report": a["report"] }));
        if !problems.is_empty() {
            return Err(format!(
                "the report is not in the shape asked for: it is a research report, and it does not hold as one yet.\n\n{}\n\nPut those right and hand in your report again, whole.",
                problems.iter().map(|p| format!("- {p}")).collect::<Vec<_>>().join("\n")
            ));
        }
        return Err(format!("the report is not in the shape asked for. Missing: {missing:?}. Hand it in again with those."));
    }
    // The second is kept as it is, marked, and passed on.
    s.ended = true;
    s.marked = true;
    s.report = Some(a["report"].clone());
    s.cause = Some("a report was passed on marked as not in the shape asked for".into());
    let _ = gate.ledger.add(&id, kinds::REPORT_PASSED_ON_MARKED, json!({ "missing": missing, "problems": problems, "report": a["report"] }));
    let _ = gate.ledger.add(&id, kinds::MARK_FOR_A_RETRO, json!({ "why": "a report not in the shape asked for" }));
    Ok(json!({ "accepted": false, "passed_on_marked": true }))
}

// carries out: dispatcher:ends-a-runner
/// 11.1 and 11.4: stop. The session is ended, and what it is running is stopped with it.
pub fn stop(gate: &mut Gate, session: &str, cause: &str) -> Value {
    let Some(s) = gate.session_mut(session) else { return json!({ "stopped": false, "why": "there is no session by that name" }) };
    if s.closed {
        return json!({ "stopped": false, "why": "it had already ended" });
    }
    s.ended = true;
    s.cause = Some(cause.to_string());
    let (command, host) = (s.running, s.host);
    if let Some(pid) = command {
        end_tree(pid);
    }
    if let Some(pid) = host {
        end_tree(pid);
    }
    json!({ "stopped": true, "command_stopped": command.is_some() })
}

#[cfg(test)]
mod hand_in_tests {
    use super::*;
    use crate::gate::{HandIn, Session};
    use std::sync::Arc;

    // shows: dispatcher:holds-a-report-as-it-is-handed-in
    #[test]
    fn a_report_that_does_not_hold_is_given_back_as_often_as_the_work_allows_and_then_taken_as_it_is() {
        let project = std::env::temp_dir().join(format!("cope-hand-in-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&project);
        std::fs::create_dir_all(&project).unwrap();
        let ledger = crate::ledger::Ledger::open(&project.join(".cope").join("gate")).unwrap();
        let mut gate = Gate::new(ledger, project.clone(), json!({}));
        let mut s = Session::new("story-finder-1", "story-finder", Limits { root: project.clone(), read: Vec::new(), write: Vec::new(), grants: Vec::new(), read_only: vec![], never_read: vec![] });
        s.shape = vec!["outcome".into()];
        // The check holds a report whose outcome is `right`, and says of any other what is wrong with it.
        s.hand_in = Some(HandIn { times: 2, left: 2, check: Arc::new(|session: &str, report: &Value| if report["outcome"] == "right" { Vec::new() } else { vec![format!("{session} said {}", report["outcome"])] }) });
        gate.sessions.insert("k".into(), s);
        let hand = |gate: &mut Gate, report: Value| take_report(gate, "k", &json!({ "report": report }));

        // One that is not in the shape asked for is sent back for that, and is not read against the check.
        assert!(hand(&mut gate, json!({ "said": "wrong" })).unwrap_err().contains("not in the shape asked for"));
        assert_eq!(gate.sessions["k"].hand_in.as_ref().unwrap().left, 2);
        // Twice it does not hold, and twice it is given back with what did not. The session goes on.
        for left in [1, 0] {
            let said = hand(&mut gate, json!({ "outcome": "wrong" })).unwrap_err();
            assert!(said.contains("- story-finder-1 said \"wrong\""), "{said}");
            assert!(!gate.sessions["k"].ended);
            let last = gate.ledger.entries().pop().unwrap();
            assert_eq!((&last["kind"], &last["body"]["times_left"]), (&json!(kinds::REPORT_GIVEN_BACK), &json!(left)));
        }
        // After that it is taken as it is. Whoever asked for the work holds it again once the session has ended.
        assert_eq!(hand(&mut gate, json!({ "outcome": "wrong" })).unwrap()["accepted"], true);
        assert!(gate.sessions["k"].ended);
        let _ = std::fs::remove_dir_all(&project);
    }

    // shows: dispatcher:holds-a-report-as-it-is-handed-in
    #[test]
    fn a_report_that_holds_as_it_is_handed_in_is_taken_at_once() {
        let project = std::env::temp_dir().join(format!("cope-hand-in-holds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&project);
        std::fs::create_dir_all(&project).unwrap();
        let ledger = crate::ledger::Ledger::open(&project.join(".cope").join("gate")).unwrap();
        let mut gate = Gate::new(ledger, project.clone(), json!({}));
        let mut s = Session::new("story-finder-1", "story-finder", Limits { root: project.clone(), read: Vec::new(), write: Vec::new(), grants: Vec::new(), read_only: vec![], never_read: vec![] });
        s.shape = vec!["outcome".into()];
        s.hand_in = Some(HandIn { times: 2, left: 2, check: Arc::new(|_: &str, _: &Value| Vec::new()) });
        gate.sessions.insert("k".into(), s);
        assert_eq!(take_report(&mut gate, "k", &json!({ "report": { "outcome": "found" } })).unwrap()["accepted"], true);
        assert!(gate.ledger.entries().iter().all(|e| e["kind"] != kinds::REPORT_GIVEN_BACK));
        let _ = std::fs::remove_dir_all(&project);
    }
}
