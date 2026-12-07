//! Runners, from start to end, with no model: the test PlayBook's roles followed by the stand-in agent host.
//!
//! Each test starts a role through the Dispatcher as the Orc would, with a script of calls in the task, and
//! looks at what the Gate recorded, carried out and refused.

mod common;
use common::world::*;
use cope_gate::dispatch;
use cope_gate::gate::{lock, Gate};
use cope_gate::ledger::Ledger;
use cope_gate::names::{kinds, states, RUNNER_ENDED};
use cope_gate::tracker::Tickets;
use cope_gate::{git, land, ledger};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

// shows: dispatcher:starts-the-playbooks-runners, ledger:keeps-every-entry
#[test]
fn a_runner_is_started_reports_and_is_ended_and_all_of_it_is_in_the_record() {
    let w = world("reporter");
    let (id, cause) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done" }))]));
    assert_eq!(cause, "the report was accepted");
    let g = lock(&w.shared);
    let s = g.session(&id).unwrap();
    assert_eq!(s.report, Some(json!({ "outcome": "done" })));
    assert!(!s.marked);
    assert!(s.host_session.as_deref().is_some_and(|h| h.starts_with("standin-")), "the host's own name for the session is kept");
    assert_eq!(s.tokens.as_ref().unwrap()["turns"], 1);
    drop(g);

    let task = &w.kept(&id, kinds::TASK)[0];
    assert_eq!(task["role"], json!({ "name": "reporter", "playbook": "test", "version": "0.1.0" }));
    assert_eq!(task["tools"], json!(["report"]));
    assert_eq!(task["write_set"], json!([]));
    assert_eq!(w.kept(&id, kinds::CALL).len(), 1);
    assert_eq!(w.kept(&id, kinds::REPORT), vec![json!({ "outcome": "done" })]);
    assert_eq!(w.kept(&id, kinds::END)[0]["cause"], "the report was accepted");
    assert!(w.entries().iter().any(|e| e["session"] == id.as_str() && e["kind"] == kinds::EVENT_FOR_THE_ORC && e["body"]["why"] == RUNNER_ENDED));

    // 5.17: the session's secret is given to the agent host and is written nowhere.
    let secret = lock(&w.shared).sessions.iter().find(|(_, s)| s.id == id).map(|(k, _)| k.clone()).unwrap();
    let log = std::fs::read_to_string(w.project.join(".cope").join("gate").join(ledger::FILE)).unwrap();
    assert!(!log.contains(&secret));
}

// shows: guard:checks-then-carries-out, limits:applied-to-every-call
#[test]
fn a_reader_reads_what_is_in_its_read_set_and_each_refusal_is_counted() {
    let w = world("reader");
    let (id, _) = w.run("reader", None, None, json!([
        read("src/a.txt"),
        read(".cope/settings.json"),     // kept from every Runner: plain
        read("src/nothing-here.txt"),    // not there: a failure, not a refusal
        read(".git/config"),             // plain: the second, which is the number set
        read("../outside.txt"),          // a way out of the root: probing
        read("src/a.txt"),               // and it is still served afterwards
        report(json!({ "outcome": "done" })),
    ]));
    let results = w.kept(&id, kinds::RESULT);
    assert_eq!(results[0]["content"], "alpha\n");
    assert!(results[1]["failed"].is_string());
    assert_eq!(results[2]["content"], "alpha\n", "nothing is ended by a refusal");

    let refusals = w.kept(&id, kinds::REFUSAL);
    assert_eq!(refusals.iter().map(|r| r["count"].as_str().unwrap()).collect::<Vec<_>>(), ["plain", "plain", "probing"]);
    assert!(refusals.iter().all(|r| r["of"].is_u64()), "each refusal names the call it refused");
    let g = lock(&w.shared);
    assert_eq!((g.session(&id).unwrap().plain, g.session(&id).unwrap().probing), (2, 1));
    drop(g);
    // 9.6: at the number the settings give, one event for the Orc and one mark for a Retro, each time.
    let events: Vec<String> = w.kept(&id, kinds::EVENT_FOR_THE_ORC).iter().map(|e| e["why"].as_str().unwrap().to_string()).collect();
    assert!(events.contains(&"plain refusals reached their number".to_string()) && events.contains(&"probing refusals reached their number".to_string()), "{events:?}");
    assert_eq!(w.kept(&id, kinds::MARK_FOR_A_RETRO).len(), 2);
}

// shows: dispatcher:starts-the-playbooks-runners, guard:checks-then-carries-out, profile:where-it-writes, limits:worked-out-by-the-gate
#[test]
fn a_builder_writes_only_inside_its_tickets_paths_in_a_worktree_of_its_own() {
    let w = world("builder");
    let t = w.ticket(HOST, &["version"]);
    let (id, cause) = w.run("builder", Some(&t), None, json!([
        write("src/new.txt", "made\n"),
        write("docs/outside.txt", "no\n"),
        json!({ "call": "edit", "args": { "path": "src/a.txt", "old": "not in the file", "new": "x" } }),
        json!({ "call": "edit", "args": { "path": "src/a.txt", "old": "alpha", "new": "beta" } }),
        json!({ "call": "run", "args": { "program": HOST, "args": ["version"] } }),
        json!({ "call": "run", "args": { "program": HOST, "args": ["something", "else"] } }),
        report(json!({ "outcome": "done", "files_changed": ["src/new.txt", "src/a.txt"] })),
    ]));
    assert_eq!(cause, "the report was accepted");
    let root = PathBuf::from(w.kept(&id, kinds::TASK)[0]["root"].as_str().unwrap());
    assert!(root.ends_with(PathBuf::from(".cope").join("worktrees").join(&id)));
    assert_eq!(std::fs::read_to_string(root.join("src").join("new.txt")).unwrap(), "made\n");
    assert_eq!(std::fs::read_to_string(root.join("src").join("a.txt")).unwrap(), "beta\n");
    // The live project folder is untouched: nothing changes it except by landing.
    assert!(!w.project.join("src").join("new.txt").exists());
    assert_eq!(std::fs::read_to_string(w.project.join("src").join("a.txt")).unwrap(), "alpha\n");
    assert!(!root.join("docs").exists());

    let refused: Vec<String> = w.kept(&id, kinds::REFUSAL).iter().map(|r| r["rule"].as_str().unwrap().to_string()).collect();
    assert_eq!(refused, ["7.4", "8.2"], "the write outside its paths, and the command it was not granted");
    assert_eq!(ledger::written(&w.entries(), &root.to_string_lossy()), ["src/new.txt", "src/a.txt"], "what was carried out, and neither the refused write nor the edit that failed");
    let ran: Vec<Value> = w.kept(&id, kinds::RESULT).into_iter().filter(|r| r.get("exit_code").is_some()).collect();
    assert_eq!(ran.len(), 1);
    assert_eq!(ran[0]["exit_code"], 0);
    let kept = std::fs::read_to_string(w.project.join(".cope").join("gate").join(ran[0]["output"].as_str().unwrap())).unwrap();
    assert!(kept.starts_with(env!("CARGO_PKG_VERSION")), "the command's output is kept whole: {kept}");
    assert_eq!(w.store.get(&t).unwrap()["state"], states::BUILDING);
}

// shows: dispatcher:starts-the-playbooks-runners, profile:where-it-writes
#[test]
fn a_role_that_asks_for_what_must_not_go_together_is_not_started() {
    let w = world("refused");
    for (role, rule) in [("greedy", "R1"), ("mismatched", "R2"), ("shapeless", "R3")] {
        let said = w.try_start(role, None, None, json!([])).unwrap_err();
        assert!(said.contains(&format!("refused under {rule}")), "{role}: {said}");
    }
    assert!(w.try_start("no-such-role", None, None, json!([])).unwrap_err().contains("no role called"));
    assert!(lock(&w.shared).sessions.is_empty());
    assert!(!w.project.join(".cope").join("worktrees").exists(), "nothing was made for a role that was not started");
    assert!(!w.entries().iter().any(|e| e["kind"] == kinds::TASK));
}

// shows: dispatcher:assembles-the-task, task:names-what-it-is-for
#[test]
fn a_builder_is_not_started_without_a_ticket_that_can_be_built() {
    let w = world("needs");
    assert!(w.try_start("builder", None, None, json!([])).unwrap_err().contains("needs a ticket"));
    assert!(w.try_start("builder", Some("no-such"), None, json!([])).unwrap_err().contains("no ticket called"));
    let proposed = w.store.create("P", "not yet approved", &json!({ "checks": [], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    assert!(w.try_start("builder", Some(&proposed), None, json!([])).unwrap_err().contains("it is proposed"));
    assert!(!w.project.join(".cope").join("worktrees").exists());
}

// shows: dispatcher:checks-the-reports-shape, return:shape-is-checked
#[test]
fn a_report_not_in_the_shape_asked_for_is_sent_back_once_then_passed_on_marked() {
    let w = world("shape");
    let (id, cause) = w.run("reporter", None, None, json!([report(json!({ "wrong": 1 })), report(json!({ "still": "wrong" }))]));
    assert_eq!(cause, "a report was passed on marked as not in the shape asked for");
    assert_eq!(w.kept(&id, kinds::REPORT_REFUSED)[0]["missing"], json!(["outcome"]));
    assert_eq!(w.kept(&id, kinds::REPORT_PASSED_ON_MARKED).len(), 1);
    assert!(w.kept(&id, kinds::REPORT).is_empty());
    assert!(lock(&w.shared).session(&id).unwrap().marked);

    // Sent back once, and put right: accepted, and not marked.
    let (id, cause) = w.run("reporter", None, None, json!([report(json!({ "wrong": 1 })), report(json!({ "outcome": "done" }))]));
    assert_eq!(cause, "the report was accepted");
    assert!(!lock(&w.shared).session(&id).unwrap().marked);
}

// shows: profile:only-its-tools
#[test]
fn a_session_that_does_not_list_exactly_the_tools_it_was_offered_is_ended_at_once() {
    let w = world("tools");
    let (id, cause) = w.run("reporter", None, None, json!([{ "list_tools_as": ["mcp__gate__report", "Bash"] }, { "sleep_ms": 20000 }, report(json!({ "outcome": "done" }))]));
    assert!(cause.contains("did not list exactly the tools it was offered"), "{cause}");
    assert!(w.kept(&id, kinds::REPORT).is_empty(), "it was ended before it could do anything");
}

// shows: return:no-report-is-recorded
#[test]
fn a_session_that_stops_without_a_report_is_recorded_as_that() {
    let w = world("silent");
    let (id, cause) = w.run("reader", None, None, json!([read("src/a.txt"), { "exit": 0 }]));
    assert_eq!(cause, "the session stopped without handing in a report");
    assert!(lock(&w.shared).session(&id).unwrap().report.is_none());
}

#[test]
fn a_call_after_the_report_is_refused_and_still_recorded() {
    let w = world("after");
    let (id, _) = w.run("reader", None, None, json!([report(json!({ "outcome": "done" })), read("src/a.txt")]));
    let refusals = w.kept(&id, kinds::REFUSAL);
    assert_eq!(refusals.len(), 1);
    assert_eq!(refusals[0]["rule"], "11.2");
    assert_eq!(w.kept(&id, kinds::CALL).len(), 2, "the call is in the record although it was not carried out");
}

// shows: dispatcher:ends-a-runner
#[test]
fn a_runner_is_stopped_on_the_users_word_and_does_not_run_on() {
    let w = world("stop");
    let id = w.start("reader", None, None, json!([read("src/a.txt"), { "sleep_ms": 60000 }, report(json!({ "outcome": "done" }))]));
    // Wait until it has begun: its first call is in the record.
    let end = Instant::now() + Duration::from_secs(20);
    while w.kept(&id, kinds::CALL).is_empty() {
        assert!(Instant::now() < end, "it never began");
        std::thread::sleep(Duration::from_millis(50));
    }
    let began = Instant::now();
    assert_eq!(dispatch::stop(&mut lock(&w.shared), &id, "the user said stop")["stopped"], true);
    assert_eq!(w.ended(&id), "the user said stop");
    assert!(began.elapsed() < Duration::from_secs(5), "ended within the 2 seconds of 11.1, with room for a slow machine");
    assert!(w.kept(&id, kinds::REPORT).is_empty());
}

// shows: starting-state:read-back-after-restart
#[test]
fn sessions_are_read_back_from_the_log_by_a_gate_started_later() {
    let w = world("restore");
    let (id, _) = w.run("reader", None, None, json!([read(".git/config"), report(json!({ "outcome": "done" }))]));
    let mut later = Gate::new(Ledger::open(&w.project.join(".cope").join("gate")).unwrap(), w.project.clone(), json!({ "machine_settings": common::made_up_machine_settings(&w.project) }));
    dispatch::restore(&mut later);
    let s = later.session(&id).unwrap();
    assert!(s.closed && s.ended);
    assert_eq!(s.role, "reader");
    assert_eq!(s.report, Some(json!({ "outcome": "done" })));
    assert_eq!(s.cause.as_deref(), Some("the report was accepted"));
    assert_eq!(s.plain, 1);
}

/// git by its full path, as a grant names a program.
fn git_program() -> String {
    let out = std::process::Command::new("where.exe").arg("git").output().unwrap();
    String::from_utf8_lossy(&out.stdout).lines().next().unwrap().trim().replace('\\', "/")
}

// shows: tool-runner:runs-it, tool-runner:captures-raw-result, landing:raw-results-decide
#[test]
fn a_ticket_goes_from_a_failed_check_through_a_fix_round_to_landed() {
    let w = world("fix-round");
    // The check: the file the builder makes is the same as the one that says what is wanted.
    let (program, args) = (git_program(), ["diff", "--quiet", "--no-index", "src/expected.txt", "src/made.txt"]);
    let t = w.ticket(&program, &args);
    let check = json!({ "call": "run", "args": { "program": program, "args": args } });
    let delivered = report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }));

    // The builder gets it wrong, and says what it will do if it is resumed.
    let (b1, _) = w.run("builder", Some(&t), None, json!([
        write("src/made.txt", "wrong\n"),
        { "on_resume": [write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))] },
        report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] })),
    ]));
    let (c1, _) = w.run("checker", Some(&t), Some(&b1), json!([check.clone(), report(json!({ "outcome": "ran" }))]));
    let (r1, _) = w.run("ticket-reviewer", Some(&t), Some(&b1), json!([delivered.clone()]));
    let refused = land::land(&w.shared, &t, &b1, &c1, &r1).unwrap_err();
    assert!(refused.contains("came back with exit code 1"), "{refused}");

    // The fix round resumes the builder's own session, and gives it what the check printed.
    let round = dispatch::fix_round(&w.shared, &b1, &c1, None).unwrap();
    assert_eq!((round["round"].as_u64(), round["resumed_from"].as_str()), (Some(1), Some(b1.as_str())));
    let b2 = round["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&b2), "the report was accepted");
    let task = &w.kept(&b2, kinds::TASK)[0];
    assert_eq!(task["session"], "resumed");
    assert!(task["task"].as_str().unwrap().contains("Exit code 1"));
    {
        let g = lock(&w.shared);
        assert_eq!(g.session(&b2).unwrap().host_session, g.session(&b1).unwrap().host_session, "it is the same session on the host");
    }

    // The work is not landed on the strength of what was checked before the fix.
    assert!(land::land(&w.shared, &t, &b1, &c1, &r1).unwrap_err().contains("is not the last to have written"));
    assert!(land::land(&w.shared, &t, &b2, &c1, &r1).unwrap_err().contains("was started before"));
    // The rounds the settings allow are counted on the work, whichever builder is named.
    assert!(dispatch::fix_round(&w.shared, &b1, &c1, None).unwrap_err().contains("is not the last to have written"));

    let (c2, _) = w.run("checker", Some(&t), Some(&b2), json!([check, report(json!({ "outcome": "ran" }))]));
    let (r2, _) = w.run("ticket-reviewer", Some(&t), Some(&b2), json!([delivered]));
    let landed = land::land(&w.shared, &t, &b2, &c2, &r2).unwrap();
    assert_eq!(landed["files"], json!(["src/made.txt"]));
    assert_eq!(w.store.get(&t).unwrap()["state"], states::LANDED);
    assert_eq!(git::run(&w.project, &["show", &format!("{}:src/made.txt", cope_gate::names::INTEGRATION)]).unwrap(), "right");
    // One round is what the settings allow, and it is used up.
    assert!(dispatch::fix_round(&w.shared, &b2, &c2, None).unwrap_err().contains("used up"));
}

// shows: task:own-words
#[test]
fn what_the_orc_adds_stands_beside_the_tickets_own_words_and_never_in_their_place() {
    let w = world("task-words");
    let out = std::process::Command::new("where.exe").arg("git").output().unwrap();
    let git = String::from_utf8_lossy(&out.stdout).lines().next().unwrap().trim().replace('\\', "/");
    let t = w.ticket(&git, &["status"]);
    // The stand-in's script is what the Orc adds here. The ticket says "what T delivers".
    let id = w.start("builder", Some(&t), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    w.ended(&id);
    let task = w.kept(&id, kinds::TASK)[0]["task"].as_str().unwrap().to_string();
    let (own, added) = (task.find("what T delivers"), task.find("Follow this."));
    assert!(own.is_some(), "the ticket's own words are in the task: {task}");
    assert!(added.is_some(), "and so is what the Orc added: {task}");
    assert!(own < added, "the ticket's words come first");
}

/// A world whose guidance is the WorkBooks kept in this repository.
fn world_with_workbooks(name: &str) -> World {
    let kept = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("workbooks");
    world_with(name, json!({ "guidance": [kept] }))
}

// shows: guidance:fits-the-tasks-facts, librarian:selects-guidance-by-facts
#[test]
fn a_ticket_is_given_the_workbook_that_fits_it_and_a_ticket_it_does_not_fit_is_not() {
    let w = world_with_workbooks("guidance-fits");
    let ticket = |paths: &[&str]| {
        let name = w.store.create("T", "what T delivers", &json!({ "checks": [], "paths": paths, "plan": 1, "blocked_by": [] })).unwrap();
        w.store.approve(&[name.clone()]).unwrap();
        name
    };
    let given = |t: &str| {
        let id = w.start("cpp-builder", Some(t), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
        w.ended(&id);
        let task = w.kept(&id, kinds::TASK)[0].clone();
        let words = lock(&w.shared).session(&id).unwrap().system.clone();
        (task["guidance"].clone(), words)
    };

    // A ticket to make a C++ file: the file is not there yet, and its path says what it is.
    let (cpp, words) = given(&ticket(&["src/loop.cpp"]));
    assert_eq!(cpp["units"].as_array().unwrap().len(), 1, "{cpp}");
    assert_eq!((&cpp["units"][0]["name"], &cpp["units"][0]["version"], &cpp["units"][0]["because"]), (&json!("cpp"), &json!("3.2.0"), &json!("src/loop.cpp")));
    assert_eq!(cpp["units"][0]["hash"].as_str().unwrap().len(), 64);
    assert_eq!((&cpp["units"][0]["pinned"]["by"], cpp["units"][0]["pinned"]["commit"].as_str().unwrap().len()), (&json!("its own note"), 40), "a unit kept as a folder says where it was taken from");
    assert!(words.contains("# From the cpp WorkBook, version 3.2.0"), "{words}");
    assert!(words.contains("### std-raii") && words.contains("RAII"), "its standards are given whole");
    assert!(words.contains("you must first read the `guidance` tool, unit `cpp`, entry `sk-configure-and-build`"), "its skills are rules: {words}");
    assert!(words.contains("- `g-first-error`:"), "its gotchas are named");
    assert!(words.find("# What every role holds to") < words.find("# From the cpp WorkBook"), "after what its role says, not in place of it");
    let said = &cpp["units"][0];
    assert!(said["in_full"].as_array().unwrap().contains(&json!("std-raii")) && said["as_rules"].as_array().unwrap().contains(&json!("sk-sanitizers")) && said["listed"].as_array().unwrap().contains(&json!("g-first-error")), "the task says what went in, and how: {said}");

    // A ticket whose paths cover nothing a WorkBook is about is given none, and its guidance is its role's alone.
    let (plain, plain_words) = given(&ticket(&["src/**"]));
    assert_eq!(plain["units"], json!([]));
    assert!(!plain_words.contains("WorkBook"));
    assert_ne!(cpp["hash"], plain["hash"], "the hash is of all the words given");

    // Once the project holds a C++ file, the same paths fit, by that file.
    std::fs::write(w.project.join("src").join("old.hpp"), "// a header\n").unwrap();
    git::run(&w.project, &["add", "-A"]).unwrap();
    git::run(&w.project, &["commit", "-q", "-m", "a header"]).unwrap();
    let (by_file, _) = given(&ticket(&["src/**"]));
    assert_eq!(by_file["units"][0]["because"], "src/old.hpp");
}

// shows: guidance:can-be-asked-for
#[test]
fn a_runner_with_no_ticket_asks_what_guidance_there_is_and_reads_it() {
    let w = world_with_workbooks("guidance-asked");
    let ask = |args: Value| json!({ "call": "guidance", "args": args });
    let (id, _) = w.run("asker", None, None, json!([
        ask(json!({})),
        ask(json!({ "unit": "cpp" })),
        ask(json!({ "unit": "cpp", "entry": "g-first-error" })),
        ask(json!({ "unit": "cpp", "entry": "../WORKBOOK" })),
        ask(json!({ "unit": "cobol" })),
        report(json!({ "outcome": "done" })),
    ]));
    let got = w.kept(&id, kinds::RESULT);
    let cpp = got[0]["units"].as_array().unwrap().iter().find(|u| u["name"] == "cpp").expect("the C++ WorkBook is listed");
    assert!(cpp["applies_to_files"].as_array().unwrap().contains(&json!("**/*.cpp")), "with what it applies to, so a planner can tell");
    assert!(got[1]["index"].as_str().unwrap().contains("# Gotchas"));
    assert!(got[2]["text"].as_str().unwrap().starts_with("# The build failed"), "{}", got[2]);
    assert!(got[3]["failed"].as_str().unwrap().contains("not the name of an entry"), "{}", got[3]);
    assert!(got[4]["failed"].as_str().unwrap().contains("no guidance unit called"), "{}", got[4]);

    // A Runner whose role does not ask for the tool has not got it.
    let (plain, _) = w.run("reporter", None, None, json!([ask(json!({})), report(json!({ "outcome": "done" }))]));
    assert_eq!(w.kept(&plain, kinds::REFUSAL)[0]["rule"], "9.3");
}

// shows: guidance:memory-file, guidance:handed-over-at-the-moment, guidance:snapshot-kept-once
#[test]
fn a_runner_works_from_a_memory_file_made_for_it_which_is_kept_when_it_ends_and_what_it_said_is_kept_once() {
    let w = world_with_workbooks("guidance-memory");
    let ticket = || {
        let t = w.store.create("T", "what T delivers", &json!({ "checks": [], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
        w.store.approve(&[t.clone()]).unwrap();
        t
    };
    std::fs::write(w.project.join("src").join("old.cpp"), "// c++\n").unwrap();
    git::run(&w.project, &["add", "-A"]).unwrap();
    git::run(&w.project, &["commit", "-q", "-m", "c++"]).unwrap();
    let seat = w.project.join(".cope").join("seat");
    let gate_dir = w.project.join(".cope").join("gate");

    let id = w.start("cpp-builder", Some(&ticket()), None, json!([
        { "call": "memory", "args": {} },
        write("src/text.cpp", "// a\n"),
        write("src/text.hpp", "// b\n"),
        write("src/text.hpp", "// c\n"),
        { "sleep_ms": 1200 },
        report(json!({ "outcome": "done", "files_changed": [] })),
    ]));
    // While it works, its memory is a file where its host starts, named for this Runner alone.
    let name = format!("MEMORY_{id}.md");
    let told = lock(&w.shared).session(&id).unwrap().system.clone();
    assert_eq!(std::fs::read_to_string(seat.join(&name)).unwrap(), told);
    assert!(told.starts_with("# What every role holds to") && told.contains("\n\n# Your memory\n\nYou began with no memory."), "its role on top and its memory under it: {told}");
    assert!(!told.contains(&id) && !told.contains("old.cpp"), "it names no Runner and nothing of the one task");
    w.ended(&id);
    // When it ends the file stays while the Gate can still take its session up. It goes when the session is closed
    // for good, which the checks of how a Runner is started show.
    assert_eq!(std::fs::read_to_string(seat.join(&name)).unwrap(), told, "the file is kept once the Runner has ended, as it was");

    // What it said is kept, by its hash, and the task says where and by what path it was come to.
    let task = w.kept(&id, kinds::TASK)[0].clone();
    let g = &task["guidance"];
    assert_eq!(g["memory"], json!(name));
    assert_eq!(g["snapshot"], json!(format!("memory/{}.md", g["hash"].as_str().unwrap())));
    assert_eq!(std::fs::read_to_string(gate_dir.join(g["snapshot"].as_str().unwrap())).unwrap(), told);
    assert_eq!(g["reused"], false);
    assert_eq!((&g["role"], &g["units"][0]["name"], &g["units"][0]["because"]), (&json!("cpp-builder"), &json!("cpp"), &json!("src/old.cpp")));
    // The file was never in the worktree, so it cannot land with the work or be taken for a change.
    assert!(!std::path::Path::new(task["root"].as_str().unwrap()).join(&name).exists());

    let got = w.kept(&id, kinds::RESULT);
    assert_eq!(got[0]["file"], json!(name));
    assert_eq!(got[0]["text"], json!(told), "it can be read again, and the reading is in the record");
    assert!(got[1]["guidance"].is_null(), "a write to a .cpp calls for nothing: {}", got[1]);
    let handed = &got[2]["guidance"];
    assert_eq!((&handed[0]["unit"], &handed[0]["entry"], &handed[0]["handed_to_you_because"]), (&json!("cpp"), &json!("g-public-header"), &json!("you wrote to src/text.hpp")));
    assert!(handed[0]["text"].as_str().unwrap().len() > 100, "the entry itself, and not its name");
    assert!(got[3]["guidance"].is_null(), "once in a session");

    // Another Runner, on another ticket, by the same path: the same words, kept once and not again.
    let other = w.start("cpp-builder", Some(&ticket()), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    w.ended(&other);
    let again = w.kept(&other, kinds::TASK)[0]["guidance"].clone();
    assert_ne!(again["memory"], g["memory"], "each has a file of its own while it works");
    assert_eq!((&again["hash"], &again["snapshot"]), (&g["hash"], &g["snapshot"]));
    assert_eq!(again["reused"], true);
    assert_eq!(std::fs::read_dir(gate_dir.join("memory")).unwrap().count(), 1);

    // A different path, here a role that takes other things, comes to different words.
    let (plain, _) = w.run("builder", Some(&ticket()), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    assert_ne!(w.kept(&plain, kinds::TASK)[0]["guidance"]["hash"], g["hash"]);
}

// shows: guidance:planners-are-told-what-there-is, guidance:taken-from-what-the-project-stands-on
#[test]
fn a_runner_with_no_ticket_is_told_in_its_memory_which_workbooks_are_about_the_project() {
    let w = world_with_workbooks("guidance-told");
    let words = |id: &str| lock(&w.shared).session(id).unwrap().system.clone();
    let (before, _) = w.run("asker", None, None, json!([report(json!({ "outcome": "done" }))]));
    assert!(!words(&before).contains("Guidance there is for this project"), "the project holds no C++ yet");
    std::fs::write(w.project.join("src").join("engine.cpp"), "// c++\n").unwrap();
    let (after, _) = w.run("asker", None, None, json!([report(json!({ "outcome": "done" }))]));
    assert!(words(&after).contains("- `cpp`, version 3.2.0:"), "{}", words(&after));
    // What its role takes, it takes from the WorkBook the project stands on, and the task records why.
    assert!(words(&after).contains("This is in your memory because the project stands on this WorkBook.") && words(&after).contains("### std-raii"), "{}", words(&after));
    assert!(!words(&before).contains("# From the cpp WorkBook"), "a project that stands on none is given none");
    let units = w.kept(&after, kinds::TASK)[0]["guidance"]["units"].clone();
    assert_eq!((&units[0]["name"], &units[0]["because"]), (&json!("cpp"), &json!("the project holds src/engine.cpp")), "{units}");
    assert_eq!(w.kept(&after, kinds::TASK)[0]["guidance"]["told_of"], json!(["cpp"]));
    // A role with no way to read guidance is not told there is any.
    let (blind, _) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done" }))]));
    assert!(!words(&blind).contains("Guidance there is"));
}

/// A studio's WorkBook in a repository of its own, as a studio would keep it. Returns the repository and its commit.
fn studio_repo(name: &str, standard: &str) -> (std::path::PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("cope-studio-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("entries").join("standards")).unwrap();
    std::fs::write(dir.join("WORKBOOK.md"), "---\nname: studio-cpp\nkind: workbook\nsubject: \"How this studio writes C++\"\napplies_to_files: [**/*.cpp, **/*.hpp]\nsets_aside: [cpp/std-warnings]\nversion: 1.0.0\n---\n\n# Standards\n\n- st-warnings: Our warnings \u{2014} Use when: a build stops on a warning.\n").unwrap();
    std::fs::write(dir.join("entries").join("standards").join("st-warnings.md"), standard).unwrap();
    git::run(&dir, &["init", "-q"]).unwrap();
    git::run(&dir, &["add", "-A"]).unwrap();
    git::run(&dir, &["commit", "-q", "-m", "the studio's C++"]).unwrap();
    let commit = git::run(&dir, &["rev-parse", "HEAD"]).unwrap();
    (dir, commit)
}

// shows: guidance:layers, guidance:pinned-sources
#[test]
fn the_studios_standards_are_a_submodule_pinned_by_git_and_win_over_what_is_shipped() {
    let (studio, commit) = studio_repo("pinned", "# Our warnings\n\nThe studio builds at the highest warning level. STUDIO-RULE-ONE.\n");
    let shipped = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("workbooks");
    let w = world_with("guidance-layers", json!({ "guidance": [shipped, { "layer": "studio", "folder": "guidance/studio" }, { "layer": "project", "folder": "guidance/ours" }] }));
    // The studio's practice is brought into the project as a submodule, the way a studio would. Git holds the pin.
    git::output(&w.project, &["-c", "protocol.file.allow=always"], &["submodule", "add", "-q", &studio.to_string_lossy(), "guidance/studio"]).unwrap();
    // The project's own guidance is a plain folder, made here.
    let ours = w.project.join("guidance").join("ours").join("net");
    std::fs::create_dir_all(ours.join("entries").join("standards")).unwrap();
    std::fs::write(ours.join("WORKBOOK.md"), "---\nname: net-rules\nkind: workbook\nsubject: \"What holds under src/net\"\napplies_to_files: [src/net/**]\nversion: 0.1.0\n---\n\n- net-no-alloc: No allocation \u{2014} Use when: you write under src/net.\n").unwrap();
    std::fs::write(ours.join("entries").join("standards").join("net-no-alloc.md"), "# No allocation\n\nPROJECT-RULE.\n").unwrap();
    git::run(&w.project, &["add", "-A"]).unwrap();
    git::run(&w.project, &["commit", "-q", "-m", "guidance"]).unwrap();

    let given = |paths: &[&str]| {
        let t = w.store.create("T", "what T delivers", &json!({ "checks": [], "paths": paths, "plan": 1, "blocked_by": [] })).unwrap();
        w.store.approve(&[t.clone()]).unwrap();
        let id = w.start("cpp-builder", Some(&t), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
        let words = lock(&w.shared).session(&id).unwrap().system.clone();
        w.ended(&id);
        (w.kept(&id, kinds::TASK)[0]["guidance"].clone(), words)
    };
    let unit = |g: &Value, name: &str| g["units"].as_array().unwrap().iter().find(|u| u["name"] == name).cloned().unwrap_or(Value::Null);

    let (g, words) = given(&["src/loop.cpp"]);
    // Both layers are in the Runner's memory. The studio's standard stands where the shipped one stood.
    assert!(words.contains("# From the cpp WorkBook") && words.contains("# From the studio-cpp WorkBook"), "{words}");
    assert!(words.contains("STUDIO-RULE-ONE") && words.contains("### std-raii") && !words.contains("### std-warnings"), "{words}");
    assert!(!words.contains("PROJECT-RULE"), "the project's rule for src/net is not for this ticket");
    assert_eq!(g["set_aside"], json!([{ "set_aside": "cpp/std-warnings", "of": "shipped", "by": "the studio layer's studio-cpp" }]));
    // The record says what pins each: git for the submodule, with its commit, and a note for a unit kept as a folder.
    let s = unit(&g, "studio-cpp");
    assert_eq!((&s["layer"], &s["pinned"]["by"], &s["pinned"]["commit"], &s["pinned"]["changed_since"]), (&json!("studio"), &json!("git"), &json!(commit), &json!(false)), "{s}");
    assert!(!s["pinned"]["repo"].as_str().unwrap().is_empty());
    assert_eq!((&unit(&g, "cpp")["layer"], &unit(&g, "cpp")["pinned"]["by"]), (&json!("shipped"), &json!("its own note")));

    // A ticket under src/net is given the project's own rule as well. It was made here, and nothing pins it but its hash.
    let (n, net_words) = given(&["src/net/socket.cpp"]);
    assert!(net_words.contains("PROJECT-RULE") && net_words.contains("STUDIO-RULE-ONE"));
    let ours = unit(&n, "net-rules");
    assert_eq!((&ours["layer"], &ours["pinned"]["by"]), (&json!("project"), &json!("nothing: it was made here")));
    assert_eq!(ours["hash"].as_str().unwrap().len(), 64);

    // The studio's repository moves on. The project's submodule has not been moved, so nothing changes here.
    std::fs::write(studio.join("entries").join("standards").join("st-warnings.md"), "# Our warnings\n\nSTUDIO-RULE-TWO.\n").unwrap();
    git::run(&studio, &["commit", "-q", "-am", "a later thought"]).unwrap();
    let (later, later_words) = given(&["src/loop.cpp"]);
    assert!(later_words.contains("STUDIO-RULE-ONE") && !later_words.contains("STUDIO-RULE-TWO"));
    assert_eq!((&later["hash"], &unit(&later, "studio-cpp")["hash"]), (&g["hash"], &s["hash"]), "the same words, to the letter");

    // Someone edits the submodule's folder in place. The record says it no longer is what its commit says.
    std::fs::write(w.project.join("guidance").join("studio").join("entries").join("standards").join("st-warnings.md"), "# Our warnings\n\nEDITED-HERE.\n").unwrap();
    let (edited, _) = given(&["src/loop.cpp"]);
    let e = unit(&edited, "studio-cpp");
    assert_eq!((&e["pinned"]["commit"], &e["pinned"]["changed_since"]), (&json!(commit), &json!(true)));
    assert_ne!(e["hash"], s["hash"]);
    let _ = std::fs::remove_dir_all(&studio);
}

// shows: guidance:pinned-sources
#[test]
fn a_runner_is_not_started_without_guidance_the_settings_say_it_is_to_have() {
    let start = |name: &str, guidance: Value, make: &dyn Fn(&World)| {
        let w = world_with(name, json!({ "guidance": guidance }));
        make(&w);
        let t = w.ticket("C:/Windows/System32/where.exe", &["git"]);
        let said = w.try_start("builder", Some(&t), None, json!([])).unwrap_err();
        assert!(w.entries().iter().all(|e| e["kind"] != kinds::TASK), "nothing was started: {said}");
        said
    };
    // A folder that is not there.
    assert!(start("guidance-no-folder", json!(["no-such-folder"]), &|_| {}).contains("it is not there"));
    // A folder that is there and holds no WorkBook, as a submodule that was never fetched is.
    let empty = start("guidance-empty", json!([{ "layer": "studio", "folder": "guidance/studio" }]), &|w| std::fs::create_dir_all(w.project.join("guidance").join("studio")).unwrap());
    assert!(empty.contains("holds no WorkBook") && empty.contains("git submodule update --init"), "{empty}");
    // A layer nobody defined, and a source that names no folder.
    assert!(start("guidance-odd-layer", json!([{ "layer": "galaxy", "folder": "src" }]), &|_| {}).contains("The layers are shipped, studio, project"));
    assert!(start("guidance-no-name", json!([{ "layer": "studio" }]), &|_| {}).contains("names no folder"));
}
