//! Landing: whether a ticket's work may reach the integration branch, the landing itself, and the final merge.
//!
//! No agent decides any of this. A ticket lands when the raw results the Gate captured meet the ticket's own
//! condition, and not otherwise. The final merge into the project's own branch happens only on the user's word,
//! given for exactly what they were shown.

use crate::names::{kinds, senders};
use crate::gate::{strings, Gate, Shared};
use crate::git::run as git;
use crate::guard;
use crate::names::INTEGRATION;
use crate::ledger::{self, last_writer, number, on_root, Query};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The worktree the integration branch is kept in, made the first time it is needed.
fn integration(project: &Path) -> Result<PathBuf, String> {
    let dir = project.join(".cope").join("worktrees").join("integration");
    if !dir.exists() {
        let at = dir.to_string_lossy().to_string();
        if crate::git::has(project, INTEGRATION) {
            git(project, &["worktree", "add", &at, INTEGRATION])?;
        } else {
            git(project, &["worktree", "add", &at, "-b", INTEGRATION])?;
        }
    }
    Ok(dir)
}

/// The exit code of each command a session ran, from the log.
// carries out: landing:report-does-not-count, return:account-not-result
/// The commands a session ran, each with how it ended, read from the calls and their results in the log. What the
/// session said of them in its report is not read here at all.
fn runs(entries: &[Value], session: &str) -> Vec<(String, Vec<String>, Option<i64>)> {
    ledger::calls(entries, session).into_iter().filter(|c| c.tool == "run")
        .filter_map(|c| c.result.as_ref().map(|r| (c.args["program"].as_str().unwrap_or("").to_string(), strings(&c.args["args"]), r["exit_code"].as_i64())))
        .collect()
}

/// Where the last run of this command by a session could not be started (spec 07, A4): the cause the Gate recorded
/// against it. Such a run ended with no code, and counts as failed.
fn could_not_start(entries: &[Value], session: &str, program: &str, args: &[String]) -> Option<String> {
    let last = ledger::calls(entries, session).into_iter().filter(|c| c.tool == "run" && c.result.is_some() && c.args["program"] == program && strings(&c.args["args"]) == args).last()?;
    let result = last.result?;
    (result["ending"] == crate::names::COULD_NOT_START).then(|| result["could_not_start"]["windows_said"].as_str().unwrap_or("").to_string())
}


// carries out: landing:raw-results-decide, landing:checks-and-review
/// Whether the record shows that this checker and this reviewer saw the work as it now stands in the worktree.
///
/// It is read from the worktree's own history, not from the names the Orc gives: the builder named must be the
/// last that worked there, nothing may still be working there, and both must have begun after that builder ended.
/// Found by a review: naming the first builder and its checker after a fix round let work land that no check had run on.
pub fn verdict(entries: &[Value], root: &str, builder: &str, checker: &str, reviewer: &str) -> Result<(), String> {
    let there = on_root(entries, root);
    let last = last_writer(entries, root);
    if last.as_deref() != Some(builder) {
        return Err(format!("{builder} is not the last to have written in that worktree: {} is. What lands is the work as it was last left, with a check and a review that saw it so", last.as_deref().unwrap_or("nobody")));
    }
    if let Some(open) = there.iter().find(|s| number(entries, &s.session, kinds::END).is_none()) {
        return Err(format!("{} has not ended, and it works in the same worktree", open.session));
    }
    let ended = number(entries, builder, kinds::END);
    for (who, did) in [(checker, "checked"), (reviewer, "read")] {
        let began = number(entries, who, kinds::TASK);
        if began.is_none() || !there.iter().any(|s| s.session == who) {
            return Err(format!("{who} did not work in the worktree of {builder}"));
        }
        if ended > began {
            return Err(format!("{who} was started before {builder} had ended, so what it {did} is not the work as it stands"));
        }
    }
    Ok(())
}

/// A task as its index view holds it, put back in the shape `verdict` and `ledger::written` read tasks in: its root,
/// its role's name, and whether it let the session write.
fn task_of(view: &Value) -> Value {
    let write_set: Vec<&str> = if view["body"]["writes"] == true { vec!["*"] } else { Vec::new() };
    json!({ "n": view["n"], "when": view["when"], "session": view["session"], "kind": view["kind"], "body": { "root": view["body"]["root"], "role": view["body"]["role"], "write_set": write_set } })
}

/// What `verdict` needs of the record, from the index: every task, with its root and whether it writes, and every
/// end. No byte of the record is read.
fn tasks_and_ends(gate: &Gate) -> Vec<Value> {
    let mut seen: Vec<Value> = gate.ledger.select_views(&Query::all().kinds(&[kinds::TASK, kinds::END])).iter().map(|v| if v["kind"] == kinds::TASK { task_of(v) } else { v.clone() }).collect();
    seen.sort_by_key(|e| e["n"].as_u64().unwrap_or(0));
    seen
}

/// The calls of the given sessions and what came of them, whole, in the order they were made. Only the lines of
/// those entries are read.
fn calls_of(gate: &Gate, sessions: &[&str]) -> Vec<Value> {
    let mut found: Vec<Value> = sessions.iter().flat_map(|s| gate.ledger.select_entries(&Query::all().session(s).kinds(&[kinds::CALL, kinds::RESULT, kinds::REFUSAL]))).collect();
    found.sort_by_key(|e| e["n"].as_u64().unwrap_or(0));
    found
}

/// Land one ticket: the builder's work, as the checker's raw results show it.
pub fn land(shared: &Shared, ticket: &str, builder: &str, checker: &str, reviewer: &str) -> Result<Value, String> {
    let mut gate = crate::gate::lock(&shared);
    let out = try_land(&mut gate, ticket, builder, checker, reviewer);
    if let Err(why) = &out {
        let _ = gate.ledger.add(senders::LANDING, kinds::LANDING_REFUSED, json!({ "ticket": ticket, "builder": builder, "checker": checker, "reviewer": reviewer, "why": why }));
    }
    out
}

// carries out: landing:raw-results-decide, landing:slot-and-record, landing:only-what-a-builder-wrote, landing:checks-and-review, tracker:decision-tickets
fn try_land(gate: &mut Gate, ticket: &str, builder: &str, checker: &str, reviewer: &str) -> Result<Value, String> {
    let project = gate.project.clone();
    let t: Value = gate.tickets.get(ticket)?;
    // Nothing is built from a decision ticket, so there is never work of one to land, whatever sessions are named.
    if crate::tracker::is_decision(&t) {
        return Err(format!("the ticket {ticket}, {}, is a decision ticket, and nothing is built from one: there is nothing of it to land", t["name"]));
    }
    if t["state"] == crate::names::states::LANDED {
        return Err(format!("the ticket {ticket} has already landed"));
    }
    // A withdrawn ticket cannot land (spec 07, E1). It is refused before anything is committed, and not only by the
    // store when it is closed, by when the work would already be on the integration branch.
    if t["state"] == crate::names::states::WITHDRAWN {
        return Err(format!("the ticket {ticket} is {}, and a ticket that is {} cannot land", crate::names::states::WITHDRAWN, crate::names::states::WITHDRAWN));
    }
    let find = |id: &str| gate.session(id);
    let (b, c) = (find(builder)?, find(checker)?);
    // What each of the three is, is read from what it was let do, and not from what its role is called: the one
    // that made the work could write, and the two that looked at it could not.
    if b.limits.write.is_empty() {
        return Err(format!("{builder} could not write, so it made no work to land"));
    }
    if !c.limits.write.is_empty() {
        return Err(format!("{checker} could write. A check is run by a session that cannot change the work it checks"));
    }
    if [builder, checker, reviewer].iter().collect::<std::collections::HashSet<_>>().len() != 3 {
        return Err("the maker of the work, its checker and its reviewer must be three sessions".into());
    }
    if b.ticket.as_deref() != Some(ticket) || c.ticket.as_deref() != Some(ticket) {
        return Err(format!("both sessions must be for the ticket {ticket}"));
    }
    if !b.closed || !c.closed {
        return Err("both sessions must have ended".into());
    }
    if c.limits.root != b.limits.root {
        return Err(format!("{checker} did not check the work of {builder}: it ran somewhere else"));
    }
    if b.marked || c.marked {
        return Err("a report was not in the shape asked for, so nothing rests on it".into());
    }
    let root = crate::paths::plain(&b.limits.root);
    // The checker and the reviewer must have seen the work as it now stands there. That is read from the index: the
    // tasks, with their roots and whether they write, and the ends.
    let seen = tasks_and_ends(gate);
    verdict(&seen, &root.to_string_lossy(), builder, checker, reviewer)?;
    // The checker's own calls and what came of them, and no one else's yet.
    let entries = calls_of(gate, &[checker]);
    // The condition: every check the ticket gives was run by the checker and came back with exit code 0. These are
    // the raw results the Gate captured, not what either report says.
    let ran = runs(&entries, checker);
    let checks = t["checks"].as_array().cloned().unwrap_or_default();
    if checks.is_empty() {
        return Err(format!("the ticket {ticket} gives no checks, so nothing says it is done"));
    }
    for check in &checks {
        let (program, args) = (check["program"].as_str().unwrap_or(""), strings(&check["args"]));
        match ran.iter().rev().find(|(p, a, _)| p == program && *a == args) {
            None => return Err(format!("the check {program} {args:?} was not run by {checker}")),
            Some((_, _, Some(0))) => {}
            // A check that could not be started is a check that failed, and the refusal gives its cause.
            Some((_, _, None)) if could_not_start(&entries, checker, program, &args).is_some() => {
                return Err(format!("the check {program} {args:?} {}: {}", crate::names::COULD_NOT_START, could_not_start(&entries, checker, program, &args).unwrap_or_default()));
            }
            Some((_, _, code)) => return Err(format!("the check {program} {args:?} came back with exit code {}, not 0", code.map(|c| c.to_string()).unwrap_or_else(|| "unknown".into()))),
        }
    }
    // The second condition: a reviewer who was given the ticket and the change, and neither the builder's account
    // nor the checker's, found everything the ticket delivers in the change. Passing checks say the tests pass;
    // they do not say the tests are the ticket's. Found by a run: a ticket landed with none of its feature built,
    // because its builder had written the tests its check ran.
    let r = find(reviewer)?;
    if !r.limits.write.is_empty() {
        return Err(format!("{reviewer} could write. A review is made by a session that cannot change the work it reads"));
    }
    if r.ticket.as_deref() != Some(ticket) || r.limits.root != b.limits.root {
        return Err(format!("{reviewer} did not review the work of {builder} on the ticket {ticket}"));
    }
    if !r.closed {
        return Err(format!("{reviewer} has not ended"));
    }
    if r.marked {
        return Err("the reviewer's report was not in the shape asked for, so nothing rests on it".into());
    }
    let finding = r.report.clone().unwrap_or(Value::Null);
    let missing = finding["missing"].as_array().cloned().unwrap_or_default();
    if finding["outcome"] != "delivered" || !missing.is_empty() {
        return Err(format!("{reviewer} did not find everything the ticket delivers in the change. Missing: {}", if missing.is_empty() { finding["summary"].to_string() } else { Value::Array(missing).to_string() }));
    }
    // What lands is what a builder wrote through the Gate's tools, as the record has it. What a command left behind
    // in the worktree, such as the output of a build or a test run, is not the builder's change and is left out.
    // That is read from the calls of every session on the worktree's root that was let write, with the tasks.
    let writers: Vec<String> = ledger::on_root(&seen, &root.to_string_lossy()).into_iter().filter(|s| s.writes).map(|s| s.session).collect();
    let mut for_written = seen.iter().filter(|e| e["kind"] == kinds::TASK).cloned().collect::<Vec<Value>>();
    for_written.extend(calls_of(gate, &writers.iter().map(String::as_str).collect::<Vec<_>>()));
    for_written.sort_by_key(|e| e["n"].as_u64().unwrap_or(0));
    let wrote = ledger::written(&for_written, &root.to_string_lossy());
    let exact_root = std::fs::canonicalize(&root).map_err(|e| format!("the worktree is not there: {e}"))?;
    for given in &wrote {
        if let Ok((real, _)) = guard::exact(&exact_root, given) {
            if let Ok(rel) = real.strip_prefix(&exact_root) {
                // A file that was written and then removed again is no change, and git says so by failing here.
                let _ = git(&root, &["add", "-A", "--", &rel.to_string_lossy().replace('\\', "/")]);
            }
        }
    }
    let names = |text: String| text.lines().map(String::from).filter(|l| !l.is_empty()).collect::<Vec<String>>();
    let staged = names(git(&root, &["diff", "--cached", "--name-only"])?);
    // A landing that was cut short after its commit is taken up where it stopped: the work is then on the
    // worktree's own branch and not yet on the integration branch.
    // Nothing here makes the integration branch: a landing that is refused leaves no trace in the repository.
    let anything_landed = crate::git::has(&project, INTEGRATION);
    let mut changed = if anything_landed { names(git(&root, &["diff", "--name-only", &format!("{INTEGRATION}...HEAD")]).unwrap_or_default()) } else { Vec::new() };
    for f in &staged {
        if !changed.contains(f) {
            changed.push(f.clone());
        }
    }
    if changed.is_empty() {
        // Nothing to commit and nothing to merge. If this builder's work is already on the integration branch,
        // all that was left undone is telling the Tracker.
        let begun = gate.ledger.select_entries(&Query::all().kind(kinds::LANDING_STARTED)).iter().any(|e| e["body"]["ticket"] == ticket && e["body"]["builder"] == builder);
        let head = git(&root, &["rev-parse", "HEAD"])?;
        if begun && anything_landed && git(&project, &["merge-base", "--is-ancestor", &head, INTEGRATION]).is_ok() {
            gate.tickets.close(ticket, &format!("landed at {head}"))?;
            return Ok(json!({ "landed": true, "ticket": ticket, "commit": head, "note": "This builder's work had already landed, and the Tracker had not been told. It has been now." }));
        }
        return Err("there is no change to land: the record shows nothing a builder wrote that differs from where it started".into());
    }
    let left_out: Vec<String> = git(&root, &["status", "--porcelain"])?.lines().filter(|l| l.starts_with(' ') || l.starts_with('?')).map(|l| l[3..].to_string()).collect();
    let paths = strings(&t["paths"]);
    if let Some(outside) = changed.iter().find(|f| guard::kept_from_runners(&f.to_lowercase()) || !paths.iter().any(|p| guard::glob(&p.to_lowercase(), &f.to_lowercase()))) {
        let _ = git(&root, &["reset", "-q"]);
        return Err(format!("the change touches {outside}, which is outside the ticket's paths"));
    }
    // The landing is recorded as starting before it happens, so that one cut short can be told from one that
    // never began.
    gate.ledger.add(senders::LANDING, kinds::LANDING_STARTED, json!({ "ticket": ticket, "builder": builder, "checker": checker, "reviewer": reviewer, "files": changed })).map_err(|e| format!("the landing could not be recorded, so it was not begun: {e}"))?;
    if !staged.is_empty() {
        git(&root, &["commit", "-q", "-m", &format!("{ticket}: {}", t["delivers"].as_str().unwrap_or(""))])?;
    }
    let home = integration(&project)?;
    // The branch is the worktree's own. After a fix round it is named for the first builder, not the resumed one.
    let branch = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if let Err(e) = git(&home, &["merge", "--no-ff", "-q", "-m", &format!("Land {ticket}"), branch.trim()]) {
        let _ = git(&home, &["merge", "--abort"]);
        let _ = gate.ledger.add(senders::LANDING, kinds::LANDING_FINISHED, json!({ "ticket": ticket, "landed": false, "why": "it does not fit with what has already landed" }));
        return Err(format!("the work is committed on its own branch and does not fit with what has already landed: {e}"));
    }
    let commit = git(&home, &["rev-parse", "HEAD"])?;
    let _ = gate.ledger.add(senders::LANDING, kinds::LANDING_FINISHED, json!({ "ticket": ticket, "landed": true, "commit": commit, "files": changed }));
    // The Tracker closes the ticket, which is what lets the tickets it blocked become ready.
    if let Err(e) = gate.tickets.close(ticket, &format!("landed at {commit}")) {
        gate.event(senders::LANDING, "a ticket landed and the Tracker could not close it", json!({ "ticket": ticket, "why": e }));
    }
    gate.event(senders::LANDING, "a ticket has landed on the integration branch", json!({ "ticket": ticket, "commit": commit }));
    // What landed is tied to the parts of the map the ticket concerned, where the project keeps its map that way.
    let tied = crate::bindings::after_landing(gate, ticket, &t, &changed, &home);
    Ok(json!({
        "landed": true, "ticket": ticket, "commit": commit, "files": changed, "tied_to_the_map": tied,
        "left_out": left_out, "left_out_note": if left_out.is_empty() { "" } else { "These were in the worktree and were not written by a builder through the Gate, so they did not land. They are most likely what a command left behind." },
        "where": "the integration branch. It is not in the project's own branch until the user approves the final merge",
    }))
}

/// Landing as a slot of an agent pattern: the slot names which of the step's slots made the work, checked it and
/// reviewed it. The outcome is `landed` or `refused`, and a refusal says why.
pub fn as_action(shared: &Shared, step: &Value, slot: &Value) -> (String, Value) {
    let of = |k: &str| step["sessions"][slot[k].as_str().unwrap_or("")].as_str().unwrap_or("").to_string();
    match land(shared, step["ticket"].as_str().unwrap_or(""), &of("maker"), &of("checker"), &of("reviewer")) {
        Ok(v) => ("landed".into(), v),
        Err(why) => ("refused".into(), json!({ "why": why })),
    }
}

/// What stands on the integration branch and is not yet in the project's own branch: what the user is shown.
pub fn standing(gate: &Gate) -> Result<Value, String> {
    let project = &gate.project;
    if !crate::git::has(project, INTEGRATION) {
        return Ok(json!({ "anything_landed": false }));
    }
    let commit = git(project, &["rev-parse", INTEGRATION])?;
    let files: Vec<String> = git(project, &["diff", "--name-only", "HEAD", INTEGRATION])?.lines().map(String::from).filter(|l| !l.is_empty()).collect();
    // From the index views of the landings: no byte of the record is read.
    let landed: Vec<Value> = gate.ledger.select_views(&Query::all().kind(kinds::LANDING_FINISHED)).iter().filter(|e| e["body"]["landed"] == true).map(|e| json!({ "ticket": e["body"]["ticket"], "commit": e["body"]["commit"] })).collect();
    Ok(json!({ "anything_landed": true, "commit": commit, "not_yet_in_the_project": !files.is_empty(), "files_that_differ": files, "tickets_landed": landed }))
}

// carries out: landing:final-merge-as-shown
/// The final merge. Only on the user's word, and only for the commit they were shown.
pub fn final_merge(shared: &Shared, shown: &str) -> Result<Value, String> {
    let mut gate = crate::gate::lock(&shared);
    let project = gate.project.clone();
    let now = git(&project, &["rev-parse", INTEGRATION]).map_err(|_| "nothing has landed, so there is nothing to merge".to_string())?;
    if shown.len() < 7 || !now.starts_with(shown) {
        let why = format!("the approval is for {shown}, and the work now stands at {now}. Show the user what stands now and ask again");
        let _ = gate.ledger.add(senders::LANDING, kinds::FINAL_MERGE_REFUSED, json!({ "shown": shown, "stands_at": now }));
        return Err(why);
    }
    gate.ledger.add(senders::LANDING, kinds::FINAL_MERGE_STARTED, json!({ "commit": now })).map_err(|e| format!("the merge could not be recorded, so it was not begun: {e}"))?;
    if let Err(e) = git(&project, &["merge", "--ff-only", "-q", INTEGRATION]) {
        let _ = gate.ledger.add(senders::LANDING, kinds::FINAL_MERGE_FINISHED, json!({ "merged": false, "why": e }));
        return Err(format!("the project's own branch could not take the work as it stands: {e}"));
    }
    let _ = gate.ledger.add(senders::LANDING, kinds::FINAL_MERGE_FINISHED, json!({ "merged": true, "commit": now }));
    Ok(json!({ "merged": true, "commit": now }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::written;

    fn entry(n: u64, session: &str, kind: &str, body: Value) -> Value {
        json!({ "n": n, "when": n, "session": session, "kind": kind, "body": body })
    }

    fn task(n: u64, session: &str, role: &str, root: &str) -> Value {
        let write_set: &[&str] = if role == "builder" { &["src/**"] } else { &[] };
        entry(n, session, "task", json!({ "role": { "name": role }, "root": root, "write_set": write_set }))
    }

    fn end(n: u64, session: &str) -> Value {
        entry(n, session, "end", json!({ "cause": "the report was accepted" }))
    }

    /// A builder, then a checker and a reviewer on its work, all ended.
    fn plain_case() -> Vec<Value> {
        vec![task(1, "b1", "builder", "W"), end(2, "b1"), task(3, "c1", "checker", "W"), task(4, "r1", "ticket-reviewer", "W"), end(5, "c1"), end(6, "r1")]
    }

    #[test]
    fn a_checker_and_a_reviewer_that_followed_the_last_builder_are_enough() {
        assert_eq!(verdict(&plain_case(), "W", "b1", "c1", "r1"), Ok(()));
        // The exact form of a path and its plain form name the same worktree.
        assert_eq!(verdict(&plain_case(), "\\\\?\\W", "b1", "c1", "r1"), Ok(()));
    }

    #[test]
    fn after_a_fix_round_the_first_builder_and_its_checker_do_not_land_the_work() {
        let mut log = plain_case();
        log.extend([task(7, "b2", "builder", "W"), end(8, "b2"), task(9, "r2", "ticket-reviewer", "W"), end(10, "r2")]);
        // The first builder with its old checker: the resumed builder's changes were never checked.
        assert!(verdict(&log, "W", "b1", "c1", "r2").unwrap_err().contains("not the last to have written in that worktree: b2 is"));
        // The resumed builder with the old checker: the checker ran before it.
        assert!(verdict(&log, "W", "b2", "c1", "r2").unwrap_err().contains("c1 was started before b2 had ended"));
        // A new checker makes it whole.
        log.extend([task(11, "c2", "checker", "W"), end(12, "c2")]);
        assert_eq!(verdict(&log, "W", "b2", "c2", "r2"), Ok(()));
    }

    #[test]
    fn nothing_lands_while_anything_still_works_in_the_worktree() {
        let mut log = plain_case();
        log.push(task(7, "c9", "checker", "W"));
        assert!(verdict(&log, "W", "b1", "c1", "r1").unwrap_err().contains("c9 has not ended"));
    }

    #[test]
    fn a_checker_from_another_worktree_is_not_this_works_checker() {
        let mut log = plain_case();
        log.extend([task(7, "cx", "checker", "ELSEWHERE"), end(8, "cx")]);
        assert!(verdict(&log, "W", "b1", "cx", "r1").unwrap_err().contains("did not work in the worktree"));
        assert!(verdict(&log, "W", "b1", "nobody", "r1").is_err());
    }

    // shows: landing:only-what-a-builder-wrote
    #[test]
    fn what_was_written_is_what_builders_there_wrote_and_had_carried_out() {
        let call = |n: u64, s: &str, tool: &str, args: Value| entry(n, s, "call", json!({ "tool": tool, "args": args }));
        let log = vec![
            task(1, "b1", "builder", "W"),
            call(2, "b1", "write", json!({ "path": "src/a.rs" })),
            entry(3, "b1", "result", json!({ "of": 2 })),
            call(4, "b1", "write", json!({ "path": "src/refused.rs" })),
            entry(5, "b1", "refusal", json!({ "of": 4 })),
            call(6, "b1", "edit", json!({ "path": "src/failed.rs" })),
            entry(7, "b1", "result", json!({ "of": 6, "failed": "no match" })),
            call(8, "b1", "move", json!({ "from": "src/a.rs", "to": "src/b.rs" })),
            entry(9, "b1", "result", json!({ "of": 8 })),
            call(10, "b1", "read", json!({ "path": "src/read.rs" })),
            entry(11, "b1", "result", json!({ "of": 10 })),
            task(12, "c1", "checker", "W"),
            call(13, "c1", "write", json!({ "path": "src/checker.rs" })),
            entry(14, "c1", "result", json!({ "of": 13 })),
            task(15, "bx", "builder", "ELSEWHERE"),
            call(16, "bx", "write", json!({ "path": "src/elsewhere.rs" })),
            entry(17, "bx", "result", json!({ "of": 16 })),
        ];
        assert_eq!(written(&log, "W"), vec!["src/a.rs", "src/b.rs"]);
    }

    // shows: landing:raw-results-decide
    #[test]
    fn a_check_counts_by_its_own_result() {
        let run = |n: u64, p: &str| entry(n, "c1", "call", json!({ "tool": "run", "args": { "program": p, "args": ["test"] } }));
        let log = vec![run(1, "cargo"), run(2, "python"), entry(3, "c1", "result", json!({ "exit_code": 0, "of": 2 })), entry(4, "c1", "result", json!({ "exit_code": 101, "of": 1 }))];
        let ran = runs(&log, "c1");
        assert_eq!(ran[0], ("cargo".to_string(), vec!["test".to_string()], Some(101)));
        assert_eq!(ran[1].2, Some(0));
    }

    // shows: landing:report-does-not-count, return:account-not-result
    #[test]
    fn what_a_checker_says_of_a_check_does_not_change_what_the_check_showed() {
        let log = vec![
            entry(1, "c1", "call", json!({ "tool": "run", "args": { "program": "cargo", "args": ["test"] } })),
            entry(2, "c1", "result", json!({ "exit_code": 101, "of": 1 })),
            // The checker reports that all is well. That is its account, and no part of what the check showed.
            entry(3, "c1", "report", json!({ "outcome": "ran", "checks": [{ "program": "cargo", "exit_code": 0, "passed": true }] })),
        ];
        assert_eq!(runs(&log, "c1"), vec![("cargo".to_string(), vec!["test".to_string()], Some(101))]);
    }

    // ---- Landing itself, on a real repository, with tickets kept in memory.

    use crate::gate::Session;
    use crate::guard::Limits;
    use crate::ledger::Ledger;
    use crate::names::states;
    use crate::tracker::{InMemory, Tickets};
    use std::path::PathBuf;
    use std::sync::{Arc, Condvar, Mutex};

    const CHECK: &str = "C:/checks/run.exe";

    /// A project with one commit, a ticket being built, and a builder's worktree in which `wrote` has been
    /// written through the Gate, checked by a checker whose check came back with `exit`, and read by a reviewer
    /// who found `missing`.
    struct Case {
        shared: Shared,
        store: Arc<InMemory>,
        project: PathBuf,
        worktree: PathBuf,
        ticket: String,
    }

    fn case(name: &str, wrote: &[&str], exit: Option<i64>, missing: &[&str]) -> Case {
        let project = std::env::temp_dir().join(format!("cope-land-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&project);
        std::fs::create_dir_all(project.join("src")).unwrap();
        std::fs::write(project.join("src").join("was.txt"), "there before\n").unwrap();
        std::fs::write(project.join(".gitignore"), ".cope/\n").unwrap();
        git(&project, &["init", "-q"]).unwrap();
        git(&project, &["add", "-A"]).unwrap();
        git(&project, &["commit", "-q", "-m", "start"]).unwrap();
        let worktree = project.join(".cope").join("worktrees").join("b1");
        git(&project, &["worktree", "add", "-q", &worktree.to_string_lossy(), "-b", "cope/b1"]).unwrap();

        let mut gate = Gate::new(Ledger::open(&project.join(".cope").join("gate")).unwrap(), project.clone(), json!({}));
        let store = Arc::new(InMemory::default());
        gate.tickets = store.clone();
        let ticket = store.create("T", "what T delivers", &json!({ "checks": [{ "program": CHECK, "args": ["all"] }], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
        store.approve(&[ticket.clone()]).unwrap();
        store.claim(&ticket).unwrap();

        let root = worktree.to_string_lossy().to_string();
        let writes = |role: &str| -> Vec<String> { if role == "builder" { vec!["src/**".to_string()] } else { Vec::new() } };
        let limits = |role: &str| Limits { root: worktree.clone(), read: vec![], write: writes(role), grants: vec![], read_only: vec![], never_read: vec![] };
        let task = |role: &str| json!({ "role": { "name": role }, "root": root, "ticket": ticket, "write_set": writes(role) });
        let done = |gate: &mut Gate, id: &str| gate.ledger.add(id, kinds::END, json!({ "cause": "the report was accepted" })).unwrap();

        gate.ledger.add("b1", kinds::TASK, task("builder")).unwrap();
        for path in wrote {
            let at = worktree.join(path);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(&at, "written by the builder\n").unwrap();
            let n = gate.ledger.add("b1", kinds::CALL, json!({ "tool": "write", "args": { "path": path } })).unwrap();
            gate.ledger.add("b1", kinds::RESULT, json!({ "of": n })).unwrap();
        }
        done(&mut gate, "b1");
        gate.ledger.add("c1", kinds::TASK, task("checker")).unwrap();
        if let Some(code) = exit {
            let n = gate.ledger.add("c1", kinds::CALL, json!({ "tool": "run", "args": { "program": CHECK, "args": ["all"] } })).unwrap();
            gate.ledger.add("c1", kinds::RESULT, json!({ "exit_code": code, "of": n })).unwrap();
        }
        done(&mut gate, "c1");
        gate.ledger.add("r1", kinds::TASK, task("ticket-reviewer")).unwrap();
        done(&mut gate, "r1");

        let ended = |id: &str, role: &str, report: Option<Value>| Session { ticket: Some(ticket.clone()), ended: true, closed: true, report, ..Session::new(id, role, limits(role)) };
        gate.sessions.insert("kb".into(), ended("b1", "builder", None));
        gate.sessions.insert("kc".into(), ended("c1", "checker", None));
        let finding = json!({ "outcome": if missing.is_empty() { "delivered" } else { "not delivered" }, "missing": missing, "summary": "" });
        gate.sessions.insert("kr".into(), ended("r1", "ticket-reviewer", Some(finding)));
        Case { shared: Arc::new((Mutex::new(gate), Condvar::new())), store, project, worktree, ticket }
    }

    impl Case {
        fn land(&self) -> Result<Value, String> {
            land(&self.shared, &self.ticket, "b1", "c1", "r1")
        }
        fn state(&self) -> String {
            self.store.get(&self.ticket).unwrap()["state"].as_str().unwrap().to_string()
        }
        fn landed_files(&self) -> Vec<String> {
            if !crate::git::has(&self.project, INTEGRATION) {
                return Vec::new();
            }
            git(&self.project, &["ls-tree", "-r", "--name-only", INTEGRATION]).unwrap().lines().map(String::from).collect()
        }
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.project);
        }
    }

    // shows: landing:raw-results-decide, landing:slot-and-record, landing:checks-and-review, tracker:closes-what-landed
    #[test]
    fn work_whose_checks_are_met_and_that_a_reviewer_found_whole_lands_and_its_ticket_is_closed() {
        let c = case("lands", &["src/new.txt"], Some(0), &[]);
        // Left behind by a command, not written by the builder through the Gate.
        std::fs::write(c.worktree.join("src").join("cache.tmp"), "left by a test run\n").unwrap();
        let said = c.land().unwrap();
        assert_eq!(said["landed"], true);
        assert_eq!(said["files"], json!(["src/new.txt"]));
        assert_eq!(said["left_out"], json!(["src/cache.tmp"]));
        assert!(c.landed_files().contains(&"src/new.txt".to_string()));
        assert!(!c.landed_files().contains(&"src/cache.tmp".to_string()), "what a command left behind does not land");
        assert_eq!(c.state(), states::LANDED);
        // The project's own branch is untouched until the user approves the final merge.
        assert!(!c.project.join("src").join("new.txt").exists());
        assert!(c.land().unwrap_err().contains("already landed"));
    }

    // shows: landing:raw-results-decide
    #[test]
    fn a_check_that_did_not_come_back_clean_or_was_not_run_lands_nothing() {
        let failed = case("check-failed", &["src/new.txt"], Some(1), &[]);
        assert!(failed.land().unwrap_err().contains("came back with exit code 1"));
        let not_run = case("check-not-run", &["src/new.txt"], None, &[]);
        assert!(not_run.land().unwrap_err().contains("was not run by c1"));
        for c in [&failed, &not_run] {
            assert!(c.landed_files().is_empty());
            assert_eq!(c.state(), states::BUILDING);
        }
    }

    // shows: landing:checks-and-review
    #[test]
    fn passing_checks_are_not_enough_when_a_reviewer_found_something_missing() {
        let c = case("missing", &["src/new.txt"], Some(0), &["the refusal of a second seat"]);
        let said = c.land().unwrap_err();
        assert!(said.contains("the refusal of a second seat"), "{said}");
        assert!(c.landed_files().is_empty());
        assert_eq!(c.state(), states::BUILDING);
    }

    #[test]
    fn a_change_outside_the_tickets_paths_lands_nothing() {
        let c = case("outside", &["src/new.txt", "docs/extra.txt"], Some(0), &[]);
        let said = c.land().unwrap_err();
        assert!(said.contains("docs/extra.txt") && said.contains("outside the ticket's paths"), "{said}");
        assert!(c.landed_files().is_empty());
    }

    #[test]
    fn a_builder_that_wrote_nothing_has_nothing_to_land() {
        let c = case("nothing", &[], Some(0), &[]);
        assert!(c.land().unwrap_err().contains("there is no change to land"));
    }

    #[test]
    fn a_refused_landing_is_in_the_record_with_its_reason() {
        let c = case("recorded", &["src/new.txt"], Some(1), &[]);
        let _ = c.land();
        let entries = crate::gate::lock(&c.shared).ledger.entries();
        let refused: Vec<&Value> = entries.iter().filter(|e| e["kind"] == kinds::LANDING_REFUSED).collect();
        assert_eq!(refused.len(), 1);
        assert!(refused[0]["body"]["why"].as_str().unwrap().contains("exit code 1"));
        assert!(!entries.iter().any(|e| e["kind"] == kinds::LANDING_STARTED));
    }

    // shows: landing:slot-and-record
    #[test]
    fn work_that_landed_while_the_tracker_could_not_be_told_is_closed_by_asking_again() {
        let c = case("untold", &["src/new.txt"], Some(0), &[]);
        *c.store.fail_close.lock().unwrap() = Some("Beads could not be run".into());
        assert_eq!(c.land().unwrap()["landed"], true, "the work is on the integration branch");
        assert_eq!(c.state(), states::BUILDING, "and the ticket was not closed");
        let events = crate::gate::lock(&c.shared).ledger.entries();
        assert!(events.iter().any(|e| e["body"]["why"] == "a ticket landed and the Tracker could not close it"));

        *c.store.fail_close.lock().unwrap() = None;
        let again = c.land().unwrap();
        assert!(again["note"].as_str().unwrap().contains("had already landed"));
        assert_eq!(c.state(), states::LANDED);
        assert_eq!(git(&c.project, &["rev-list", "--count", &format!("main..{INTEGRATION}")]).or_else(|_| git(&c.project, &["rev-list", "--count", &format!("master..{INTEGRATION}")])).unwrap(), "2", "one commit and one merge, not two of each");
    }

    // shows: landing:final-merge-as-shown
    #[test]
    fn the_final_merge_is_made_only_for_the_commit_the_user_was_shown() {
        let c = case("merge", &["src/new.txt"], Some(0), &[]);
        let commit = c.land().unwrap()["commit"].as_str().unwrap().to_string();
        let stale = final_merge(&c.shared, "0123456789abcdef").unwrap_err();
        assert!(stale.contains("the work now stands at"), "{stale}");
        assert!(!c.project.join("src").join("new.txt").exists(), "nothing was merged for an approval of something else");
        assert!(final_merge(&c.shared, "abc").is_err(), "too short to name a commit");

        assert_eq!(final_merge(&c.shared, &commit).unwrap()["merged"], true);
        assert!(c.project.join("src").join("new.txt").exists());
        let entries = crate::gate::lock(&c.shared).ledger.entries();
        assert_eq!(entries.iter().filter(|e| e["kind"] == kinds::FINAL_MERGE_REFUSED).count(), 2);
        assert_eq!(entries.iter().filter(|e| e["kind"] == kinds::FINAL_MERGE_FINISHED && e["body"]["merged"] == true).count(), 1);
    }
}
