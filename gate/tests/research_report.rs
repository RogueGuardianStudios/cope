//! What a research report holds (spec 07, B7). Where a role's card gives the research shape for its report under
//! `report_shape`, the Gate checks the report as it is handed in: an outcome, an answer in plain words, a list of
//! facts and a list of what was looked for and not found, each fact with its source. For a role given a tool of the
//! Claude program a fact's source is a web address, and a quotation over 125 characters not marked 'retold' is sent
//! back; for a role that reads the machine a fact's source names the file and the line, and it carries its words. A
//! report that does not hold is sent back to the Runner saying what is wrong, the way a report missing a key is.
//! With the stand-in agent host and the test PlayBook's cards (the far-reader, given the program's tools, and the
//! wanderer, which reads the machine), under made-up names the Gate does not know.

mod common;
use common::world::*;
use cope_gate::engine;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};

fn script(steps: Value) -> String {
    format!("<<<standin {steps} standin>>>")
}

/// A quotation of exactly `n` characters.
fn quotation(n: usize) -> String {
    "q".repeat(n)
}

/// A sound fact drawn from a page: its web address, the day it was read, and a short quotation.
fn page_fact() -> Value {
    json!({ "fact": "LazyLock is stable", "source": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/", "read_on": "2026-11-25", "words": "LazyLock is now stable" })
}

/// A sound fact drawn from a file: the file and the line, and the words.
fn file_fact() -> Value {
    json!({ "fact": "the file says alpha", "source": "src/a.txt:1", "words": "alpha" })
}

/// A research report holding these facts.
fn research(facts: Value) -> Value {
    json!({ "outcome": "done", "answer": "what was asked, in plain words", "facts": facts, "not_found": ["a page that says otherwise"], "second_hand": "all of it is at second hand" })
}

/// Start the far-reader as it may be started: in the test pattern in which a screener with no tool but the report
/// tool reads its report. Returns the far-reader's session, once it has ended.
fn run_far(w: &World, steps: Value) -> (String, String) {
    let notes = json!({ "far": script(steps), "sifter": script(json!([report(json!({ "outcome": "done", "report": {}, "taken_out": [] }))])) });
    let step = engine::start(&w.shared, "sifted", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let far = lock(&w.shared).runs[&step].sessions["far"].clone();
    let cause = w.ended(&far);
    (far, cause)
}

fn internet_world(name: &str) -> World {
    world_with(name, json!({ names::INTERNET: true }))
}

/// The Gate's answers to the session's hand-ins that it sent back, in order: what the Runner was told.
fn sent_back(w: &World, id: &str) -> Vec<String> {
    w.kept(id, kinds::RESULT).into_iter().filter_map(|r| r["failed"].as_str().map(String::from)).collect()
}

/// What the record holds of the one report the session handed in that was refused, and the words it was sent back with.
fn refused_once(w: &World, id: &str) -> (Value, String) {
    let refused = w.kept(id, kinds::REPORT_REFUSED);
    assert_eq!(refused.len(), 1, "sent back once: {refused:?}");
    let back = sent_back(w, id);
    assert_eq!(back.len(), 1, "one answer sent back: {back:?}");
    (refused[0].clone(), back[0].clone())
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn an_internet_report_with_a_fact_that_has_no_source_is_sent_back_saying_so_and_one_put_right_is_taken() {
    let w = internet_world("research-report-no-source-page");
    let mut sourceless = page_fact();
    sourceless.as_object_mut().unwrap().remove("source");
    let (id, cause) = run_far(&w, json!([report(research(json!([page_fact(), sourceless]))), report(research(json!([page_fact(), page_fact()])))]));
    let (refused, said) = refused_once(&w, &id);
    assert!(said.contains("fact 2") && said.contains("no source"), "the Runner is told what is wrong: {said}");
    assert!(!said.contains("fact 1"), "only what is wrong is named: {said}");
    assert!(refused["problems"].to_string().contains("no source"), "{refused}");
    assert_eq!(cause, "the report was accepted");
    assert_eq!(w.kept(&id, kinds::REPORT).len(), 1);
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn an_internet_quotation_of_200_characters_not_marked_retold_is_sent_back_and_marked_retold_it_is_taken() {
    let w = internet_world("research-report-long-quote");
    let mut long = page_fact();
    long["words"] = json!(quotation(200));
    let mut retold = long.clone();
    retold["retold"] = json!(true);
    let (id, cause) = run_far(&w, json!([report(research(json!([long]))), report(research(json!([retold])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("fact 1") && said.contains("200") && said.contains("125") && said.contains("retold"), "{said}");
    assert_eq!(cause, "the report was accepted", "a retelling marked 'retold' may be as long as it needs");
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn an_internet_quotation_of_125_characters_is_taken_and_one_of_126_is_not() {
    let w = internet_world("research-report-125");
    // Counted in characters, not in the bytes they take: each of these takes two.
    let mut at_most = page_fact();
    at_most["words"] = json!("é".repeat(125));
    let (id, cause) = run_far(&w, json!([report(research(json!([at_most])))]));
    assert_eq!(cause, "the report was accepted");
    assert!(w.kept(&id, kinds::REPORT_REFUSED).is_empty());

    let mut over = page_fact();
    over["words"] = json!(quotation(126));
    let (id, _) = run_far(&w, json!([report(research(json!([over]))), report(research(json!([page_fact()])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("126"), "{said}");
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_sound_internet_report_is_taken_at_once() {
    let w = internet_world("research-report-sound-page");
    let (id, cause) = run_far(&w, json!([report(research(json!([page_fact()])))]));
    assert_eq!(cause, "the report was accepted");
    assert!(w.kept(&id, kinds::REPORT_REFUSED).is_empty() && sent_back(&w, &id).is_empty());
    assert_eq!(w.kept(&id, kinds::REPORT)[0]["facts"][0], page_fact());
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn an_internet_fact_whose_source_is_not_a_web_address_is_sent_back() {
    let w = internet_world("research-report-not-an-address");
    let mut from_a_file = page_fact();
    from_a_file["source"] = json!("src/a.txt:1");
    let (id, cause) = run_far(&w, json!([report(research(json!([from_a_file]))), report(research(json!([page_fact()])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("fact 1") && said.contains("web address"), "{said}");
    assert_eq!(cause, "the report was accepted");
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn an_internet_fact_with_no_day_read_is_sent_back_saying_so() {
    let w = internet_world("research-report-no-day");
    let mut undated = page_fact();
    undated.as_object_mut().unwrap().remove("read_on");
    let (id, cause) = run_far(&w, json!([report(research(json!([page_fact(), undated]))), report(research(json!([page_fact()])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("fact 2") && said.contains("day") && said.contains("read_on"), "{said}");
    assert!(!said.contains("fact 1"), "{said}");
    assert_eq!(cause, "the report was accepted");
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn an_internet_fact_with_neither_a_quotation_nor_a_retelling_is_sent_back_saying_so() {
    let w = internet_world("research-report-no-words");
    let mut wordless = page_fact();
    wordless.as_object_mut().unwrap().remove("words");
    // Marked 'retold' with no retelling is no more words than none.
    let mut retold_of_nothing = wordless.clone();
    retold_of_nothing["retold"] = json!(true);
    let (id, cause) = run_far(&w, json!([report(research(json!([wordless, retold_of_nothing, page_fact()]))), report(research(json!([page_fact()])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("fact 1") && said.contains("fact 2") && said.contains("no words"), "{said}");
    assert!(!said.contains("fact 3"), "{said}");
    assert_eq!(cause, "the report was accepted");
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn an_internet_report_that_does_not_say_all_of_it_is_at_second_hand_is_sent_back_saying_so() {
    let w = internet_world("research-report-no-second-hand");
    let mut unsaid = research(json!([page_fact()]));
    unsaid.as_object_mut().unwrap().remove("second_hand");
    let (id, cause) = run_far(&w, json!([report(unsaid), report(research(json!([page_fact()])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("second hand") && said.contains("second_hand"), "{said}");
    assert_eq!(cause, "the report was accepted");
    // The machine's files are read at first hand: a machine report need not say so.
    let mut machine = research(json!([file_fact()]));
    machine.as_object_mut().unwrap().remove("second_hand");
    let (id, cause) = w.run("wanderer", None, None, json!([report(machine)]));
    assert_eq!(cause, "the report was accepted");
    assert!(w.kept(&id, kinds::REPORT_REFUSED).is_empty());
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_machine_report_with_a_fact_that_has_no_source_is_sent_back_saying_so_and_one_put_right_is_taken() {
    let w = world("research-report-no-source-file");
    let (id, cause) = w.run("wanderer", None, None, json!([report(research(json!([{ "fact": "alpha", "words": "alpha" }]))), report(research(json!([file_fact()])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("fact 1") && said.contains("no source"), "{said}");
    assert_eq!(cause, "the report was accepted");
    assert_eq!(w.kept(&id, kinds::REPORT)[0]["facts"][0], file_fact());
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_machine_report_may_quote_200_characters_since_the_limit_is_the_internets() {
    let w = world("research-report-long-file-words");
    let mut long = file_fact();
    long["words"] = json!(quotation(200));
    let (id, cause) = w.run("wanderer", None, None, json!([report(research(json!([long])))]));
    assert_eq!(cause, "the report was accepted");
    assert!(w.kept(&id, kinds::REPORT_REFUSED).is_empty());
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_machine_fact_must_name_the_file_and_the_line_and_carry_its_words() {
    let w = world("research-report-file-and-line");
    let no_line = json!({ "fact": "alpha", "source": "src/a.txt", "words": "alpha" });
    let no_words = json!({ "fact": "alpha", "source": "src/a.txt:1" });
    let (id, cause) = w.run("wanderer", None, None, json!([report(research(json!([no_line, no_words]))), report(research(json!([file_fact()])))]));
    let (refused, said) = refused_once(&w, &id);
    assert!(said.contains("fact 1") && said.contains("line"), "{said}");
    assert!(said.contains("fact 2") && said.contains("words"), "{said}");
    assert_eq!(refused["problems"].as_array().unwrap().len(), 2, "{refused}");
    assert_eq!(cause, "the report was accepted");
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_research_report_must_hold_an_answer_in_plain_words_a_list_of_facts_and_a_list_of_what_was_not_found() {
    let w = world("research-report-parts");
    let bad = json!({ "outcome": "done", "answer": 7, "facts": "one fact", "not_found": "nothing" });
    let (id, cause) = w.run("wanderer", None, None, json!([report(bad), report(research(json!([file_fact()])))]));
    let (_, said) = refused_once(&w, &id);
    for words in ["answer", "facts", "not_found"] {
        assert!(said.contains(words), "names {words}: {said}");
    }
    assert_eq!(cause, "the report was accepted");

    // A fact that is not a fact at all.
    let (id, _) = w.run("wanderer", None, None, json!([report(json!({ "outcome": "done", "answer": "a", "facts": ["alpha"], "not_found": [] })), report(research(json!([])))]));
    let (_, said) = refused_once(&w, &id);
    assert!(said.contains("fact 1"), "{said}");
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_report_sent_back_twice_for_its_research_shape_is_passed_on_marked() {
    let w = world("research-report-twice");
    let sourceless = json!({ "fact": "alpha", "words": "alpha" });
    let (id, cause) = w.run("wanderer", None, None, json!([report(research(json!([sourceless.clone()]))), report(research(json!([sourceless])))]));
    assert_eq!(cause, "a report was passed on marked as not in the shape asked for");
    assert_eq!(w.kept(&id, kinds::REPORT_PASSED_ON_MARKED).len(), 1);
    assert!(w.kept(&id, kinds::REPORT_PASSED_ON_MARKED)[0]["problems"].to_string().contains("no source"));
    assert!(w.kept(&id, kinds::REPORT).is_empty());
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_report_of_a_role_whose_card_gives_no_research_shape_is_not_held_to_it() {
    let w = world("research-report-plain");
    let (id, cause) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done", "facts": [{ "fact": "with no source" }], "answer": 7 }))]));
    assert_eq!(cause, "the report was accepted");
    assert!(w.kept(&id, kinds::REPORT_REFUSED).is_empty());
}

// shows: dispatcher:checks-the-reports-shape
#[test]
fn a_resumed_session_is_held_to_its_cards_research_shape_as_before() {
    let w = world("research-report-resumed");
    let (id, cause) = w.run("wanderer", None, None, json!([report(research(json!([file_fact()])))]));
    assert_eq!(cause, "the report was accepted");
    let steps = json!([report(research(json!([{ "fact": "alpha", "words": "alpha" }]))), report(research(json!([file_fact()])))]);
    let resumed = cope_gate::dispatch::resume_session(&w.shared, &id, &format!("Look again. {}", script(steps))).unwrap()["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&resumed), "the report was accepted");
    let (_, said) = refused_once(&w, &resumed);
    assert!(said.contains("no source"), "{said}");
}
