//! The past tool: what a Runner may read of the project's record.
//!
//! A Retro works from what happened, and what happened is in the log: every task, call, refusal and report, in
//! order. The log is too long to hand over whole, and most of it is not what a Retro is looking for. So this
//! gives it in four sizes: an overview of every session with what was refused and sent back; one session, call
//! by call; every entry of one kind; and one entry in full.
//!
//! It reads and changes nothing. No secret is in the log, so none can be read here.

use crate::names::kinds;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A value cut to a length a Runner can read, with what was left off said.
fn cut(v: &Value, to: usize) -> Value {
    let text = match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let n = text.chars().count();
    if n <= to {
        return v.clone();
    }
    json!(format!("{} ... [{} more characters; ask for the entry by its number to read all of it]", text.chars().take(to).collect::<String>(), n - to))
}

fn brief(e: &Value, to: usize) -> Value {
    json!({ "n": e["n"], "when": e["when"], "session": e["session"], "kind": e["kind"], "body": cut(&e["body"], to) })
}

/// The record as `asked` reads it: the index view of each entry (the fields the answers pick entries by, and count),
/// and a way to read one whole entry by its number. Nothing else of the record is read.
struct Record<'a> {
    views: Vec<Value>,
    whole: &'a dyn Fn(u64) -> Value,
}

// carries out: ledger:shows-a-runner-the-record
/// What a Runner that asks about the past is told. With nothing: an overview. With `session`: that session, call
/// by call. With `kind`: every entry of that kind. With `entry`: that entry in full. `from` is the number to
/// start at, where there is more than one answer holds.
///
/// This is given the entries whole, and is what the record gave before it was read through the index; the Gate
/// asks `asked_in`.
pub fn asked(entries: &[Value], a: &Value) -> Result<Value, String> {
    let whole = |n: u64| entries.iter().find(|e| e["n"].as_u64() == Some(n)).cloned().unwrap_or(Value::Null);
    answer(&Record { views: crate::ledger::index_views(entries), whole: &whole }, a)
}

/// The record as the Gate holds it for one asking, taken under the Gate's lock and used after it is let go: the index
/// views of every entry anyone but a screener may read (a report not yet screened, and a screener's task, are left
/// out as if they were not there, spec 07, B6), and the Gate's folder. Nothing is read from a part here. A line is
/// written and synced before the index points at it and is never written again, so the lines can be read later,
/// each by its own place, with no lock held.
pub struct Held {
    views: Vec<Value>,
    dir: std::path::PathBuf,
}

static READ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// For tests: the bytes this tool has read of the record's parts and side files since the count was last reset.
pub fn bytes_read() -> u64 {
    READ.load(std::sync::atomic::Ordering::SeqCst)
}

/// For tests: start that count again from nothing.
pub fn reset_read_count() {
    READ.store(0, std::sync::atomic::Ordering::SeqCst);
}

/// The places of the entries' lines, by number, from the index file, read once when first wanted.
struct Places {
    dir: std::path::PathBuf,
    at: std::cell::OnceCell<std::collections::HashMap<u64, crate::ledger::IndexEntry>>,
    /// The record read whole, by number: only if a line could not be had from its place, and then once for the whole
    /// of this answer.
    whole: std::cell::OnceCell<std::collections::HashMap<u64, Value>>,
}

impl Places {
    /// One whole entry, from its own line and its side files, and nothing else.
    fn entry(&self, n: u64) -> Value {
        let at = self.at.get_or_init(|| crate::ledger::read_index(&self.dir).into_iter().map(|e| (e.n, e)).collect());
        match at.get(&n).and_then(|e| self.line(e, n)) {
            Some(v) => v,
            // An index that does not hold the entry (it was not kept), or whose place for it is not that entry's line:
            // the record read whole, as a last resort. It is read once for the answer, whatever number of entries
            // are missing.
            None => self.whole.get_or_init(|| self.parts()).get(&n).cloned().unwrap_or(Value::Null),
        }
    }

    fn parts(&self) -> std::collections::HashMap<u64, Value> {
        let size: u64 = crate::ledger::part_files(&self.dir).iter().filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
        READ.fetch_add(size, std::sync::atomic::Ordering::SeqCst);
        crate::ledger::read_parts(&self.dir).into_iter().filter_map(|e| Some((e["n"].as_u64()?, e))).collect()
    }

    /// Entry `n` from the line at `e`'s place. Taken only if it is a whole line (it ends with its end of line), it
    /// parses, and it is entry `n`: an index left behind by a rebuild that failed may point anywhere.
    fn line(&self, e: &crate::ledger::IndexEntry, n: u64) -> Option<Value> {
        use std::io::{Read, Seek, SeekFrom};
        let name = if e.part <= 1 { crate::ledger::FILE.to_string() } else { format!("ledger.{}.jsonl", e.part) };
        let mut f = std::fs::File::open(self.dir.join(name)).ok()?;
        f.seek(SeekFrom::Start(e.pos)).ok()?;
        let mut line = vec![0u8; e.len as usize];
        f.read_exact(&mut line).ok()?;
        READ.fetch_add(e.len, std::sync::atomic::Ordering::SeqCst);
        if line.last() != Some(&b'\n') {
            return None;
        }
        let mut entry = serde_json::from_slice::<Value>(&line).ok()?["e"].clone();
        if entry["n"].as_u64() != Some(n) {
            return None;
        }
        self.restore(&mut entry["body"]);
        Some(entry)
    }

    /// The texts kept in side files put back, as the Ledger puts them back. A side file that is missing, or is not
    /// the text it is named for, leaves its pointer in place.
    fn restore(&self, v: &mut Value) {
        if let Some(o) = v.as_object().filter(|o| o.len() == 2) {
            if let (Some(hash), Some(len)) = (o.get("side_file").and_then(Value::as_str), o.get("length").and_then(Value::as_u64)) {
                if let Ok(bytes) = std::fs::read(crate::ledger::side_file_path(&self.dir, hash)) {
                    READ.fetch_add(bytes.len() as u64, std::sync::atomic::Ordering::SeqCst);
                    if bytes.len() as u64 == len {
                        if let Ok(text) = String::from_utf8(bytes) {
                            *v = Value::String(text);
                            return;
                        }
                    }
                }
            }
        }
        match v {
            Value::Array(a) => a.iter_mut().for_each(|x| self.restore(x)),
            Value::Object(o) => o.values_mut().for_each(|x| self.restore(x)),
            _ => {}
        }
    }
}

impl Held {
    /// Take the views and the folder. This is all that is done with the Gate's lock held.
    pub fn of(l: &crate::ledger::Ledger) -> Held {
        Held { views: crate::research::without_unscreened(&l.select_views(&crate::ledger::Query::all())), dir: l.dir.clone() }
    }

    /// What `asked` tells, reading only the lines the answer quotes, with no lock held.
    pub fn asked(&self, a: &Value) -> Result<Value, String> {
        let places = Places { dir: self.dir.clone(), at: Default::default(), whole: Default::default() };
        let whole = |n: u64| places.entry(n);
        answer(&Record { views: self.views.clone(), whole: &whole }, a)
    }

    /// What `memory_of` tells, reading only that session's task, with no lock held.
    pub fn memory(&self, session: &str) -> Result<Value, String> {
        let places = Places { dir: self.dir.clone(), at: Default::default(), whole: Default::default() };
        let mine = self.views.iter().filter(|v| v["kind"] == kinds::TASK && v["session"] == session);
        memory_from(mine.map(|v| places.entry(v["n"].as_u64().unwrap_or(0))), &self.dir, session)
    }
}

/// `asked`, from the record as the Ledger holds it now.
pub fn asked_in(l: &crate::ledger::Ledger, a: &Value) -> Result<Value, String> {
    Held::of(l).asked(a)
}

fn answer(r: &Record, a: &Value) -> Result<Value, String> {
    let (views, whole) = (&r.views, r.whole);
    let from = a["from"].as_u64().unwrap_or(0);
    let number = |v: &Value| v["n"].as_u64().unwrap_or(0);
    if let Some(n) = a["entry"].as_u64() {
        if !views.iter().any(|v| number(v) == n) {
            return Err(format!("the record has no entry {n}. It has {} entries", views.len()));
        }
        return Ok(brief(&whole(n), 30_000));
    }
    if let Some(session) = a["session"].as_str().filter(|s| !s.is_empty()) {
        let mine: Vec<&Value> = views.iter().filter(|v| v["session"] == session && number(v) >= from).collect();
        if mine.is_empty() {
            return Err(format!("the record has nothing from a session called {session}, from entry {from} on. Ask with nothing to see the sessions there are"));
        }
        let shown: Vec<Value> = mine.iter().take(120).map(|v| brief(&whole(number(v)), if v["kind"] == kinds::TASK || v["kind"] == kinds::REPORT { 4000 } else { 500 })).collect();
        return Ok(json!({ "session": session, "entries": shown, "more_from": mine.get(120).map(|v| v["n"].clone()) }));
    }
    if let Some(kind) = a["kind"].as_str().filter(|s| !s.is_empty()) {
        let mine: Vec<&Value> = views.iter().filter(|v| v["kind"] == kind && number(v) >= from).collect();
        if mine.is_empty() {
            let there: std::collections::BTreeSet<&str> = views.iter().filter_map(|v| v["kind"].as_str()).collect();
            return Err(format!("the record has no entry of the kind {kind:?}, from entry {from} on. The kinds it has are: {}", there.into_iter().collect::<Vec<_>>().join(", ")));
        }
        return Ok(json!({ "kind": kind, "entries": mine.iter().take(40).map(|v| brief(&whole(number(v)), 1500)).collect::<Vec<_>>(), "more_from": mine.get(40).map(|v| v["n"].clone()) }));
    }

    // The overview: how much there is, what was marked, what was sent back and refused, and every session. It is made
    // from the views and the counts of them, and reads whole only the entries it quotes: every task, what was marked,
    // given back, held for the Retro or not written, the first 60 refusals, and the last report and end of each
    // session it shows.
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut sessions: BTreeMap<String, Value> = BTreeMap::new();
    let mut last_report: BTreeMap<String, u64> = BTreeMap::new();
    let mut last_end: BTreeMap<String, u64> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let (mut marked, mut sent_back, mut refused, mut not_written) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut given_back, mut for_the_retro) = (Vec::new(), Vec::new());
    for v in views {
        let (kind, session, n) = (v["kind"].as_str().unwrap_or(""), v["session"].as_str().unwrap_or(""), v["n"].clone());
        *by_kind.entry(kind.to_string()).or_default() += 1;
        if kind == kinds::TASK {
            let body = whole(number(v))["body"].clone();
            if !sessions.contains_key(session) {
                order.push(session.to_string());
            }
            sessions.insert(session.to_string(), json!({ "session": session, "started_at_entry": n, "role": body["role"]["name"], "ticket": body["ticket"], "resumed_from": body["resumed_from"], "task": cut(&body["task"], 160), "calls": 0, "refusals": 0 }));
            last_report.remove(session);
            last_end.remove(session);
            // A Runner started again in its own session was told what did not hold. That is what a Retro reads first.
            if body["session"] == "resumed" {
                sent_back.push(json!({ "entry": n, "session": session, "resumed_from": body["resumed_from"], "told": cut(&body["task"], 700) }));
            }
        }
        if let Some(s) = sessions.get_mut(session) {
            match kind {
                k if k == kinds::CALL => s["calls"] = json!(s["calls"].as_u64().unwrap_or(0) + 1),
                k if k == kinds::REFUSAL => s["refusals"] = json!(s["refusals"].as_u64().unwrap_or(0) + 1),
                k if k == kinds::REPORT => {
                    last_report.insert(session.to_string(), number(v));
                }
                k if k == kinds::END => {
                    last_end.insert(session.to_string(), number(v));
                }
                _ => {}
            }
        }
        let quoted = || whole(number(v))["body"].clone();
        if kind == kinds::MARK_FOR_A_RETRO {
            marked.push(json!({ "entry": n, "session": session, "why": quoted()["why"] }));
        }
        // A line the Gate put on the work's record for its Retro, such as a check that could not start. It is handed
        // over whole, with what it names.
        if kind == kinds::FOR_THE_RETRO {
            let body = quoted();
            for_the_retro.push(json!({ "entry": n, "session": session, "ticket": body["ticket"], "line": body["line"] }));
        }
        if kind == kinds::REPORT_GIVEN_BACK {
            let body = quoted();
            given_back.push(json!({ "entry": n, "session": session, "times_left": body["times_left"], "problems": cut(&body["problems"], 700) }));
        }
        if kind == kinds::REFUSAL && refused.len() < 60 {
            let body = quoted();
            refused.push(json!({ "entry": n, "session": session, "rule": body["rule"], "why": cut(&body["why"], 200) }));
        }
        if kind == kinds::MAP_PROPOSED || kind == kinds::MAP_CHANGE_REFUSED {
            let body = quoted();
            if kind == kinds::MAP_CHANGE_REFUSED || body["problems"].as_array().is_some_and(|p| !p.is_empty()) {
                not_written.push(json!({ "entry": n, "kind": kind, "session": body["session"], "problems": cut(&body["problems"], 700) }));
            }
        }
    }
    let all: Vec<Value> = order.iter().filter_map(|s| sessions.get(s).cloned()).collect();
    let mut shown: Vec<Value> = all.iter().filter(|s| s["started_at_entry"].as_u64().unwrap_or(0) >= from).take(150).cloned().collect();
    for s in &mut shown {
        let id = s["session"].as_str().unwrap_or("").to_string();
        if let Some(n) = last_report.get(&id) {
            s["outcome"] = whole(*n)["body"]["outcome"].clone();
        }
        if let Some(n) = last_end.get(&id) {
            let body = whole(*n)["body"].clone();
            s["how_it_ended"] = body["cause"].clone();
            s["turns"] = body["tokens"]["turns"].clone();
            s["seconds"] = json!(body["tokens"]["ms"].as_u64().map(|ms| ms / 1000));
        }
    }
    Ok(json!({
        "entries": views.len(),
        "of_each_kind": by_kind,
        "marked_for_a_retro": marked,
        "for_the_retro": for_the_retro,
        "runners_sent_back_with_what_did_not_hold": sent_back,
        "reports_given_back_as_they_were_handed_in": given_back,
        "the_gate_did_not_write": not_written,
        "calls_refused": refused,
        "sessions": shown,
        "more_sessions_from": all.iter().filter(|s| s["started_at_entry"].as_u64().unwrap_or(0) >= from).nth(150).map(|s| s["started_at_entry"].clone()),
        "note": "Ask again with `session` to read one session call by call, with `kind` to read every entry of one kind, or with `entry` to read one entry in full. `from` is an entry number to start at. Evidence is named by entry number.",
    }))
}

/// What a session was told when it started: its memory, which holds its role's rules and what each WorkBook
/// added. It is kept once by its hash, in the Gate's folder, and outlives the Runner's own file.
pub fn memory_of(entries: &[Value], dir: &std::path::Path, session: &str) -> Result<Value, String> {
    memory_from(entries.iter().filter(|e| e["session"] == session && e["kind"] == kinds::TASK).cloned(), dir, session)
}

/// `memory_of`, from the record as the Ledger holds it now.
pub fn memory_in(l: &crate::ledger::Ledger, session: &str) -> Result<Value, String> {
    Held::of(l).memory(session)
}

fn memory_from(mut tasks: impl Iterator<Item = Value>, dir: &std::path::Path, session: &str) -> Result<Value, String> {
    let task = tasks.find(|e| e["body"]["guidance"]["snapshot"].is_string()).ok_or_else(|| format!("the record has no task for a session called {session} that says what its memory was. A session that was resumed kept the memory of the one it was resumed from"))?;
    let kept_at = task["body"]["guidance"]["snapshot"].as_str().unwrap_or("");
    if !kept_at.starts_with("memory/") || kept_at.contains("..") || kept_at.contains('\\') {
        return Err("the record names no memory kept for that session".into());
    }
    let text = std::fs::read_to_string(dir.join(kept_at)).map_err(|_| "the memory kept for that session is not there".to_string())?;
    Ok(json!({ "session": session, "role": task["body"]["role"]["name"], "workbooks_given": task["body"]["guidance"]["units"], "memory": text }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(n: u64, session: &str, kind: &str, body: Value) -> Value {
        json!({ "n": n, "when": n * 10, "session": session, "kind": kind, "body": body })
    }

    // shows: ledger:shows-a-runner-the-record
    #[test]
    fn the_record_is_given_in_four_sizes_and_what_was_sent_back_is_said_first() {
        let long = "x".repeat(5000);
        let log = vec![
            entry(1, "gate", kinds::START, json!({})),
            entry(2, "mapper-2", kinds::TASK, json!({ "role": { "name": "mapper" }, "session": "fresh", "task": "Propose the parts." })),
            entry(3, "mapper-2", kinds::CALL, json!({ "tool": "read", "args": { "path": "a.cpp" } })),
            entry(4, "mapper-2", kinds::REFUSAL, json!({ "rule": "7.4", "why": "not in your read set" })),
            entry(5, "mapper-2", kinds::REPORT, json!({ "outcome": "mapped", "said": long })),
            entry(6, "mapper-2", kinds::END, json!({ "cause": "the report was accepted", "tokens": { "turns": 4, "ms": 31000 } })),
            entry(7, "library", kinds::MAP_PROPOSED, json!({ "session": "mapper-2", "problems": ["A connection joins Glad to itself."] })),
            entry(8, "mapper-8", kinds::TASK, json!({ "role": { "name": "mapper" }, "session": "resumed", "resumed_from": "mapper-2", "task": "The Gate held your report against the files, and did not keep it.\n\n- A connection joins Glad to itself." })),
            entry(9, "mapper-8", kinds::MARK_FOR_A_RETRO, json!({ "why": "refusals" })),
            entry(10, "mapper-8", kinds::REPORT_GIVEN_BACK, json!({ "problems": ["A connection joins Glad to itself."], "times_left": 2 })),
        ];
        let over = asked(&log, &json!({})).unwrap();
        assert_eq!(over["entries"], 10);
        assert_eq!(over["reports_given_back_as_they_were_handed_in"], json!([{ "entry": 10, "session": "mapper-8", "times_left": 2, "problems": ["A connection joins Glad to itself."] }]));
        assert_eq!(over["runners_sent_back_with_what_did_not_hold"][0]["resumed_from"], "mapper-2");
        assert!(over["runners_sent_back_with_what_did_not_hold"][0]["told"].as_str().unwrap().contains("Glad to itself"));
        assert_eq!(over["the_gate_did_not_write"][0]["entry"], 7);
        assert_eq!(over["marked_for_a_retro"][0]["entry"], 9);
        assert_eq!(over["sessions"][0], json!({ "session": "mapper-2", "started_at_entry": 2, "role": "mapper", "ticket": null, "resumed_from": null, "task": "Propose the parts.", "calls": 1, "refusals": 1, "outcome": "mapped", "how_it_ended": "the report was accepted", "turns": 4, "seconds": 31 }));
        // One session, call by call. A long report is cut, and says how to read all of it.
        let one = asked(&log, &json!({ "session": "mapper-2" })).unwrap();
        assert_eq!(one["entries"].as_array().unwrap().len(), 5);
        assert!(one["entries"][3]["body"].as_str().unwrap().contains("more characters; ask for the entry by its number"));
        // One kind, and one entry in full.
        assert_eq!(asked(&log, &json!({ "kind": kinds::REFUSAL })).unwrap()["entries"][0]["n"], 4);
        assert_eq!(asked(&log, &json!({ "entry": 5 })).unwrap()["body"]["said"].as_str().unwrap().len(), 5000);
        // What is not there is said, with what is.
        assert!(asked(&log, &json!({ "entry": 99 })).unwrap_err().contains("has no entry 99"));
        assert!(asked(&log, &json!({ "kind": "no such kind" })).unwrap_err().contains("The kinds it has are"));
        assert!(asked(&log, &json!({ "session": "nobody" })).unwrap_err().contains("nothing from a session called nobody"));
    }
}
