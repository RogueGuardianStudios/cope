//! Spec 02, B1 and B2: one Gate per project, and a taken port is refused.

mod common;
use common::*;
use std::net::TcpListener;

#[test]
fn a_second_serve_is_refused_naming_the_first_and_a_kill_blocks_nothing() {
    let port = free_port();
    let p = project("b1", port);
    let mut first = Running(spawn_serve(&p));
    wait_up(&p, port);

    let record: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(gate_dir(&p).join("address.json")).unwrap()).unwrap();
    assert_eq!(record["port"], port);
    assert_eq!(record["pid"], first.0.id());
    assert!(record["version"].is_string() && record["stamp"].is_string());

    let (code, said) = serve_to_end(&p);
    assert_eq!(code, Some(3), "{said}");
    assert!(said.contains(&format!("127.0.0.1:{port}")), "{said}");

    // Killed outright: nothing is cleared by hand, and the next start works.
    first.0.kill().unwrap();
    first.0.wait().unwrap();
    let _second = Running(spawn_serve(&p));
    wait_up(&p, port);
}

#[test]
fn a_taken_port_is_refused_by_name_and_no_lock_is_held() {
    let port = free_port();
    let p = project("b2", port);
    let holder = TcpListener::bind(("127.0.0.1", port)).unwrap();

    let (code, said) = serve_to_end(&p);
    assert_eq!(code, Some(2), "{said}");
    assert!(said.contains(&port.to_string()), "{said}");

    // Released: it starts. That also shows no lock was left held, nor another port used.
    drop(holder);
    let _g = Running(spawn_serve(&p));
    wait_up(&p, port);
}
