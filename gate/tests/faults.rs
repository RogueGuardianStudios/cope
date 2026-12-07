//! Faults found by the review of 2026-11-20, each shown against a real Gate.

mod common;
use common::*;

#[test]
fn an_address_no_one_could_read_does_not_take_the_gate_down() {
    let port = free_port();
    let p = project("fault-address", port);
    let _gate = Running(spawn_serve(&p));
    wait_up(&p, port);
    let state = b"GET /api/state HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
    assert_eq!(raw(port, state), Some(200));
    // A percent sign, one hex digit, then a two-byte character: read as text, a cut in the middle of a character.
    // It needs no secret, and it once ended the Gate for every session.
    let _ = raw(port, b"GET /api/card?path=%a\xc3\xa9 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    let _ = raw(port, b"GET /api/card?path=%\xf0\x9f\x98\x80 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert_eq!(raw(port, state), Some(200), "the Gate still answers");
    assert_eq!(raw(port, state), Some(200), "and goes on answering");
}

#[test]
fn the_seat_the_plugin_starts_is_refused_while_another_gate_holds_the_project() {
    let port = free_port();
    let p = project("fault-two-gates", port);
    let _first = Running(spawn_serve(&p));
    wait_up(&p, port);
    let entries_before = std::fs::read_to_string(gate_dir(&p).join("ledger.jsonl")).unwrap().lines().count();

    // `orc` is how the agent host starts the Gate today. Its standard input is closed, so one that was let in
    // would start, write to the log, and end by itself.
    let mut second = gate_command(&p);
    second.arg("orc").arg(&p);
    let (code, said) = to_end(second);
    assert_eq!(code, Some(3), "{said}");
    assert!(said.contains("already runs"), "{said}");
    assert!(said.contains(&format!("127.0.0.1:{port}")), "{said}");

    // The second wrote nothing to the first's log, and the chain still holds.
    let log = std::fs::read_to_string(gate_dir(&p).join("ledger.jsonl")).unwrap();
    assert_eq!(log.lines().count(), entries_before);
    assert!(cope_gate::ledger::verify(&gate_dir(&p).join("ledger.jsonl")).is_ok());
}
