//! Noting what has run past its usual time (spec 01, 8.7 and 8.12). Nothing is ever ended by it.

use crate::gate::Gate;
use crate::ledger::Query;
use crate::names::kinds;
use serde_json::json;

/// 8.7 and 12.11: for each session with a running command, note once, in the log and as an event for the Orc,
/// that it has run past the factor times its usual time. Nothing is stopped or ended by it.
pub fn overdue(gate: &mut Gate, now_secs: u64) {
    let running: Vec<(String, u64, String, Vec<String>)> = gate.sessions.values()
        .filter(|s| !s.overrun_noted)
        .filter_map(|s| match (s.running_since, &s.running_what) {
            (Some(since), Some((p, a))) if s.running.is_some() => Some((s.id.clone(), since, p.clone(), a.clone())),
            _ => None,
        })
        .collect();
    // 8.12: sessions not yet ended, not yet noted.
    let open: Vec<(String, String)> = gate.sessions.values().filter(|s| !s.ended && !s.overrun_session_noted).map(|s| (s.id.clone(), s.role.clone())).collect();
    if running.is_empty() && open.is_empty() {
        return;
    }
    // Index views of the tasks, the ends, and the run calls with their results: no byte of any part is read.
    let entries = gate.ledger.select_views(&Query::all().kinds(&[kinds::TASK, kinds::END, kinds::CALL, kinds::RESULT]));
    for (id, role) in open {
        let Some(began) = entries.iter().find(|e| e["kind"] == kinds::TASK && e["session"] == id.as_str()).and_then(|e| e["when"].as_u64()) else { continue };
        let elapsed = now_secs.saturating_sub(began) as f64;
        let usual = crate::usual::task(&entries, &role, &gate.settings);
        let what = format!("{id} ({role})");
        let Some(mut over) = crate::usual::over(&what, elapsed, usual, &gate.settings) else { continue };
        over["session"] = json!(id);
        over["role"] = json!(role);
        let _ = gate.ledger.add(&id, kinds::OVER_WHAT_IS_USUAL, over.clone());
        gate.event(&id, &format!("{what} has been running for {elapsed} seconds; what is usual is {} seconds", usual.unwrap_or(0.0)), over);
        if let Some(s) = gate.session_mut(&id) {
            s.overrun_session_noted = true;
        }
    }
    for (id, since, program, args) in running {
        let elapsed = now_secs.saturating_sub(since) as f64;
        let usual = crate::usual::command(&entries, &program, &args, &gate.settings);
        let what = std::iter::once(program.clone()).chain(args.iter().cloned()).collect::<Vec<_>>().join(" ");
        let Some(mut over) = crate::usual::over(&what, elapsed, usual, &gate.settings) else { continue };
        over["program"] = json!(program);
        over["args"] = json!(args);
        let _ = gate.ledger.add(&id, kinds::OVER_WHAT_IS_USUAL, over.clone());
        gate.event(&id, &format!("{what} has been running for {elapsed} seconds; what is usual is {} seconds", usual.unwrap_or(0.0)), over);
        if let Some(s) = gate.session_mut(&id) {
            s.overrun_noted = true;
        }
    }
}

/// Keep watch from now on: once a second, note what has run past its usual time.
pub fn watch(shared: &crate::gate::Shared) {
    let watched = shared.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        overdue(&mut crate::gate::lock(&watched), crate::clock::now_secs());
    });
}

#[cfg(test)]
mod overrun_tests {
    use super::*;
    use crate::gate::{Session, Shared};
    use crate::guard::Limits;
    use crate::ledger::Ledger;
    use crate::runner::call;
    use std::collections::HashMap;
    use serde_json::Value;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::{Arc, Condvar, Mutex};

    /// Lines put on the record at times of their own, which the Ledger's `add` cannot take (it writes the time of the
    /// moment). The Ledger is then opened again, as the Gate opens it, and takes them into its index.
    fn put(dir: &std::path::Path, lines: &[(u64, &str, &str, Value)]) -> Ledger {
        let first = Ledger::open(dir).unwrap().select_count(&Query::all());
        let path = dir.join("ledger.jsonl");
        let mut chain = fs::read_to_string(&path).unwrap_or_default().lines().last().map(|l| serde_json::from_str::<Value>(l).unwrap()["chain"].as_str().unwrap().to_string()).unwrap_or_default();
        let mut f = fs::OpenOptions::new().append(true).open(&path).unwrap();
        for (i, (when, session, kind, body)) in lines.iter().enumerate() {
            let e = json!({ "n": first + i as u64 + 1, "when": when, "session": session, "kind": kind, "body": body });
            use sha2::{Digest, Sha256};
            let mut h = Sha256::new();
            h.update(chain.as_bytes());
            h.update(e.to_string().as_bytes());
            chain = crate::secret::hex(&h.finalize());
            writeln!(f, "{}", json!({ "e": e, "chain": chain })).unwrap();
        }
        drop(f);
        Ledger::open(dir).unwrap()
    }

    /// A Gate whose log holds `runs` earlier runs of `p a`, each about 10 seconds, and one session running `p a`
    /// since second 1000.
    fn gate_with(runs: u64, name: &str) -> Gate {
        let dir = std::env::temp_dir().join(format!("cope-overrun-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut lines = Vec::new();
        for i in 0..runs {
            let at = i * 100;
            lines.push((at, "old", "call", json!({ "tool": "run", "args": { "program": "p", "args": ["a"] } })));
            lines.push((at + 10, "old", "result", json!({ "exit_code": 0 })));
        }
        let ledger = put(&dir, &lines);
        let s = Session {
            running: Some(1), running_since: Some(1000), running_what: Some(("p".into(), vec!["a".into()])),
            ..Session::new("builder-1", "builder", Limits { root: PathBuf::new(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] })
        };
        let mut sessions = HashMap::new();
        sessions.insert("k".to_string(), s);
        let mut g = Gate::new(ledger, PathBuf::new(), json!({}));
        g.sessions = sessions;
        g
    }

    fn kept(g: &Gate, kind: &str) -> Vec<Value> {
        g.ledger.select_entries(&Query::all().kind(kind))
    }

    #[test]
    fn overrun_command_stores_one_entry_and_one_event_once() {
        let mut g = gate_with(20, "once");
        overdue(&mut g, 1025);
        let over = kept(&g, "over what is usual");
        assert_eq!(over.len(), 1);
        assert_eq!(over[0]["body"]["program"], "p");
        assert_eq!(over[0]["body"]["args"], json!(["a"]));
        assert_eq!(over[0]["body"]["time"], 25.0);
        assert_eq!(over[0]["body"]["usual"], 10.0);
        assert_eq!(kept(&g, "event for the Orc").len(), 1);
        overdue(&mut g, 1060);
        assert_eq!(kept(&g, "over what is usual").len(), 1);
        assert_eq!(kept(&g, "event for the Orc").len(), 1);
    }

    #[test]
    fn overrun_command_stops_and_ends_nothing() {
        let mut g = gate_with(20, "nostop");
        overdue(&mut g, 1025);
        let s = &g.sessions["k"];
        assert!(!s.ended && !s.closed);
        assert_eq!(s.running, Some(1));
        assert!(s.overrun_noted);
    }

    #[test]
    fn overrun_command_within_the_factor_stores_nothing() {
        let mut g = gate_with(20, "within");
        overdue(&mut g, 1020);
        assert!(kept(&g, "over what is usual").is_empty());
    }

    /// `runs` earlier builder sessions of 60 seconds each, and builder-1's own task entry at second 5000.
    fn with_role_runs(g: &mut Gate, runs: u64) {
        let mut lines = Vec::new();
        for i in 0..runs {
            let id = format!("old-{i}");
            lines.push((i * 1000, id.clone(), "task", json!({ "role": { "name": "builder" } })));
            lines.push((i * 1000 + 60, id, "end", json!({})));
        }
        lines.push((5000, "builder-1".to_string(), "task", json!({ "role": { "name": "builder" } })));
        let lines: Vec<(u64, &str, &str, Value)> = lines.iter().map(|(w, s, k, b)| (*w, s.as_str(), *k, b.clone())).collect();
        let dir = g.ledger.dir.clone();
        g.ledger = put(&dir, &lines);
    }

    fn quiet(g: &mut Gate) {
        let s = g.sessions.get_mut("k").unwrap();
        s.running = None;
        s.running_since = None;
        s.running_what = None;
    }

    #[test]
    fn overrun_session_stores_one_event_and_one_entry_and_still_carries_out_calls() {
        let mut g = gate_with(0, "session");
        quiet(&mut g);
        with_role_runs(&mut g, 20);
        let root = fs::canonicalize(&g.ledger.dir).unwrap();
        {
            let s = g.sessions.get_mut("k").unwrap();
            s.tools = vec!["list".into()];
            s.limits = Limits { root, read: vec!["**".into()], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] };
        }
        overdue(&mut g, 5130);
        let over = kept(&g, "over what is usual");
        assert_eq!(over.len(), 1);
        assert_eq!(over[0]["session"], "builder-1");
        assert_eq!(over[0]["body"]["time"], 130.0);
        assert_eq!(over[0]["body"]["usual"], 60.0);
        assert_eq!(over[0]["body"]["role"], "builder");
        let events = kept(&g, "event for the Orc");
        assert_eq!(events.len(), 1);
        let why = events[0]["body"]["why"].as_str().unwrap();
        assert!(why.contains("builder-1") && why.contains("builder") && why.contains("130") && why.contains("60"), "{why}");
        assert!(!g.sessions["k"].ended && !g.sessions["k"].closed);
        let shared: Shared = Arc::new((Mutex::new(g), Condvar::new()));
        let (v, is_error) = call(&shared, "k", "list", &json!({}));
        assert!(!is_error && v.get("entries").is_some(), "{v}");
        let mut g = crate::gate::lock(&shared);
        overdue(&mut g, 5200);
        assert_eq!(kept(&g, "over what is usual").len(), 1);
        assert_eq!(kept(&g, "event for the Orc").len(), 1);
    }

    #[test]
    fn overrun_session_with_19_earlier_runs_stores_nothing() {
        let mut g = gate_with(0, "session19");
        quiet(&mut g);
        with_role_runs(&mut g, 19);
        overdue(&mut g, 5130);
        assert!(kept(&g, "over what is usual").is_empty());
        assert!(kept(&g, "event for the Orc").is_empty());
    }

    #[test]
    fn overrun_session_and_its_command_each_store_their_own_event() {
        let mut g = gate_with(20, "both");
        with_role_runs(&mut g, 20);
        overdue(&mut g, 5130);
        assert_eq!(kept(&g, "over what is usual").len(), 2);
        assert_eq!(kept(&g, "event for the Orc").len(), 2);
        assert!(g.sessions["k"].overrun_noted && g.sessions["k"].overrun_session_noted);
    }

    #[test]
    fn overrun_command_with_19_earlier_runs_stores_nothing() {
        let mut g = gate_with(19, "nineteen");
        overdue(&mut g, 1025);
        assert!(kept(&g, "over what is usual").is_empty());
        assert!(kept(&g, "event for the Orc").is_empty());
    }
}
