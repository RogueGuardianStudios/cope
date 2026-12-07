//! From a node to tickets. A spec-writer's report becomes a spec card once the user has agreed it. A slicer's
//! report becomes proposed tickets once the Gate's checks on it are met. An approved plan's tickets become ready.
//!
//! No agent decides whether a plan is sound: the checks here are code, and a plan that does not meet them is
//! not written at all.

use crate::names::{kinds, senders, states};
use crate::gate::{strings, Gate, Shared};
use crate::mapchange;
use serde_json::{json, Value};
use std::collections::HashMap;

/// The report a session handed in, from this sitting or an earlier one.
pub(crate) fn report(gate: &Gate, session: &str, holding: &str) -> Result<Value, String> {
    let s = gate.session(session)?;
    // What a report is for is read from what it holds, and not from what the role that made it is called.
    if s.report.as_ref().is_some_and(|r| r.get(holding).is_none()) {
        return Err(format!("the report of {session} holds no {holding}, so it is not one this can be made from"));
    }
    if s.marked {
        return Err(format!("the report of {session} was not in the shape asked for, so nothing is built on it"));
    }
    s.report.clone().ok_or_else(|| format!("{session} has handed in no report"))
}

/// Any value as lines of a list: text as it is, a set of fields as "field: value".
fn bullets(v: &Value) -> String {
    let line = |x: &Value| match x {
        Value::String(s) => s.clone(),
        // A behaviour is set out by its id, with its value and its check beneath it.
        Value::Object(o) if o.get("id").is_some() && o.get("behaviour").is_some() => {
            let get = |k: &str| o.get(k).map(|v| v.as_str().map(String::from).unwrap_or_else(|| v.to_string())).unwrap_or_default().replace('\n', " ");
            let mut text = format!("**{}.** {}", get("id"), get("behaviour"));
            for (k, v) in o.iter().filter(|(k, _)| k.as_str() != "id" && k.as_str() != "behaviour") {
                let label = k[..1].to_uppercase() + &k[1..];
                text += &format!("\n  - **{label}:** {}", v.as_str().map(String::from).unwrap_or_else(|| v.to_string()).replace('\n', " "));
            }
            text
        }
        Value::Object(o) => o.iter().map(|(k, v)| format!("**{k}:** {}", v.as_str().map(String::from).unwrap_or_else(|| v.to_string()))).collect::<Vec<_>>().join(". "),
        other => other.to_string(),
    };
    match v {
        Value::Array(a) if !a.is_empty() => a.iter().map(|x| format!("- {}", if x.get("id").is_some() { line(x) } else { line(x).replace('\n', " ") })).collect::<Vec<_>>().join("\n"),
        Value::String(s) if !s.trim().is_empty() => s.clone(),
        _ => "None.".to_string(),
    }
}

/// The user has agreed a spec. It is set out as a card and kept, checked like any other change to the map.
pub fn keep_spec(shared: &Shared, session: &str, card: &str, title: &str, words: &str) -> Result<Value, String> {
    let (spec, user, nodes) = {
        let g = crate::gate::lock(&shared);
        let r = report(&g, session, "spec")?;
        if r["outcome"] == "not ready" {
            return Err(format!("{session} reported that the node is not ready for a spec. Its open decisions are the user's to settle first: {}", r["open_decisions"]));
        }
        let tasks = g.ledger.select_entries(&crate::ledger::Query::all().session(session).kind(kinds::TASK));
        let nodes = tasks.first().map(|e| strings(&e["body"]["pointers"])).unwrap_or_default();
        (r["spec"].clone(), g.settings["user"].as_str().unwrap_or("human:user").to_string(), nodes)
    };
    if !spec.is_object() {
        return Err(format!("the report of {session} holds no spec"));
    }
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    let text = |k: &str| spec[k].as_str().unwrap_or("").trim().to_string();
    let now = crate::clock::iso_now();
    let body = format!(
        "---\ntype: Spec\ntitle: {}\ndescription: {}\nstate: agreed\nstatus: stable\nverified: {{ by: {user}, at: {now} }}\nnodes: [{}]\ngenerated: {{ by: cope-gate/{}, at: {now} }}\n---\n\n# Problem\n\n{}\n\n# Solution\n\n{}\n\n# Behaviours\n\n{}\n\n# Seams\n\n{}\n\n# Out of scope\n\n{}\n\n# Notes\n\n{}\n",
        quoted(title), quoted(&text("problem").chars().take(200).collect::<String>()), nodes.join(", "), env!("CARGO_PKG_VERSION"),
        if text("problem").is_empty() { "None.".into() } else { text("problem") }, if text("solution").is_empty() { "None.".into() } else { text("solution") },
        bullets(&spec["behaviours"]), bullets(&spec["seams"]), bullets(&spec["out_of_scope"]), bullets(&spec["notes"]),
    );
    mapchange::change(shared, card, mapchange::What::SpecText(&body), words)
}

/// The key of a check that names a longer limit for itself, in whole seconds (spec 07, A5). The plan's proposing keeps
/// it with the check, and the grant made from the check carries it.
pub const CHECK_LIMIT: &str = "limit_secs";

/// Where a program is, by its full path: the file the one finder of programs names for it, looking with the
/// machine's settings as they are now (A3, A6). A check is written with its program named that way (spec 8.1). A
/// ticket whose words are changed has its checks found the same way (E2).
pub(crate) fn full_path(settings: &Value, program: &str) -> Option<String> {
    crate::command::find(settings, program).ok().map(|file| file.to_string_lossy().into_owned())
}

// carries out: task:done-is-runnable-checks
/// What stands in the way of a slicer's tickets being a plan, and each ticket's checks with their programs
/// named by full path. This decides; it writes nothing and runs nothing. `find` says where a program is on this
/// machine, or that it is not.
pub fn check(tickets: &[Value], spec: &str, spec_there: bool, find: &dyn Fn(&str) -> Option<String>) -> (Vec<String>, Vec<Vec<Value>>) {
    let mut problems = Vec::new();
    if !spec_there {
        problems.push(format!("there is no spec card at {spec}"));
    }
    if tickets.is_empty() {
        problems.push("the report holds no tickets".to_string());
    }
    let titles: Vec<String> = tickets.iter().map(|t| t["title"].as_str().unwrap_or("").trim().to_string()).collect();
    let mut resolved: Vec<Vec<Value>> = Vec::new();
    for (i, t) in tickets.iter().enumerate() {
        let name = if titles[i].is_empty() { format!("ticket {}", i + 1) } else { format!("\"{}\"", titles[i]) };
        if titles[i].is_empty() {
            problems.push(format!("{name} has no title"));
        }
        if titles.iter().filter(|x| **x == titles[i]).count() > 1 {
            problems.push(format!("{name}: another ticket has the same title"));
        }
        if t["delivers"].as_str().unwrap_or("").trim().is_empty() {
            problems.push(format!("{name} does not say what it delivers"));
        }
        if strings(&t["paths"]).is_empty() {
            problems.push(format!("{name} gives no paths, so its builder could write nothing"));
        }
        let mut checks = Vec::new();
        for c in t["checks"].as_array().cloned().unwrap_or_default() {
            let program = c["program"].as_str().unwrap_or("");
            // A longer limit the check names for itself is kept with it (spec 07, A5), and is whole seconds above none.
            let limit = match c.get(CHECK_LIMIT).filter(|v| !v.is_null()) {
                None => Ok(None),
                Some(v) => v.as_u64().filter(|s| *s > 0).map(Some).ok_or(v),
            };
            if let Err(v) = &limit {
                problems.push(format!("{name}: the check's limit {v} is not a whole number of seconds above 0"));
                continue;
            }
            // And no longer than one day, as the Orc's write of the command limit is held, so no wait can overflow.
            let ceiling = crate::command::LIMIT_CEILING.as_secs();
            if let Ok(Some(secs)) = limit.as_ref().map(|s| s.filter(|s| *s > ceiling)) {
                problems.push(format!("{name}: the check's limit {secs} is more than one day ({ceiling} seconds), the longest a command may run"));
                continue;
            }
            match find(program) {
                Some(p) => {
                    let mut kept = json!({ "program": p, "args": strings(&c["args"]) });
                    if let Ok(Some(secs)) = limit {
                        kept[CHECK_LIMIT] = json!(secs);
                    }
                    checks.push(kept)
                }
                None => problems.push(format!("{name}: the check's program {program:?} is not on this machine")),
            }
        }
        if checks.is_empty() {
            problems.push(format!("{name} has no check that can be run, so nothing would say it is done"));
        }
        resolved.push(checks);
        for b in strings(&t["blocked_by"]) {
            if !titles.contains(&b) {
                problems.push(format!("{name} waits on \"{b}\", which is not a ticket of this plan"));
            }
        }
    }
    // Nothing may wait on itself, however long the way round.
    let waits: HashMap<&str, Vec<String>> = tickets.iter().enumerate().map(|(i, t)| (titles[i].as_str(), strings(&t["blocked_by"]))).collect();
    fn loops(at: &str, waits: &HashMap<&str, Vec<String>>, seen: &mut Vec<String>) -> bool {
        if seen.iter().any(|s| s == at) {
            return true;
        }
        seen.push(at.to_string());
        let found = waits.get(at).is_some_and(|w| w.iter().any(|n| loops(n, waits, seen)));
        seen.pop();
        found
    }
    for t in &titles {
        if loops(t, &waits, &mut Vec::new()) {
            problems.push(format!("\"{t}\" waits on itself, through the tickets it is blocked by"));
        }
    }
    (problems, resolved)
}

/// A slicer's tickets are checked, and written as proposed only if every check is met.
pub fn propose(shared: &Shared, session: &str, spec_card: &str) -> Result<Value, String> {
    let mut g = crate::gate::lock(&shared);
    let r = report(&g, session, "tickets")?;
    if r["outcome"] == "not ready" {
        return Err(format!("{session} reported that the spec is not ready to be cut. Its open decisions: {}", r["open_decisions"]));
    }
    let tickets = r["tickets"].as_array().cloned().unwrap_or_default();
    let spec = crate::cards::name(spec_card);
    let bundle = crate::cards::bundle(&g)?;
    // A slicer's report becomes a plan once. Put to the checks again it would write every ticket a second time.
    if g.ledger.select_views(&crate::ledger::Query::all().kind(kinds::PLAN_PROPOSED)).iter().any(|e| e["body"]["from"] == session) {
        return Err(format!("the tickets {session} cut are already written, as a plan. Proposing them again would write each one twice"));
    }
    let settings = g.settings.clone();
    let (problems, resolved) = check(&tickets, &spec, crate::cards::read(&bundle, &spec).is_ok(), &|program: &str| full_path(&settings, program));
    let titles: Vec<String> = tickets.iter().map(|t| t["title"].as_str().unwrap_or("").trim().to_string()).collect();
    let waits: HashMap<&str, Vec<String>> = tickets.iter().enumerate().map(|(i, t)| (titles[i].as_str(), strings(&t["blocked_by"]))).collect();
    let n = g.ledger.add(senders::TRACKER, kinds::PLAN_PUT_TO_THE_CHECKS, json!({ "from": session, "spec": spec, "tickets": titles, "problems": problems })).map_err(|e| e.to_string())?;
    if !problems.is_empty() {
        return Ok(json!({ "proposed": false, "why": "the plan's checks were not met, so no ticket was written", "checks_not_met": problems }));
    }
    let store = g.tickets.clone();
    let mut names: HashMap<String, String> = HashMap::new();
    for (i, t) in tickets.iter().enumerate() {
        let mut pointers = vec![spec.clone()];
        pointers.extend(strings(&t["nodes"]).into_iter().filter(|p| p.ends_with(".md")));
        let cope = json!({ "checks": resolved[i], "paths": strings(&t["paths"]), "pointers": pointers, "spec": spec, "plan": n, "blocked_by": [] });
        let name = store.create(&titles[i], t["delivers"].as_str().unwrap_or(""), &cope)?;
        names.insert(titles[i].clone(), name);
    }
    // The blocking edges are written once every ticket has its name.
    for (i, t) in tickets.iter().enumerate() {
        let on: Vec<String> = strings(&t["blocked_by"]).iter().filter_map(|b| names.get(b).cloned()).collect();
        if on.is_empty() {
            continue;
        }
        let me = &names[&titles[i]];
        for b in &on {
            store.blocks(me, b)?;
        }
        let mut pointers = vec![spec.clone()];
        pointers.extend(strings(&t["nodes"]).into_iter().filter(|p| p.ends_with(".md")));
        store.set(me, &json!({ "checks": resolved[i], "paths": strings(&t["paths"]), "pointers": pointers, "spec": spec, "plan": n, "blocked_by": on }))?;
    }
    let written: Vec<Value> = titles.iter().map(|t| json!({ "ticket": names[t], "title": t, "waits_on": waits[t.as_str()].iter().filter_map(|b| names.get(b)).collect::<Vec<_>>() })).collect();
    let _ = g.ledger.add(senders::TRACKER, kinds::PLAN_PROPOSED, json!({ "plan": n, "from": session, "spec": spec, "tickets": written }));
    Ok(json!({ "proposed": true, "plan": n, "tickets": written, "checks_met": ["every ticket has a title, what it delivers, paths and a check that can be run on this machine", "every ticket it waits on is in the plan", "nothing waits on itself"], "note": "The tickets are proposed. None can be built until the plan is approved." }))
}

/// A plan is approved: its tickets are no longer only proposed, and those nothing blocks are ready.
pub fn approve(shared: &Shared, plan: u64) -> Result<Value, String> {
    let mut g = crate::gate::lock(&shared);
    // Only a plan that was written whole can be approved. One cut short part way has tickets and no such entry,
    // and its tickets would not all know what they wait on.
    if !g.ledger.select_views(&crate::ledger::Query::all().kind(kinds::PLAN_PROPOSED)).iter().any(|e| e["body"]["plan"].as_u64() == Some(plan)) {
        return Err(format!("no plan {plan} was proposed whole, so there is nothing to approve"));
    }
    let store = g.tickets.clone();
    let of_plan = |state: &str| -> Result<Vec<String>, String> {
        Ok(store.list()?.iter().filter(|t| t["plan"].as_u64() == Some(plan) && t["state"] == state).filter_map(|t| t["name"].as_str().map(String::from)).collect())
    };
    let mine = of_plan(states::PROPOSED)?;
    if mine.is_empty() {
        return Err(format!("no proposed tickets belong to plan {plan}"));
    }
    store.approve(&mine)?;
    let _ = g.ledger.add(senders::TRACKER, kinds::PLAN_APPROVED, json!({ "plan": plan, "tickets": mine }));
    Ok(json!({ "approved": true, "plan": plan, "tickets": mine, "ready_now": of_plan(states::READY)? }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::Session;
    use crate::guard::Limits;
    use crate::ledger::Ledger;
    use crate::tracker::{InMemory, Tickets};
    use std::sync::{Arc, Condvar, Mutex};

    fn ticket(title: &str, waits_on: &[&str]) -> Value {
        json!({ "title": title, "delivers": format!("what {title} delivers"), "paths": ["src/**"], "checks": [{ "program": "cargo", "args": ["test"] }], "blocked_by": waits_on, "nodes": ["/gate.md"] })
    }

    fn found(program: &str) -> Option<String> {
        (program == "cargo").then(|| "C:/bin/cargo.exe".to_string())
    }

    fn problems(tickets: &[Value]) -> Vec<String> {
        check(tickets, "/spec.md", true, &found).0
    }

    // shows: task:done-is-runnable-checks
    #[test]
    fn a_sound_plan_has_no_problems_and_its_checks_name_their_programs_in_full() {
        let (problems, resolved) = check(&[ticket("A", &[]), ticket("B", &["A"])], "/spec.md", true, &found);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(resolved[0][0], json!({ "program": "C:/bin/cargo.exe", "args": ["test"] }));
    }

    #[test]
    fn each_thing_a_ticket_must_have_is_missed_by_name() {
        let without = |key: &str| { let mut t = ticket("A", &[]); t.as_object_mut().unwrap().remove(key); t };
        assert!(problems(&[without("title")]).iter().any(|p| p.contains("has no title")));
        assert!(problems(&[without("delivers")]).iter().any(|p| p.contains("does not say what it delivers")));
        assert!(problems(&[without("paths")]).iter().any(|p| p.contains("gives no paths")));
        assert!(problems(&[without("checks")]).iter().any(|p| p.contains("has no check that can be run")));
        assert!(problems(&[]).iter().any(|p| p.contains("holds no tickets")));
        assert!(check(&[ticket("A", &[])], "/spec.md", false, &found).0.iter().any(|p| p.contains("no spec card")));
    }

    // shows: task:done-is-runnable-checks
    #[test]
    fn a_check_whose_program_is_not_on_this_machine_is_no_check() {
        let mut t = ticket("A", &[]);
        t["checks"] = json!([{ "program": "nosuchprogram", "args": [] }]);
        let found = problems(&[t]);
        assert!(found.iter().any(|p| p.contains("is not on this machine")), "{found:?}");
        assert!(found.iter().any(|p| p.contains("has no check that can be run")), "{found:?}");
    }

    // shows: task:done-is-runnable-checks
    #[test]
    fn a_check_that_names_a_longer_limit_keeps_it_and_one_that_names_none_has_none() {
        let mut t = ticket("A", &[]);
        t["checks"] = json!([{ "program": "cargo", "args": ["test"], "limit_secs": 1800 }, { "program": "cargo", "args": ["build"] }]);
        let (problems, resolved) = check(&[t], "/spec.md", true, &found);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(resolved[0][0], json!({ "program": "C:/bin/cargo.exe", "args": ["test"], "limit_secs": 1800 }));
        assert_eq!(resolved[0][1], json!({ "program": "C:/bin/cargo.exe", "args": ["build"] }));
    }

    #[test]
    fn a_checks_limit_that_is_not_a_whole_number_of_seconds_above_nothing_is_refused() {
        for bad in [json!(0), json!(-5), json!(1.5), json!("ten minutes")] {
            let mut t = ticket("A", &[]);
            t["checks"] = json!([{ "program": "cargo", "args": ["test"], "limit_secs": bad }]);
            let found = problems(&[t]);
            assert!(found.iter().any(|p| p.contains("limit") && p.contains("whole number of seconds")), "{bad}: {found:?}");
        }
    }

    // shows: tracker:proposes-behind-one-approval
    #[test]
    fn the_plans_proposing_keeps_a_checks_longer_limit_with_the_check_on_the_ticket() {
        let mut t = real_ticket("A", &[]);
        t["checks"][0]["limit_secs"] = json!(1800);
        let (shared, store, dir) = gate_with_a_slicers_report("limit", json!([t]));
        assert_eq!(propose(&shared, "slicer-1", "/spec.md").unwrap()["proposed"], true);
        let written = &store.list().unwrap()[0];
        assert_eq!(written["checks"][0]["limit_secs"], 1800, "{written}");
        assert_eq!(written["checks"][0]["args"], json!(["--list"]));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn two_tickets_of_one_title_and_a_wait_on_a_ticket_not_in_the_plan_are_refused() {
        assert!(problems(&[ticket("A", &[]), ticket("A", &[])]).iter().any(|p| p.contains("the same title")));
        assert!(problems(&[ticket("A", &["Z"])]).iter().any(|p| p.contains("which is not a ticket of this plan")));
    }

    #[test]
    fn nothing_may_wait_on_itself_however_long_the_way_round() {
        assert!(problems(&[ticket("A", &["A"])]).iter().any(|p| p.contains("waits on itself")));
        let round = problems(&[ticket("A", &["C"]), ticket("B", &["A"]), ticket("C", &["B"])]);
        assert_eq!(round.iter().filter(|p| p.contains("waits on itself")).count(), 3, "{round:?}");
        assert!(problems(&[ticket("A", &[]), ticket("B", &["A"]), ticket("C", &["A", "B"])]).is_empty());
    }

    /// A Gate with a map holding one spec, tickets kept in memory, and a slicer that has reported these tickets.
    fn gate_with_a_slicers_report(name: &str, tickets: Value) -> (Shared, Arc<InMemory>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("cope-plan-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("map")).unwrap();
        std::fs::write(dir.join("map").join("spec.md"), "---\ntype: Spec\n---\n\n# Problem\n").unwrap();
        let mut gate = Gate::new(Ledger::open(&dir.join("gate")).unwrap(), dir.clone(), json!({ "cards": "map" }));
        let store = Arc::new(InMemory::default());
        gate.tickets = store.clone();
        let slicer = Session { report: Some(json!({ "outcome": "cut", "tickets": tickets })), closed: true, ..Session::new("slicer-1", "slicer", Limits { root: dir.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }) };
        gate.sessions.insert("k".into(), slicer);
        (Arc::new((Mutex::new(gate), Condvar::new())), store, dir)
    }

    /// A check whose program is surely on this machine: the test program itself, by its full path.
    fn real_ticket(title: &str, waits_on: &[&str]) -> Value {
        let mut t = ticket(title, waits_on);
        t["checks"] = json!([{ "program": std::env::current_exe().unwrap().to_string_lossy(), "args": ["--list"] }]);
        t
    }

    // shows: tracker:proposes-behind-one-approval, tracker:advances-and-claims
    #[test]
    fn a_plan_is_written_as_proposed_then_approved_and_only_what_waits_on_nothing_is_ready() {
        let (shared, store, dir) = gate_with_a_slicers_report("whole", json!([real_ticket("A", &[]), real_ticket("B", &["A"])]));
        let said = propose(&shared, "slicer-1", "/spec.md").unwrap();
        assert_eq!(said["proposed"], true, "{said}");
        let plan = said["plan"].as_u64().unwrap();
        let all = store.list().unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|t| t["state"] == states::PROPOSED && t["plan"].as_u64() == Some(plan)));
        let b = all.iter().find(|t| t["title"] == "B").unwrap();
        let a = all.iter().find(|t| t["title"] == "A").unwrap();
        assert_eq!(b["blocked_by"], json!([a["name"]]), "B waits on A by the name the Tracker gave A");
        assert_eq!(b["pointers"], json!(["/spec.md", "/gate.md"]));

        let approved = approve(&shared, plan).unwrap();
        assert_eq!(approved["ready_now"], json!([a["name"]]));
        assert_eq!(store.get(b["name"].as_str().unwrap()).unwrap()["state"], states::BLOCKED);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_slicers_report_becomes_a_plan_once() {
        let (shared, store, dir) = gate_with_a_slicers_report("once", json!([real_ticket("A", &[])]));
        assert_eq!(propose(&shared, "slicer-1", "/spec.md").unwrap()["proposed"], true);
        let again = propose(&shared, "slicer-1", "/spec.md").unwrap_err();
        assert!(again.contains("already written"), "{again}");
        assert_eq!(store.list().unwrap().len(), 1, "no ticket was written a second time");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_plan_that_does_not_meet_the_checks_writes_no_ticket_and_can_be_put_again() {
        let (shared, store, dir) = gate_with_a_slicers_report("unmet", json!([real_ticket("A", &["nobody"])]));
        let said = propose(&shared, "slicer-1", "/spec.md").unwrap();
        assert_eq!(said["proposed"], false);
        assert!(store.list().unwrap().is_empty());
        assert_eq!(propose(&shared, "slicer-1", "/spec.md").unwrap()["proposed"], false, "refused for its checks, not for having been put before");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_plan_cut_short_part_way_cannot_be_approved() {
        let (shared, store, dir) = gate_with_a_slicers_report("short", json!([real_ticket("A", &[])]));
        // Tickets that carry a plan's number, with no entry saying that plan was proposed whole.
        store.create("left behind", "from a plan cut short", &json!({ "plan": 41, "checks": [], "paths": [] })).unwrap();
        let said = approve(&shared, 41).unwrap_err();
        assert!(said.contains("was proposed whole"), "{said}");
        assert_eq!(store.list().unwrap()[0]["state"], states::PROPOSED);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tracker_that_cannot_be_asked_stops_an_approval_and_says_why() {
        let (shared, store, dir) = gate_with_a_slicers_report("down", json!([real_ticket("A", &[])]));
        let plan = propose(&shared, "slicer-1", "/spec.md").unwrap()["plan"].as_u64().unwrap();
        *store.fail.lock().unwrap() = Some("Beads could not be run".into());
        assert!(approve(&shared, plan).unwrap_err().contains("could not be run"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
