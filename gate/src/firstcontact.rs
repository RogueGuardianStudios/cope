//! First Contact: a repository that already holds code is read, from its files to a map of it, with nobody asked.
//!
//! It gives three things, to the best the Gate and its Runners can do: the project's taxonomy, its code graph and
//! its ontology. The taxonomy and the code graph are facts, read by the Gate. The ontology is judgement: Runners
//! propose the parts, a level at a time, then what each part does, then the stories that walk the parts. None of
//! that is taken on a Runner's word where the files can settle it. A part's files must be there. A behaviour must
//! quote the code that shows it, and the quote must be in the file. A story must follow the connections. Then a
//! second Runner, which is not given how any claim was come to, checks each claim against the code, and what it
//! finds is written beside the claim.
//!
//! The stages, their order, the role each uses and its numbers are the PlayBook's, read from
//! `first-contact/first-contact.md`. How each stage is carried out is here. Every card written is marked as
//! extracted from the code and reviewed by nobody. The last stage writes a card that says how right the whole
//! came out, by counts the Gate made itself.
//!
//! A stage does what is not yet done, so First Contact that was stopped can be started again and goes on.

use crate::cards;
use crate::dispatch::{self, Ask};
use crate::gate::{lock, strings, HandIn, Shared};
use crate::names::{kinds, senders};
use crate::ontology::{self, Card};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

/// Where what First Contact came to is written, among the cards.
pub const REPORT: &str = "/facts/first-contact.md";

/// The stages the Gate knows how to carry out.
const STAGES: [&str; 7] = ["facts", "top level", "lower levels", "behaviours", "stories", "check", "report"];

// carries out: librarian:first-contact-is-the-playbooks
/// First Contact as the PlayBook writes it: the one block of JSON in `first-contact/first-contact.md`.
pub fn procedure(playbook: &Path) -> Result<Value, String> {
    let at = playbook.join("first-contact").join("first-contact.md");
    let text = fs::read_to_string(&at).map_err(|_| format!("the PlayBook has no First Contact: there is nothing at {}", at.display()))?.replace("\r\n", "\n");
    let block = text.split_once("```json\n").and_then(|(_, rest)| rest.split_once("\n```")).map(|(b, _)| b).ok_or("the PlayBook's First Contact holds no procedure")?;
    let def: Value = serde_json::from_str(block).map_err(|e| format!("the PlayBook's First Contact cannot be read: {e}"))?;
    let stages = def["stages"].as_array().cloned().unwrap_or_default();
    if stages.is_empty() {
        return Err("the PlayBook's First Contact has no stages".into());
    }
    for s in &stages {
        let name = s["name"].as_str().unwrap_or("");
        if !STAGES.contains(&name) {
            return Err(format!("the PlayBook's First Contact has a stage called {name:?}, and the Gate knows no such stage. Those it knows are: {}", STAGES.join(", ")));
        }
        if !["facts", "report"].contains(&name) && s["role"].as_str().map_or(true, str::is_empty) {
            return Err(format!("the stage {name} of First Contact names no role to fill it"));
        }
    }
    Ok(def)
}

/// What First Contact has done so far, kept in the Gate's folder so that it can be gone on with.
struct State {
    at: PathBuf,
    v: Value,
}

impl State {
    fn open(dir: &Path) -> State {
        let at = dir.join("first-contact.json");
        let v = fs::read_to_string(&at).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({ "done": {}, "runners": 0, "not_understood": [] }));
        State { at, v }
    }
    fn done(&self, stage: &str, key: &str) -> bool {
        !self.v["done"][stage][key].is_null()
    }
    fn mark(&mut self, stage: &str, key: &str, how: Value) {
        self.v["done"][stage][key] = how;
        self.save();
    }
    fn save(&self) {
        let _ = fs::write(&self.at, serde_json::to_string_pretty(&self.v).unwrap_or_default());
    }
    fn all(&self, stage: &str) -> Vec<(String, Value)> {
        self.v["done"][stage].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default()
    }
    /// Keep what a Runner said it did not understand, with who said it.
    fn not_understood(&mut self, of: &str, report: &Value) {
        for item in report["not_understood"].as_array().cloned().unwrap_or_default() {
            let said = match &item {
                Value::String(s) => s.clone(),
                other => other.as_object().map(|o| o.values().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(": ")).unwrap_or_else(|| other.to_string()),
            };
            let said = one_line(&said);
            if !said.is_empty() {
                if let Some(list) = self.v["not_understood"].as_array_mut() {
                    list.push(json!({ "of": of, "said": said }));
                }
            }
        }
        self.save();
    }
}

fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ").replace('|', "/").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_of(v: &Value) -> Option<String> {
    v.as_str().map(one_line).filter(|s| !s.is_empty())
}

/// Say where First Contact is: to whoever is watching the Gate run, to the Gate itself, and to the log.
fn say(shared: &Shared, stage: &str, what: &str) {
    eprintln!("first contact: {stage}: {what}");
    let mut g = lock(shared);
    let mut now = g.first_contact.clone().unwrap_or_else(|| json!({ "running": true, "said": [] }));
    now["stage"] = json!(stage);
    if let Some(list) = now["said"].as_array_mut() {
        list.push(json!(format!("{stage}: {what}")));
    }
    g.first_contact = Some(now);
    let _ = g.ledger.add(senders::LIBRARY, kinds::FIRST_CONTACT, json!({ "stage": stage, "said": what }));
}

/// The map as it stands: its cards, the files tied to each part, and where it is kept.
struct Map {
    bundle: PathBuf,
    cards: Vec<Card>,
    tied: BTreeMap<String, Vec<String>>,
}

impl Map {
    fn read(shared: &Shared) -> Result<Map, String> {
        let g = lock(shared);
        let bundle = crate::paths::plain(&cards::bundle(&g)?);
        Ok(Map { cards: ontology::read(&bundle), tied: crate::bindings::read(&bundle), bundle })
    }
    fn nodes(&self) -> Vec<&Card> {
        self.cards.iter().filter(|c| c.kind == "Node").collect()
    }
    fn root(&self) -> Result<&Card, String> {
        self.nodes().into_iter().find(|c| c.part_of.is_none()).ok_or_else(|| "the map has no card for the project".to_string())
    }
    fn parts(&self, of: &Card) -> Vec<&Card> {
        self.nodes().into_iter().filter(|c| c.part_of.as_deref() == Some(of.path.as_str())).collect()
    }
    fn stories(&self, of: &Card) -> Vec<&Card> {
        self.cards.iter().filter(|c| c.kind == "Story" && c.owned_by.as_deref() == Some(of.path.as_str())).collect()
    }
    fn text(&self, card: &str) -> String {
        fs::read_to_string(self.bundle.join(card.trim_start_matches('/'))).unwrap_or_default().replace("\r\n", "\n")
    }
    /// Whether a part was read as code someone else wrote. A part inside such a part is too.
    fn outside(&self, card: &Card) -> bool {
        let (mut at, mut steps) = (Some(card), 0);
        while let Some(c) = at {
            if cards::front(&self.text(&c.path)).0.get("whose").and_then(|v| v.as_str()) == Some("outside") {
                return true;
            }
            steps += 1;
            if steps > self.cards.len() {
                break;
            }
            at = c.part_of.as_deref().and_then(|p| self.cards.iter().find(|k| k.path == p));
        }
        false
    }
    /// How many levels below the whole project a part is.
    fn depth(&self, card: &Card) -> u64 {
        let (mut at, mut n) = (card, 0);
        while let Some(parent) = at.part_of.as_deref().and_then(|p| self.cards.iter().find(|k| k.path == p)) {
            n += 1;
            if n > self.cards.len() as u64 {
                break;
            }
            at = parent;
        }
        n
    }
}

/// The lines of a section of a card, by its heading.
fn section(text: &str, name: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines.iter().position(|l| l.trim() == format!("# {name}")) else { return Vec::new() };
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    lines[start + 1..end].iter().map(|l| l.to_string()).collect()
}

fn bullets(text: &str, name: &str) -> Vec<String> {
    section(text, name).iter().filter_map(|l| l.trim().strip_prefix("- ")).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

/// A card with a section put at its end, in place of one of that name if it has one.
fn with_section(text: &str, name: &str, body: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut skipping = false;
    for l in &lines {
        if l.starts_with("# ") {
            skipping = l.trim() == format!("# {name}");
        }
        if !skipping {
            kept.push(l);
        }
    }
    format!("{}\n\n# {name}\n\n{}\n", kept.join("\n").trim_end(), body.trim_end())
}

/// A card with a sentence added to the end of a section, which is made if it is not there.
fn add_to_section(text: &str, name: &str, sentence: &str) -> String {
    let now = section(text, name).join("\n").trim().to_string();
    if now.is_empty() {
        return with_section(text, name, sentence);
    }
    let lines: Vec<String> = text.lines().map(String::from).collect();
    let start = lines.iter().position(|l| l.trim() == format!("# {name}")).unwrap_or(0);
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    let mut out = lines[..=start].to_vec();
    out.extend(["".to_string(), format!("{now} {sentence}"), "".to_string()]);
    out.extend(lines[end..].iter().cloned());
    out.join("\n").trim_end().to_string() + "\n"
}

/// The files of the project that are code: of a kind of work some WorkBook says how to read.
fn code_files(shared: &Shared) -> Result<BTreeSet<String>, String> {
    let (project, settings) = {
        let g = lock(shared);
        (g.project.clone(), g.settings.clone())
    };
    let (units, _) = crate::guidance::units(&project, &settings)?;
    let files = crate::taxonomy::files(&project, &settings);
    let on = crate::taxonomy::stands_on(&units, &settings, &files);
    Ok(files.iter().filter(|f| crate::uses::is_read(&on, f)).cloned().collect())
}

/// What the ontology check says is wrong with the map once some cards are written, tried on a copy. Nothing is
/// written to the map.
fn trial_problems(shared: &Shared, write: &[(String, String)]) -> Result<Vec<String>, String> {
    let g = lock(shared);
    let bundle = crate::paths::plain(&cards::bundle(&g)?);
    let scratch = g.ledger.dir.join("scratch").join(format!("trial-{}", g.ledger.number));
    trial_at(&bundle, &scratch, write)
}

/// The same, on a copy made at `scratch`. It asks nothing of the Gate, so it can be used where the Gate is held.
fn trial_at(bundle: &Path, scratch: &Path, write: &[(String, String)]) -> Result<Vec<String>, String> {
    let trial = scratch.join("cards");
    crate::mapchange::copy(bundle, &trial).map_err(|e| format!("the cards could not be copied: {e}"))?;
    for (rel, text) in write {
        let at = trial.join(rel);
        at.parent().map(fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
        fs::write(&at, text).map_err(|e| e.to_string())?;
    }
    let found = ontology::check(&trial);
    let _ = fs::remove_dir_all(scratch);
    Ok(found.problems)
}

/// Write cards to the map, once the map's own checks are met with them written. They are tried on a copy first.
/// Returns what was not met; with nothing not met, they are written.
fn write_checked(shared: &Shared, write: &[(String, String)], why: &str) -> Result<Vec<String>, String> {
    let mut gate = lock(shared);
    let bundle = crate::paths::plain(&cards::bundle(&gate)?);
    let named: Vec<String> = write.iter().map(|(rel, _)| format!("/{rel}")).collect();
    let n = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE, json!({ "cards": named, "by": "first contact", "why": why })).map_err(|e| e.to_string())?;
    let scratch = gate.ledger.dir.join("scratch").join(n.to_string());
    let trial = scratch.join("cards");
    crate::mapchange::copy(&bundle, &trial).map_err(|e| format!("the cards could not be copied: {e}"))?;
    let put = |into: &Path| -> Result<(), String> {
        for (rel, text) in write {
            let at = into.join(rel);
            at.parent().map(fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
            fs::write(&at, text).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    put(&trial)?;
    let mut problems: Vec<String> = crate::mapchange::tools(&mut gate, "map_checks", &trial, &scratch)?
        .into_iter()
        .filter(|r| r["exit_code"] != 0)
        .map(|r| format!("{}: {}", r["tool"].as_str().unwrap_or("a check of the map"), one_line(r["output"].as_str().unwrap_or("")).chars().take(600).collect::<String>()))
        .collect();
    problems.extend(ontology::check(&trial).problems);
    let _ = fs::remove_dir_all(&scratch);
    if !problems.is_empty() {
        let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_REFUSED, json!({ "change": n, "problems": problems }));
        return Ok(problems);
    }
    put(&bundle)?;
    let spare = gate.ledger.dir.join("scratch");
    let _ = crate::mapchange::tools(&mut gate, "after_map_change", &bundle, &spare);
    let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_APPLIED, json!({ "change": n, "cards": named }));
    Ok(Vec::new())
}

/// One Runner's worth of work in a stage.
struct Job {
    /// What it is about: a card.
    key: String,
    role: String,
    question: String,
    pointers: Vec<String>,
    /// How many times its Runner may be asked again when what it handed in does not hold.
    rounds: u64,
    /// What the stage needs to remember about it.
    data: Value,
    /// What its Runner's report is held against as it is handed in, where the stage says how many times.
    hand_in: Option<HandIn>,
}

/// What came of holding a Runner's report against the files.
enum Took {
    Kept(Value),
    /// What did not hold, to be said to the Runner.
    Refused(Vec<String>),
}

type Take<'a> = dyn FnMut(&Job, &str, &Value, bool) -> Result<Took, String> + 'a;

/// What a Runner is told when what it handed in did not hold.
fn again(problems: &[String]) -> String {
    format!("The Gate held your report against the files and the map, and did not keep it.\n\n{}\n\nPut those right and hand in your report again, in the same shape and whole. Change nothing that was not named.", problems.iter().map(|p| format!("- {p}")).collect::<Vec<_>>().join("\n"))
}

// carries out: librarian:first-contact-asks-again-with-what-did-not-hold
/// Put each job through a Runner, `side` of them at a time. What a Runner hands in is given to `take`, which
/// holds it against the files and keeps it or says what did not hold. A Runner whose report did not hold is asked
/// again, in its own session, with what did not hold, as many times as the job allows. One that hands in nothing
/// is started once more, fresh. Returns each job's card with how it ended: kept, refused, no report, not started
/// or failed.
fn run_jobs(shared: &Shared, jobs: Vec<Job>, side: usize, st: &mut State, take: &mut Take) -> Vec<(String, String, Value)> {
    let mut queue: VecDeque<(Job, bool)> = jobs.into_iter().map(|j| (j, true)).collect();
    // Each Runner at work: its job, its session, the rounds it has left, and whether a fresh one may follow it.
    let mut active: Vec<(Job, String, u64, bool)> = Vec::new();
    let mut done = Vec::new();
    loop {
        while active.len() < side.max(1) {
            let Some((job, fresh_left)) = queue.pop_front() else { break };
            // The question is the Gate's, built from the project's map: handed as text that is not the asker's own
            // words, so that a role whose card names a tool of the Claude program's is not handed it (decision 50),
            // judged on the card the start reads.
            let started = dispatch::start_given(shared, &Ask { role: &job.role, ticket: None, question: None, worktree_of: None, pointers: Some(&job.pointers), hand_in: job.hand_in.clone(), one_tier_up: false }, &job.question);
            match started.as_ref().map(|v| v["session"].as_str().unwrap_or("").to_string()) {
                Ok(session) if !session.is_empty() => {
                    st.v["runners"] = json!(st.v["runners"].as_u64().unwrap_or(0) + 1);
                    let rounds = job.rounds;
                    active.push((job, session, rounds, fresh_left));
                }
                Ok(_) => done.push((job.key.clone(), "not started".to_string(), json!("the Gate named no session for it"))),
                Err(why) => done.push((job.key.clone(), "not started".to_string(), json!(why))),
            }
        }
        if active.is_empty() {
            break;
        }
        // Wait for any one of them to end.
        let at = {
            let mut g = lock(shared);
            loop {
                if let Some(i) = active.iter().position(|(_, s, ..)| g.session(s).map(|s| s.closed).unwrap_or(true)) {
                    break i;
                }
                g = shared.1.wait(g).unwrap_or_else(|e| e.into_inner());
            }
        };
        let (job, session, left, fresh_left) = active.remove(at);
        let (report, marked, cause) = {
            let g = lock(shared);
            match g.session(&session) {
                Ok(s) => (s.report.clone(), s.marked, s.cause.clone().unwrap_or_default()),
                Err(_) => (None, false, "its session is not there".to_string()),
            }
        };
        let Some(report) = report.filter(|_| !marked) else {
            if fresh_left {
                queue.push_back((job, false));
            } else {
                done.push((job.key.clone(), "no report".to_string(), json!(cause)));
            }
            continue;
        };
        match take(&job, &session, &report, left == 0) {
            Ok(Took::Kept(v)) => {
                st.not_understood(&job.key, &report);
                done.push((job.key.clone(), "kept".to_string(), v));
            }
            Ok(Took::Refused(problems)) if left > 0 => match dispatch::resume_session(shared, &session, &again(&problems)) {
                Ok(v) => {
                    let next = v["session"].as_str().unwrap_or("").to_string();
                    active.push((job, next, left - 1, fresh_left));
                }
                Err(why) => done.push((job.key.clone(), "refused".to_string(), json!({ "problems": problems, "and_it_could_not_be_asked_again": why }))),
            },
            Ok(Took::Refused(problems)) => done.push((job.key.clone(), "refused".to_string(), json!({ "problems": problems }))),
            Err(why) => done.push((job.key.clone(), "failed".to_string(), json!(why))),
        }
        st.save();
    }
    done
}

/// The task of a Runner of a stage: what the Gate asks, and then whatever the PlayBook adds for that stage.
fn asked(stage: &Value, question: String) -> String {
    match stage["adds"].as_str().filter(|a| !a.trim().is_empty()) {
        Some(adds) => format!("{question}\n\n{adds}"),
        None => question,
    }
}

/// What a write that was not made said, as lines for a Runner.
fn problems_of(v: &Value) -> Vec<String> {
    let mut out = strings(&v["problems"]);
    for c in v["checks_not_met"].as_array().cloned().unwrap_or_default() {
        let said = strings(&c["said"]);
        if said.is_empty() {
            out.push(format!("{}: {}", c["tool"].as_str().unwrap_or("a check of the map"), one_line(c["output"].as_str().unwrap_or("it was not met")).chars().take(600).collect::<String>()));
        } else {
            out.extend(said);
        }
    }
    if out.is_empty() {
        out.push(v["why"].as_str().unwrap_or("It was not written.").to_string());
    }
    out
}

fn count(done: &[(String, String, Value)], how: &str) -> usize {
    done.iter().filter(|(_, h, _)| h == how).count()
}

/// The top level: the parts of the whole project, proposed by one mapper and held against the files.
fn top_level(shared: &Shared, stage: &Value, words: &str, st: &mut State) -> Result<Value, String> {
    let m = Map::read(shared)?;
    let root = m.root()?.path.clone();
    if !m.parts(m.root()?).is_empty() {
        return Ok(json!({ "already_there": true }));
    }
    let job = Job { hand_in: None,
        key: root.clone(), role: stage["role"].as_str().unwrap_or_default().to_string(), rounds: stage["rounds"].as_u64().unwrap_or(2), data: Value::Null,
        question: asked(stage, "Propose the parts of this project from the facts and the code. Say whose each part is, propose the kinds of file that are the project's own, and say in one line what the project as a whole appears to be.".to_string()),
        pointers: vec![crate::scan::FACTS.to_string()],
    };
    let mut take = |_: &Job, session: &str, _: &Value, _: bool| -> Result<Took, String> {
        let v = crate::scan::propose_under(shared, session, words, None)?;
        Ok(if v["written"] == true { Took::Kept(v) } else { Took::Refused(problems_of(&v)) })
    };
    let done = run_jobs(shared, vec![job], 1, st, &mut take);
    match done.first() {
        Some((_, how, v)) if how == "kept" => {
            st.mark("top level", &root, json!({ "how": "kept", "parts": v["parts"].as_array().map(Vec::len), "connections": v["connections"] }));
            Ok(json!({ "parts": v["parts"].as_array().map(Vec::len), "connections": v["connections"] }))
        }
        Some((_, how, v)) => Err(format!("no map of the whole project could be made. The mapper's proposal ended as {how}: {v}")),
        None => Err("no mapper could be started".into()),
    }
}

// carries out: librarian:maps-a-level-down
/// The levels below: each part of the project's own code that is large enough is given parts of its own.
fn lower_levels(shared: &Shared, stage: &Value, words: &str, st: &mut State, side: usize) -> Result<Value, String> {
    let more_than = stage["where_a_part_has_more_code_files_than"].as_u64().unwrap_or(12) as usize;
    let down = stage["levels_down"].as_u64().unwrap_or(1);
    let code = code_files(shared)?;
    let mut all = Vec::new();
    for _ in 0..down {
        let m = Map::read(shared)?;
        let jobs: Vec<Job> = m
            .nodes()
            .into_iter()
            .filter(|c| c.part_of.is_some() && m.parts(c).is_empty() && !m.outside(c) && m.depth(c) <= down && !st.done("lower levels", &c.path))
            .filter(|c| m.tied.get(&c.path).map(|f| f.iter().filter(|f| code.contains(*f)).count()).unwrap_or(0) > more_than)
            .map(|c| Job { hand_in: None,
                key: c.path.clone(), role: stage["role"].as_str().unwrap_or_default().to_string(), rounds: stage["rounds"].as_u64().unwrap_or(2), data: json!({ "title": c.title }),
                question: asked(stage, format!(
                    "Propose the parts of {t}, one level down. {t} is one part of this project. Its card, and the card that names the files tied to it, are among the cards you are pointed to. Propose between two and eight parts of it. Every file you give a part must be one of the files tied to {t}, and each of those files goes to one part at most. A connection joins two of its parts, or one of its parts and something outside {t}, which you name by the title of the part of the project it is in. Leave out `kinds` and `project`: those are said once, for the whole project. If {t} is one thing with no parts worth drawing, hand in the outcome `one part` with no parts, and say why in `not_understood`.",
                    t = c.title
                )),
                pointers: vec![crate::scan::FACTS.to_string(), c.path.clone(), format!("/{}", crate::bindings::card_of(&c.path))],
            })
            .collect();
        if jobs.is_empty() {
            break;
        }
        say(shared, "lower levels", &format!("{} parts are large enough to be given parts of their own", jobs.len()));
        let mut take = |job: &Job, session: &str, report: &Value, _: bool| -> Result<Took, String> {
            if report["outcome"] == "one part" {
                return Ok(Took::Kept(json!({ "one_part": true })));
            }
            let v = crate::scan::propose_under(shared, session, words, Some(&job.key))?;
            Ok(if v["written"] == true { Took::Kept(json!({ "parts": v["parts"].as_array().map(Vec::len), "connections": v["connections"] })) } else { Took::Refused(problems_of(&v)) })
        };
        let done = run_jobs(shared, jobs, side, st, &mut take);
        for (key, how, v) in &done {
            st.mark("lower levels", key, json!({ "how": how, "more": v }));
        }
        all.extend(done);
    }
    Ok(json!({ "parts_looked_into": all.len(), "given_parts": all.iter().filter(|(_, h, v)| h == "kept" && v["one_part"] != true).count(), "left_as_one_part": all.iter().filter(|(_, _, v)| v["one_part"] == true).count(), "not_made": all.iter().filter(|(_, h, _)| h != "kept").count() }))
}

/// Where a quote is in a file: the line its first line is on. Nothing where the file does not hold the quote.
/// Runs of white space count as one, so a quote need not match the file's indenting.
fn found_at(file: &Path, quote: &str) -> Option<usize> {
    let squeeze = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = String::from_utf8_lossy(&fs::read(file).ok()?).to_string();
    let wanted = squeeze(quote);
    if wanted.chars().count() < 10 || !squeeze(&text).contains(&wanted) {
        return None;
    }
    let first = squeeze(quote.lines().find(|l| !l.trim().is_empty()).unwrap_or(""));
    Some(text.lines().position(|l| !first.is_empty() && squeeze(l).contains(&first)).map(|p| p + 1).unwrap_or(1))
}

// carries out: librarian:a-behaviour-points-to-the-code-that-shows-it
/// Hold a reader's behaviours against the files, and write those that hold onto the part's card. A behaviour is
/// kept only with a file of the project and a quote that is in that file: the Gate finds the quote itself, and
/// the line it writes is the one it found it on.
fn take_behaviours(shared: &Shared, job: &Job, session: &str, report: &Value, last: bool) -> Result<Took, String> {
    let (project, settings) = {
        let g = lock(shared);
        (g.project.clone(), g.settings.clone())
    };
    let files = crate::taxonomy::files(&project, &settings);
    let root = crate::taxonomy::work_root(&project);
    let (mut good, mut problems) = (Vec::new(), Vec::new());
    let said = report["behaviours"].as_array().cloned().unwrap_or_default();
    if said.is_empty() {
        problems.push("The report holds no behaviours. Say what the part does, each with the file and the quote that shows it.".to_string());
    }
    for (i, b) in said.iter().enumerate() {
        let n = i + 1;
        let (Some(does), Some(file), Some(quote)) = (text_of(&b["does"]), b["file"].as_str(), b["quote"].as_str()) else {
            problems.push(format!("Behaviour {n} does not say what is done, the file that shows it, and a quote from that file."));
            continue;
        };
        let file = file.trim().trim_matches('`').replace('\\', "/").trim_start_matches("./").to_string();
        if !files.contains(&file) {
            problems.push(format!("Behaviour {n} names {file}, and the project holds no such file. Give the path from the root of the project."));
            continue;
        }
        match found_at(&root.join(&file), quote) {
            Some(line) => {
                let shown: String = one_line(quote.lines().find(|l| !l.trim().is_empty()).unwrap_or("")).replace('`', "'").chars().take(140).collect();
                good.push(format!("{}{} Shown by `{file}` line {line}: `{shown}`", does.replace('`', "'"), if does.ends_with(['.', '!', '?']) { "" } else { "." }));
            }
            None => problems.push(format!("Behaviour {n} quotes text that is not in {file}: {:?}. A quote is one to three lines copied from the file exactly as they are there, and at least ten characters long.", quote.chars().take(120).collect::<String>())),
        }
    }
    if good.is_empty() || (!problems.is_empty() && !last) {
        return Ok(Took::Refused(problems));
    }
    let m = Map::read(shared)?;
    let mut text = m.text(&job.key);
    for line in &good {
        text = crate::mapchange::apply(&text, &json!({ "op": "add_line", "section": "Behaviours", "new": line }))?;
    }
    if let Some(purpose) = text_of(&report["purpose"]) {
        text = crate::mapchange::apply(&text, &json!({ "op": "set_text", "section": "Purpose", "new": purpose }))?;
        text = crate::mapchange::apply(&text, &json!({ "op": "set_front", "key": "description", "new": purpose.chars().take(160).collect::<String>() }))?;
    }
    text = add_to_section(&text, "Standing", &format!("Its purpose and its behaviours were then read from its code by {session}. Each behaviour quotes the code that shows it, and the Gate found each quote in the file it names."));
    let not_met = write_checked(shared, &[(job.key.trim_start_matches('/').to_string(), text)], "behaviours read from the code")?;
    if !not_met.is_empty() {
        return Ok(Took::Refused(not_met));
    }
    Ok(Took::Kept(json!({ "behaviours": good.len(), "left_out_for_no_quote_in_the_code": problems.len() })))
}

/// The behaviours: what each part of the project's own code does, read from the code by one reader for each.
fn behaviours(shared: &Shared, stage: &Value, st: &mut State, side: usize) -> Result<Value, String> {
    let code = code_files(shared)?;
    let m = Map::read(shared)?;
    let jobs: Vec<Job> = m
        .nodes()
        .into_iter()
        .filter(|c| c.part_of.is_some() && m.parts(c).is_empty() && !m.outside(c) && !st.done("behaviours", &c.path) && bullets(&c.body, "Behaviours").is_empty())
        .filter(|c| m.tied.get(&c.path).is_some_and(|f| f.iter().any(|f| code.contains(f))))
        .map(|c| Job { hand_in: None,
            key: c.path.clone(), role: stage["role"].as_str().unwrap_or_default().to_string(), rounds: stage["rounds"].as_u64().unwrap_or(2), data: json!({ "title": c.title }),
            question: asked(stage, format!("Read the code of {t} and say what it does. {t} is one part of this project. Its card, and the card that names the files tied to it, are the cards you are pointed to. Those files are its code.", t = c.title)),
            pointers: vec![c.path.clone(), format!("/{}", crate::bindings::card_of(&c.path))],
        })
        .collect();
    say(shared, "behaviours", &format!("{} parts are to be read for what they do", jobs.len()));
    let mut take = |job: &Job, session: &str, report: &Value, last: bool| take_behaviours(shared, job, session, report, last);
    let done = run_jobs(shared, jobs, side, st, &mut take);
    for (key, how, v) in &done {
        st.mark("behaviours", key, json!({ "how": how, "more": v }));
    }
    let sum = |k: &str| done.iter().filter_map(|(_, _, v)| v[k].as_u64()).sum::<u64>();
    Ok(json!({ "parts_read": done.len(), "parts_given_behaviours": count(&done, "kept"), "behaviours_written": sum("behaviours"), "left_out_for_no_quote_in_the_code": sum("left_out_for_no_quote_in_the_code") }))
}

/// A story-finder's stories as the cards they would be, and what does not hold of them.
struct Weighed {
    /// Each story that walks the map, as the card to be written: where, and its text.
    good: Vec<(String, String)>,
    problems: Vec<String>,
    /// How many stories were handed in.
    said: usize,
}

/// Hold a story-finder's stories against the map, and keep those that walk it: every step taken by a part of the
/// level or by something its connections reach, and every hand-off along a connection.
fn take_stories(shared: &Shared, job: &Job, session: &str, report: &Value, last: bool) -> Result<Took, String> {
    let (project, settings) = {
        let g = lock(shared);
        (g.project.clone(), g.settings.clone())
    };
    let files = crate::taxonomy::files(&project, &settings);
    let Weighed { good, mut problems, said } = weigh_stories(&files, &job.key, job.data["is_root"] == true, session, report, &|write| trial_problems(shared, write))?;
    if good.is_empty() || (!problems.is_empty() && !last) {
        if problems.is_empty() {
            problems.push("No story was handed in that could be kept.".to_string());
        }
        return Ok(Took::Refused(problems));
    }
    let not_met = write_checked(shared, &good, "stories found in the code")?;
    if !not_met.is_empty() {
        return Ok(Took::Refused(not_met));
    }
    Ok(Took::Kept(json!({ "stories": good.len(), "left_out_for_not_following_the_map": said - good.len() })))
}

// carries out: librarian:a-story-from-code-follows-the-connections
/// Read a story-finder's stories against the map, and write nothing. `key` is the card of the level they are of.
/// `trial` says what the map's own reading finds wrong with the map once some cards are written, tried on a copy.
/// This is done twice for a report: as it is handed in, where the stage asks for that, and once its session has
/// ended.
fn weigh_stories(files: &[String], key: &str, is_root: bool, session: &str, report: &Value, trial: &dyn Fn(&[(String, String)]) -> Result<Vec<String>, String>) -> Result<Weighed, String> {
    let by = format!("cope-gate/{}", env!("CARGO_PKG_VERSION"));
    let folder = match is_root {
        true => "stories".to_string(),
        false => format!("{}/stories", key.trim_start_matches('/').trim_end_matches(".md")),
    };
    let mut made: Vec<(String, String, String)> = Vec::new();
    let mut problems = Vec::new();
    let said = report["stories"].as_array().cloned().unwrap_or_default();
    if said.is_empty() {
        problems.push("The report holds no stories.".to_string());
    }
    for (i, s) in said.iter().enumerate() {
        let (Some(title), Some(about)) = (text_of(&s["title"]), text_of(&s["about"])) else {
            problems.push(format!("Story {} does not say its title and what it is about.", i + 1));
            continue;
        };
        let seen = s["seen_in"].as_str().map(|f| f.trim().trim_matches('`').replace('\\', "/")).filter(|f| !f.is_empty());
        if let Some(f) = seen.as_ref().filter(|f| !files.contains(f)) {
            problems.push(format!("The story {title} says it was seen in {f}, and the project holds no such file."));
            continue;
        }
        let steps: Vec<Value> = s["steps"].as_array().cloned().unwrap_or_default().iter().map(|st| json!({ "who": text_of(&st["who"]).unwrap_or_default(), "does": text_of(&st["does"]).unwrap_or_default() })).collect();
        if steps.len() < 2 {
            problems.push(format!("The story {title} has fewer than two steps."));
            continue;
        }
        let purpose = format!("{about}{} Extracted from the code by {session}{}, and reviewed by nobody.", if about.ends_with(['.', '!', '?']) { "" } else { "." }, seen.map(|f| format!(", which saw it in `{f}`")).unwrap_or_default());
        let card = json!({ "type": "Story", "title": title, "description": about.chars().take(200).collect::<String>(), "owned_by": key, "purpose": purpose, "steps": steps });
        match crate::mapchange::new_card(&card, &by) {
            Ok(text) => {
                let rel = format!("{folder}/{}.md", crate::scan::slug(&title));
                if made.iter().any(|(r, ..)| r == &rel) {
                    problems.push(format!("Two stories are called {title}."));
                } else {
                    made.push((rel, text.replacen("\nstatus: draft\n", "\nfound: extracted\nstatus: draft\n", 1), title));
                }
            }
            Err(why) => problems.push(format!("The story {title}: {why}.")),
        }
    }
    // Each story is tried on a copy of the map, and what the map's own reading says against it is kept with it.
    let all: Vec<(String, String)> = made.iter().map(|(rel, text, _)| (rel.clone(), text.clone())).collect();
    let found = trial(&all)?;
    let bad = |title: &str| found.iter().any(|p| p.contains(&format!("The story {title},")) || p.contains(&format!("The story {title} ")));
    problems.extend(found.iter().cloned());
    let good: Vec<(String, String)> = made.iter().filter(|(_, _, title)| !bad(title)).map(|(rel, text, _)| (rel.clone(), text.clone())).collect();
    Ok(Weighed { good, problems, said: said.len() })
}

/// The stories: for each level that has parts, what it does from start to end as steps taken by its parts.
fn stories(shared: &Shared, stage: &Value, st: &mut State, side: usize) -> Result<Value, String> {
    let m = Map::read(shared)?;
    // What a story-finder's report is read against as it is handed in, where the PlayBook says how many times.
    let times = stage["given_back_at_hand_in"].as_u64().unwrap_or(0) as u32;
    let (project, settings, bundle, dir) = {
        let g = lock(shared);
        (g.project.clone(), g.settings.clone(), crate::paths::plain(&cards::bundle(&g)?), g.ledger.dir.clone())
    };
    let files = std::sync::Arc::new(crate::taxonomy::files(&project, &settings));
    let jobs: Vec<Job> = m
        .nodes()
        .into_iter()
        .filter(|c| m.parts(c).len() >= 2 && m.stories(c).is_empty() && !m.outside(c) && !st.done("stories", &c.path))
        .map(|c| {
            let parts = m.parts(c);
            let conns = ontology::connections(&c.body);
            let mut pointers = vec![c.path.clone()];
            pointers.extend(parts.iter().take(14).map(|p| p.path.clone()));
            let hand_in = (times > 0).then(|| {
                let (key, is_root, files, bundle, dir) = (c.path.clone(), c.part_of.is_none(), files.clone(), bundle.clone(), dir.clone());
                HandIn {
                    times,
                    left: times,
                    // Where the reading cannot be made, the report is taken, and read once its session has ended.
                    check: std::sync::Arc::new(move |session: &str, report: &Value| {
                        let scratch = dir.join("scratch").join(format!("hand-in-{session}"));
                        weigh_stories(&files, &key, is_root, session, report, &|write| trial_at(&bundle, &scratch, write)).map(|w| w.problems).unwrap_or_default()
                    }),
                }
            });
            Job {
                hand_in,
                key: c.path.clone(), role: stage["role"].as_str().unwrap_or_default().to_string(), rounds: stage["rounds"].as_u64().unwrap_or(2), data: json!({ "title": c.title, "is_root": c.part_of.is_none() }),
                question: asked(stage, format!(
                    "Find the stories of {t}: what it does from start to end, as steps each taken by one of its parts. Its card and the cards of its parts are the cards you are pointed to.\n\nIts parts are: {}.\n\nIts connections are:\n{}\n\nEvery step is taken by one of those parts, named by its title exactly, or by something outside {t} that one of those connections names. Each hand-off from one step's taker to the next's must follow one of those connections, in either direction.",
                    parts.iter().map(|p| p.title.clone()).collect::<Vec<_>>().join(", "),
                    if conns.is_empty() { "- none".to_string() } else { conns.iter().map(|k| format!("- {}: {} to {}, carrying {}", k.id, k.from, k.to, k.carries)).collect::<Vec<_>>().join("\n") },
                    t = c.title
                )),
                pointers,
            }
        })
        .collect();
    say(shared, "stories", &format!("{} levels are to be walked for their stories", jobs.len()));
    let mut take = |job: &Job, session: &str, report: &Value, last: bool| take_stories(shared, job, session, report, last);
    let done = run_jobs(shared, jobs, side, st, &mut take);
    for (key, how, v) in &done {
        st.mark("stories", key, json!({ "how": how, "more": v }));
    }
    let sum = |k: &str| done.iter().filter_map(|(_, _, v)| v[k].as_u64()).sum::<u64>();
    Ok(json!({ "levels_walked": done.len(), "levels_given_stories": count(&done, "kept"), "stories_written": sum("stories"), "left_out_for_not_following_the_map": sum("left_out_for_not_following_the_map") }))
}

/// The claims a card makes that a second Runner can check against the code, each with a name to answer by: the
/// part's purpose, its behaviours, its connections, its stories, and the purposes of its parts that have no
/// behaviours of their own to be checked by.
fn claims(m: &Map, card: &Card) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let purpose = |c: &Card| section(&c.body, "Purpose").join(" ").trim().to_string();
    let behaviours = bullets(&card.body, "Behaviours");
    let parts = m.parts(card);
    if card.part_of.is_some() && (!behaviours.is_empty() || !parts.is_empty()) {
        out.push(("P".to_string(), "purpose".to_string(), format!("What {} is for: {}", card.title, purpose(card))));
    }
    for (i, b) in behaviours.iter().enumerate() {
        out.push((format!("B{}", i + 1), "behaviour".to_string(), b.clone()));
    }
    for c in ontology::connections(&card.body) {
        let (a, b) = (parts.iter().any(|p| p.title.eq_ignore_ascii_case(&c.from)), parts.iter().any(|p| p.title.eq_ignore_ascii_case(&c.to)));
        if a || b {
            out.push((c.id.clone(), "connection".to_string(), format!("{} uses {}, and what passes between them is: {}", c.from, c.to, c.carries)));
        }
    }
    for (i, s) in m.stories(card).iter().enumerate() {
        let steps = ontology::steps(&s.body).iter().enumerate().map(|(n, st)| format!("{}. {}: {}", n + 1, st.who, st.does)).collect::<Vec<_>>().join(" ");
        out.push((format!("S{}", i + 1), "story".to_string(), format!("The story \"{}\" happens as told: {steps}", s.title)));
    }
    for (i, p) in parts.iter().filter(|p| m.parts(p).is_empty() && bullets(&p.body, "Behaviours").is_empty()).enumerate() {
        out.push((format!("K{}", i + 1), "purpose".to_string(), format!("What {} is for: {}", p.title, purpose(p))));
    }
    out
}

// carries out: librarian:claims-checked-by-a-second-runner
/// Take a checker's verdicts, and write each beside the claim it is about. A behaviour that did not hold is taken
/// out of the part's behaviours and kept apart, with why, so that nothing is built on it and nothing is hidden.
fn take_check(shared: &Shared, job: &Job, session: &str, report: &Value, last: bool) -> Result<Took, String> {
    let asked = job.data["claims"].as_array().cloned().unwrap_or_default();
    let said = report["claims"].as_array().cloned().unwrap_or_default();
    let verdict_of = |id: &str| {
        said.iter().find(|c| c["claim"].as_str().is_some_and(|n| n.trim().eq_ignore_ascii_case(id))).and_then(|c| {
            let v = c["verdict"].as_str().unwrap_or("").trim().to_lowercase();
            let v = ["holds", "does not hold", "cannot tell"].into_iter().find(|k| *k == v)?;
            Some((v, text_of(&c["because"]).unwrap_or_default(), text_of(&c["where"]).unwrap_or_default()))
        })
    };
    let missing: Vec<String> = asked.iter().filter_map(|c| c["id"].as_str()).filter(|id| verdict_of(id).is_none()).map(String::from).collect();
    if !missing.is_empty() && !last {
        return Ok(Took::Refused(vec![format!("These claims have no verdict that is one of `holds`, `does not hold` or `cannot tell`: {}. Give one for each, named as it was named to you.", missing.join(", "))]));
    }
    let m = Map::read(shared)?;
    let mut text = m.text(&job.key);
    let mut lines = vec![format!("Checked against the code by {session}, a second Runner, which was given the claims and not how they were come to.\n")];
    let mut counts: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    let mut not_upheld = Vec::new();
    for c in &asked {
        let (id, kind, claim) = (c["id"].as_str().unwrap_or(""), c["kind"].as_str().unwrap_or(""), c["claim"].as_str().unwrap_or(""));
        let (verdict, because, at) = verdict_of(id).unwrap_or(("not checked", String::new(), String::new()));
        *counts.entry(kind.to_string()).or_default().entry(verdict.to_string()).or_default() += 1;
        let short: String = claim.chars().take(110).collect();
        lines.push(format!("- {id}: {verdict}. {short}{}{}{}", if claim.chars().count() > 110 { "..." } else { "" }, if because.is_empty() { String::new() } else { format!(" Because: {because}") }, if at.is_empty() { String::new() } else { format!(" Looked at: {at}") }));
        if verdict == "does not hold" && kind == "behaviour" {
            if let Ok(without) = crate::mapchange::apply(&text, &json!({ "op": "remove_line", "section": "Behaviours", "old": claim })) {
                text = without;
                not_upheld.push(format!("- {claim} Not upheld by {session}: {}", if because.is_empty() { "no reason was given.".to_string() } else { because.clone() }));
            }
        }
    }
    if !not_upheld.is_empty() {
        // The part's behaviours stay where they are on the card. What was not upheld is kept after them.
        if bullets(&text, "Behaviours").is_empty() {
            text = crate::mapchange::apply(&text, &json!({ "op": "set_text", "section": "Behaviours", "new": "None decided yet." }))?;
        }
        let mut apart: Vec<String> = section(&text, "Said and not upheld").into_iter().filter(|l| !l.trim().is_empty()).collect();
        apart.extend(not_upheld);
        text = with_section(&text, "Said and not upheld", &apart.join("\n"));
    }
    text = with_section(&text, "Checked", &lines.join("\n"));
    let mut write = vec![(job.key.trim_start_matches('/').to_string(), text)];
    // A story's verdict is written on the story's own card as well, so that whoever reads the story sees it.
    if let Some(level) = m.cards.iter().find(|c| c.path == job.key) {
        for (i, s) in m.stories(level).iter().enumerate() {
            if let Some((verdict, because, _)) = verdict_of(&format!("S{}", i + 1)) {
                let said = format!("- {verdict}, by {session}, a second Runner, which was given the story and not how it was come to.{}", if because.is_empty() { String::new() } else { format!(" Because: {because}") });
                write.push((s.path.trim_start_matches('/').to_string(), with_section(&m.text(&s.path), "Checked", &said)));
            }
        }
    }
    let not_met = write_checked(shared, &write, "a second Runner's verdicts on what the card claims")?;
    if !not_met.is_empty() {
        return Ok(Took::Refused(not_met));
    }
    Ok(Took::Kept(json!({ "counts": counts })))
}

/// The check: every claim the map now makes is put to a second Runner, a card at a time.
fn check(shared: &Shared, stage: &Value, st: &mut State, side: usize) -> Result<Value, String> {
    let m = Map::read(shared)?;
    let jobs: Vec<Job> = m
        .nodes()
        .into_iter()
        .filter(|c| !st.done("check", &c.path) && section(&c.body, "Checked").is_empty())
        .filter_map(|c| {
            let claimed = claims(&m, c);
            if claimed.is_empty() {
                return None;
            }
            let mut pointers = vec![c.path.clone()];
            if m.tied.contains_key(&c.path) {
                pointers.push(format!("/{}", crate::bindings::card_of(&c.path)));
            }
            for p in m.parts(c).iter().take(14) {
                pointers.push(p.path.clone());
                pointers.push(format!("/{}", crate::bindings::card_of(&p.path)));
            }
            pointers.retain(|p| m.bundle.join(p.trim_start_matches('/')).is_file());
            Some(Job { hand_in: None,
                key: c.path.clone(), role: stage["role"].as_str().unwrap_or_default().to_string(), rounds: stage["rounds"].as_u64().unwrap_or(1),
                question: asked(stage, format!(
                    "Check each of these claims about {} against the code. Another Runner wrote them from the code, and you are not given how it came to them. The cards you are pointed to name the files of each part.\n\n{}",
                    c.title,
                    claimed.iter().map(|(id, _, claim)| format!("{id}: {claim}")).collect::<Vec<_>>().join("\n\n")
                )),
                data: json!({ "title": c.title, "claims": claimed.iter().map(|(id, kind, claim)| json!({ "id": id, "kind": kind, "claim": claim })).collect::<Vec<_>>() }),
                pointers,
            })
        })
        .collect();
    say(shared, "check", &format!("{} cards have claims to be checked by a second Runner", jobs.len()));
    let mut take = |job: &Job, session: &str, report: &Value, last: bool| take_check(shared, job, session, report, last);
    let done = run_jobs(shared, jobs, side, st, &mut take);
    for (key, how, v) in &done {
        st.mark("check", key, json!({ "how": how, "more": v }));
    }
    Ok(json!({ "cards_put_to_a_checker": done.len(), "cards_checked": count(&done, "kept") }))
}

/// The verdicts of every check so far, by kind of claim.
fn verdicts(st: &State) -> BTreeMap<String, BTreeMap<String, u64>> {
    let mut all: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for (_, v) in st.all("check") {
        for (kind, by) in v["more"]["counts"].as_object().into_iter().flatten() {
            for (verdict, n) in by.as_object().into_iter().flatten() {
                *all.entry(kind.clone()).or_default().entry(verdict.clone()).or_default() += n.as_u64().unwrap_or(0);
            }
        }
    }
    all
}

fn percent(n: u64, of: u64) -> String {
    if of == 0 { "none to count".to_string() } else { format!("{n} of {of}, {}%", (n * 100 + of / 2) / of) }
}

// carries out: librarian:says-how-right-first-contact-was
/// The report: what First Contact made and how right it came out, by counts the Gate made itself. It is written
/// as a card, and given back.
fn report(shared: &Shared, st: &mut State, stages: &[(String, Value)]) -> Result<Value, String> {
    let (project, settings) = {
        let g = lock(shared);
        (g.project.clone(), g.settings.clone())
    };
    let m = Map::read(shared)?;
    let files = crate::taxonomy::files(&project, &settings);
    let taxonomy = crate::taxonomy::standing(&project, &settings)?;
    let against = crate::conformance::of(&project, &settings)?;
    let found = ontology::check(&m.bundle);
    let nodes = m.nodes();
    let of_a_kind = (files.len() - taxonomy["files_of_no_kind_in_all"].as_u64().unwrap_or(0) as usize) as u64;
    let tied: BTreeSet<&String> = m.tied.values().flatten().collect();
    let tied_n = files.iter().filter(|f| tied.contains(f)).count() as u64;
    let n = |k: &str| against[k].as_u64().unwrap_or(0);
    let conns = n("confirmed") + n("on_the_map_and_not_in_the_code") + n("cannot_be_seen_in_the_code");
    let behaviours_n: usize = nodes.iter().map(|c| bullets(&c.body, "Behaviours").len()).sum();
    let not_upheld: usize = nodes.iter().map(|c| bullets(&c.body, "Said and not upheld").len()).sum();
    let stories_n = m.cards.iter().filter(|c| c.kind == "Story").count();
    let all = verdicts(st);
    let total = |v: &str| all.values().map(|by| by.get(v).copied().unwrap_or(0)).sum::<u64>();
    let (holds, not, cannot, unchecked) = (total("holds"), total("does not hold"), total("cannot tell"), total("not checked"));
    let checked = holds + not + cannot;
    let by_depth: BTreeMap<u64, usize> = nodes.iter().filter(|c| c.part_of.is_some()).fold(BTreeMap::new(), |mut acc, c| {
        *acc.entry(m.depth(c)).or_default() += 1;
        acc
    });
    let read = &against["read"];
    let declared = m.text(crate::scan::THINGS);
    let things_n = declared.lines().filter(|l| l.starts_with("| ") && !l.starts_with("| Type | What |")).count();

    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    let mut text = format!(
        "---\ntype: Note\ntitle: {}\ndescription: {}\nstatus: draft\ngenerated: {{ by: cope-gate/{}, at: {} }}\n---\n\n# Purpose\n\nWhat First Contact made of this project, and how right it came out. Nobody was asked anything while it ran. Every part, behaviour and story it wrote is marked as extracted from the code and reviewed by nobody.\n\nThe counts here were made by the Gate. Where a count rests on a Runner's judgement, it says so.\n",
        quoted("What First Contact came to"), quoted("What First Contact made of this project with nobody asked, and how right it came out, by counts the Gate made."), env!("CARGO_PKG_VERSION"), crate::clock::iso_now()
    );
    text.push_str("\n# How right it came out\n\n");
    text.push_str(&format!("- **Claims a second Runner upheld:** {}. Each purpose, behaviour, connection and story was put to a second Runner, which was given the claim and not how it was come to, and read the code. {not} did not hold, and {cannot} could not be told. This is one Runner's judgement of another's, and not a person's.\n", percent(holds, checked)));
    text.push_str(&format!("- **Connections the code confirms:** {}. The Gate lifts what each file uses to the parts the files are tied to. Connections on the map that are not seen in the code: {}. Uses in the code with no connection on the map: {}.\n", percent(n("confirmed"), conns), n("on_the_map_and_not_in_the_code"), n("in_the_code_and_not_on_the_map")));
    text.push_str(&format!("- **Files tied to a part:** {}.\n", percent(tied_n, files.len() as u64)));
    text.push_str(&format!("- **Files of a kind:** {}.\n", percent(of_a_kind, files.len() as u64)));
    text.push_str(&format!("- **Behaviours that quote the code:** every one of the {behaviours_n} kept. The Gate found each quote in the file it names, and left out any it could not find.\n"));
    text.push_str("\n# By kind of claim\n\n| Claim | Holds | Does not hold | Cannot tell | Not checked |\n|---|---|---|---|---|\n");
    for (kind, by) in &all {
        let g = |v: &str| by.get(v).copied().unwrap_or(0);
        text.push_str(&format!("| {kind} | {} | {} | {} | {} |\n", g("holds"), g("does not hold"), g("cannot tell"), g("not checked")));
    }
    if all.is_empty() {
        text.push_str("| none was checked | 0 | 0 | 0 | 0 |\n");
    }
    text.push_str("\n# What was made\n\n");
    text.push_str(&format!("- **Taxonomy:** [the kinds of thing](/{}). {} files, {of_a_kind} of a kind.\n", crate::taxonomy::CARD, files.len()));
    text.push_str(&format!("- **Code graph:** [what each file uses]({}), {} uses read from {} files, and [the types the code declares]({}), {things_n} of them. Folder by folder it is on [the facts card]({}).\n", crate::scan::USES, read["uses"], read["files_read_for_what_they_use"], crate::scan::THINGS, crate::scan::FACTS));
    text.push_str(&format!("- **Ontology:** {} parts{}, {conns} connections between parts, {behaviours_n} behaviours and {stories_n} stories.\n", nodes.len().saturating_sub(1), if by_depth.is_empty() { String::new() } else { format!(" ({})", by_depth.iter().map(|(d, c)| format!("{c} at level {d}")).collect::<Vec<_>>().join(", ")) }));
    if not_upheld > 0 {
        text.push_str(&format!("- {not_upheld} behaviours were written and then not upheld by the second Runner. They were taken out of the behaviours and are kept on their parts' cards under \"Said and not upheld\".\n"));
    }
    text.push_str("\n# How each stage ended\n\n");
    for (name, v) in stages {
        let said = v.as_object().map(|o| o.iter().map(|(k, v)| format!("{}: {}", k.replace('_', " "), v.as_str().map(String::from).unwrap_or_else(|| v.to_string()))).collect::<Vec<_>>().join("; ")).unwrap_or_else(|| v.to_string());
        text.push_str(&format!("- **{name}:** {}\n", one_line(&said)));
    }
    text.push_str(&format!("\n{} Runners were started in all.\n", st.v["runners"].as_u64().unwrap_or(0)));
    let failed: Vec<String> = ["lower levels", "behaviours", "stories", "check"].iter().flat_map(|s| st.all(s).into_iter().filter(|(_, v)| v["how"] != "kept").map(move |(k, v)| format!("- {s}, {k}: {}", v["how"].as_str().unwrap_or("not done")))).collect();
    if !failed.is_empty() {
        text.push_str(&format!("\n# What was not done\n\n{}\n", failed.join("\n")));
    }
    text.push_str("\n# The differences between the map and the code\n\n");
    let mut any = false;
    for level in against["levels"].as_array().into_iter().flatten() {
        for c in level["on_the_map_and_not_in_the_code"].as_array().into_iter().flatten() {
            text.push_str(&format!("- In {}, on the map and not seen in the code: {}\n", level["level"].as_str().unwrap_or(""), one_line(c["connection"].as_str().unwrap_or(""))));
            any = true;
        }
        for c in level["in_the_code_and_not_on_the_map"].as_array().into_iter().flatten() {
            text.push_str(&format!("- In {}, in the code with no connection on the map: {} and {}. {}\n", level["level"].as_str().unwrap_or(""), c["parts"][0].as_str().unwrap_or(""), c["parts"][1].as_str().unwrap_or(""), one_line(c["code"][0].as_str().unwrap_or(""))));
            any = true;
        }
    }
    if !any {
        text.push_str("None.\n");
    }
    let not_understood = st.v["not_understood"].as_array().cloned().unwrap_or_default();
    text.push_str("\n# What the Runners did not understand\n\n");
    if not_understood.is_empty() {
        text.push_str("Nothing was said.\n");
    }
    for item in not_understood.iter().take(60) {
        text.push_str(&format!("- {}: {}\n", item["of"].as_str().unwrap_or(""), item["said"].as_str().unwrap_or("")));
    }
    text.push_str("\n# What is still open\n\nThese are for the user, or for a Retro. First Contact does not decide them.\n\n- What the project is for. Its card says only what it appears to be.\n- Every part is waiting to be reviewed. A part is reviewed before work starts in it, and not before.\n");
    for open in found.open.iter().filter(|o| !o.contains("was extracted from the code") && !o.contains("Nobody has said yet")).take(40) {
        text.push_str(&format!("- {open}\n"));
    }
    let not_met = write_checked(shared, &[(REPORT.trim_start_matches('/').to_string(), text)], "what First Contact came to")?;
    if !not_met.is_empty() {
        return Err(format!("the report of First Contact could not be written: {}", not_met.join("; ")));
    }
    Ok(json!({
        "card": REPORT,
        "claims_a_second_runner_upheld": { "holds": holds, "does_not_hold": not, "cannot_tell": cannot, "not_checked": unchecked, "said": percent(holds, checked) },
        "connections_the_code_confirms": { "confirmed": n("confirmed"), "on_the_map_and_not_in_the_code": n("on_the_map_and_not_in_the_code"), "in_the_code_and_not_on_the_map": n("in_the_code_and_not_on_the_map"), "said": percent(n("confirmed"), conns) },
        "files_tied_to_a_part": percent(tied_n, files.len() as u64),
        "files_of_a_kind": percent(of_a_kind, files.len() as u64),
        "parts": nodes.len().saturating_sub(1), "behaviours": behaviours_n, "stories": stories_n, "types_declared": things_n,
        "runners_started": st.v["runners"],
        "the_map_holds_together": found.problems.is_empty(),
        "note": "Nobody was asked anything. Every part, behaviour and story is marked as extracted from the code and reviewed by nobody. Take the user to the report card first, then through the parts.",
    }))
}

// carries out: librarian:first-contact-runs-to-the-end-with-nobody-asked
/// Run First Contact from where it stands to its end, and give back what it came to. Nobody is asked anything on
/// the way. `words` is what was said that started it, kept with every card it writes.
pub fn run(shared: &Shared, words: &str) -> Value {
    let ended = |shared: &Shared, v: Value| {
        let mut g = lock(shared);
        let said = g.first_contact.as_ref().map(|n| n["said"].clone()).unwrap_or(json!([]));
        g.first_contact = Some(json!({ "running": false, "said": said, "result": v }));
        let _ = g.ledger.add(senders::LIBRARY, kinds::FIRST_CONTACT, json!({ "ended": v["ended"], "why": v["why"] }));
        drop(g);
        shared.1.notify_all();
        v
    };
    let (project, settings, dir) = {
        let mut g = lock(shared);
        g.first_contact = Some(json!({ "running": true, "said": [] }));
        (g.project.clone(), g.settings.clone(), g.ledger.dir.clone())
    };
    let book = match crate::playbook::in_force(&project, &settings) {
        Ok((book, _)) => book,
        Err(why) => return ended(shared, json!({ "ended": "failed", "why": why })),
    };
    let def = match procedure(&book) {
        Ok(d) => d,
        Err(why) => return ended(shared, json!({ "ended": "failed", "why": why })),
    };
    // Each stage's Runner is handed a question the Gate builds from the project's map, and is asked again with what
    // did not hold, which names the project's files. A role given a tool of the Claude program's own is handed no
    // text of a project's files (the Orc's decision 50), so a stage filled by one is refused before anything starts.
    for stage in def["stages"].as_array().into_iter().flatten() {
        let Some(role) = stage["role"].as_str().filter(|r| !r.is_empty()) else { continue };
        if let Ok(card) = crate::playbook::load(&book, role) {
            if !card.program_tools.is_empty() {
                let why = format!("the stage {} of First Contact is filled by {role}, whose card names the Claude program's own {}. First Contact hands its Runners the project's map and what did not hold in the project's files, and a role given such a tool is handed no text of a project's files, so nothing was started", stage["name"].as_str().unwrap_or(""), card.program_tools.join(" and "));
                return ended(shared, json!({ "ended": "failed", "why": why }));
            }
        }
    }
    let side = def["side_by_side"].as_u64().unwrap_or(4) as usize;
    let mut st = State::open(&dir);
    let mut came_to: Vec<(String, Value)> = Vec::new();
    let mut result = Value::Null;
    for stage in def["stages"].as_array().cloned().unwrap_or_default() {
        let name = stage["name"].as_str().unwrap_or("").to_string();
        say(shared, &name, "begun");
        let did = match name.as_str() {
            "facts" => crate::scan::facts(&mut lock(shared)).map(|v| json!({ "files": v["files"], "uses": v["uses"], "types_declared": v["types_declared"], "files_of_no_kind": v["files_of_no_kind"] })),
            "top level" => top_level(shared, &stage, words, &mut st),
            "lower levels" => lower_levels(shared, &stage, words, &mut st, side),
            "behaviours" => behaviours(shared, &stage, &mut st, side),
            "stories" => stories(shared, &stage, &mut st, side),
            "check" => check(shared, &stage, &mut st, side),
            "report" => report(shared, &mut st, &came_to),
            other => Err(format!("the Gate knows no stage of First Contact called {other}")),
        };
        match did {
            Ok(v) => {
                say(shared, &name, &format!("done: {v}"));
                if name == "report" {
                    result = v.clone();
                }
                came_to.push((name, v));
            }
            Err(why) => {
                say(shared, &name, &format!("stopped: {why}"));
                return ended(shared, json!({ "ended": "stopped", "at": name, "why": why, "stages": came_to.iter().map(|(n, v)| json!({ "stage": n, "came_to": v })).collect::<Vec<_>>(), "note": "What was written before it stopped is kept. Starting First Contact again goes on from there." }));
            }
        }
    }
    ended(shared, json!({ "ended": "done", "report": result, "stages": came_to.iter().map(|(n, v)| json!({ "stage": n, "came_to": v })).collect::<Vec<_>>() }))
}

/// Start First Contact and come back at once. It runs beside whatever else the Gate is doing.
pub fn start(shared: &Shared, words: &str) -> Result<Value, String> {
    if words.trim().is_empty() {
        return Err("First Contact is started on the user's word that the code may be mapped, and none of their words was given".into());
    }
    {
        let mut g = lock(shared);
        if g.first_contact.as_ref().is_some_and(|f| f["running"] == true) {
            return Err("First Contact is already running. Wait for it with wait_for_first_contact".into());
        }
        g.first_contact = Some(json!({ "running": true, "said": [] }));
    }
    let (shared2, said) = (shared.clone(), words.to_string());
    std::thread::spawn(move || {
        run(&shared2, &said);
    });
    Ok(json!({ "started": true, "note": "First Contact is running. It asks nobody anything. Wait for it with wait_for_first_contact, which gives what it came to. where_am_i says what stage it is at." }))
}

/// Wait until First Contact has ended, and give what it came to.
pub fn wait(shared: &Shared) -> Result<Value, String> {
    let mut g = lock(shared);
    loop {
        match &g.first_contact {
            None => return Err("First Contact has not been started in this sitting".into()),
            Some(f) if f["running"] != true => return Ok(f["result"].clone()),
            Some(_) => g = shared.1.wait(g).unwrap_or_else(|e| e.into_inner()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // shows: librarian:a-behaviour-points-to-the-code-that-shows-it
    #[test]
    fn a_quote_is_found_in_the_file_whatever_its_indenting_and_one_that_is_not_there_is_not() {
        let dir = std::env::temp_dir().join(format!("cope-quote-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("world.cpp");
        fs::write(&file, "void b2World::Step(float dt)\n{\n\tif (m_newContacts)\n\t{\n\t\tm_contactManager.FindNewContacts();\n\t}\n}\n").unwrap();
        assert_eq!(found_at(&file, "if (m_newContacts)\n{\n    m_contactManager.FindNewContacts();"), Some(3), "the line its first line is on");
        assert_eq!(found_at(&file, "m_contactManager.FindNewContacts();"), Some(5));
        assert_eq!(found_at(&file, "m_contactManager.Collide();"), None, "text the file does not hold");
        assert_eq!(found_at(&file, "{"), None, "too short to show anything");
        assert_eq!(found_at(&dir.join("no-such.cpp"), "m_contactManager.FindNewContacts();"), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_section_is_added_put_in_place_of_one_of_its_name_and_added_to() {
        let card = "---\ntype: Node\n---\n\n# Purpose\n\nMoves bodies.\n\n# Standing\n\nExtracted.\n";
        let checked = with_section(card, "Checked", "- P: holds.");
        assert!(checked.ends_with("# Standing\n\nExtracted.\n\n# Checked\n\n- P: holds.\n"), "{checked}");
        let again = with_section(&checked, "Checked", "- P: does not hold.");
        assert!(again.contains("- P: does not hold.") && !again.contains("- P: holds."), "{again}");
        let more = add_to_section(card, "Standing", "Read again.");
        assert!(more.contains("# Standing\n\nExtracted. Read again.\n"), "{more}");
        assert_eq!(bullets(&again, "Checked"), ["P: does not hold."]);
    }

    // shows: librarian:first-contact-is-the-playbooks
    #[test]
    fn first_contact_is_read_from_the_playbook_and_a_stage_the_gate_does_not_know_is_refused() {
        let book = std::env::temp_dir().join(format!("cope-first-contact-book-{}", std::process::id()));
        fs::create_dir_all(book.join("first-contact")).unwrap();
        let write = |block: &str| fs::write(book.join("first-contact").join("first-contact.md"), format!("# First Contact\n\n```json\n{block}\n```\n")).unwrap();
        write(r#"{ "side_by_side": 2, "stages": [{ "name": "facts" }, { "name": "top level", "role": "mapper", "rounds": 2 }, { "name": "report" }] }"#);
        let def = procedure(&book).unwrap();
        assert_eq!(def["stages"].as_array().unwrap().len(), 3);
        write(r#"{ "stages": [{ "name": "guess" }] }"#);
        assert!(procedure(&book).unwrap_err().contains("the Gate knows no such stage"));
        write(r#"{ "stages": [{ "name": "behaviours" }] }"#);
        assert!(procedure(&book).unwrap_err().contains("names no role"));
        let _ = fs::remove_dir_all(&book);
        assert!(procedure(&book).unwrap_err().contains("has no First Contact"));
    }

    // shows: librarian:says-how-right-first-contact-was
    #[test]
    fn a_share_is_said_as_a_count_and_a_percentage_and_nothing_is_made_of_nothing() {
        assert_eq!(percent(41, 50), "41 of 50, 82%");
        assert_eq!(percent(0, 0), "none to count");
    }
}
