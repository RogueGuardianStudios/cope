//! What is usual (spec 8.7, 8.12, 14, 12.11): how long a granted command, or a kind of task, usually takes,
//! worked out from the index views of the log's entries (`Ledger::select_views`), which hold the fields used here
//! (spec 08, R6 and R7); whole entries serve as well. Nothing here reads the clock or the disk.

use crate::names::kinds;
use serde_json::{json, Value};

/// 14: how many earlier runs there must be before there is a usual time.
pub const RUNS: u64 = 20;
/// 14: how far past the usual time counts as over.
pub const FACTOR: f64 = 2.0;

/// The number of earlier runs wanted, from the settings value `usual.runs`.
pub fn runs(settings: &Value) -> u64 {
    settings["usual"]["runs"].as_u64().unwrap_or(RUNS)
}

/// How many times the usual counts as over, from the settings value `usual.factor`.
pub fn factor(settings: &Value) -> f64 {
    settings["usual"]["factor"].as_f64().filter(|f| *f > 0.0).unwrap_or(FACTOR)
}

fn mean(durations: &[u64], wanted: u64) -> Option<f64> {
    if durations.is_empty() || (durations.len() as u64) < wanted {
        return None;
    }
    Some(durations.iter().sum::<u64>() as f64 / durations.len() as f64)
}

fn when(e: &Value) -> u64 {
    e["when"].as_u64().unwrap_or(0)
}

/// 8.7: the usual time, in seconds, of a granted command keyed by program and args exactly. A run is a run
/// call entry and the result entry that follows it in the same session; a refused call has no result and is no run.
pub fn command(entries: &[Value], program: &str, args: &[String], settings: &Value) -> Option<f64> {
    let durations: Vec<u64> = crate::ledger::all_calls(entries).iter()
        .filter(|c| c.tool == "run" && c.result.is_some() && c.args["program"].as_str() == Some(program))
        .filter(|c| c.args["args"].as_array().map(|v| v.iter().map(|x| x.as_str()).eq(args.iter().map(|s| Some(s.as_str())))).unwrap_or(args.is_empty()))
        .filter_map(|c| c.ended.map(|end| end.saturating_sub(c.when)))
        .collect();
    mean(&durations, runs(settings))
}

/// 8.12: the usual time, in seconds, of a kind of task keyed by the role's name: the task entry to the end entry.
pub fn task(entries: &[Value], role: &str, settings: &Value) -> Option<f64> {
    let mut durations = Vec::new();
    let mut open: std::collections::HashMap<&str, u64> = std::collections::HashMap::new();
    for e in entries {
        let session = e["session"].as_str().unwrap_or("");
        match e["kind"].as_str().unwrap_or("") {
            "task" if e["body"]["role"]["name"].as_str() == Some(role) => {
                open.insert(session, when(e));
            }
            kinds::END => {
                if let Some(start) = open.remove(session) {
                    durations.push(when(e).saturating_sub(start));
                }
            }
            _ => {}
        }
    }
    mean(&durations, runs(settings))
}

/// 12.11: what an 'over what is usual' entry holds.
pub fn over(what: &str, elapsed: f64, usual: Option<f64>, settings: &Value) -> Option<Value> {
    let usual = usual?;
    let f = factor(settings);
    if elapsed > usual * f {
        Some(json!({ "what": what, "time": elapsed, "over_by": elapsed - usual * f, "usual": usual, "factor": f }))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_pair(entries: &mut Vec<Value>, session: &str, program: &str, args: &[&str], at: u64, took: u64) {
        let n = entries.len() as u64;
        entries.push(json!({ "n": n + 1, "when": at, "session": session, "kind": "call", "body": { "tool": "run", "args": { "program": program, "args": args } } }));
        entries.push(json!({ "n": n + 2, "when": at + took, "session": session, "kind": "result", "body": { "exit_code": 0 } }));
    }

    fn runs_of(count: u64, program: &str) -> Vec<Value> {
        let mut v = Vec::new();
        for i in 0..count {
            // Durations 10 and 20 alternating.
            run_pair(&mut v, "s", program, &["a"], i * 100, if i % 2 == 0 { 10 } else { 20 });
        }
        v
    }

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn usual_19_earlier_runs_give_none_and_20_give_the_mean() {
        let s = json!({});
        assert_eq!(command(&runs_of(19, "p"), "p", &args(&["a"]), &s), None);
        assert_eq!(command(&runs_of(20, "p"), "p", &args(&["a"]), &s), Some(15.0));
    }

    #[test]
    fn usual_the_number_of_runs_comes_from_the_settings() {
        let s = json!({ "usual": { "runs": 3 } });
        assert_eq!(command(&runs_of(3, "p"), "p", &args(&["a"]), &s), Some(40.0 / 3.0));
    }

    #[test]
    fn usual_two_commands_are_kept_apart() {
        let mut v = runs_of(20, "p");
        for i in 0..20 {
            run_pair(&mut v, "s", "q", &["a"], 10_000 + i * 100, 100);
        }
        run_pair(&mut v, "s", "p", &["b"], 20_000, 500);
        let s = json!({});
        assert_eq!(command(&v, "p", &args(&["a"]), &s), Some(15.0));
        assert_eq!(command(&v, "q", &args(&["a"]), &s), Some(100.0));
        assert_eq!(command(&v, "p", &args(&["b"]), &s), None);
    }

    #[test]
    fn usual_a_refused_call_is_not_a_run() {
        let mut v = runs_of(19, "p");
        v.push(json!({ "when": 9000, "session": "s", "kind": "call", "body": { "tool": "run", "args": { "program": "p", "args": ["a"] } } }));
        v.push(json!({ "when": 9001, "session": "s", "kind": "refusal", "body": {} }));
        v.push(json!({ "when": 9500, "session": "s", "kind": "call", "body": { "tool": "read", "args": { "path": "x" } } }));
        v.push(json!({ "when": 9600, "session": "s", "kind": "result", "body": {} }));
        assert_eq!(command(&v, "p", &args(&["a"]), &json!({})), None);
    }

    #[test]
    fn usual_a_kind_of_task_is_the_mean_of_its_sessions_from_task_to_end() {
        let mut v = Vec::new();
        for i in 0..20u64 {
            let id = format!("builder-{i}");
            v.push(json!({ "when": i * 1000, "session": id, "kind": "task", "body": { "role": { "name": "builder" } } }));
            v.push(json!({ "when": i * 1000 + 60 + i % 2 * 20, "session": id, "kind": "end", "body": {} }));
        }
        v.push(json!({ "when": 0, "session": "checker-1", "kind": "task", "body": { "role": { "name": "checker" } } }));
        v.push(json!({ "when": 5, "session": "checker-1", "kind": "end", "body": {} }));
        let s = json!({});
        assert_eq!(task(&v, "builder", &s), Some(70.0));
        assert_eq!(task(&v, "checker", &s), None);
        assert_eq!(task(&v[..38], "builder", &s), None);
    }

    #[test]
    fn usual_exactly_twice_is_not_over_and_a_second_past_is() {
        let s = json!({});
        assert!(over("cargo", 200.0, Some(100.0), &s).is_none());
        let e = over("cargo", 201.0, Some(100.0), &s).unwrap();
        assert_eq!(e["what"], "cargo");
        assert_eq!(e["time"], 201.0);
        assert_eq!(e["usual"], 100.0);
        assert_eq!(e["over_by"], 1.0);
    }

    #[test]
    fn usual_with_no_usual_time_nothing_is_over() {
        assert!(over("cargo", 1.0e9, None, &json!({})).is_none());
    }

    #[test]
    fn usual_from_index_views_gives_what_whole_entries_give() {
        let mut v = runs_of(20, "p");
        v.push(json!({ "when": 9000, "session": "s", "kind": "call", "body": { "tool": "run", "args": { "program": "p", "args": ["a"] } } }));
        for (i, e) in v.iter_mut().enumerate() {
            e["n"] = json!(i as u64 + 1);
        }
        for i in 0..20u64 {
            let id = format!("builder-{i}");
            let n = v.len() as u64;
            v.push(json!({ "n": n + 1, "when": i * 1000, "session": id, "kind": "task", "body": { "role": { "name": "builder" }, "texts": "not in a view" } }));
            v.push(json!({ "n": n + 2, "when": i * 1000 + 60 + i % 2 * 20, "session": id, "kind": "end", "body": { "cause": "c" } }));
        }
        let views = crate::ledger::index_views(&v);
        let s = json!({});
        assert_eq!(command(&views, "p", &args(&["a"]), &s), Some(15.0));
        assert_eq!(command(&views, "p", &args(&["a"]), &s), command(&v, "p", &args(&["a"]), &s));
        assert_eq!(task(&views, "builder", &s), Some(70.0));
        assert_eq!(task(&views, "builder", &s), task(&v, "builder", &s));
    }
}
