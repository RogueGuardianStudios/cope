//! The Gate's one listener, on the local machine only (spec 01, 5.14): the page, the Orc's seat, and Runners.

use crate::clock::now_secs;
use crate::gate::{Seat, Shared};
use crate::names::{kinds, senders};
use crate::runner::message;
use crate::seat::orc_secret;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

pub(crate) fn send(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: keep-alive\r\n\r\n{body}", body.len())?;
    stream.flush()
}

pub(crate) fn reply(stream: &mut TcpStream, status: &str, body: &str) -> io::Result<()> {
    send(stream, status, "application/json", body)
}

/// A value from an address, with its %-escapes turned back into the characters they stand for.
pub(crate) fn unescape(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        // The two characters after a % are read as bytes. Read as text they could be cut in the middle of a
        // character, which is a panic, and this runs on addresses anyone on the machine can send.
        let hex = (bytes[i] == b'%').then(|| bytes.get(i + 1..i + 3)).flatten().and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (_, Some(b)) => { out.push(b); i += 3; }
            (b'+', _) => { out.push(b' '); i += 1; }
            (b, _) => { out.push(b); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

pub(crate) fn connection(shared: Shared, stream: TcpStream) {
    let Ok(mut out) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    loop {
        let mut first = String::new();
        if reader.read_line(&mut first).unwrap_or(0) == 0 {
            return;
        }
        let mut parts = first.split_whitespace();
        let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
        let mut headers = HashMap::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                break;
            }
            if let Some((k, v)) = line.split_once(':') {
                headers.insert(k.trim().to_lowercase(), v.trim().to_string());
            }
        }
        let mut body = vec![0u8; headers.get("content-length").and_then(|n| n.parse().ok()).unwrap_or(0)];
        if reader.read_exact(&mut body).is_err() {
            return;
        }
        let secret = headers.get("authorization").and_then(|a| a.strip_prefix("Bearer ")).unwrap_or("").to_string();
        // The frontend: the page, and what is happening now. Both only read, and need no secret. They can be
        // reached only from this machine.
        let (route, query) = path.split_once('?').unwrap_or((path.as_str(), ""));
        let sent = if method == "GET" && (route == "/" || route == "/index.html") {
            // The page itself is part of the Gate. It holds nothing: it asks for everything it shows.
            send(&mut out, "200 OK", "text/html; charset=utf-8", include_str!("../web/index.html"))
        } else if method == "GET" && route == "/map-page" {
            send(&mut out, "200 OK", "text/html; charset=utf-8", &crate::page::build(&shared))
        } else if method == "GET" && route == "/api/code-graph" {
            // A tool reads the code for this, so the Gate is not held while it is made.
            reply(&mut out, "200 OK", &crate::page::code_graph(&shared).to_string())
        } else if method == "GET" && route == "/api/guidance" {
            // The guidance there is reads the project's list of files, so the Gate is not held while it is made.
            let asked = |key: &str| unescape(query.split('&').find_map(|p| p.strip_prefix(key)).unwrap_or(""));
            if query.is_empty() {
                reply(&mut out, "200 OK", &crate::page::guidance(&shared).to_string())
            } else {
                match crate::page::guidance_entry(&shared, &asked("unit="), &asked("entry=")) {
                    Ok(v) => reply(&mut out, "200 OK", &v.to_string()),
                    Err(e) => reply(&mut out, "404 Not Found", &json!({ "why": e }).to_string()),
                }
            }
        } else if method == "GET" && route == "/api/playbooks" {
            // The PlayBooks there are are listed with the Gate let go of, as the guidance is: no lock is held over folders.
            reply(&mut out, "200 OK", &crate::page::playbooks(&shared).to_string())
        } else if method == "GET" && route == "/api/playbook-card" {
            let asked = |key: &str| unescape(query.split('&').find_map(|p| p.strip_prefix(key)).unwrap_or(""));
            match crate::page::playbook_card(&shared, &asked("playbook="), &asked("card=")) {
                Ok(v) => reply(&mut out, "200 OK", &v.to_string()),
                Err(e) => reply(&mut out, "404 Not Found", &json!({ "why": e }).to_string()),
            }
        } else if method == "GET" && route == "/api/role-words" {
            let asked = unescape(query.split('&').find_map(|p| p.strip_prefix("role=")).unwrap_or(""));
            match crate::page::role_words(&shared, &asked) {
                Ok(v) => reply(&mut out, "200 OK", &v.to_string()),
                Err(e) => reply(&mut out, "404 Not Found", &json!({ "why": e }).to_string()),
            }
        } else if method == "GET" && route.starts_with("/api/") {
            let g = crate::gate::lock(&shared);
            let v = match route {
                "/api/state" => Ok(crate::api::state(&g)),
                "/api/cards" => Ok(crate::api::all_cards(&g)),
                "/api/record" => Ok(crate::api::record(&g)),
                "/api/entry" => crate::api::record_entry(&g, &unescape(query.split('&').find_map(|p| p.strip_prefix("n=")).unwrap_or(""))),
                "/api/card" => crate::api::one_card(&g, &unescape(query.split('&').find_map(|p| p.strip_prefix("path=")).unwrap_or(""))),
                _ => Err("there is nothing at that address".to_string()),
            };
            drop(g);
            match v {
                Ok(v) => reply(&mut out, "200 OK", &v.to_string()),
                Err(e) => reply(&mut out, "404 Not Found", &json!({ "why": e }).to_string()),
            }
        } else if method == "GET" && path == "/state.json" {
            let g = crate::gate::lock(&shared);
            let v = crate::api::standing_now(&g);
            drop(g);
            reply(&mut out, "200 OK", &v.to_string())
        } else if route == "/seat" && method == "POST" {
            // A seat (spec 02 A3, B3): one held connection at a time. It has ended when this connection drops.
            let held = orc_secret(&crate::gate::lock(&shared).ledger.dir).ok();
            if secret.is_empty() || held.as_deref() != Some(secret.as_str()) {
                reply(&mut out, "401 Unauthorized", "{\"refused\":true,\"why\":\"that is not the Orc's secret\"}")
            } else {
                let asked: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                let name = asked["name"].as_str().unwrap_or("").to_string();
                let id = {
                    let mut g = crate::gate::lock(&shared);
                    if let Some(s) = &g.seat {
                        let why = json!({ "refused": true, "why": format!("a seat is already held, by {}, since {}", s.name, s.since), "seated": { "name": s.name, "since": s.since } });
                        drop(g);
                        let _ = reply(&mut out, "409 Conflict", &why.to_string());
                        continue;
                    }
                    let since = now_secs();
                    let id = format!("seat-{since}-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0));
                    let _ = g.ledger.add(senders::ORC, kinds::SEAT_MADE, json!({ "seat": id, "name": name, "version": asked["version"], "stamp": asked["stamp"], "since": since }));
                    g.seat = Some(Seat { id: id.clone(), name: name.clone(), since });
                    (id, since)
                };
                let _ = reply(&mut out, "200 OK", &json!({ "seat": id.0, "since": id.1 }).to_string());
                // Held: nothing more is read from the seat but its end.
                let mut buf = [0u8; 256];
                while matches!(reader.read(&mut buf), Ok(n) if n > 0) {}
                let mut g = crate::gate::lock(&shared);
                if g.seat.as_ref().is_some_and(|s| s.id == id.0) {
                    g.seat = None;
                    let _ = g.ledger.add(senders::ORC, kinds::SEAT_ENDED, json!({ "seat": id.0, "name": name }));
                }
                return;
            }
        } else if route == "/orc" {
            // The Orc's tools, served to the Orc's secret alone (spec 02 F1). A Runner's secret does not give them.
            let held = orc_secret(&crate::gate::lock(&shared).ledger.dir).ok();
            let seat_refusal = if !secret.is_empty() && held.as_deref() == Some(secret.as_str()) {
                match (&crate::gate::lock(&shared).seat, headers.get("x-seat")) {
                    (None, _) => Some("no seat is held, so the Orc's calls are not carried out"),
                    (Some(s), Some(id)) if s.id == *id => None,
                    (Some(_), _) => Some("the call does not carry the id of the seat that is held"),
                }
            } else {
                None
            };
            if let Some(why) = seat_refusal {
                reply(&mut out, "409 Conflict", &json!({ "refused": true, "why": why }).to_string())
            } else if secret.is_empty() || held.as_deref() != Some(secret.as_str()) {
                reply(&mut out, "401 Unauthorized", "{\"refused\":true,\"why\":\"that is not the Orc's secret\"}")
            } else if method != "POST" {
                reply(&mut out, "405 Method Not Allowed", "{}")
            } else {
                match serde_json::from_slice::<Value>(&body).ok().and_then(|m| crate::orc::handle(&shared, &m)) {
                    Some(v) => reply(&mut out, "200 OK", &v.to_string()),
                    None => reply(&mut out, "200 OK", "{}"),
                }
            }
        } else if path != "/mcp" {
            reply(&mut out, "404 Not Found", "{}")
        } else if !crate::gate::lock(&shared).sessions.contains_key(&secret) {
            // 5.15: nothing is served to a request with no secret, or one the Gate holds no limits for.
            reply(&mut out, "401 Unauthorized", "{\"refused\":true,\"rule\":\"5.15\",\"why\":\"the Gate holds no limits for that secret\"}")
        } else if method != "POST" {
            reply(&mut out, "405 Method Not Allowed", "{}")
        } else {
            match serde_json::from_slice::<Value>(&body).ok().and_then(|m| message(&shared, &secret, &m)) {
                Some(v) => reply(&mut out, "200 OK", &v.to_string()),
                None => reply(&mut out, "202 Accepted", ""),
            }
        };
        if sent.is_err() {
            return;
        }
    }
}

/// 5.14: listen only on the address that cannot be reached from another machine. Returns the port.
pub fn listen(shared: &Shared, wanted: u16) -> io::Result<u16> {
    listen_with(shared, wanted, false)
}

/// With `strict`, a named port that is taken is an error and not a fall back to another port (spec 02, B2).
pub fn listen_with(shared: &Shared, wanted: u16, strict: bool) -> io::Result<u16> {
    // The port the settings name, so the page's address stays the same from one sitting to the next, or any
    // free one where they name none or it is taken.
    let listener = if strict && wanted != 0 {
        TcpListener::bind(("127.0.0.1", wanted))?
    } else {
        TcpListener::bind(("127.0.0.1", wanted)).or_else(|_| TcpListener::bind(("127.0.0.1", 0)))?
    };
    let port = listener.local_addr()?.port();
    let shared = shared.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let shared = shared.clone();
            std::thread::spawn(move || connection(shared, stream));
        }
    });
    Ok(port)
}

#[cfg(test)]
mod faults {
    use super::*;
    use crate::gate::{lock, Gate};
    use crate::ledger::Ledger;

    #[test]
    fn an_address_with_a_percent_before_a_wide_character_is_read_and_not_a_panic() {
        assert_eq!(unescape("%a\u{e9}"), "%a\u{e9}");
        assert_eq!(unescape("a%20b+c"), "a b c");
        assert_eq!(unescape("%"), "%");
        assert_eq!(unescape("%4"), "%4");
        assert_eq!(unescape("%zz"), "%zz");
        assert_eq!(unescape("caf%C3%A9"), "caf\u{e9}");
    }

    #[test]
    fn a_panic_under_the_lock_does_not_take_the_gate_down() {
        let dir = std::env::temp_dir().join(format!("cope-poison-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let shared: Shared = std::sync::Arc::new((std::sync::Mutex::new(Gate::new(Ledger::open(&dir).unwrap(), dir.clone(), json!({}))), std::sync::Condvar::new()));
        let other = shared.clone();
        let _ = std::thread::spawn(move || {
            let _held = lock(&other);
            panic!("a fault while the Gate is held");
        })
        .join();
        assert!(shared.0.is_poisoned());
        assert!(lock(&shared).ledger.add(senders::GATE, kinds::START, json!({})).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
