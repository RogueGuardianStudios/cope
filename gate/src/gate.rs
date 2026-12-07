//! The Gate as it is held while it runs: its sessions, the Orc's seat, its log, its project and its settings.
//!
//! Everything else in the crate is something the Gate does. This is only what it is.

use crate::guard::Limits;
use crate::ledger::Ledger;
use crate::names::kinds;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};

/// What reads a report as it is handed in: it is given the session's name and the report, and says what does not
/// hold. It is called with the Gate held, so it asks nothing of the Gate.
pub type HandInCheck = Arc<dyn Fn(&str, &Value) -> Vec<String> + Send + Sync>;

/// What a session's report is held against as it is handed in, and how many times it may be given back.
#[derive(Clone)]
pub struct HandIn {
    pub check: HandInCheck,
    /// How many times a report may be given back in one session.
    pub times: u32,
    /// How many of those are left in this one.
    pub left: u32,
}

pub struct Session {
    pub id: String,
    pub role: String,
    pub ticket: Option<String>,
    pub limits: Limits,
    /// The tools this session is offered (6.1, 6.2).
    pub tools: Vec<String>,
    /// The keys its report must have (10.3).
    pub shape: Vec<String>,
    /// The cards its task points to (6.5).
    pub pointers: Vec<String>,
    pub plain: u32,
    pub probing: u32,
    pub bad_reports: u32,
    /// No more calls are carried out.
    pub ended: bool,
    /// Its agent host process has gone and its end is recorded.
    pub closed: bool,
    pub cause: Option<String>,
    pub report: Option<Value>,
    /// The report was passed on marked as not in the shape asked for (10.4).
    pub marked: bool,
    /// The command it is running now, so that stop can end it (11.4).
    pub running: Option<u32>,
    /// When the command it is running began (seconds since the epoch), and what it is: program and args.
    pub running_since: Option<u64>,
    pub running_what: Option<(String, Vec<String>)>,
    /// An overrun has already been noted for the command running now (8.7).
    pub overrun_noted: bool,
    /// An overrun has already been noted for the session itself (8.12).
    pub overrun_session_noted: bool,
    /// Its agent host process.
    pub host: Option<u32>,
    pub tokens: Option<Value>,
    /// The agent host's own name for the session, so that a fix round can resume it.
    pub host_session: Option<String>,
    /// How many fix rounds this builder has had.
    pub round: u32,
    /// What it was started with, kept for a fix round.
    pub system: String,
    /// Entries of the WorkBooks that fit, which the Gate hands over itself when it sees the moment for one, and
    /// those it has handed over already.
    pub on_call: Vec<crate::guidance::OnCall>,
    pub handed: Vec<String>,
    pub model: String,
    pub effort: String,
    /// What its report is held against as it is handed in, where the work it is part of names a check.
    pub hand_in: Option<HandIn>,
    /// Where the agent host could not be launched for it, or ended before its session had begun: which program,
    /// and what Windows said. None for every other session, among them one ended for listing the wrong tools.
    pub could_not_start: Option<Value>,
    /// When it was started, so that its research limit is counted from then (spec 07, B11).
    pub began: std::time::Instant,
    /// How long it had run when the Orc's wait last came back at its research limit: nought until it first has. The
    /// next coming back is one limit after this.
    pub limit_last: std::time::Duration,
    /// Whether the Orc's wait has come back at its research limit and the user's answer has not yet been given
    /// (spec 07, B11, the setting).
    pub awaiting_answer: bool,
}

impl Session {
    /// A session as it is before anything has happened in it. Every place that makes one starts from this, so a
    /// new field is given its starting value here and nowhere else.
    pub fn new(id: &str, role: &str, limits: Limits) -> Session {
        Session {
            id: id.to_string(), role: role.to_string(), ticket: None, limits,
            tools: Vec::new(), shape: Vec::new(), pointers: Vec::new(),
            plain: 0, probing: 0, bad_reports: 0, ended: false, closed: false, cause: None, report: None, marked: false,
            running: None, running_since: None, running_what: None, overrun_noted: false, overrun_session_noted: false,
            host: None, tokens: None, host_session: None, round: 0, system: String::new(), on_call: Vec::new(), handed: Vec::new(), model: String::new(), effort: String::new(), hand_in: None, could_not_start: None,
            began: std::time::Instant::now(), limit_last: std::time::Duration::ZERO,
            awaiting_answer: false,
        }
    }
}

/// One piece of work on its way through an agent pattern.
pub struct Run {
    pub id: String,
    pub pattern: String,
    /// The hash of the pattern as it was when the step started. The step keeps to that pattern whatever the file
    /// says later.
    pub pattern_hash: String,
    /// The pattern as it was read when the step started.
    pub def: Value,
    pub ticket: Option<String>,
    pub question: Option<String>,
    /// What the Orc adds for a slot, beside the task, by the slot's name.
    pub notes: Value,
    /// The cards every Runner of the step is pointed to.
    pub pointers: Vec<String>,
    /// The session that last filled each slot.
    pub sessions: HashMap<String, String>,
    /// The one word each slot last returned, which is what the pattern routes on.
    pub outcomes: HashMap<String, String>,
    pub details: HashMap<String, Value>,
    /// Slots that were started and have not finished.
    pub waiting: Vec<String>,
    /// Slots that have finished since the last move.
    pub finished: Vec<String>,
    /// How many times each counted way back may still be taken.
    pub counts: HashMap<String, u64>,
    /// The outcome the step ended in, once it has.
    pub ended: Option<String>,
    pub why: Option<String>,
    /// The number of its last token in the log.
    pub token: u64,
    /// A move is being carried out, so what has finished so far is not yet the whole of it.
    pub firing: bool,
    /// The slots whose Runner could not start, each with that Runner's session, held until the user says what is to
    /// be done. Every pattern has this, and no pattern card names it.
    pub could_not_start: Vec<(String, String)>,
    /// Why the step waits for the user's word, in plain words, while it does. It has not ended while it waits, so
    /// nothing of it is closed for good.
    pub waits: Option<String>,
}

/// Something the Gate itself does as a slot of a pattern, such as landing. It is given the step's ticket and
/// sessions and the slot as the pattern writes it, and returns its outcome as one word, with the detail.
pub type Action = fn(&Shared, &Value, &Value) -> (String, Value);
/// What takes a Runner's report: the Gate, the session's secret and what was handed in. It answers what the Runner
/// is told, or what was wrong with the report.
pub type TakeReport = fn(&mut Gate, &str, &Value) -> Result<Value, String>;

pub struct Seat {
    pub id: String,
    pub name: String,
    /// Seconds since the epoch, as recorded at seating.
    pub since: u64,
}

pub struct Gate {
    pub ledger: Ledger,
    /// By secret (5.15).
    pub sessions: HashMap<String, Session>,
    pub project: PathBuf,
    pub settings: Value,
    pub port: u16,
    pub count: u32,
    /// The seat held now, if any (spec 02 A3): one held connection, one at a time.
    pub seat: Option<Seat>,
    /// Where tickets are kept. Beads, unless a check has put something else in its place.
    pub tickets: crate::tracker::Store,
    /// Steps in progress, and those that have ended in this run of the Gate.
    pub runs: HashMap<String, Run>,
    /// What the Gate can do as a slot of a pattern, by name. Filled where the Gate is put together.
    pub actions: HashMap<String, Action>,
    /// The part that takes a Runner's report. Set where the parts are put together.
    pub take_report: Option<TakeReport>,
    /// What reading each pattern as a net found, by the hash of the pattern's contents: that it is sound, or what is
    /// wrong with it. A pattern is read once for each hash, and never judged by its name.
    pub readings: HashMap<String, Result<String, String>>,
    /// First Contact, where one has been started in this sitting: whether it is still running, what stage it is
    /// at, and what it came to.
    pub first_contact: Option<Value>,
}

/// The Gate, and a bell that is rung whenever a session closes, for anything waiting on one.
pub type Shared = Arc<(Mutex<Gate>, Condvar)>;

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// The Gate, locked. A thread that panicked while it held the lock does not take the Gate down with it: the lock
/// is taken all the same, since every change to the Gate that matters is in the log first.
pub fn lock(shared: &Shared) -> std::sync::MutexGuard<'_, Gate> {
    shared.0.lock().unwrap_or_else(|e| e.into_inner())
}

impl Gate {
    /// The one place a Gate is built, so later fields need one place.
    pub fn new(mut ledger: Ledger, project: PathBuf, settings: Value) -> Gate {
        ledger.set_part_size(crate::caps::part_size(&settings));
        let tickets: crate::tracker::Store = Arc::new(crate::tracker::Beads::new(&project, &settings));
        Gate { ledger, sessions: HashMap::new(), project, settings, port: 0, count: 0, seat: None, tickets, runs: HashMap::new(), actions: HashMap::new(), take_report: None, readings: HashMap::new(), first_contact: None }
    }

    /// A session by the name it goes by. Sessions are kept by their secret; everything but a Runner's own call
    /// knows one by its name.
    pub fn session(&self, id: &str) -> Result<&Session, String> {
        self.sessions.values().find(|s| s.id == id).ok_or_else(|| format!("there is no session called {id}"))
    }

    pub fn session_mut(&mut self, id: &str) -> Option<&mut Session> {
        self.sessions.values_mut().find(|s| s.id == id)
    }

    /// An entry that needs the Orc's attention (12.12). Returns its number.
    pub fn event(&mut self, session: &str, why: &str, more: Value) -> u64 {
        self.ledger.add(session, kinds::EVENT_FOR_THE_ORC, json!({ "why": why, "more": more })).unwrap_or(0)
    }
}
