//! The Tracker: tickets, what blocks what, which are ready, and their state.
//!
//! The rest of the Gate asks for tickets through `Tickets` and does not know where they are kept. `Beads` keeps
//! them in the Beads issue tracker, and is the only code that touches it. `InMemory` keeps them in memory, for
//! checks that are about what the Gate decides and not about Beads.
//!
//! What COPE needs beyond what an issue holds as its own fields, such as a ticket's checks and paths, is kept in
//! the issue's metadata under `cope`. A ticket that has been cut and not yet approved carries the label
//! `proposed`, and is left out of what is ready. A ticket that was withdrawn carries the label `withdrawn` and is
//! otherwise left as it was: it is not closed, so nothing that waits on it is freed.
//!
//! A decision ticket is kept beside the tickets that build. Its block under `cope` carries a mark that says it is
//! a decision and of which type, and a ticket whose block has no such mark is one that builds. It is written
//! open, with no label, and is read apart from them: `list` gives the tickets that build and never a decision
//! ticket, `decisions` gives the decision tickets, and `get` finds a ticket of either kind. Where one stands is
//! one of the four in `names::standings`, and never a state of a ticket that builds.

use crate::names::{standings, states, PROPOSED_LABEL, WITHDRAWN_LABEL};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Where tickets are kept. Every answer is a `Result`: a tracker that could not be asked is never taken for one
/// that holds nothing.
pub trait Tickets: Send + Sync {
    /// Every ticket COPE wrote to build something, by name. No decision ticket is among them.
    fn list(&self) -> Result<Vec<Value>, String>;
    /// Write one proposed ticket. Returns the name it was given.
    fn create(&self, title: &str, delivers: &str, cope: &Value) -> Result<String, String>;
    /// `name` waits on `on`.
    fn blocks(&self, name: &str, on: &str) -> Result<(), String>;
    /// A ticket's extra fields, told again whole.
    fn set(&self, name: &str, cope: &Value) -> Result<(), String>;
    // carries out: tracker:proposes-behind-one-approval
    /// A plan was approved: these tickets are no longer only proposed.
    fn approve(&self, names: &[String]) -> Result<(), String>;
    /// A builder has been started on it. On a decision ticket: it is taken up.
    fn claim(&self, name: &str) -> Result<(), String>;
    // carries out: tracker:decision-tickets
    /// A ticket that was taken up is put back to open, so that it can be taken up afresh.
    fn put_down(&self, name: &str) -> Result<(), String>;
    // carries out: tracker:closes-what-landed
    /// Its work has landed. What it is closed with is kept on it, unchanged: on a decision ticket that is its
    /// answer.
    fn close(&self, name: &str, why: &str) -> Result<(), String>;
    // carries out: tracker:decision-tickets
    /// Close a decision ticket with its answer, which is kept on it unchanged. Any open one is closed, one that
    /// still waits on an open ticket included, and what it waited on is left as it was. It is a forced close:
    /// the store's own record is told what a decision ticket waits on, through `blocks`, and a plain `close` of
    /// one that still waits is refused by the store.
    fn close_decision(&self, id: &str, answer: &str) -> Result<(), String>;
    // carries out: tracker:decision-tickets
    /// Write one decision ticket: its name, its question, its type, the cards it came from, and the ids of the
    /// tickets it waits on, of either kind. It is open from the moment it is written, and never proposed.
    /// What it waits on is kept by this in COPE's own fields on the ticket, and nowhere else: the store's own
    /// record of what waits on what is told afterwards, through `blocks`, by whoever had it written.
    /// Returns the id it was given.
    fn write_decision(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String]) -> Result<String, String>;
    /// Write one decision ticket that belongs to a chart, as `write_decision` writes one of no chart, with the
    /// chart's card kept in COPE's own fields on the ticket, in the same act of the store as the ticket. Such a
    /// ticket gives that card as its `chart` wherever it is read, and a ticket of no chart gives no `chart`.
    /// A store that does not keep it refuses, and writes nothing.
    fn write_decision_of_chart(&self, _name: &str, _question: &str, _kind: &str, _cards: &[String], _waits_on: &[String], _chart: &str) -> Result<String, String> {
        Err("this store keeps no chart with a ticket".to_string())
    }
    /// A ticket that builds is put back from building to ready, so that a builder can be started on it afresh.
    /// What it waits on is not changed. A store that has no such act refuses, and changes nothing.
    fn back_to_ready(&self, _name: &str) -> Result<(), String> {
        Err("this store cannot put a ticket back to ready".to_string())
    }
    /// A ticket that builds is marked withdrawn, which is a state of its own (`states::WITHDRAWN`). It is kept
    /// and reads as withdrawn; it frees the decision tickets that wait on it, whenever it was withdrawn, so
    /// they read as open unless they wait on something else; it does not free a ticket that builds; it cannot
    /// be claimed and cannot be closed as landed. What it waits on is not changed. A store that has no such act
    /// refuses, and changes nothing.
    fn withdraw(&self, _name: &str) -> Result<(), String> {
        Err("this store cannot withdraw a ticket".to_string())
    }
    /// The title of a ticket that builds, and what it delivers, are changed. Its checks, paths and cards change
    /// through `set`. What it waits on is not changed. A store that has no such act refuses, and changes nothing.
    fn reword(&self, _name: &str, _title: &str, _delivers: &str) -> Result<(), String> {
        Err("this store cannot change a ticket's words".to_string())
    }
    /// Every decision ticket, by id, each with where it stands, and its answer once it is settled. `list` gives
    /// none of them.
    fn decisions(&self) -> Result<Vec<Value>, String>;
    /// One ticket of either kind, by the id the store gave it. A decision ticket says that it is one
    /// (`is_decision`); a ticket that builds is given as `list` gives it.
    fn get(&self, name: &str) -> Result<Value, String>;
}

/// The Gate's tickets, shared so that a slow answer is waited for without the Gate being held.
pub type Store = Arc<dyn Tickets>;

/// Whether an issue carries the mark of a withdrawn ticket.
fn withdrawn(v: &Value) -> bool {
    v["labels"].as_array().is_some_and(|l| l.iter().any(|x| x == WITHDRAWN_LABEL))
}

/// Each issue by id, and whether it frees what waits on it: it is closed, and was not withdrawn.
fn freeing(issues: &[Value]) -> HashMap<String, bool> {
    issues.iter().map(|v| (v["id"].as_str().unwrap_or("").to_string(), v["status"] == "closed" && !withdrawn(v))).collect()
}

/// The same for what a decision ticket waits on: a withdrawn ticket holds nothing, whenever it was withdrawn.
fn freeing_decisions(issues: &[Value]) -> HashMap<String, bool> {
    issues.iter().map(|v| (v["id"].as_str().unwrap_or("").to_string(), v["status"] == "closed" || withdrawn(v))).collect()
}

// carries out: tracker:advances-and-claims
/// A ticket as the rest of the Gate reads it, from an issue in the shape Beads returns.
fn ticket(v: &Value, closed: &HashMap<String, bool>) -> Value {
    let cope = &v["metadata"]["cope"];
    let proposed = v["labels"].as_array().is_some_and(|l| l.iter().any(|x| x == PROPOSED_LABEL));
    let blocked_by: Vec<String> = cope["blocked_by"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let waiting = blocked_by.iter().any(|b| !closed.get(b).copied().unwrap_or(false));
    let state = match v["status"].as_str().unwrap_or("open") {
        _ if withdrawn(v) => states::WITHDRAWN,
        "closed" => states::LANDED,
        _ if proposed => states::PROPOSED,
        "in_progress" => states::BUILDING,
        _ if waiting => states::BLOCKED,
        _ => states::READY,
    };
    json!({
        "name": v["id"], "title": v["title"], "delivers": v["description"], "state": state,
        "checks": cope["checks"].as_array().cloned().unwrap_or_default(),
        "paths": cope["paths"].as_array().cloned().unwrap_or_default(),
        "pointers": cope["pointers"].as_array().cloned().unwrap_or_default(),
        "blocked_by": blocked_by, "spec": cope["spec"], "plan": cope["plan"],
    })
}

/// The tickets among a tracker's issues: those COPE wrote to build something, each with its state worked out, by
/// name. A decision ticket is not among them.
fn tickets(issues: &[Value]) -> Vec<Value> {
    let closed = freeing(issues);
    let mut list: Vec<Value> = issues.iter().filter(|v| v["metadata"]["cope"].is_object() && !decides(v)).map(|v| ticket(v, &closed)).collect();
    list.sort_by_key(|t| t["name"].as_str().unwrap_or("").to_string());
    list
}

/// The field of COPE's block that marks a ticket as a decision. What it holds is the decision's type. A ticket
/// whose block has no such field is one that builds.
const DECISION: &str = "decision";

/// What a decision ticket gives as its `kind` when it is read. A ticket that builds gives no `kind`, as it never
/// has.
const DECISION_KIND: &str = "decision";

// carries out: tracker:decision-tickets
/// Whether a ticket, as `get` gave it, is a decision ticket and not one that builds.
pub fn is_decision(ticket: &Value) -> bool {
    ticket["kind"] == DECISION_KIND
}

/// COPE's block for a decision ticket. What it waits on is kept as a ticket that builds keeps it.
fn decision_block(kind: &str, cards: &[String], waits_on: &[String]) -> Value {
    json!({ DECISION: kind, "cards": cards, "blocked_by": waits_on })
}

/// The field of COPE's block that holds the card of the chart a decision ticket belongs to. A ticket of no chart
/// has no such field.
const CHART: &str = "chart";

/// COPE's block for a decision ticket that belongs to a chart: the same, with the chart's card.
fn decision_block_of_chart(kind: &str, cards: &[String], waits_on: &[String], chart: &str) -> Value {
    let mut block = decision_block(kind, cards, waits_on);
    block[CHART] = json!(chart);
    block
}

/// Whether an issue is a decision ticket: one COPE wrote, whose block carries the mark.
fn decides(v: &Value) -> bool {
    v["metadata"]["cope"][DECISION].is_string()
}

// carries out: tracker:decision-tickets
/// A decision ticket as the rest of the Gate reads it, from an issue in the shape Beads returns. Its `name` is
/// the words a person calls it by, and its `id` is what the store gave it.
fn decision(v: &Value, closed: &HashMap<String, bool>) -> Value {
    // Where it stands is one of four, and never a state of a ticket that builds, whatever labels the issue
    // carries: settled once it is closed; taken up while it has the status `claim` sets; waiting while a ticket
    // it waits on, of either kind, is not closed or is not known at all; and otherwise one that can be taken now.
    // One that is waiting says which ids still hold it, in `still_waits_on`. One that is settled gives the
    // reason it was closed with as its `answer`, unchanged.
    let cope = &v["metadata"]["cope"];
    let waits_on: Vec<String> = cope["blocked_by"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let held_by: Vec<String> = waits_on.iter().filter(|b| !closed.get(*b).copied().unwrap_or(false)).cloned().collect();
    let standing = match v["status"].as_str().unwrap_or("open") {
        "closed" => standings::SETTLED,
        "in_progress" => standings::TAKEN_UP,
        _ if !held_by.is_empty() => standings::WAITING,
        _ => standings::CAN_BE_TAKEN_NOW,
    };
    let mut read = json!({
        "kind": DECISION_KIND, "id": v["id"], "name": v["title"], "question": v["description"], "type": cope[DECISION],
        "cards": cope["cards"].as_array().cloned().unwrap_or_default(),
        "waits_on": waits_on, "standing": standing,
        "still_waits_on": if standing == standings::WAITING { held_by } else { Vec::new() },
    });
    if standing == standings::SETTLED {
        read["answer"] = v["close_reason"].clone();
    }
    // Only a ticket that belongs to a chart says so.
    if cope[CHART].is_string() {
        read["chart"] = cope[CHART].clone();
    }
    read
}

/// The decision tickets among a tracker's issues, each with where it stands worked out, by id.
fn decisions(issues: &[Value]) -> Vec<Value> {
    let closed = freeing_decisions(issues);
    let mut list: Vec<Value> = issues.iter().filter(|v| decides(v)).map(|v| decision(v, &closed)).collect();
    list.sort_by_key(|t| t["id"].as_str().unwrap_or("").to_string());
    list
}

// carries out: tracker:decision-tickets
/// One ticket of either kind among a tracker's issues, by the id the store gave it. A ticket that builds is
/// given as `tickets` gives it, and a decision ticket as `decisions` does, which is how it says which it is.
fn found(issues: &[Value], id: &str) -> Result<Value, String> {
    tickets(issues).into_iter().find(|t| t["name"] == id).or_else(|| decisions(issues).into_iter().find(|t| t["id"] == id)).ok_or_else(|| format!("there is no ticket called {id}"))
}

/// The state of a ticket that builds, as `found` gave it. A decision ticket has none, and is refused: the acts
/// that ask this are for tickets that build.
fn state_of<'a>(ticket: &'a Value, name: &str) -> Result<&'a str, String> {
    if is_decision(ticket) {
        return Err(format!("{name} is a decision ticket, and not a ticket that builds"));
    }
    Ok(ticket["state"].as_str().unwrap_or(""))
}

/// Refuses where an issue carries the mark of a withdrawn ticket: `to` says what was asked of it.
fn not_withdrawn(issue: &Value, name: &str, to: &str) -> Result<(), String> {
    if withdrawn(issue) {
        return Err(format!("{name} is {}, and a ticket that is {} cannot be {to}", states::WITHDRAWN, states::WITHDRAWN));
    }
    Ok(())
}

/// Whether a ticket may be withdrawn: any ticket that builds, but one that has landed. One that is withdrawn
/// already is left as it is, which `Ok(false)` says.
fn may_be_withdrawn(ticket: &Value, name: &str) -> Result<bool, String> {
    match state_of(ticket, name)? {
        states::LANDED => Err(format!("{name} has {}, and a ticket that has {} is not withdrawn", states::LANDED, states::LANDED)),
        states::WITHDRAWN => Ok(false),
        _ => Ok(true),
    }
}

/// Whether a ticket may be put back to ready: only one that builds.
fn may_go_back(ticket: &Value, name: &str) -> Result<(), String> {
    match state_of(ticket, name)? {
        states::BUILDING => Ok(()),
        state => Err(format!("{name} is {state}, and only a ticket that is {} is put back to {}", states::BUILDING, states::READY)),
    }
}

// ---------------------------------------------------------------------------------------------- Beads

/// Tickets kept in Beads, in the project's own folder.
pub struct Beads {
    project: PathBuf,
    program: String,
    /// What Beads last said, kept for a few seconds: the page asks often. It is the issues as Beads gave them,
    /// so that the tickets that build and the decision tickets are read from one asking.
    seen: Mutex<Option<(Instant, Vec<Value>)>>,
}

/// The file that says a `.beads` folder is this project's own tracker, written once that has been seen to be so.
const OWN: &str = "cope-own";

impl Beads {
    pub fn new(project: &Path, settings: &Value) -> Beads {
        Beads { project: project.to_path_buf(), program: settings["beads"]["program"].as_str().unwrap_or("bd").to_string(), seen: Mutex::new(None) }
    }

    fn folder(&self) -> PathBuf {
        self.project.join(".beads")
    }

    /// Run Beads on this project's own database. It is named on every call, because Beads otherwise looks up
    /// through the folders above for one. Found by the first run on this repository, which sits under a folder
    /// with a shared tracker: Beads copied that tracker down and wrote to its settings.
    fn bd(&self, args: &[&str]) -> Result<String, String> {
        *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let out = Command::new(&self.program).args(args).current_dir(&self.project).env("BD_NON_INTERACTIVE", "1").env("BEADS_DIR", self.folder()).output().map_err(|e| format!("Beads could not be run: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        } else {
            Err(format!("Beads said: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string())
        }
    }

    fn issues(&self) -> Result<Vec<Value>, String> {
        let text = self.bd(&["list", "--all", "--limit", "0", "--json"])?;
        serde_json::from_str(text.trim()).map_err(|e| format!("what Beads said could not be read: {e}"))
    }

    // carries out: tracker:decision-tickets
    /// The issues as Beads last gave them, asked for again only once they are five seconds old. The tickets that
    /// build and the decision tickets are both read from this, so one asking of Beads serves both. Reading does
    /// not clear it; anything said to Beads does. A project with no `.beads` folder has no tickets yet, and Beads
    /// is not asked: asked there, it ends with an error, which would read as a store that cannot be asked.
    fn kept(&self) -> Result<Vec<Value>, String> {
        if !self.folder().is_dir() {
            return Ok(Vec::new());
        }
        if let Some((at, issues)) = self.seen.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            if at.elapsed() < Duration::from_secs(5) {
                return Ok(issues.clone());
            }
        }
        let issues = self.issues()?;
        *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), issues.clone()));
        Ok(issues)
    }

    /// Refuses where the ticket is withdrawn, read afresh from Beads, which would itself carry out what was asked.
    fn not_withdrawn(&self, name: &str, to: &str) -> Result<(), String> {
        *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = None;
        match self.kept()?.iter().find(|v| v["id"] == name) {
            Some(issue) => not_withdrawn(issue, name, to),
            None => Ok(()),
        }
    }

    /// Beads is started in the project's folder the first time it is needed, and is used only once it has been
    /// seen to be this project's own: holding nothing, or nothing but tickets COPE wrote. A tracker that is not
    /// is refused every time, not only the first.
    fn ensure(&self) -> Result<(), String> {
        let mark = self.folder().join(OWN);
        if mark.is_file() {
            return Ok(());
        }
        if !self.folder().is_dir() {
            let name: String = self.project.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default().chars().filter(|c| c.is_ascii_alphanumeric()).take(4).collect();
            let prefix = if name.is_empty() { "t".to_string() } else { name };
            // Beads adds lines to the project's .gitignore. That file is the project's, so it is put back as it
            // was, and what Beads keeps is left out of git through the folder's own exclude list instead. Its
            // "stealth" start-up is not used: it writes to the settings of a tracker in a folder above.
            let ignore = self.project.join(".gitignore");
            let before = std::fs::read(&ignore).ok();
            let started = self.bd(&["init", "--prefix", &prefix, "--skip-hooks", "--skip-agents", "--quiet"]);
            match &before {
                Some(bytes) => { let _ = std::fs::write(&ignore, bytes); }
                None => { let _ = std::fs::remove_file(&ignore); }
            }
            started?;
            let exclude = self.project.join(".git").join("info").join("exclude");
            if exclude.parent().is_some_and(|p| p.is_dir()) {
                let had = std::fs::read_to_string(&exclude).unwrap_or_default();
                if !had.lines().any(|l| l.trim() == ".beads/") {
                    let _ = std::fs::write(&exclude, format!("{}\n# kept by COPE's Tracker\n.beads/\n*.gate.lock*\n", had.trim_end()));
                }
            }
        }
        let foreign = self.issues()?.iter().filter(|v| !v["metadata"]["cope"].is_object()).count();
        if foreign > 0 {
            return Err(format!("the Beads tracker in this folder holds {foreign} tickets COPE did not write, so it is not this project's own. Nothing was written to it. Remove the .beads folder here, or say where this project's tickets should be kept"));
        }
        std::fs::write(&mark, "This tracker was started by COPE for this project alone.\n").map_err(|e| format!("the tracker could not be marked as this project's own: {e}"))
    }
}

impl Tickets for Beads {
    fn list(&self) -> Result<Vec<Value>, String> {
        Ok(tickets(&self.kept()?))
    }

    fn get(&self, name: &str) -> Result<Value, String> {
        // Asked for where a decision rests on it, so it is read afresh.
        *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = None;
        found(&self.kept()?, name)
    }

    fn create(&self, title: &str, delivers: &str, cope: &Value) -> Result<String, String> {
        self.ensure()?;
        let meta = json!({ "cope": cope }).to_string();
        // The title is given by its flag, so one that begins with a dash is a title and not a flag of its own.
        let out = self.bd(&["create", "--title", title, "-d", delivers, "-l", PROPOSED_LABEL, "--metadata", &meta, "--silent"])?;
        out.lines().map(str::trim).filter(|l| !l.is_empty()).last().map(String::from).ok_or_else(|| "Beads gave the ticket no name".to_string())
    }

    fn blocks(&self, name: &str, on: &str) -> Result<(), String> {
        self.bd(&["dep", "add", name, on]).map(|_| ())
    }

    fn set(&self, name: &str, cope: &Value) -> Result<(), String> {
        self.bd(&["update", name, "--metadata", &json!({ "cope": cope }).to_string()]).map(|_| ())
    }

    fn approve(&self, names: &[String]) -> Result<(), String> {
        for n in names {
            self.bd(&["label", "remove", n, PROPOSED_LABEL])?;
        }
        Ok(())
    }

    fn claim(&self, name: &str) -> Result<(), String> {
        self.not_withdrawn(name, "claimed")?;
        self.bd(&["update", name, "--status", "in_progress"]).map(|_| ())
    }

    // carries out: tracker:decision-tickets
    fn put_down(&self, name: &str) -> Result<(), String> {
        // The status an issue has before `claim`: Beads then reads it back as open.
        self.bd(&["update", name, "--status", "open"]).map(|_| ())
    }

    fn close(&self, name: &str, why: &str) -> Result<(), String> {
        self.not_withdrawn(name, "closed as landed")?;
        self.bd(&["close", name, "--reason", why]).map(|_| ())
    }

    fn back_to_ready(&self, name: &str) -> Result<(), String> {
        may_go_back(&self.get(name)?, name)?;
        // The status an issue has before `claim`. Beads keeps its dependencies as they were.
        self.bd(&["update", name, "--status", "open"]).map(|_| ())
    }

    fn withdraw(&self, name: &str) -> Result<(), String> {
        if !may_be_withdrawn(&self.get(name)?, name)? {
            return Ok(());
        }
        // Beads has no status that keeps an issue and frees nothing: a closed issue frees what waits on it. So
        // the mark is a label, and the issue's status, its other labels and its dependencies stay as they were.
        self.bd(&["label", "add", name, WITHDRAWN_LABEL]).map(|_| ())
    }

    fn reword(&self, name: &str, title: &str, delivers: &str) -> Result<(), String> {
        state_of(&self.get(name)?, name)?;
        // Beads lets both be changed in one update, and leaves the issue's status, labels, metadata and
        // dependencies as they were. Each is given by its flag, as `create` gives the title.
        self.bd(&["update", name, "--title", title, "-d", delivers]).map(|_| ())
    }

    // carries out: tracker:decision-tickets
    fn close_decision(&self, id: &str, answer: &str) -> Result<(), String> {
        // Beads knows what a decision ticket waits on: `decisions::write` tells it through `blocks`, which is
        // `bd dep add`, once the ticket is written. So a plain `bd close` of one that still waits on an open
        // issue ends with `cannot close blocked issue`, and any open decision ticket may be closed. That is why
        // this close is forced. Forced, it closes one that is waiting, one that is in progress and one that is
        // neither, gives the answer back unchanged as `close_reason`, and leaves what it waited on open.
        // Beads does not refuse a second close, so one that is settled is refused before this is asked.
        self.bd(&["close", id, "--force", "--reason", answer]).map(|_| ())
    }

    fn write_decision(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String]) -> Result<String, String> {
        self.ensure()?;
        let meta = json!({ "cope": decision_block(kind, cards, waits_on) }).to_string();
        // No label is given, so the issue is open and not proposed: Beads then writes it with no `labels` at all.
        // This one `bd create` puts what the ticket waits on into COPE's block alone, which is what the Gate
        // works out where it stands from. It tells Beads of no dependency. Beads's own record is told afterwards
        // by `decisions::write`, one `blocks` for each ticket it waits on, as `plan::propose` tells it for a
        // ticket that builds. A wait Beads was not told of stops no plain close in Beads.
        let out = self.bd(&["create", "--title", name, "-d", question, "--metadata", &meta, "--silent"])?;
        out.lines().map(str::trim).filter(|l| !l.is_empty()).last().map(String::from).ok_or_else(|| "Beads gave the ticket no name".to_string())
    }

    fn write_decision_of_chart(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String], chart: &str) -> Result<String, String> {
        self.ensure()?;
        // The one `bd create` that writes the ticket carries the chart's card in COPE's block.
        let meta = json!({ "cope": decision_block_of_chart(kind, cards, waits_on, chart) }).to_string();
        let out = self.bd(&["create", "--title", name, "-d", question, "--metadata", &meta, "--silent"])?;
        out.lines().map(str::trim).filter(|l| !l.is_empty()).last().map(String::from).ok_or_else(|| "Beads gave the ticket no name".to_string())
    }

    fn decisions(&self) -> Result<Vec<Value>, String> {
        Ok(decisions(&self.kept()?))
    }
}

// ---------------------------------------------------------------------------------------------- in memory

/// Tickets kept in memory, as issues in the shape Beads returns, so both kinds work out a ticket's state, and
/// where a decision ticket stands, the same way. `fail` makes every later call fail with what it holds, to show
/// what the Gate does then.
#[derive(Default)]
pub struct InMemory {
    issues: Mutex<Vec<Value>>,
    pub fail: Mutex<Option<String>>,
    /// Makes only the closing of a ticket fail.
    pub fail_close: Mutex<Option<String>>,
    /// Makes only `blocks` fail: the store's own record cannot be told what a ticket waits on.
    pub fail_blocks: Mutex<Option<String>>,
    /// The words every reading is to fail with once a change has been let through, and whether one has been
    /// since they were given. Set and unset by `fail_readings_after_the_next_change`.
    fail_readings: Mutex<Option<(String, bool)>>,
    /// What `blocks` has told it, as Beads keeps what `bd dep add` tells it: each a ticket, and one it waits on.
    /// It is the store's own record of what waits on what, apart from the `blocked_by` in COPE's block, and is
    /// all a plain `close` looks at.
    told: Mutex<Vec<(String, String)>>,
}

impl InMemory {
    fn with<T>(&self, f: impl FnOnce(&mut Vec<Value>) -> Result<T, String>) -> Result<T, String> {
        if let Some(why) = self.fail.lock().unwrap().clone() {
            return Err(why);
        }
        f(&mut self.issues.lock().unwrap())
    }

    /// One of the three readings: `list`, `decisions` or `get`. It fails where readings were made to fail and a
    /// change has been let through since.
    fn reading<T>(&self, f: impl FnOnce(&mut Vec<Value>) -> Result<T, String>) -> Result<T, String> {
        if let Some((why, true)) = self.fail_readings.lock().unwrap().clone() {
            return Err(why);
        }
        self.with(f)
    }

    /// Anything that is not a reading. One that was carried out is the change readings fail after, where they
    /// were made to.
    fn change<T>(&self, f: impl FnOnce(&mut Vec<Value>) -> Result<T, String>) -> Result<T, String> {
        let done = self.with(f)?;
        if let Some((_, changed)) = self.fail_readings.lock().unwrap().as_mut() {
            *changed = true;
        }
        Ok(done)
    }

    fn on<T>(&self, name: &str, f: impl FnOnce(&mut Value) -> T) -> Result<T, String> {
        self.change(|issues| issues.iter_mut().find(|v| v["id"] == name).map(f).ok_or_else(|| format!("there is no ticket called {name}")))
    }

    /// A third way to make it fail on purpose, beside `fail` and `fail_close`: given words, it goes on letting
    /// changes through, and every reading (`list`, `decisions`, `get`) that comes after the next change fails
    /// with those words. That is a store that took a step and then could not be asked what it holds. Given none,
    /// readings answer again.
    pub fn fail_readings_after_the_next_change(&self, why: Option<&str>) {
        *self.fail_readings.lock().unwrap() = why.map(|why| (why.to_string(), false));
    }

    // carries out: tracker:decision-tickets
    /// Close an issue with what it is closed with, which is kept where Beads gives it back, unchanged. Unless it
    /// is forced, an issue that still waits on one that is not closed is refused, as Beads refuses it and in
    /// words like Beads's, and nothing is changed. What an issue waits on is here what the store was told
    /// through `blocks`, as it is in Beads, and never the `blocked_by` in COPE's block: a wait the store was not
    /// told of stops no close.
    fn closed(&self, name: &str, why: &str, forced: bool) -> Result<(), String> {
        if let Some(why) = self.fail_close.lock().unwrap().clone() {
            return Err(why);
        }
        self.change(|issues| {
            if !forced {
                let told = self.told.lock().unwrap();
                let held_by: Vec<&str> = told.iter().filter(|(waits, _)| waits == name).map(|(_, on)| on.as_str()).filter(|on| issues.iter().any(|v| v["id"] == *on && v["status"] != "closed")).collect();
                if !held_by.is_empty() {
                    return Err(format!("cannot close blocked issue {name}: it still waits on {}", held_by.join(", ")));
                }
            }
            let issue = issues.iter_mut().find(|v| v["id"] == name).ok_or_else(|| format!("there is no ticket called {name}"))?;
            issue["status"] = json!("closed");
            issue["close_reason"] = json!(why);
            Ok(())
        })
    }

    // carries out: tracker:decision-tickets
    /// What it was told through `blocks`, in the order it was told: each a ticket, and one it waits on. A wait
    /// that is only in COPE's block of a ticket, and was never told through `blocks`, is not among them.
    pub fn told_through_blocks(&self) -> Vec<(String, String)> {
        self.told.lock().unwrap().clone()
    }

    /// An issue COPE did not write, as a shared tracker would hold.
    pub fn add_foreign(&self, id: &str) {
        self.issues.lock().unwrap().push(json!({ "id": id, "title": "someone else's", "status": "open", "labels": [] }));
    }
}

impl Tickets for InMemory {
    fn list(&self) -> Result<Vec<Value>, String> {
        self.reading(|issues| Ok(tickets(issues)))
    }

    fn get(&self, name: &str) -> Result<Value, String> {
        self.reading(|issues| found(issues, name))
    }

    fn create(&self, title: &str, delivers: &str, cope: &Value) -> Result<String, String> {
        self.change(|issues| {
            let id = format!("t-{}", issues.len() + 1);
            issues.push(json!({ "id": id, "title": title, "description": delivers, "status": "open", "labels": [PROPOSED_LABEL], "metadata": { "cope": cope } }));
            Ok(id)
        })
    }

    // carries out: tracker:decision-tickets
    fn blocks(&self, name: &str, on: &str) -> Result<(), String> {
        if let Some(why) = self.fail_blocks.lock().unwrap().clone() {
            return Err(why);
        }
        // As `bd dep add` does: an id nobody knows is refused, one that is already closed may be waited on, and
        // what it is told twice is one edge.
        self.change(|issues| {
            for id in [on, name] {
                if !issues.iter().any(|v| v["id"] == id) {
                    return Err(format!("there is no ticket called {id}"));
                }
            }
            let mut told = self.told.lock().unwrap();
            if !told.iter().any(|(waits, held_by)| waits == name && held_by == on) {
                told.push((name.to_string(), on.to_string()));
            }
            Ok(())
        })
    }

    fn set(&self, name: &str, cope: &Value) -> Result<(), String> {
        self.on(name, |v| v["metadata"]["cope"] = cope.clone())
    }

    fn approve(&self, names: &[String]) -> Result<(), String> {
        for n in names {
            self.on(n, |v| v["labels"] = json!([]))?;
        }
        Ok(())
    }

    fn claim(&self, name: &str) -> Result<(), String> {
        self.change(|issues| {
            let issue = issues.iter_mut().find(|v| v["id"] == name).ok_or_else(|| format!("there is no ticket called {name}"))?;
            not_withdrawn(issue, name, "claimed")?;
            issue["status"] = json!("in_progress");
            Ok(())
        })
    }

    fn put_down(&self, name: &str) -> Result<(), String> {
        self.on(name, |v| v["status"] = json!("open"))
    }

    // carries out: tracker:decision-tickets
    fn close(&self, name: &str, why: &str) -> Result<(), String> {
        // A plain close, which is refused for an issue that still waits, as Beads refuses it. A withdrawn ticket
        // is refused before that, and nothing is changed.
        if let Some(issue) = self.issues.lock().unwrap().iter().find(|v| v["id"] == name) {
            not_withdrawn(issue, name, "closed as landed")?;
        }
        self.closed(name, why, false)
    }

    fn back_to_ready(&self, name: &str) -> Result<(), String> {
        self.change(|issues| {
            may_go_back(&found(issues, name)?, name)?;
            let issue = issues.iter_mut().find(|v| v["id"] == name).ok_or_else(|| format!("there is no ticket called {name}"))?;
            issue["status"] = json!("open");
            Ok(())
        })
    }

    fn withdraw(&self, name: &str) -> Result<(), String> {
        self.change(|issues| {
            if !may_be_withdrawn(&found(issues, name)?, name)? {
                return Ok(());
            }
            let issue = issues.iter_mut().find(|v| v["id"] == name).ok_or_else(|| format!("there is no ticket called {name}"))?;
            // As `bd label add` does: the label is put beside those the issue has, and nothing else is changed.
            match issue["labels"].as_array_mut() {
                Some(labels) => labels.push(json!(WITHDRAWN_LABEL)),
                None => issue["labels"] = json!([WITHDRAWN_LABEL]),
            }
            Ok(())
        })
    }

    fn reword(&self, name: &str, title: &str, delivers: &str) -> Result<(), String> {
        self.change(|issues| {
            state_of(&found(issues, name)?, name)?;
            let issue = issues.iter_mut().find(|v| v["id"] == name).ok_or_else(|| format!("there is no ticket called {name}"))?;
            issue["title"] = json!(title);
            issue["description"] = json!(delivers);
            Ok(())
        })
    }

    // carries out: tracker:decision-tickets
    fn close_decision(&self, id: &str, answer: &str) -> Result<(), String> {
        // A forced close, as Beads is asked for one: it closes an issue that still waits, and leaves what it
        // waited on as it was.
        self.closed(id, answer, true)
    }

    fn write_decision(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String]) -> Result<String, String> {
        self.change(|issues| {
            let id = format!("t-{}", issues.len() + 1);
            // As Beads writes an issue that was given no label: open, and with no `labels` at all.
            issues.push(json!({ "id": id, "title": name, "description": question, "status": "open", "metadata": { "cope": decision_block(kind, cards, waits_on) } }));
            Ok(id)
        })
    }

    fn write_decision_of_chart(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String], chart: &str) -> Result<String, String> {
        self.change(|issues| {
            let id = format!("t-{}", issues.len() + 1);
            issues.push(json!({ "id": id, "title": name, "description": question, "status": "open", "metadata": { "cope": decision_block_of_chart(kind, cards, waits_on, chart) } }));
            Ok(id)
        })
    }

    fn decisions(&self) -> Result<Vec<Value>, String> {
        self.reading(|issues| Ok(decisions(issues)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cope(blocked_by: &[&str]) -> Value {
        json!({ "checks": [], "paths": ["src/**"], "pointers": [], "spec": "/spec.md", "plan": 7, "blocked_by": blocked_by })
    }

    fn state(t: &InMemory, name: &str) -> String {
        t.get(name).unwrap()["state"].as_str().unwrap().to_string()
    }

    // shows: tracker:advances-and-claims, tracker:closes-what-landed
    #[test]
    fn a_ticket_goes_from_proposed_to_landed_and_frees_what_waited_on_it() {
        let t = InMemory::default();
        let a = t.create("A", "the first", &cope(&[])).unwrap();
        let b = t.create("B", "waits on A", &cope(&[&a])).unwrap();
        t.blocks(&b, &a).unwrap();
        assert_eq!((state(&t, &a), state(&t, &b)), (states::PROPOSED.to_string(), states::PROPOSED.to_string()), "nothing is ready before its plan is approved");

        t.approve(&[a.clone(), b.clone()]).unwrap();
        assert_eq!((state(&t, &a), state(&t, &b)), (states::READY.to_string(), states::BLOCKED.to_string()));

        t.claim(&a).unwrap();
        assert_eq!((state(&t, &a), state(&t, &b)), (states::BUILDING.to_string(), states::BLOCKED.to_string()));

        t.close(&a, "landed").unwrap();
        assert_eq!((state(&t, &a), state(&t, &b)), (states::LANDED.to_string(), states::READY.to_string()), "landing A is what makes B ready");
    }

    // shows: tracker:advances-and-claims
    #[test]
    fn a_ticket_that_waits_on_one_nobody_knows_stays_blocked() {
        let t = InMemory::default();
        let a = t.create("A", "waits on a ticket that is not there", &cope(&["gone"])).unwrap();
        t.approve(&[a.clone()]).unwrap();
        assert_eq!(state(&t, &a), states::BLOCKED);
    }

    #[test]
    fn only_what_cope_wrote_is_a_ticket() {
        let t = InMemory::default();
        t.add_foreign("someone-1");
        let a = t.create("A", "ours", &cope(&[])).unwrap();
        let list = t.list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["name"], a.as_str());
        assert!(t.get("someone-1").is_err());
    }

    #[test]
    fn a_tracker_that_cannot_be_asked_is_an_error_and_not_an_empty_plan() {
        let t = InMemory::default();
        t.create("A", "ours", &cope(&[])).unwrap();
        *t.fail.lock().unwrap() = Some("Beads could not be run".into());
        assert!(t.list().is_err());
        assert!(t.get("t-1").unwrap_err().contains("could not be run"), "not: there is no ticket called t-1");
    }
}
