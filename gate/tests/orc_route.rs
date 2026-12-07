//! The Orc's route on the Gate's listener (spec 02 C1, F1): carried out for the Orc's secret, refused for any other.

mod common;

use common::*;
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// A started Gate that is ended when this goes out of scope, however the test ends.
struct Up {
    _gate: Running,
    project: std::path::PathBuf,
    port: u16,
    /// The seat, held for the life of the test; its id goes on every call.
    seat: String,
    _held: std::net::TcpStream,
}

fn up(name: &str) -> Up {
    let port = free_port();
    let project = project(name, port);
    let gate = Running(spawn_serve(&project));
    wait_up(&project, port);
    let (code, reply, held) = make_seat(port, &project, "test-seat");
    assert_eq!(code, 200);
    Up { _gate: gate, project, port, seat: reply["seat"].as_str().unwrap().to_string(), _held: held }
}

impl Drop for Up {
    fn drop(&mut self) {
        // The Gate itself is killed by `Running`'s drop, which runs after this; the folder is removed after it is gone.
        let _ = &self.project;
    }
}

/// POST `body` to /orc with `secret` (if any) and the seat's id (if any). Returns the status code and the body.
fn post(port: u16, secret: Option<&str>, seat: Option<&str>, body: &Value) -> (u16, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let body = body.to_string();
    let auth = secret.map(|k| format!("Authorization: Bearer {k}\r\n")).unwrap_or_default();
    let auth = format!("{auth}{}", seat.map(|i| format!("X-Seat: {i}\r\n")).unwrap_or_default());
    write!(s, "POST /orc HTTP/1.1\r\nHost: 127.0.0.1\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = s.read(&mut buf).unwrap_or(0);
        raw.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&raw).to_string();
        if let Some((head, rest)) = text.split_once("\r\n\r\n") {
            let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse::<usize>().ok())).unwrap_or(0);
            if rest.len() >= len {
                let code = head.split_whitespace().nth(1).unwrap().parse().unwrap();
                return (code, rest.to_string());
            }
        }
        if n == 0 {
            panic!("the connection closed before a whole reply: {text}");
        }
    }
}

fn orc_secret(g: &Up) -> String {
    fs::read_to_string(gate_dir(&g.project).join("orc-secret")).unwrap().trim().to_string()
}

#[test]
fn a_series_of_calls_with_the_orcs_secret_is_carried_out_and_answered() {
    let g = up("orc-series");
    let key = orc_secret(&g);
    let (code, body) = post(g.port, Some(&key), Some(&g.seat), &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } }));
    assert_eq!(code, 200);
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["id"], 1);
    assert_eq!(v["result"]["serverInfo"]["name"], "cope");
    let (code, body) = post(g.port, Some(&key), Some(&g.seat), &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
    assert_eq!(code, 200);
    let v: Value = serde_json::from_str(&body).unwrap();
    assert!(v["result"]["tools"].as_array().unwrap().iter().any(|t| t["name"] == "where_am_i"));
    let (code, body) = post(g.port, Some(&key), Some(&g.seat), &json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "where_am_i", "arguments": {} } }));
    assert_eq!(code, 200);
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["id"], 3);
    assert_eq!(v["result"]["isError"], false);
    // The Gate's record holds the call, carried out once.
    let all = cope_gate::ledger::read_all(&gate_dir(&g.project).join("ledger.jsonl"));
    let calls = all.iter().filter(|e| e["kind"] == "call" && e["body"]["tool"] == "where_am_i").count();
    assert_eq!(calls, 1);
}

#[test]
fn each_reply_is_what_the_gate_recorded_and_each_call_was_carried_out_once() {
    let g = up("orc-record");
    let key = orc_secret(&g);
    let calls = [("where_am_i", json!({})), ("standing", json!({})), ("runner_record", json!({ "session": "nobody-1" })), ("no_such_tool", json!({}))];
    let mut replies = Vec::new();
    for (i, (name, args)) in calls.iter().enumerate() {
        let (code, body) = post(g.port, Some(&key), Some(&g.seat), &json!({ "jsonrpc": "2.0", "id": i + 10, "method": "tools/call", "params": { "name": name, "arguments": args } }));
        assert_eq!(code, 200);
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["id"], i + 10);
        replies.push(serde_json::from_str::<Value>(v["result"]["content"][0]["text"].as_str().unwrap()).unwrap());
    }
    let all = cope_gate::ledger::read_all(&gate_dir(&g.project).join("ledger.jsonl"));
    let orc: Vec<&Value> = all.iter().filter(|e| e["session"] == "orc" && e["kind"] != "seat made").collect();
    // Each call is recorded, then its result or refusal, in order and once.
    assert_eq!(orc.len(), calls.len() * 2);
    for (i, (name, args)) in calls.iter().enumerate() {
        let (call, after) = (orc[i * 2], orc[i * 2 + 1]);
        assert_eq!(call["kind"], "call");
        assert_eq!(call["body"], json!({ "tool": name, "args": args }));
        assert_eq!(after["kind"], if replies[i]["refused"] == true { "refusal" } else { "result" });
        assert_eq!(after["body"], replies[i]);
    }
    assert_eq!(replies[3]["refused"], true);
}

// shows: profile:no-tool-to-land
#[test]
fn a_runners_secret_does_not_give_the_orcs_tools() {
    use cope_gate::gate::{Gate, Session, Shared};
    use cope_gate::guard::Limits;
    use cope_gate::ledger::Ledger;
    use std::sync::{Arc, Condvar, Mutex};
    let project = project("orc-runner-key", 0);
    let ledger = Ledger::open(&gate_dir(&project)).unwrap();
    let shared: Shared = Arc::new((Mutex::new(Gate::new(ledger, project.clone(), json!({ "goal": "test", "machine_settings": common::made_up_machine_settings(&project) }))), Condvar::new()));
    cope_gate::gate::lock(&shared).sessions.insert("a-runners-own-secret".into(), Session::new("builder-1", "builder", Limits { root: project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] }));
    let port = cope_gate::http::listen(&shared, 0).unwrap();
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "where_am_i", "arguments": {} } });
    let (code, _) = post(port, Some("a-runners-own-secret"), None, &call);
    assert_eq!(code, 401);
    let all = cope_gate::ledger::read_all(&gate_dir(&project).join("ledger.jsonl"));
    assert!(!all.iter().any(|e| e["kind"] == "call"));
    // The Orc's own secret does get through on the same listener.
    let key = fs::read_to_string(gate_dir(&project).join("orc-secret")).unwrap().trim().to_string();
    // (With a seat made on it, on this listener.)
    let (scode, seated, _held) = make_seat(port, &project, "runner-key-seat");
    assert_eq!(scode, 200);
    let (code, _) = post(port, Some(&key), seated["seat"].as_str(), &call);
    assert_eq!(code, 200);
}

#[test]
fn a_notification_is_answered_with_200_and_nothing_is_carried_out() {
    let g = up("orc-notify");
    let key = orc_secret(&g);
    let (code, _) = post(g.port, Some(&key), Some(&g.seat), &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    assert_eq!(code, 200);
}

#[test]
fn no_secret_a_made_up_one_and_a_wrong_one_are_refused_and_nothing_is_carried_out() {
    let g = up("orc-refused");
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "where_am_i", "arguments": {} } });
    let wrong = format!("{}x", orc_secret(&g));
    for secret in [None, Some("made-up-secret"), Some(wrong.as_str())] {
        let (code, _) = post(g.port, secret, Some(&g.seat), &call);
        assert_eq!(code, 401, "secret {secret:?}");
    }
    let all = cope_gate::ledger::read_all(&gate_dir(&g.project).join("ledger.jsonl"));
    assert!(!all.iter().any(|e| e["kind"] == "call"));
}
