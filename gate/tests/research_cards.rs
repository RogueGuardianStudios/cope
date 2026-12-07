//! The Runner PlayBook's research cards (spec 07, B1, and the cards of B4, B6, B7, B10 and A5). Beside the finder,
//! which is left as it is, the Runner PlayBook has a role that reads on the user's machine and one that reads the
//! Internet, both writing nothing and with no tool that runs a command; a screener with one tool, the one that hands in
//! its report; and a pattern joining the Internet role to the screener. What each may reach is said on its card in the
//! keys the Gate reads. The builder's card says it may read the source folder, and the slicer's that a check may name a
//! longer limit for itself. The Gate's code names none of the three roles nor the pattern.

mod common;
use common::world::*;
use cope_gate::playbook::{self, Role};
use cope_gate::{dispatch, engine, names};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The role that reads on the user's machine.
const MACHINE: &str = "machine-reader";
/// The role that reads the Internet.
const WEB: &str = "web-reader";
/// The role that screens the Internet role's report.
const SCREENER: &str = "web-screener";
/// The pattern that joins the Internet role to the screener.
const PATTERN: &str = "web-research";

/// The Runner PlayBook as it is kept in this repository.
fn runner_book() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("runner")
}

fn card(role: &str) -> Role {
    playbook::load(&runner_book(), role).unwrap_or_else(|e| panic!("{role}: {e}"))
}

/// The words of a role's own card, as the Runner is told them.
fn words(role: &str) -> String {
    card(role).guidance
}

const WRITES_OR_RUNS: [&str; 5] = ["write", "edit", "move", "delete", "run"];

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

#[test]
fn each_new_role_of_the_runner_playbook_loads_and_is_not_refused() {
    for role in [MACHINE, WEB, SCREENER] {
        let r = card(role);
        assert_eq!(r.playbook, "runner", "{role}");
        assert_eq!(playbook::refused(&r), None, "{role} is refused");
        assert_eq!(r.writing, "none", "{role} writes nothing");
        assert_eq!(r.worktree, "none", "{role} has no worktree");
        assert_eq!(r.session, "fresh", "{role}");
        assert_eq!(r.needs, ["question"], "{role} is started on a question");
        assert!(!r.returns.is_empty(), "{role} gives the shape of its report");
        assert!(!r.tools.iter().any(|t| WRITES_OR_RUNS.contains(&t.as_str())), "{role} has a tool that writes or runs: {:?}", r.tools);
    }
}

#[test]
fn the_machine_role_reads_the_machine_with_the_research_limit_and_reports_facts_from_files() {
    let r = card(MACHINE);
    assert!(r.reads_machine, "it may read the machine");
    assert!(!r.reads_source, "it does not ask for the source folder as well (R8)");
    assert!(r.program_tools.is_empty(), "no tool of the Claude program's: {:?}", r.program_tools);
    assert!(r.research_limit, "the research limit holds for it");
    assert_ne!(r.report_shape, playbook::DEFAULT_REPORT_SHAPE, "its report is checked in the research shape");
    assert_eq!(r.returns, ["outcome", "answer", "facts", "not_found"]);
    for t in ["read", "list", "search", "report"] {
        assert!(r.tools.iter().any(|x| x == t), "it reads, lists and searches, and hands in a report: {:?}", r.tools);
    }
    // Its card says where its facts come from, in the form the Gate checks: the file and the line, and the words.
    let w = words(MACHINE);
    assert!(w.contains("file:line"), "{w}");
    assert!(w.contains("never-read") || w.contains("never read"), "it is told of the never-read list: {w}");
}

#[test]
fn the_internet_role_has_the_two_tools_of_the_program_and_no_tool_of_the_gates_but_the_report() {
    let r = card(WEB);
    assert_eq!(r.program_tools, playbook::PROGRAM_TOOLS.iter().map(|t| t.to_string()).collect::<Vec<_>>(), "the search tool and the page-reading tool");
    assert_eq!(r.tools, [dispatch::HANDS_IN], "no tool of the Gate's that reads a project");
    assert!(!r.reads_machine && !r.reads_source, "it reads neither the machine nor the source folder");
    assert!(r.research_limit, "the research limit holds for it");
    assert_ne!(r.report_shape, playbook::DEFAULT_REPORT_SHAPE, "its report is checked in the research shape");
    assert_eq!(r.returns, ["outcome", "answer", "facts", "not_found", cope_gate::research::SECOND_HAND]);
    assert!(r.guidance_in_full.is_empty() && r.guidance_rules.is_empty() && r.guidance_listed.is_empty(), "it is given no WorkBook of the project's");
}

#[test]
fn the_internet_roles_card_says_never_to_read_an_address_on_the_machine_or_the_local_network_and_that_all_it_reports_is_at_second_hand() {
    let w = words(WEB);
    assert!(w.contains("Never read an address on the machine or on the local network"), "{w}");
    for address in ["localhost", "127.", "10.", "192.168.", "172.16.", "169.254.", "::1"] {
        assert!(w.contains(address), "the card names {address}: {w}");
    }
    assert!(w.contains("at second hand"), "{w}");
    // And the shape the Gate checks: the day read, a quotation of at most so many characters, or a retelling marked.
    for key in [cope_gate::research::READ_ON, cope_gate::research::RETOLD, cope_gate::research::SECOND_HAND] {
        assert!(w.contains(&format!("`{key}`")), "the card names the key {key}: {w}");
    }
    assert!(w.contains(&cope_gate::research::QUOTATION_LIMIT.to_string()), "{w}");
}

#[test]
fn the_screener_has_one_tool_the_one_that_hands_in_its_report() {
    let r = card(SCREENER);
    assert_eq!(r.tools, [dispatch::HANDS_IN]);
    assert!(r.program_tools.is_empty());
    assert!(!r.reads_machine && !r.reads_source && !r.research_limit);
    assert_eq!(r.report_shape, playbook::DEFAULT_REPORT_SHAPE, "it is not checked as a research report of its own");
    assert_eq!(r.returns, ["outcome", "report", "taken_out"]);
    assert!(r.guidance_in_full.is_empty() && r.guidance_rules.is_empty() && r.guidance_listed.is_empty());
}

#[test]
fn the_finder_is_left_as_it_is() {
    let r = card("finder");
    assert!(r.program_tools.is_empty() && !r.reads_machine && !r.reads_source && !r.research_limit);
    assert_eq!(r.report_shape, playbook::DEFAULT_REPORT_SHAPE);
    assert_eq!(r.returns, ["outcome", "answer", "facts", "not_found"]);
}

#[test]
fn the_builders_card_says_it_may_read_the_source_folder() {
    let r = card("builder");
    assert!(r.reads_source, "reads_source");
    assert!(!r.reads_machine && r.program_tools.is_empty());
    assert_eq!(playbook::refused(&r), None);
    let w = words("builder");
    assert!(w.contains("source folder"), "{w}");
    assert!(w.contains("the user's own rights"), "the card says plainly what a granted command can reach: {w}");
}

#[test]
fn the_slicers_card_says_a_check_may_name_a_longer_limit_for_itself_in_the_form_the_gate_takes() {
    let w = words("slicer");
    let key = cope_gate::plan::CHECK_LIMIT;
    assert!(w.contains(&format!("`{key}`")), "{w}");
    // The example it gives is a check as the Gate takes it: one object with a program, its arguments, and the limit
    // as a whole number of seconds above nothing.
    let example = w.lines().find(|l| l.contains(&format!("\"{key}\""))).unwrap_or_else(|| panic!("no example naming {key}: {w}"));
    let at = example.find('{').unwrap();
    let to = example.rfind('}').unwrap();
    let check: Value = serde_json::from_str(&example[at..=to]).unwrap_or_else(|e| panic!("{e}: {example}"));
    assert!(check["program"].is_string() && check["args"].is_array(), "{check}");
    assert!(check[key].as_u64().is_some_and(|s| s > 0), "{check}");
}

#[test]
fn the_pattern_is_judged_sound() {
    let said = engine::said_of(&runner_book(), PATTERN);
    assert!(said.is_ok(), "{said:?}");
    let def = engine::read_file(&runner_book(), PATTERN).unwrap();
    let roles: Vec<&str> = def["slots"].as_object().unwrap().values().filter_map(|s| s["role"].as_str()).collect();
    assert!(roles.contains(&WEB) && roles.contains(&SCREENER), "{def}");
    // The screener's slot is given what the Internet role's returned.
    let web_slot = def["slots"].as_object().unwrap().iter().find(|(_, s)| s["role"] == WEB).unwrap().0.clone();
    assert_eq!(dispatch::screeners_of(&runner_book(), &def, &web_slot).len(), 1, "{def}");
    assert!(engine::names(&runner_book()).contains(&PATTERN.to_string()));
}

#[test]
fn the_gate_lets_the_internet_role_start_through_the_pattern_and_not_alone() {
    let w = world_with("research-cards-through", json!({ "playbook": runner_book(), names::INTERNET: true }));
    // Started alone it is refused.
    let said = w.try_start(WEB, None, None, json!([report(json!({ "outcome": "answered" }))])).unwrap_err();
    assert!(said.contains(&format!("the role {WEB} is not started alone")), "{said}");

    let def = engine::read_file(&runner_book(), PATTERN).unwrap();
    let slot_of = |role: &str| def["slots"].as_object().unwrap().iter().find(|(_, s)| s["role"] == role).unwrap().0.clone();
    let (web, screen) = (slot_of(WEB), slot_of(SCREENER));
    let first = json!({
        "outcome": "answered", "answer": "LazyLock was made stable in Rust 1.80.",
        "facts": [{ "source": "https://example.com/rust-1.80", "read_on": "2026-11-26", "words": "LazyLock is now stable" }],
        "not_found": [], "second_hand": "All of it is at second hand: read on pages, not seen at first hand.",
    });
    let notes = json!({
        web.clone(): script(json!([report(first.clone())])),
        screen.clone(): script(json!([report(json!({ "outcome": "answered", "report": first, "taken_out": [] }))])),
    });
    let step = engine::start(&w.shared, PATTERN, None, Some("When was LazyLock made stable?"), &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "answered", "{ended}");
    let started: Vec<String> = w.entries().iter().filter(|e| e["kind"] == names::kinds::TASK).map(|e| e["body"]["role"]["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(started, [WEB, SCREENER], "the Internet role, then its screener");
    let web_session = ended["sessions"][&web].as_str().unwrap();
    assert_eq!(w.kept(web_session, names::kinds::TASK)[0]["program_tools"], json!(playbook::PROGRAM_TOOLS));
    let screener = ended["sessions"][&screen].as_str().unwrap();
    assert_eq!(w.kept(screener, names::kinds::TASK)[0]["tools"], json!([dispatch::HANDS_IN]));
}

fn every_file(dir: &Path, into: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        if e.path().is_dir() { every_file(&e.path(), into) } else { into.push(e.path()) }
    }
}

#[test]
fn the_gates_source_names_neither_research_role_nor_the_screener_nor_the_pattern() {
    let mut files = Vec::new();
    every_file(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    assert!(files.len() > 10);
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for name in [MACHINE, WEB, SCREENER, PATTERN] {
            assert!(!text.contains(name), "{} names {name}", file.display());
        }
    }
}

#[test]
fn the_playbooks_indexes_list_the_new_cards() {
    let index = |at: &[&str]| std::fs::read_to_string(at.iter().fold(runner_book(), |p, s| p.join(s))).unwrap();
    let roles = index(&["find-out", "index.md"]);
    for role in [MACHINE, WEB, SCREENER] {
        assert!(roles.contains(&format!("({role}.md)")), "{roles}");
    }
    assert!(index(&["patterns", "index.md"]).contains(&format!("({PATTERN}.md)")));
    assert!(index(&["index.md"]).contains("[find-out](find-out/) - 5 cards"), "{}", index(&["index.md"]));
}
