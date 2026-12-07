//! The kinds of entry a Runner's run writes are pinned (spec 08, R10), before the record is changed: one stand-in
//! Runner of the test PlayBook reads a file and hands in its report, and the kinds of the entries its run wrote, in
//! order, are the list below, which is what the Gate writes today. The report is written twice: once as the
//! arguments of the report call and once as the report entry.

mod common;
use common::world::*;
use serde_json::json;

// shows: ledger:keeps-every-entry
#[test]
fn a_runner_that_reads_a_file_and_reports_writes_these_kinds_of_entry_in_this_order() {
    let w = world("record-kinds");
    let (id, cause) = w.run("reader", None, None, json!([read("src/a.txt"), report(json!({ "outcome": "done" }))]));
    assert_eq!(cause, "the report was accepted");
    let kinds: Vec<String> = w.entries().into_iter().filter(|e| e["session"] == id.as_str()).map(|e| e["kind"].as_str().unwrap().to_string()).collect();
    assert_eq!(kinds, ["task", "call", "result", "call", "report", "result", "end", "event for the Orc"]);
}

// shows: ledger:keeps-every-entry
#[test]
fn the_report_is_written_twice_once_as_the_arguments_of_the_report_call_and_once_as_the_report_entry() {
    let w = world("record-kinds-twice");
    let body = json!({ "outcome": "done" });
    let (id, _) = w.run("reader", None, None, json!([read("src/a.txt"), report(body.clone())]));
    let calls = w.kept(&id, "call");
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!(calls[1], json!({ "tool": "report", "args": { "report": body } }));
    assert_eq!(w.kept(&id, "report"), vec![body]);
}
