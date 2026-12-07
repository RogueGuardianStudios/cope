//! The keys a role card has for what a Runner may reach beyond the Gate's own tools: the tools of the agent host
//! it wants, whether it may read the machine or the source folder, whether the research limit holds for it, and
//! the shape of its report. They are read for any role, from the card, and the Gate names no role. The roles
//! here are the test PlayBook's, under made-up names.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::playbook;
use serde_json::json;
use std::path::PathBuf;

fn test_book() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test")
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn each_new_key_is_read_from_a_role_card() {
    let far = playbook::load(&test_book(), "far-reader").unwrap();
    assert_eq!(far.program_tools, ["WebSearch", "WebFetch"]);
    assert!(far.research_limit);
    assert_eq!(far.report_shape, "facts-from-pages");
    assert!(!far.reads_machine && !far.reads_source);

    let wanderer = playbook::load(&test_book(), "wanderer").unwrap();
    assert!(wanderer.reads_machine);
    assert!(!wanderer.reads_source);
    assert!(wanderer.research_limit);
    assert_eq!(wanderer.report_shape, "facts-from-files");
    assert!(wanderer.program_tools.is_empty());

    let source = playbook::load(&test_book(), "source-reader").unwrap();
    assert!(source.reads_source);
    assert!(!source.reads_machine && !source.research_limit);

    // A card that says none of them asks for none: no tool of the agent host's, neither place, no research
    // limit, and a report whose keys alone are checked.
    let plain = playbook::load(&test_book(), "reporter").unwrap();
    assert!(plain.program_tools.is_empty());
    assert!(!plain.reads_machine && !plain.reads_source && !plain.research_limit);
    assert_eq!(plain.report_shape, "keys");
}

// shows: dispatcher:starts-the-playbooks-runners, profile:where-it-writes
#[test]
fn a_card_naming_the_page_reading_tool_and_the_read_tool_is_refused_at_start_with_both_named() {
    let w = world("role-keys-both");
    let said = w.try_start("straddler", None, None, json!([report(json!({ "outcome": "done" }))])).unwrap_err();
    assert!(said.contains("refused under R6"), "{said}");
    assert!(said.contains("the role straddler is not started"), "{said}");
    // The two things it asked for, each by its name.
    assert!(said.contains("the Claude program's own tool WebFetch"), "{said}");
    assert!(said.contains("the read tool"), "{said}");
    assert!(lock(&w.shared).sessions.is_empty(), "nothing was started");
}

/// A PlayBook of one role, made for a check, beside the test PlayBook's own.
fn one_role_book(name: &str, tools: &str, program_tools: &str) -> PathBuf {
    let book = std::env::temp_dir().join(format!("cope-role-keys-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&book);
    std::fs::create_dir_all(book.join("work")).unwrap();
    std::fs::write(book.join("PLAYBOOK.md"), "---\ntype: PlayBook\nname: made-up\nversion: 0.0.1\n---\n\n# What every role holds to\n\nFollow the script.\n").unwrap();
    // It writes for a ticket in a worktree of its own, so that no other rule refuses a writing tool first.
    std::fs::write(book.join("work").join("one.md"), format!("---\ntype: Role\nrole: one\nwriting: ticket\nworktree: own\ntools: [{tools}]\nprogram_tools: [{program_tools}]\nsession: fresh\nneeds: [question]\ntier: low\nreturns: [outcome]\n---\n\n# One\n")).unwrap();
    book
}

// shows: profile:where-it-writes
#[test]
fn a_role_given_a_tool_of_the_agent_host_is_given_no_tool_of_the_gates_that_reads_a_project() {
    // Each tool of the Gate's that reads a file, a folder, the history, a WorkBook, a command's output or a card
    // of a project, or that writes or runs there, beside a tool of the Claude program's own, is refused, and the
    // reply names the two.
    let barred = ["read", "list", "search", "write", "edit", "move", "delete", "run", "card", "history", "past", "guidance", "record"];
    for tool in barred {
        let book = one_role_book(tool, &format!("{tool}, report"), "WebSearch");
        let role = playbook::load(&book, "one").unwrap();
        let (rule, why) = playbook::refused(&role).unwrap_or_else(|| panic!("{tool} was let through beside WebSearch"));
        assert_eq!(rule, "R6", "{tool}: {why}");
        assert!(why.contains("the Claude program's own tool WebSearch") && why.contains(&format!("the {tool} tool")), "{tool}: {why}");
        let _ = std::fs::remove_dir_all(&book);
    }
    // Only the report, memory and ask tools may stand beside a tool of the Claude program's.
    // A role with such a tool writes nothing and needs no ticket (spec 07, B3), so this one is made to write nothing.
    let book = one_role_book("beside", "report, memory, ask", "WebSearch, WebFetch");
    let card = book.join("work").join("one.md");
    std::fs::write(&card, std::fs::read_to_string(&card).unwrap().replace("writing: ticket\nworktree: own", "writing: none\nworktree: none")).unwrap();
    assert!(playbook::refused(&playbook::load(&book, "one").unwrap()).is_none());
    let _ = std::fs::remove_dir_all(&book);
    // The barred tools with no tool of the Claude program's are let through, as before.
    let book = one_role_book("gate-only", &format!("{}, report", barred.join(", ")), "");
    assert!(playbook::refused(&playbook::load(&book, "one").unwrap()).is_none(), "{:?}", playbook::refused(&playbook::load(&book, "one").unwrap()));
    let _ = std::fs::remove_dir_all(&book);
}

/// A PlayBook of one role that may read the machine, made for a check, with the asks given.
fn machine_role_book(name: &str, writing: &str, worktree: &str, tools: &str) -> PathBuf {
    let book = one_role_book(name, tools, "");
    let card = book.join("work").join("one.md");
    let text = std::fs::read_to_string(&card).unwrap().replace("writing: ticket\nworktree: own", &format!("writing: {writing}\nworktree: {worktree}\nreads_machine: true"));
    std::fs::write(&card, text).unwrap();
    book
}

// shows: dispatcher:starts-the-playbooks-runners, profile:where-it-writes
#[test]
fn a_card_that_may_read_the_machine_and_names_a_tool_that_writes_or_runs_or_a_worktree_of_its_own_is_refused() {
    // Each tool that writes, edits, moves, deletes or runs, on a card that writes for a ticket in a worktree of its
    // own, so that no other rule refuses it first.
    for tool in ["write", "edit", "move", "delete", "run"] {
        let book = machine_role_book(&format!("machine-{tool}"), "ticket", "own", &format!("read, {tool}, report"));
        let role = playbook::load(&book, "one").unwrap();
        assert!(role.reads_machine);
        let (rule, why) = playbook::refused(&role).unwrap_or_else(|| panic!("{tool} was let through on a card that may read the machine"));
        assert_eq!(rule, "R7", "{tool}: {why}");
        assert!(why.contains("read the machine") && why.contains(&format!("the {tool} tool")), "{tool}: {why}");
        let _ = std::fs::remove_dir_all(&book);
    }
    // A worktree of its own, with no tool that writes or runs.
    let book = machine_role_book("machine-worktree", "none", "own", "read, report");
    let (rule, why) = playbook::refused(&playbook::load(&book, "one").unwrap()).expect("a worktree of its own is refused");
    assert_eq!(rule, "R7", "{why}");
    assert!(why.contains("read the machine") && why.contains("a worktree of its own"), "{why}");
    let _ = std::fs::remove_dir_all(&book);
    // A card that may read the machine with only the tools that read, and no worktree, is let through.
    let book = machine_role_book("machine-reads", "none", "none", "read, list, search, report");
    assert!(playbook::refused(&playbook::load(&book, "one").unwrap()).is_none());
    let _ = std::fs::remove_dir_all(&book);
    // The tools that write or run, on a card that does not read the machine, are let through as before.
    let book = one_role_book("not-machine", "read, write, edit, move, delete, run, report", "");
    assert!(playbook::refused(&playbook::load(&book, "one").unwrap()).is_none());
    let _ = std::fs::remove_dir_all(&book);
    // Started, the card is refused with a plain reply that names the rule, the role and the tool, and nothing starts.
    let w = world("role-keys-roamer");
    let said = w.try_start("roamer", None, None, json!([report(json!({ "outcome": "done" }))])).unwrap_err();
    assert!(said.contains("refused under R7"), "{said}");
    assert!(said.contains("the role roamer is not started"), "{said}");
    assert!(said.contains("the run tool"), "{said}");
    assert!(lock(&w.shared).sessions.is_empty(), "nothing was started");
}

// shows: dispatcher:starts-the-playbooks-runners, profile:where-it-writes
#[test]
fn a_card_that_may_read_both_the_machine_and_the_source_folder_is_refused() {
    // Read only and with no worktree, so that R7 does not refuse it first.
    let book = machine_role_book("machine-and-source", "none", "none", "read, list, search, report");
    let card = book.join("work").join("one.md");
    let text = std::fs::read_to_string(&card).unwrap().replace("reads_machine: true", "reads_machine: true\nreads_source: true");
    std::fs::write(&card, text).unwrap();
    let role = playbook::load(&book, "one").unwrap();
    assert!(role.reads_machine && role.reads_source);
    let (rule, why) = playbook::refused(&role).expect("a card asking for both places is refused");
    assert_eq!(rule, "R8", "{why}");
    assert!(why.contains("read the machine") && why.contains("source folder"), "{why}");
    let _ = std::fs::remove_dir_all(&book);
    // Either key alone is let through, as before.
    assert!(playbook::refused(&playbook::load(&test_book(), "source-reader").unwrap()).is_none());
    assert!(playbook::refused(&playbook::load(&test_book(), "wanderer").unwrap()).is_none());
    // Started, the card is refused with a plain reply that names the rule and the role, and nothing starts.
    let w = world("role-keys-both-places");
    let said = w.try_start("two-places", None, None, json!([report(json!({ "outcome": "done" }))])).unwrap_err();
    assert!(said.contains("refused under R8"), "{said}");
    assert!(said.contains("the role two-places is not started"), "{said}");
    assert!(lock(&w.shared).sessions.is_empty(), "nothing was started");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_card_naming_only_tools_of_the_agent_host_is_not_refused() {
    let w = world_with("role-keys-host-only", json!({ cope_gate::names::INTERNET: true }));
    let role = playbook::load(&test_book(), "far-reader").unwrap();
    assert!(playbook::refused(&role).is_none(), "{:?}", playbook::refused(&role));
    // Started as it may be (spec 07, B6): through the test PlayBook's pattern in which a reader with no tool but the
    // report tool is given its report.
    let script = |steps: serde_json::Value| format!("<<<standin {steps} standin>>>");
    let notes = json!({ "far": script(json!([report(json!({ "outcome": "done", "answer": "a", "facts": [], "not_found": [], "second_hand": "all of it is at second hand" }))])), "sifter": script(json!([report(json!({ "outcome": "done", "report": {}, "taken_out": [] }))])) });
    let step = cope_gate::engine::start(&w.shared, "sifted", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let id = cope_gate::engine::wait(&w.shared, &step).unwrap()["sessions"]["far"].as_str().unwrap().to_string();
    assert_eq!(lock(&w.shared).session(&id).unwrap().cause.as_deref(), Some("the report was accepted"));
    // What it was offered of the Gate's: no tool that reads a project.
    let task = &w.kept(&id, cope_gate::names::kinds::TASK)[0];
    assert_eq!(task["tools"], json!(["report"]), "{task}");
}

#[test]
fn the_gates_code_names_none_of_the_test_roles_that_carry_the_new_keys() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    fn walk(dir: &std::path::Path, into: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() { walk(&e.path(), into) } else { into.push(e.path()) }
        }
    }
    walk(&src, &mut files);
    assert!(!files.is_empty());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for name in ["far-reader", "wanderer", "source-reader", "straddler", "roamer", "two-places"] {
            assert!(!text.contains(name), "{} names the role {name}", file.display());
        }
    }
}
