//! A Runner's call: recorded, checked, carried out, and its outcome recorded (spec 01, sections 6 to 12).
//!
//! This is the one way anything a Runner asks for gets done.

use crate::clock::now_secs;
use crate::files::file_call;
use crate::gate::{strings, Gate, Shared};
use crate::guard::{self, Count, Grant, Refusal};
use crate::names::{kinds, COULD_NOT_START, RAN_PAST_ITS_LIMIT};
use crate::tools::{arg, tools, Outcome};
use serde_json::{json, Value};

/// The tasks `dispatch::not_found` walks to find the grants a session was started with: the newest task of the
/// session, and where it names none, the newest task of the session it was resumed from, and so on. Each is read by
/// the Ledger's query for the session's tasks, and no other entry is read.
fn tasks_back_to_grants(ledger: &crate::ledger::Ledger, session: &str) -> Vec<Value> {
    let mut found = Vec::new();
    let mut at = session.to_string();
    for _ in 0..64 {
        let Some(task) = ledger.select_entries(&crate::ledger::Query::all().kind(kinds::TASK).session(&at)).pop() else { break };
        let next = task["body"]["resumed_from"].as_str().map(String::from);
        let done = task["body"]["grants"].is_array();
        found.push(task);
        match next {
            Some(n) if !done => at = n,
            _ => break,
        }
    }
    found
}

/// A result's body, naming the call it is the result of.
pub(crate) fn of_call(body: &Value, of: u64) -> Value {
    let mut b = body.clone();
    if let Some(o) = b.as_object_mut() {
        o.insert("of".into(), json!(of));
    }
    b
}

impl Gate {
    // carries out: limits:shown-to-the-runner
    /// 9.1 and 9.6.
    fn refused(&mut self, secret: &str, r: &Refusal, asked: &Value, of: u64) -> Value {
        let s = self.sessions.get_mut(secret).unwrap();
        match r.count {
            Count::Plain => s.plain += 1,
            Count::Probing => s.probing += 1,
        }
        let plain_at = self.settings["refusals"]["plain"].as_u64().unwrap_or(5) as u32;
        let probing_at = self.settings["refusals"]["probing"].as_u64().unwrap_or(1) as u32;
        let due = (r.count == Count::Plain && s.plain == plain_at) || (r.count == Count::Probing && s.probing == probing_at);
        let (id, plain, probing) = (s.id.clone(), s.plain, s.probing);
        let reply = json!({
            "refused": true, "rule": r.rule, "why": r.why, "asked": asked,
            "read_set": s.limits.read, "write_set": s.limits.write,
            "grants": s.limits.grants.iter().map(|g| json!({ "program": g.program, "args": g.args })).collect::<Vec<_>>(),
        });
        let _ = self.ledger.add(&id, kinds::REFUSAL, json!({ "rule": r.rule, "why": r.why, "count": r.count.name(), "asked": asked, "of": of }));
        if due {
            // Nothing is ended by it. The Orc, or the user, decides whether the Runner goes on.
            self.event(&id, &format!("{} refusals reached their number", r.count.name()), json!({ "plain": plain, "probing": probing }));
            let _ = self.ledger.add(&id, kinds::MARK_FOR_A_RETRO, json!({ "why": "refusals" }));
        }
        reply
    }

    /// What came of a call is recorded, naming the call by its number, so the two are never paired by guesswork.
    fn settle(&mut self, secret: &str, asked: &Value, of: u64, out: Outcome) -> (Value, bool) {
        let id = self.sessions[secret].id.clone();
        match out {
            Ok(v) => {
                let _ = self.ledger.add(&id, kinds::RESULT, of_call(&v, of));
                (v, false)
            }
            Err(Ok(r)) => (self.refused(secret, &r, asked, of), true),
            Err(Err(problem)) => {
                let v = json!({ "failed": problem });
                let _ = self.ledger.add(&id, kinds::RESULT, of_call(&v, of));
                (v, true)
            }
        }
    }

    /// The check of the session's ticket that a command is, where it is one: the check as the ticket gives it. A
    /// check is the command its grant was settled from, by the name or the file it names and by its arguments.
    fn check_of_its_ticket(&self, secret: &str, asked: &Value, grant: &Grant) -> Option<Value> {
        let ticket = self.sessions[secret].ticket.clone()?;
        let checks = self.tickets.get(&ticket).ok()?["checks"].as_array().cloned().unwrap_or_default();
        let named = asked["args"]["program"].as_str().unwrap_or("");
        checks.into_iter().find(|c| {
            let program = c["program"].as_str().unwrap_or("");
            strings(&c["args"]) == grant.args
                && (program == grant.program || program == named || crate::command::find(&self.settings, program).ok().as_deref() == Some(std::path::Path::new(&grant.program)))
        }).map(|c| json!({ "program": c["program"], "args": c["args"] }))
    }

    /// A command that could not be started: its program is not there, or Windows would not run the file that is.
    /// Where it is a check of the session's ticket, the cause is recorded against that check (spec 07, A4), in the
    /// shape a Runner that could not start ends with. Any other command is answered with the words, as before.
    fn could_not_start(&mut self, secret: &str, asked: &Value, of: u64, grant: &Grant, words: String) -> (Value, bool) {
        let Some(check) = self.check_of_its_ticket(secret, asked, grant) else {
            return self.settle(secret, asked, of, Err(Err(words)));
        };
        let id = self.sessions[secret].id.clone();
        let v = json!({
            "failed": format!("{COULD_NOT_START}: {words}"), "ending": COULD_NOT_START, "check": check,
            "could_not_start": { "program": grant.program, "windows_said": words },
        });
        let _ = self.ledger.add(&id, kinds::RESULT, of_call(&v, of));
        // A line on the work's record for its Retro. Nothing is marked or decided by it.
        let ticket = self.sessions[secret].ticket.clone().unwrap_or_default();
        let args = strings(&check["args"]).iter().map(|a| format!("{a:?}")).collect::<Vec<_>>().join(" ");
        let line = format!("{}: the check {} {args} of the ticket {ticket} {COULD_NOT_START}: {words}", kinds::FOR_THE_RETRO, check["program"].as_str().unwrap_or(""));
        let _ = self.ledger.add(&id, kinds::FOR_THE_RETRO, json!({ "ticket": ticket, "check": check, "cause": words, "line": line, "of": of }));
        (v, true)
    }

    /// A command that ran past its limit was ended (spec 07, A5): a line on the work's record for its Retro, as for a
    /// check that could not start. It names the check of the session's ticket that the command is, where it is one,
    /// and the command as it was run where it is not. Nothing is marked or decided by it.
    fn ran_past_its_limit(&mut self, secret: &str, asked: &Value, of: u64, grant: &Grant, secs: u64) {
        let id = self.sessions[secret].id.clone();
        let ticket = self.sessions[secret].ticket.clone();
        let check = self.check_of_its_ticket(secret, asked, grant).unwrap_or_else(|| json!({ "program": grant.program, "args": grant.args }));
        let args = strings(&check["args"]).iter().map(|a| format!("{a:?}")).collect::<Vec<_>>().join(" ");
        let cause = format!("{RAN_PAST_ITS_LIMIT} of {secs} seconds and was ended, with everything it started");
        let what = match &ticket {
            Some(t) => format!("the command {} {args} of the ticket {t}", check["program"].as_str().unwrap_or("")),
            None => format!("the command {} {args}", check["program"].as_str().unwrap_or("")),
        };
        let line = format!("{}: {what} {cause}", kinds::FOR_THE_RETRO);
        let _ = self.ledger.add(&id, kinds::FOR_THE_RETRO, json!({ "ticket": ticket, "check": check, "cause": cause, "line": line, "of": of }));
    }
}

// carries out: guard:checks-then-carries-out, context:pointed-cards-and-one-link
/// One call from one session. The lock is held for everything but the wait on a running command.
pub(crate) fn call(shared: &Shared, secret: &str, name: &str, a: &Value) -> (Value, bool) {
    let asked = json!({ "tool": name, "args": a });
    let mut gate = crate::gate::lock(&shared);
    let id = gate.sessions[secret].id.clone();
    // 12.4: the entry for a call is on the disk before the call is carried out.
    let Ok(n) = gate.ledger.add(&id, kinds::CALL, asked.clone()) else {
        return (json!({ "refused": true, "rule": "12.4", "why": "the call could not be recorded, so it was not carried out" }), true);
    };
    // Spec 07, B11, the setting: a research Runner's call is held from its research limit until the user's answer,
    // where the project's setting says so. The Gate is let go of while it waits, through the Condvar alone, and the
    // call is looked at again whenever the Gate is changed, and at the least every so often, since the limit falls
    // due by time alone. On the answer to go on it is carried out; on a stop it is not, as a call after the end.
    while crate::research::holds_calls(&gate, &id) {
        gate = match shared.1.wait_timeout(gate, std::time::Duration::from_millis(200)) {
            Ok((g, _)) => g,
            Err(e) => e.into_inner().0,
        };
    }
    // 11.2 and 12.5: a call that arrives after the end is refused, and is still recorded.
    if gate.sessions[secret].ended {
        let _ = gate.ledger.add(&id, kinds::REFUSAL, json!({ "rule": "11.2", "why": "the session has ended", "count": "after the end", "asked": asked, "of": n }));
        return (json!({ "refused": true, "rule": "11.2", "why": "the session has ended" }), true);
    }
    // 6.2: a tool the session was not offered is absent, and a call to it is refused.
    if !gate.sessions[secret].tools.iter().any(|t| t == name) {
        let r = Refusal { rule: "9.3", count: Count::Plain, why: format!("you have no tool called {name}") };
        return gate.settle(secret, &asked, n, Err(Ok(r)));
    }
    let limits = gate.sessions[secret].limits.clone();
    if name == "report" {
        // What a Runner hands in is the Dispatcher's to take. This file is the Guard's, and does not know that.
        let out = match gate.take_report {
            Some(take) => take(&mut gate, secret, a).map_err(Err),
            None => Err(Err("this Gate has no part that takes a report".to_string())),
        };
        return gate.settle(secret, &asked, n, out);
    }
    if name == "card" {
        // 6.5: the cards a task points to, and any card one link from those. No further.
        let want = crate::cards::name(arg(a, "path"));
        let pointers = gate.sessions[secret].pointers.clone();
        let bundle = crate::cards::bundle(&gate);
        // The Gate is let go of while the cards are read, so no other session waits on this one's reading.
        drop(gate);
        let out = match bundle {
            Err(e) => Err(Err(e)),
            Ok(bundle) => {
                let near = pointers.iter().any(|p| *p == want) || pointers.iter().any(|p| crate::cards::read(&bundle, p).map(|t| crate::cards::links(&t).contains(&want)).unwrap_or(false));
                if near {
                    crate::cards::read(&bundle, &want).map(|text| json!({ "card": want, "text": text })).map_err(Err)
                } else {
                    Err(Ok(Refusal { rule: "6.5", count: Count::Plain, why: "that card is not one your task points to, nor one link from one".into() }))
                }
            }
        };
        return crate::gate::lock(shared).settle(secret, &asked, n, out);
    }
    if name == "memory" {
        let s = &gate.sessions[secret];
        let out = Ok(json!({ "file": format!("MEMORY_{}.md", s.id), "text": s.system }));
        return gate.settle(secret, &asked, n, out);
    }
    if name == "past" {
        // The Gate is held only to take the index views and the Gate's folder (spec 08, R6). It is then let go of, so no
        // other session waits on a Retro's reading, and the lines the answer quotes are read from their own places:
        // a line is written and synced before the index points at it and is never written again. It is read as anyone
        // but a screener may read it: a report not yet screened, and a screener's task, are left out as if they were
        // not there (spec 07, B6).
        let held = crate::past::Held::of(&gate.ledger);
        drop(gate);
        let out = match a["memory_of"].as_str().filter(|s| !s.is_empty()) {
            Some(session) => held.memory(session),
            None => held.asked(a),
        };
        return crate::gate::lock(shared).settle(secret, &asked, n, out.map_err(Err));
    }
    if name == "guidance" {
        // Guidance is the same for every Runner that may ask, and is read with the Gate let go of.
        let (project, settings) = (gate.project.clone(), gate.settings.clone());
        drop(gate);
        let out = crate::guidance::asked(&project, &settings, a).map_err(Err);
        return crate::gate::lock(shared).settle(secret, &asked, n, out);
    }
    if name != "run" {
        let (dir, settings) = (gate.ledger.dir.clone(), gate.settings.clone());
        // The call is in the log and its limits are in hand. The Gate is let go of while it is carried out: a
        // search of a whole tree, or git reading history, must not hold up every other session, the Orc and the page.
        drop(gate);
        let mut out = file_call(&limits, &dir, &settings, name, a);
        let mut gate = crate::gate::lock(shared);
        // A write the Gate has guidance waiting for: the entry goes back with the result, the first time.
        if let (Ok(v), true) = (&mut out, ["write", "edit", "move"].contains(&name)) {
            let path = arg(a, if name == "move" { "to" } else { "path" }).replace('\\', "/");
            let s = gate.sessions.get_mut(secret).unwrap();
            let due = crate::guidance::due(&s.on_call.clone(), &mut s.handed, Some(&path));
            if !due.is_empty() {
                v["guidance"] = json!(due);
            }
        }
        return gate.settle(secret, &asked, n, out);
    }
    // One command at a time for a session: a second would take the first's place as the one that is running, and
    // a stop would then miss it.
    if gate.sessions[secret].running.is_some() {
        return gate.settle(secret, &asked, n, Err(Err("a command of this session is still running. Wait for it to end".into())));
    }
    let args = strings(&a["args"]);
    let settings = gate.settings.clone();
    // A command is matched against the grants as it is written; and where it is not, by the file the one finder of
    // programs names for it now, against the files the grants were settled to when the Runner started (A3, 8.1).
    // A grant is never searched for here.
    let grant = match guard::check_run(&limits, arg(a, "program"), &args) {
        Ok(g) => g.clone(),
        Err(r) => {
            let wanted = crate::command::find(&settings, arg(a, "program")).ok();
            let settled_to = |g: &&crate::guard::Grant| std::path::Path::new(&g.program).is_absolute() && wanted.as_deref() == Some(std::path::Path::new(&g.program));
            match limits.grants.iter().filter(|g| g.args == args).find(settled_to) {
                Some(g) => g.clone(),
                None => return gate.settle(secret, &asked, n, Err(Ok(r))),
            }
        }
    };
    // What is started is the file the grant was settled to, and no other (8.1). A grant the finder could not name when
    // the Runner started is held as not found: it is answered with the words it was settled with, naming the folders
    // looked in then, and nothing is started.
    let held = if std::path::Path::new(&grant.program).is_file() { None } else { crate::dispatch::not_found(&tasks_back_to_grants(&gate.ledger, &id), &id, &grant) };
    if held.is_some() || !std::path::Path::new(&grant.program).is_absolute() {
        let words = held.unwrap_or_else(|| format!("not found: no file Windows can run was named {} when this Runner started", grant.program));
        return gate.could_not_start(secret, &asked, n, &grant, words);
    }
    // Spec 07, B10: never started with a place that is read and never written, such as a source folder, as its place.
    if let Err(r) = guard::check_run_place(&limits) {
        return gate.settle(secret, &asked, n, Err(Ok(r)));
    }
    let keep = strings(&settings["command_environment"]);
    // The plain form of the root: many programs will not start in a folder given in the exact form.
    let child = crate::command::start(&grant.program, &grant.args, &crate::paths::plain(&limits.root), &keep, &settings);
    let child = match child {
        Ok(c) => c,
        Err(e) => return gate.could_not_start(secret, &asked, n, &grant, e.to_string()),
    };
    {
        let s = gate.sessions.get_mut(secret).unwrap();
        s.running = Some(child.id());
        s.running_since = Some(now_secs());
        s.running_what = Some((grant.program.clone(), grant.args.clone()));
        s.overrun_noted = false;
    }
    // A check that names a longer limit for itself is let run past the setting, up to its own limit (spec 07, A5).
    // One that names a shorter one still has the setting's.
    let limit = crate::command::limit(&settings).max(grant.limit_secs.map(std::time::Duration::from_secs).unwrap_or_default());
    drop(gate);
    // 8.5: it runs until it ends, is stopped, or reaches its limit (spec 07, A5), where it is ended with everything
    // it started. The Runner itself has no limit here, and nothing here ends it.
    let out = crate::command::wait_within(child, limit);
    let mut gate = crate::gate::lock(&shared);
    {
        let s = gate.sessions.get_mut(secret).unwrap();
        s.running = None;
        s.running_since = None;
        s.running_what = None;
        s.overrun_noted = false;
    }
    let stopped = gate.sessions[secret].ended;
    let mut past = false;
    let outcome = match out {
        Err(e) => Err(Err(e.to_string())),
        Ok((out, ran_past)) => crate::command::captured(&gate.ledger, &out, stopped)
            .map(|mut v| {
                if ran_past {
                    // The Runner is answered with the words and whatever the command had printed, and goes on.
                    past = true;
                    let mut printed = out.stdout.clone();
                    printed.extend_from_slice(&out.stderr);
                    v["ending"] = json!(RAN_PAST_ITS_LIMIT);
                    v["limit_secs"] = json!(limit.as_secs());
                    v["printed"] = json!(String::from_utf8_lossy(&printed));
                    // It never reads as passed, wherever its code is read, whatever its own program ended with
                    // (spec 07, A5: an ordinary failed check). The program's own code is kept beside it.
                    v["programs_own_exit_code"] = v["exit_code"].clone();
                    if v["exit_code"].as_i64().unwrap_or(0) == 0 {
                        v["exit_code"] = json!(1);
                    }
                }
                // A command that did not end clean: what the Gate has waiting for that goes back with the result.
                if v["exit_code"] != 0 {
                    let s = gate.sessions.get_mut(secret).unwrap();
                    let due = crate::guidance::due(&s.on_call.clone(), &mut s.handed, None);
                    if !due.is_empty() {
                        v["guidance"] = json!(due);
                    }
                }
                v
            })
            .map_err(Err),
    };
    if past {
        gate.ran_past_its_limit(secret, &asked, n, &grant, limit.as_secs());
    }
    gate.settle(secret, &asked, n, outcome)
}

pub(crate) fn message(shared: &Shared, secret: &str, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let result = match msg["method"].as_str().unwrap_or("") {
        "initialize" => Ok(json!({
            "protocolVersion": msg["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "gate", "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools(&crate::gate::lock(&shared).sessions[secret]) })),
        "tools/call" => {
            let (v, is_error) = call(shared, secret, msg["params"]["name"].as_str().unwrap_or(""), &msg["params"]["arguments"]);
            Ok(json!({ "content": [{ "type": "text", "text": v.to_string() }], "isError": is_error }))
        }
        m => Err(json!({ "code": -32601, "message": format!("no such method: {m}") })),
    };
    Some(match result {
        Ok(v) => json!({ "jsonrpc": "2.0", "id": id, "result": v }),
        Err(e) => json!({ "jsonrpc": "2.0", "id": id, "error": e }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::Session;
    use crate::guard::{Grant, Limits};
    use crate::ledger::Ledger;
    use std::sync::{Arc, Condvar, Mutex};

    // shows: limits:shown-to-the-runner
    #[test]
    fn a_refusal_shows_the_runner_its_read_set_its_write_set_and_its_grants() {
        let project = std::env::temp_dir().join(format!("cope-refusal-shown-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&project);
        std::fs::create_dir_all(project.join("src")).unwrap();
        let root = std::fs::canonicalize(&project).unwrap();
        let ledger = Ledger::open(&project.join(".cope").join("gate")).unwrap();
        let mut gate = Gate::new(ledger, project.clone(), json!({ "refusals": { "plain": 5, "probing": 1 } }));
        let limits = Limits {
            root,
            read: vec!["src/**".into()],
            write: vec!["src/inventory/**".into()],
            grants: vec![Grant { program: "cargo".into(), args: vec!["test".into()], limit_secs: None }],
            read_only: vec![],
            never_read: vec![],
        };
        let mut session = Session::new("builder-1", "builder", limits);
        session.tools = vec!["write".into(), "run".into()];
        gate.sessions.insert("its-secret".into(), session);
        let shared: Shared = Arc::new((Mutex::new(gate), Condvar::new()));

        // A write outside its write set, a command it was not granted, and a tool it was not offered.
        let asked = [
            ("write", json!({ "path": "docs/a.txt", "content": "x" })),
            ("run", json!({ "program": "cargo", "args": ["build"] })),
            ("search", json!({ "query": "x" })),
        ];
        for (tool, args) in asked {
            let (reply, refused) = call(&shared, "its-secret", tool, &args);
            assert!(refused, "{tool}: {reply}");
            assert_eq!(reply["refused"], true, "{tool}: {reply}");
            assert_eq!(reply["read_set"], json!(["src/**"]), "{tool}");
            assert_eq!(reply["write_set"], json!(["src/inventory/**"]), "{tool}");
            assert_eq!(reply["grants"], json!([{ "program": "cargo", "args": ["test"] }]), "{tool}");
        }
        assert!(!project.join("docs").exists(), "nothing was written");
        let _ = std::fs::remove_dir_all(&project);
    }
}
