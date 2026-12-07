//! Withdrawing a ticket, or a whole plan, on the user's words (spec 07, E1), in the shape the plan's decision 3
//! gives the act. Asked without the user's words, it withdraws nothing and returns the list of what would go: the
//! ticket, every ticket that waits on it, and so on down, and whether any of them is being built and by which
//! Runners. A ticket with nothing waiting on it and no Runner on it is withdrawn at once on the user's words. Any
//! other is withdrawn only by a call that carries the user's words given after that list, which names the list it
//! was shown by its number in the record.
//!
//! A withdrawn ticket is kept by the store of tickets, which reads it as withdrawn; this act decides what goes and
//! records it. A ticket that has landed is never withdrawn. A ticket that is being built is always listed with its
//! Runners, so it never goes at once: the user is asked first. Then each step under way on it ends, its Runners are
//! stopped, their work is dropped (each one's own worktree and branch), and it is withdrawn with what waits on it.
//! Nothing closes it by force.

use crate::gate::{lock, strings, Gate, Shared};
use crate::names::{kinds, senders, standings, states};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant};

/// What the Orc asked: one ticket by name, or one plan by number; the user's words, where they were given; and the
/// number of the list the user was shown, where one was.
pub struct Asked<'a> {
    pub ticket: Option<&'a str>,
    pub plan: Option<u64>,
    pub users_words: Option<&'a str>,
    pub shown: Option<u64>,
}

/// The Runners whose sessions are open on a ticket, by their names.
fn runners_on(gate: &Gate, ticket: &str) -> Vec<String> {
    let mut on: Vec<String> = gate.sessions.values().filter(|s| !s.closed && s.ticket.as_deref() == Some(ticket)).map(|s| s.id.clone()).collect();
    on.sort();
    on
}

/// What would go: the tickets asked for, then every ticket that waits on one of them, and so on down, each once,
/// with one already withdrawn left out. Apart from them, `decision_tickets` lists every open decision ticket that
/// waits on one of them: freed, and not withdrawn. Each ticket that goes is given with its title, its state, what it waits on, and the Runners
/// on it. Refused where a ticket asked for has landed or is withdrawn already, or there is nothing to withdraw.
fn list(gate: &Gate, asked: &Asked) -> Result<Value, String> {
    let all = gate.tickets.list()?;
    let mut going: Vec<Value> = Vec::new();
    let mut left: Vec<Value> = Vec::new();
    match (asked.ticket, asked.plan) {
        (Some(name), None) => {
            let Some(t) = all.iter().find(|t| t["name"] == name) else {
                // Not a ticket that builds: the store says what it is instead, a decision ticket or none.
                let found = gate.tickets.get(name)?;
                return Err(format!("{name} is not a ticket that builds, and only such a ticket is withdrawn: {}", found["name"]));
            };
            match t["state"].as_str().unwrap_or("") {
                states::LANDED => return Err(format!("{name} has {}, and a ticket that has {} is not withdrawn. Nothing was withdrawn", states::LANDED, states::LANDED)),
                states::WITHDRAWN => return Err(format!("{name} is {} already. Nothing was withdrawn", states::WITHDRAWN)),
                _ => going.push(t.clone()),
            }
        }
        (None, Some(plan)) => {
            let mine: Vec<&Value> = all.iter().filter(|t| t["plan"].as_u64() == Some(plan)).collect();
            if mine.is_empty() {
                return Err(format!("no ticket belongs to plan {plan}. Nothing was withdrawn"));
            }
            for t in mine {
                if t["state"] == states::LANDED || t["state"] == states::WITHDRAWN {
                    left.push(json!({ "ticket": t["name"], "title": t["title"], "state": t["state"] }));
                } else {
                    going.push(t.clone());
                }
            }
            if going.is_empty() {
                return Err(format!("every ticket of plan {plan} has landed or is withdrawn already. Nothing was withdrawn"));
            }
        }
        _ => return Err("name one ticket, or one plan by its number, and not both. Nothing was withdrawn".into()),
    }
    // Down the chain: whatever waits on something that goes, goes with it.
    let mut seen: Vec<String> = going.iter().filter_map(|t| t["name"].as_str().map(String::from)).collect();
    let mut at = 0;
    while at < seen.len() {
        let on = seen[at].clone();
        for t in all.iter().filter(|t| strings(&t["blocked_by"]).contains(&on)) {
            let name = t["name"].as_str().unwrap_or("").to_string();
            if seen.contains(&name) {
                continue;
            }
            seen.push(name);
            if t["state"] != states::WITHDRAWN && t["state"] != states::LANDED {
                going.push(t.clone());
            }
        }
        at += 1;
    }
    let names_going: Vec<String> = going.iter().filter_map(|t| t["name"].as_str().map(String::from)).collect();
    let tickets: Vec<Value> = going.iter().map(|t| {
        let name = t["name"].as_str().unwrap_or("");
        json!({ "ticket": name, "title": t["title"], "state": t["state"], "waits_on": t["blocked_by"], "runners": runners_on(gate, name) })
    }).collect();
    // Apart from what goes: each open decision ticket that waits on a ticket that goes. It is freed and not withdrawn.
    let mut freed: Vec<Value> = Vec::new();
    for d in gate.tickets.decisions()?.iter().filter(|d| d["standing"] != standings::SETTLED) {
        let on: Vec<String> = strings(&d["waits_on"]).into_iter().filter(|b| names_going.contains(b)).collect();
        if !on.is_empty() {
            freed.push(json!({ "id": d["id"], "name": d["name"], "waits_on_what_goes": on }));
        }
    }
    let being_built: Vec<Value> = tickets.iter().filter(|t| t["state"] == states::BUILDING || !t["runners"].as_array().is_some_and(|r| r.is_empty())).map(|t| json!({ "ticket": t["ticket"], "runners": t["runners"] })).collect();
    let mut out = json!({ "tickets": tickets, "decision_tickets": freed, "being_built": being_built });
    if asked.plan.is_some() {
        out["left_as_they_are"] = json!(left);
    }
    Ok(out)
}

/// What was asked, as the record keeps it.
fn what(asked: &Asked) -> Value {
    match asked.plan {
        Some(plan) => json!({ "plan": plan }),
        None => json!({ "ticket": asked.ticket }),
    }
}

/// How long the Runners stopped are waited for to end before their work is dropped.
const ENDING: Duration = Duration::from_secs(30);

/// The act. See the top of this file.
pub fn withdraw(shared: &Shared, asked: &Asked) -> Result<Value, String> {
    let mut g = lock(shared);
    let list = list(&g, asked)?;
    let words = asked.users_words.filter(|w| !w.trim().is_empty());
    let being_built = list["being_built"].as_array().cloned().unwrap_or_default();
    // A decision ticket that would be freed is shown to the user first, so such a ticket never goes at once.
    let one_and_free = list["tickets"].as_array().is_some_and(|t| t.len() == 1) && being_built.is_empty() && list["decision_tickets"].as_array().is_some_and(|d| d.is_empty());
    // The list the user was shown, where one is named: it must be a list given for this same asking, and hold
    // exactly what would go now. A ticket being built is always in the list's `being_built`, so it never goes at
    // once: the user is asked first.
    let seen = asked.shown.is_some_and(|n| g.ledger.entry(n).is_some_and(|e| e["kind"] == kinds::WITHDRAWAL_LISTED && e["body"]["asked"] == what(asked) && e["body"]["list"] == list));
    let Some(words) = words.filter(|_| one_and_free || seen) else {
        let n = g.ledger.add(senders::TRACKER, kinds::WITHDRAWAL_LISTED, json!({ "asked": what(asked), "list": list })).map_err(|e| format!("the list could not be recorded: {e}"))?;
        return Ok(json!({ "withdrawn": false, "shown": n, "list": list, "why": "Nothing was withdrawn. Show the user this list, whole" }));
    };
    let names: Vec<String> = list["tickets"].as_array().into_iter().flatten().filter_map(|t| t["ticket"].as_str().map(String::from)).collect();
    let building: Vec<String> = being_built.iter().filter_map(|b| b["ticket"].as_str().map(String::from)).collect();
    // First what is being built is stopped: each step under way on it ends, and every Runner on it is stopped,
    // in one holding of the Gate, so that nothing of it moves on in between.
    let mut steps_ended: Vec<String> = Vec::new();
    let mut stopped: Vec<String> = Vec::new();
    for ticket in &building {
        steps_ended.extend(crate::engine::end_on_withdrawal(&mut g, ticket, words));
        let why = format!("its ticket {ticket} was withdrawn on the user's words: {words}");
        for runner in runners_on(&g, ticket) {
            crate::dispatch::stop(&mut g, &runner, &why);
            stopped.push(runner);
        }
    }
    // Every session the steps ended had, and every one on the tickets being built, open or not: their work goes.
    let mut on_them: Vec<String> = g.sessions.values().filter(|s| s.ticket.as_ref().is_some_and(|t| building.contains(t))).map(|s| s.id.clone()).collect();
    on_them.sort();
    on_them.dedup();
    // Each is withdrawn in turn. Where the store fails part way, the record says which went and which did not.
    let mut done: Vec<String> = Vec::new();
    let mut failed = None;
    for name in &names {
        match g.tickets.withdraw(name) {
            Ok(()) => done.push(name.clone()),
            Err(why) => {
                failed = Some(format!("{name} could not be withdrawn: {why}"));
                break;
            }
        }
    }
    drop(g);
    shared.1.notify_all();
    // Every Runner stopped is waited for until it has closed, so that nothing of its is still working in what is
    // dropped, whether or not its host's process was known when it was stopped.
    let end = Instant::now() + ENDING;
    let mut g = lock(shared);
    while on_them.iter().any(|id| g.session(id).is_ok_and(|s| !s.closed)) && Instant::now() < end {
        g = shared.1.wait_timeout(g, Duration::from_millis(100)).unwrap_or_else(|e| e.into_inner()).0;
    }
    let project = g.project.clone();
    drop(g);
    let (dropped, not_dropped) = drop_work(&project, &on_them);
    crate::dispatch::closed_for_good(shared);
    let mut g = lock(shared);
    let _ = g.ledger.add(senders::TRACKER, kinds::TICKETS_WITHDRAWN, json!({ "asked": what(asked), "users_words": words, "list": list, "shown": asked.shown, "withdrawn": done, "failed": failed, "runners_stopped": stopped, "steps_ended": steps_ended, "work_dropped": dropped, "work_not_dropped": not_dropped }));
    drop(g);
    if let Some(why) = failed {
        return Err(format!("{why}. Withdrawn before that: {}", if done.is_empty() { "none".to_string() } else { done.join(", ") }));
    }
    let mut said = json!({ "withdrawn": true, "tickets": done, "list": list });
    if !building.is_empty() {
        said["runners_stopped"] = json!(stopped);
        said["steps_ended"] = json!(steps_ended);
        said["work_dropped"] = json!(dropped);
        if !not_dropped.is_empty() {
            said["work_not_dropped"] = json!(not_dropped);
        }
    }
    Ok(said)
}

/// The work of these sessions is dropped: each one's own worktree, where it had one, and its branch. A worktree is
/// tried a few times, since Windows may hold a folder for a moment after what worked in it has ended. Gives what
/// went, and what could not, with why.
fn drop_work(project: &Path, sessions: &[String]) -> (Vec<Value>, Vec<Value>) {
    let (mut dropped, mut not) = (Vec::new(), Vec::new());
    for id in sessions {
        let dir = project.join(".cope").join("worktrees").join(id);
        let branch = format!("cope/{id}");
        let had_branch = crate::git::has(project, &branch);
        if !dir.is_dir() && !had_branch {
            continue;
        }
        let mut why = None;
        if dir.is_dir() {
            let at = dir.to_string_lossy().to_string();
            for tried in 0..10 {
                match crate::git::run(project, &["worktree", "remove", "--force", "--force", &at]) {
                    Ok(_) => {
                        why = None;
                        break;
                    }
                    Err(e) => why = Some(e),
                }
                if tried < 9 {
                    std::thread::sleep(Duration::from_millis(300));
                }
            }
            let _ = crate::git::run(project, &["worktree", "prune"]);
        }
        if why.is_none() && had_branch {
            if let Err(e) = crate::git::run(project, &["branch", "-D", &branch]) {
                why = Some(e);
            }
        }
        match why {
            None => dropped.push(json!({ "session": id, "worktree": dir.to_string_lossy(), "branch": branch })),
            Some(e) => not.push(json!({ "session": id, "worktree": dir.to_string_lossy(), "branch": branch, "why": e })),
        }
    }
    (dropped, not)
}
