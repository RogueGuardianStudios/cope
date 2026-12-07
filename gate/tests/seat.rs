//! A seat is one held connection, one at a time (spec 02 A3, B3, B4, H1). Also: a test that starts a Gate
//! process ends every process it started, also when the test fails.

mod common;
use common::*;
use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpStream;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

#[test]
fn a_gate_started_by_a_test_that_fails_is_ended() {
    let port = free_port();
    let p = project("seat-fail", port);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _gate = Running(spawn_serve(&p));
        wait_up(&p, port);
        panic!("the test fails with the Gate up");
    }));
    assert!(result.is_err());
    assert!(!port_answers(port), "the Gate was left running");
}

#[test]
fn a_gate_started_by_something_else_is_ended_when_the_guard_goes() {
    let port = free_port();
    let p = project("seat-adopted", port);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _guard = Adopted(p.clone());
        // Stands in for the relay: the child handle is dropped, which does not end the process.
        drop(spawn_serve(&p));
        wait_up(&p, port);
        panic!("the test fails with the Gate up");
    }));
    assert!(result.is_err());
    assert!(!port_answers(port), "the Gate was left running");
}

fn up(name: &str) -> (Running, std::path::PathBuf, u16) {
    let port = free_port();
    let p = project(name, port);
    let g = Running(spawn_serve(&p));
    wait_up(&p, port);
    (g, p, port)
}

/// An Orc call on /orc, on a connection of its own, carrying `seat` if given.
fn orc_call(port: u16, project: &std::path::Path, seat: Option<&str>) -> (u16, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "where_am_i", "arguments": {} } }).to_string();
    let seat = seat.map(|i| format!("X-Seat: {i}\r\n")).unwrap_or_default();
    write!(s, "POST /orc HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {}\r\n{seat}Content-Length: {}\r\n\r\n{body}", orc_secret_of(project), body.len()).unwrap();
    read_reply(&mut s)
}

fn entries(project: &std::path::Path, kind: &str) -> Vec<Value> {
    cope_gate::ledger::read_all(&gate_dir(project).join("ledger.jsonl")).into_iter().filter(|e| e["kind"] == kind).collect()
}

#[test]
fn a_seat_is_made_and_recorded_under_orc() {
    let (_g, p, port) = up("seat-made");
    let (code, reply, _held) = make_seat(port, &p, "seat-one");
    assert_eq!(code, 200);
    assert!(reply["seat"].as_str().is_some_and(|s| !s.is_empty()), "{reply}");
    let made = entries(&p, "seat made");
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["session"], "orc");
    assert_eq!(made[0]["body"]["name"], "seat-one");
    assert_eq!(made[0]["body"]["version"], "0.0.0");
    assert_eq!(made[0]["body"]["stamp"], "test-stamp");
}

#[test]
fn a_second_seat_is_refused_with_the_first_ones_name_and_time_and_the_first_still_has_its_calls_carried_out() {
    let (_g, p, port) = up("seat-second");
    let (code, first, _held) = make_seat(port, &p, "seat-one");
    assert_eq!(code, 200);
    let (code, refused, _second) = make_seat(port, &p, "seat-two");
    assert_ne!(code, 200);
    assert_eq!(refused["refused"], true);
    assert_eq!(refused["seated"]["name"], "seat-one");
    // The start time is the one recorded at seating.
    assert_eq!(refused["seated"]["since"], first["since"]);
    assert!(first["since"].as_u64().is_some());
    assert_eq!(entries(&p, "seat made").len(), 1);
    let (code, body) = orc_call(port, &p, first["seat"].as_str());
    assert_eq!(code, 200, "{body}");
}

#[test]
fn when_the_connection_drops_no_one_is_seated_and_the_next_seat_is_accepted_at_once() {
    let (_g, p, port) = up("seat-drop");
    let (_, first, held) = make_seat(port, &p, "seat-one");
    drop(held);
    let started = Instant::now();
    let mut next = make_seat(port, &p, "seat-two");
    // The Gate sees the drop on its own thread: allow it a moment, but there is no timer to wait out.
    while next.0 != 200 && started.elapsed() < Duration::from_secs(5) {
        next = make_seat(port, &p, "seat-two");
    }
    assert_eq!(next.0, 200, "{}", next.1);
    assert!(started.elapsed() < Duration::from_secs(5));
    let ended = entries(&p, "seat ended");
    assert_eq!(ended.len(), 1);
    assert_eq!(ended[0]["session"], "orc");
    assert_eq!(ended[0]["body"]["name"], "seat-one");
    // The first seat's id no longer carries calls out.
    let (code, _) = orc_call(port, &p, first["seat"].as_str());
    assert_eq!(code, 409);
}

#[test]
fn calls_on_orc_are_refused_when_no_seat_is_held_and_nothing_is_carried_out() {
    let (_g, p, port) = up("seat-none");
    let (code, _) = orc_call(port, &p, None);
    assert_eq!(code, 409);
    let (code, _) = orc_call(port, &p, Some("seat-made-up"));
    assert_eq!(code, 409);
    assert!(entries(&p, "call").is_empty());
}

#[test]
fn a_seat_needs_the_orcs_secret() {
    let (_g, p, port) = up("seat-secret");
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let body = json!({ "name": "x", "version": "0", "stamp": "s" }).to_string();
    write!(s, "POST /seat HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer made-up\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    assert_eq!(read_reply(&mut s).0, 401);
    assert!(entries(&p, "seat made").is_empty());
}

/// The machine's own non-loopback address, if it has one.
fn other_address() -> Option<std::net::IpAddr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

#[test]
fn with_a_seat_connected_the_listener_is_not_reachable_by_the_machines_other_address() {
    let Some(ip) = other_address() else {
        eprintln!("skipped: this machine has no non-loopback address");
        return;
    };
    let (_g, p, port) = up("seat-b4");
    let (code, _, _held) = make_seat(port, &p, "seat-one");
    assert_eq!(code, 200);
    assert!(TcpStream::connect_timeout(&(ip, port).into(), Duration::from_secs(3)).is_err(), "reachable at {ip}:{port}");
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok());
}
