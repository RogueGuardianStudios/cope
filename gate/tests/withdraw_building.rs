//! Withdrawing a ticket that is being built: E1 of the spec "The first pass of fixes from the walk", for a ticket a
//! Runner is on, with the shape the plan's decision 3 gives the act. The user is asked first; then the ticket's
//! Runners are stopped, their work is dropped, a step under way on it ends, and the ticket is withdrawn with what
//! waits on it. The record keeps the user's words and the list.
//!
//! Every Runner here is the stand-in agent host on a made-up project, and every call is the Orc's own tool.

mod common;
use common::world::*;
use cope_gate::gate::{lock, Session};
use cope_gate::guard::Limits;
use cope_gate::names::{kinds, states};
use cope_gate::tracker::Tickets;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The user's words, as the Orc passes them on.
const WORDS: &str = "stop that one, withdraw it and what waits on it";

/// One call of the Orc's, as the Orc makes it: what it was told, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).unwrap()["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn state(w: &World, name: &str) -> String {
    w.store.get(name).unwrap()["state"].as_str().unwrap().to_string()
}

/// A ticket of plan 1 that waits on `on`, approved.
fn approved(w: &World, title: &str, on: &[&str]) -> String {
    let name = w.store.create(title, &format!("what {title} delivers"), &json!({ "checks": [{ "program": HOST, "args": [] }], "paths": ["src/**"], "plan": 1, "blocked_by": on })).unwrap();
    for b in on {
        w.store.blocks(&name, b).unwrap();
    }
    w.store.approve(&[name.clone()]).unwrap();
    name
}

/// A builder that writes a file and then works on for a long while, far longer than any test waits.
fn working() -> Value {
    json!([write("src/made.txt", "begun\n"), { "sleep_ms": 120000 }, report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))])
}

/// Wait until a file is there: the Runner has begun its work.
fn until_there(at: &Path) {
    let end = Instant::now() + Duration::from_secs(30);
    while !at.is_file() {
        assert!(Instant::now() < end, "{} was never written", at.display());
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn root_of(w: &World, session: &str) -> PathBuf {
    lock(&w.shared).session(session).unwrap().limits.root.clone()
}

fn file_of(w: &World, session: &str) -> PathBuf {
    w.project.join(".cope").join("seat").join(cope_gate::dispatch::memory_name(session))
}

/// Whether a session is open: not ended, and not closed.
fn open(w: &World, session: &str) -> bool {
    let g = lock(&w.shared);
    let s = g.session(session).unwrap();
    !s.ended && !s.closed
}

fn recorded(w: &World, kind: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kind).map(|e| e["body"].clone()).collect()
}

// E1: "While it is being built the user is asked first; then its Runners are stopped and their work is dropped.
// Tickets that wait on it are shown to the user and withdrawn with it." Ticket 16: "a step under way on it ends".
// Decision 3: a ticket with a Runner on it is withdrawn "only by a call that carries the user's words given after
// that list". E1: "The record keeps the user's words and the list."
#[test]
fn a_ticket_being_built_in_a_step_goes_only_after_the_list_and_then_its_runners_work_and_step_end() {
    let w = world("wb-step");
    let a = approved(&w, "A", &[]);
    let b = approved(&w, "B", &[&a]);
    let (started, refused) = orc(&w, "start_step", json!({ "pattern": "build", "ticket": a, "notes": { "builder": format!("<<<standin {} standin>>>", working()) } }));
    assert!(!refused, "{started}");
    let step = started["step"].as_str().unwrap().to_string();
    let builder = {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(s) = lock(&w.shared).runs[&step].sessions.get("builder").cloned() {
                break s;
            }
            assert!(Instant::now() < end, "the builder was never started");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let worktree = root_of(&w, &builder);
    until_there(&worktree.join("src").join("made.txt"));
    assert_eq!(state(&w, &a), states::BUILDING);

    // Not withdrawn before the user's word: without words, only the list, which names the Runner on it.
    let (listed, refused) = orc(&w, "withdraw", json!({ "ticket": a }));
    assert!(!refused, "{listed}");
    assert_eq!(listed["withdrawn"], false, "{listed}");
    assert_eq!(listed["list"]["being_built"], json!([{ "ticket": a, "runners": [builder] }]), "{listed}");
    assert_eq!(listed["list"]["tickets"].as_array().unwrap().iter().map(|t| t["ticket"].clone()).collect::<Vec<_>>(), vec![json!(a), json!(b)], "{listed}");
    // With the user's words but no list named: a ticket being built never goes at once.
    let (again, _) = orc(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS }));
    assert_eq!(again["withdrawn"], false, "{again}");
    assert_eq!((state(&w, &a), state(&w, &b)), (states::BUILDING.to_string(), states::BLOCKED.to_string()), "nothing was withdrawn");
    assert!(open(&w, &builder), "its Runner works on");
    assert!(worktree.is_dir(), "its work is there");
    assert!(lock(&w.shared).runs[&step].ended.is_none(), "its step goes on");

    // The user's words after the list, naming it: the Runner is ended, the work is gone, the step has ended, and
    // the ticket reads 'withdrawn' with what waits on it.
    let (went, refused) = orc(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS, "shown": listed["shown"] }));
    assert!(!refused, "{went}");
    assert_eq!(went["withdrawn"], true, "{went}");
    let cause = w.ended(&builder);
    assert!(!cause.is_empty());
    {
        let g = lock(&w.shared);
        let s = g.session(&builder).unwrap();
        assert!(s.ended && s.closed, "the builder is ended");
        assert!(s.report.is_none(), "it was stopped before it handed anything in");
    }
    assert!(!worktree.exists(), "the builder's worktree is gone: {}", worktree.display());
    assert!(!cope_gate::git::has(&w.project, &format!("cope/{builder}")), "the builder's branch is gone");
    assert!(!file_of(&w, &builder).is_file(), "its session is closed for good");
    let (ended, refused) = orc(&w, "wait_for_step", json!({ "step": step }));
    assert!(!refused, "{ended}");
    assert_eq!(ended["outcome"], states::WITHDRAWN, "the step has ended: {ended}");
    assert_eq!((state(&w, &a), state(&w, &b)), (states::WITHDRAWN.to_string(), states::WITHDRAWN.to_string()));
    let (here, _) = orc(&w, "where_am_i", json!({}));
    let of = |t: &str| here["tickets"].as_array().unwrap().iter().find(|x| x["ticket"] == t).unwrap()["state"].clone();
    assert_eq!(of(&a), states::WITHDRAWN, "{here}");

    let kept = recorded(&w, kinds::TICKETS_WITHDRAWN);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["users_words"], WORDS);
    assert_eq!(kept[0]["list"], listed["list"], "the list the user was shown");
    // Nothing is closed by force: the ticket was never landed.
    let why = cope_gate::land::land(&w.shared, &a, &builder, "checker-1", "reviewer-1").unwrap_err();
    assert!(why.contains(states::WITHDRAWN), "{why}");
}

// E1: "its Runners are stopped", for a Runner stopped the moment it was started, before its host's process is
// known: it is not left to work on, and is closed well within what it was told to sleep. And once the withdrawal
// has returned, what it stopped has closed and its work is gone, with nothing waited for.
#[test]
fn a_runner_withdrawn_the_moment_it_was_started_is_stopped_and_does_not_work_on() {
    let w = world("wb-at-once");
    let a = approved(&w, "A", &[]);
    // Far longer than any wait here.
    let sleeping = || json!([{ "sleep_ms": 120000 }, report(json!({ "outcome": "done", "files_changed": [] }))]);
    let why = "stopped the moment it was started";
    let host_known = |g: &cope_gate::gate::Gate, id: &str| g.session(id).unwrap().host.is_some();

    // The gap reached on purpose: straight after the Runner is started, and while the Gate is held, its host's
    // process is not yet known, and it is stopped then, under that same holding. The stop is the one the Orc's
    // `stop` and the withdrawal both make; neither can be called while the Gate is held, since each holds it
    // itself. Where the host was known already, that Runner is stopped and a fresh one tried.
    let (first, stopped_at) = loop {
        let id = w.start("builder", Some(&a), None, sleeping());
        let mut g = lock(&w.shared);
        let known = host_known(&g, &id);
        cope_gate::dispatch::stop(&mut g, &id, why);
        let at = Instant::now();
        drop(g);
        if !known {
            break (id, at);
        }
        w.ended(&id);
    };
    // Nothing else stops it from here on, so it closes well within its sleep only if the Gate ended its host
    // when that host became known.
    let end = stopped_at + Duration::from_secs(20);
    while !lock(&w.shared).session(&first).unwrap().closed {
        assert!(Instant::now() < end, "{first} was left to work on after it was stopped before its host was known");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(lock(&w.shared).session(&first).unwrap().report.is_none());
    let first_worktree = root_of(&w, &first);

    // Whether a real Runner's host is still unknown when the withdrawal stops it, and still not closed when the
    // withdrawal would stop waiting, the test cannot hold to: the Runner's own thread races the act. So beside it
    // the ticket has one more Runner, made up, that is in just that state: on the ticket, with its own worktree
    // and branch, and no host known. Like a Runner whose host is launched late, it closes some seconds after it
    // is stopped; a thread of the test's own plays the part of its run, closing it then, as the Gate does.
    let late = "builder-late";
    let late_worktree = w.project.join(".cope").join("worktrees").join(late);
    cope_gate::git::run(&w.project, &["worktree", "add", "-q", "-b", &format!("cope/{late}"), &late_worktree.to_string_lossy(), "HEAD"]).unwrap();
    {
        let mut s = Session::new(late, "builder", Limits { root: late_worktree.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] });
        s.ticket = Some(a.clone());
        lock(&w.shared).sessions.insert("secret-late".into(), s);
    }
    let closer = {
        let shared = w.shared.clone();
        std::thread::spawn(move || {
            let end = Instant::now() + Duration::from_secs(60);
            while !lock(&shared).session(late).unwrap().ended {
                if Instant::now() > end {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            std::thread::sleep(Duration::from_secs(5));
            let mut g = lock(&shared);
            let s = g.session_mut(late).unwrap();
            s.closed = true;
            s.cause.get_or_insert_with(|| "its host ended late".into());
            drop(g);
            shared.1.notify_all();
        })
    };

    // A Runner on the ticket withdrawn the moment it was started: the list is asked for at once, and the
    // withdrawal is made while the host is still not known, as far as the test can see. Where it was known
    // already, that Runner is stopped and a fresh one tried, and the list asked for again.
    let (builder, listed) = loop {
        let id = w.start("builder", Some(&a), None, sleeping());
        let (listed, _) = orc(&w, "withdraw", json!({ "ticket": a }));
        let mut g = lock(&w.shared);
        if !host_known(&g, &id) {
            break (id, listed);
        }
        cope_gate::dispatch::stop(&mut g, &id, why);
        drop(g);
        w.ended(&id);
    };
    let worktree = root_of(&w, &builder);
    assert!(worktree.is_dir(), "{}", worktree.display());
    let (went, refused) = orc(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS, "shown": listed["shown"] }));
    assert!(!refused && went["withdrawn"] == true, "{went}");
    // Straight after the withdrawal returns, with no waiting: what it stopped has closed, and its work is gone.
    {
        let g = lock(&w.shared);
        let s = g.session(&builder).unwrap();
        assert!(s.closed, "{builder} had not closed when the withdrawal returned");
        assert!(s.report.is_none());
    }
    assert!(!worktree.exists(), "the builder's worktree is gone: {}", worktree.display());
    assert!(!cope_gate::git::has(&w.project, &format!("cope/{builder}")), "the builder's branch is gone");
    assert!(!first_worktree.exists(), "the first builder's worktree is gone: {}", first_worktree.display());
    assert!(!cope_gate::git::has(&w.project, &format!("cope/{first}")), "the first builder's branch is gone");
    // And the one whose host was not known when it was stopped was waited for until it had closed, and only then
    // was its work dropped.
    assert!(lock(&w.shared).session(late).unwrap().closed, "{late}, stopped before its host was known, had not closed when the withdrawal returned");
    assert!(!late_worktree.exists(), "its worktree is gone: {}", late_worktree.display());
    assert!(!cope_gate::git::has(&w.project, &format!("cope/{late}")), "its branch is gone");
    closer.join().unwrap();
    assert_eq!(state(&w, &a), states::WITHDRAWN);
}

// The same for a Runner on the ticket that no step started: it is stopped, its work dropped, and its one file goes
// with it, since a session whose ticket has been withdrawn is closed for good (the plan's decision 1).
#[test]
fn a_runner_on_the_ticket_outside_a_step_is_stopped_its_work_dropped_and_its_file_removed() {
    let w = world("wb-alone");
    let a = approved(&w, "A", &[]);
    let builder = w.start("builder", Some(&a), None, working());
    let worktree = root_of(&w, &builder);
    until_there(&worktree.join("src").join("made.txt"));

    let (listed, _) = orc(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS }));
    assert_eq!(listed["withdrawn"], false, "one with a Runner on it is never withdrawn at once: {listed}");
    assert!(open(&w, &builder));
    let (went, refused) = orc(&w, "withdraw", json!({ "ticket": a, "users_words": WORDS, "shown": listed["shown"] }));
    assert!(!refused && went["withdrawn"] == true, "{went}");
    w.ended(&builder);
    assert!(!worktree.exists(), "the work is gone");
    assert!(!cope_gate::git::has(&w.project, &format!("cope/{builder}")));
    assert!(!file_of(&w, &builder).is_file(), "the file of a session whose ticket is withdrawn is removed");
    assert_eq!(state(&w, &a), states::WITHDRAWN);
}
