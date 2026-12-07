//! The Gate is asked whether the chart that is open is finished, and says so only when no decision ticket of it
//! is open and nothing stands under 'Not yet specified': spec 05, the chart's behaviour 9, the last value of
//! behaviour 5 (a second chart once the first is finished) and what behaviour 10 says of a finished chart.
//!
//! Each test drives a Gate by a script, one call of the Orc's tools at a time, on a made-up project whose map
//! holds one card for the whole project, which the Gate checks itself, and whose tickets are kept in memory.
//! Nothing here reaches inside the Gate: what is read is the reply, the card on the map, the record, the Gate's
//! list of tools, the Orc's instructions and the binding card. No card of the map gives these as behaviours with
//! a name, so no marker says which behaviour a test shows.

mod common;
use common::book::{call, put, recorded, tools};
use common::world::{world_with, World};
use cope_gate::gate::{lock, Gate, Shared};
use cope_gate::ledger::Ledger;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};

// The names this plan fixes, each written once.
const FINISH_CHART: &str = "finish_chart";
const ADD_LINE: &str = "add_chart_line";
const REMOVE_LINE: &str = "remove_chart_line";
const READ_CHART: &str = "read_chart";
const MAKE_CHART: &str = "make_chart";
const WRITE_TICKET: &str = "write_decision_ticket";
const CLOSE_TICKET: &str = "close_decision_ticket";
const WHERE_AM_I: &str = "where_am_i";
const MAP_CHANGE: &str = "map change";
const FINISH_ASKED: &str = "chart finish asked";
const CHART_CARD: &str = "/charts/chart-1.md";
const SECOND_CARD: &str = "/charts/chart-2.md";

const NOT_YET_SPECIFIED: &str = "Not yet specified";

const NAME: &str = "The \"first\" chart: a (try) | one";
/// The destination `gate/tests/chart_made.rs` uses: a line ended `\r\n`, an empty line, a line with spaces before
/// a hash, and a line starting `generated:`.
const DESTINATION: &str = "Ship the editor: \"quoted\" | bar  two spaces é.\r\n\r\nNot the player:\n  # not a heading\ngenerated: by hand";
const WORDS: &str = "yes, that is where it is heading";
const DESCRIPTION: &str = "A chart: where one piece of planning is heading, what has been decided, what is still too vague to ask, and what was ruled out.";
const SECOND_NAME: &str = "The second chart";
const SECOND_DESTINATION: &str = "Ship the player too.\r\n\r\nstate: open\n  And \"nothing\" else: é.";
const VAGUE: &str = "How the \"shop\" is paid for: später, im café — naïve?";

// The refusals, in the ticket's words.
const NO_CHART: &str = "no chart is open";
const NO_WORDS: &str = "the Gate is asked whether a chart is finished only with the user's own words, and none were given";
const TICKET_WITH_NO_CHART: &str = "the decision ticket was not written: it is written for the chart, and no chart is open";
const SECOND_REFUSED: &str = "the chart was not made: the chart \"The \"first\" chart: a (try) | one\" (/charts/chart-1.md) is not finished, and only one chart is open at a time";
const MADE_TO_FAIL: &str = "the store was made to fail on purpose";

const FINISH_CHART_DOES: &str = "Ask the Gate whether the chart that is open is finished, when the user says the planning is done. Pass their words on unchanged: they are recorded as their word, and they do not make it finished. The Gate says it is finished only when no decision ticket that belongs to it is open and nothing stands under Not yet specified. Until both hold it says what is left.";

/// The sentence of the Orc's instructions the new ones stand straight after, and the four new ones.
const STANDS_AFTER: &str = "the Gate refuses one with no reason.";
const SENTENCES: [&str; 4] = [
    "When the user says the charting is done, call `finish_chart` with their words in `users_words`.",
    "The Gate says the chart is finished only when no decision ticket of it is open and nothing stands under 'Not yet specified'.",
    "Until both hold it says what is left, and the user's word alone does not make it finished.",
    "Once a chart is finished, a new one can be made.",
];
/// What the line of the chart held in their place, which is taken out.
const TAKEN_OUT: [&str; 3] = [
    "The Gate cannot yet say that a chart is finished",
    "so a second chart cannot yet be made.",
    "Where the method calls for that, tell the user so.",
];
const BOUND_FILE: &str = "gate/tests/chart_finished.rs";
const BOUND_LINE: &str = "- `gate/tests/chart_finished.rs`: The Gate asked whether the open chart is finished: not while a decision ticket of it is open or a vague line stands, the user's word recorded apart, a second chart made once the first is finished, and no chart named in \"where am I\" then.";

const PROJECT_CARD: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n";

/// A made-up project: one card for the whole of it, checked by the Gate itself, with any other settings changed.
fn project_with(name: &str, change: Value) -> World {
    let mut settings = json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] });
    for (k, v) in change.as_object().into_iter().flatten() {
        settings[k] = v.clone();
    }
    let w = world_with(name, settings);
    put(&w.project.join("map").join("project.md"), PROJECT_CARD);
    w
}

fn project(name: &str) -> World {
    project_with(name, json!({}))
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// The bytes of a chart's card, as the file holds them.
fn bytes_of(w: &World, card: &str) -> Vec<u8> {
    fs::read(w.project.join("map").join(card.trim_start_matches('/'))).unwrap()
}

fn bytes(w: &World) -> Vec<u8> {
    bytes_of(w, CHART_CARD)
}

fn chart_text(w: &World) -> String {
    String::from_utf8(bytes(w)).unwrap()
}

/// The front matter of a card's text: what stands before the line that closes it.
fn front(text: &str) -> &str {
    &text[..text.find("\n---\n").expect("the card has front matter")]
}

/// A card's text without the line of its front matter that says when it was written. That line is the first that
/// starts `generated:`; the destination's own line that starts the same way comes after it and is left in.
fn but_stamp(text: &str) -> String {
    let at = text.find("\ngenerated: {").expect("the front matter says when the card was written") + 1;
    let end = at + text[at..].find('\n').unwrap() + 1;
    format!("{}{}", &text[..at], &text[end..])
}

/// The destination, read from the card's bytes.
fn destination_bytes(w: &World) -> Vec<u8> {
    let all = bytes(w);
    let (from, to) = (b"# Destination\n\n".as_slice(), b"\n\n# Decisions so far\n".as_slice());
    let start = all.windows(from.len()).position(|at| at == from).unwrap() + from.len();
    let end = start + all[start..].windows(to.len()).position(|at| at == to).unwrap();
    all[start..end].to_vec()
}

/// The texts of the cards of type Chart the folder `charts` holds.
fn charts(w: &World) -> Vec<String> {
    let Ok(read) = fs::read_dir(w.project.join("map").join("charts")) else { return Vec::new() };
    read.flatten().filter_map(|e| fs::read_to_string(e.path()).ok()).filter(|text| text.starts_with("---\ntype: Chart\n")).collect()
}

/// Make the chart every test starts from.
fn make(w: &World) {
    let (reply, refused) = call(w, MAKE_CHART, &json!({ "name": NAME, "destination": DESTINATION, "users_words": WORDS }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
}

/// Write a decision ticket, for the chart or for none. Returns its id.
fn ticket(w: &World, name: &str, for_chart: bool) -> String {
    let mut args = json!({ "name": name, "question": format!("What about {name}?"), "cards": ["/project.md"], "users_words": "yes, ask that" });
    if for_chart {
        args["for_chart"] = json!(true);
    }
    let (reply, refused) = call(w, WRITE_TICKET, &args);
    assert!(!refused, "{reply}");
    assert_eq!(reply["written"], true, "{reply}");
    reply["decision_ticket"]["id"].as_str().unwrap().to_string()
}

fn close(w: &World, id: &str, answer: &str) {
    let (reply, refused) = call(w, CLOSE_TICKET, &json!({ "ticket": id, "answer": answer }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["closed"], true, "{reply}");
    assert_eq!(reply["chart_line"]["written"], true, "{reply}");
}

fn add_vague(w: &World, line: &str) {
    let (reply, refused) = call(w, ADD_LINE, &json!({ "under": NOT_YET_SPECIFIED, "line": line, "users_words": "park that one" }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["added"], true, "{reply}");
}

fn remove_vague(w: &World, line: &str) {
    let (reply, refused) = call(w, REMOVE_LINE, &json!({ "line": line, "users_words": "that one is ruled out" }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["removed"], true, "{reply}");
}

/// Ask whether the chart is finished, with the user's words. The reply is no refusal.
fn ask(w: &World, words: &str) -> Value {
    let (reply, refused) = call(w, FINISH_CHART, &json!({ "users_words": words }));
    assert!(!refused, "{reply}");
    assert!(reply.get("refused").is_none(), "{reply}");
    reply
}

fn where_am_i(w: &World) -> Value {
    let (reply, refused) = call(w, WHERE_AM_I, &json!({}));
    assert!(!refused, "{reply}");
    reply
}

fn asked(w: &World) -> Vec<Value> {
    recorded(w, FINISH_ASKED)
}

fn map_changes(w: &World) -> Vec<Value> {
    recorded(w, MAP_CHANGE)
}

/// A chart with nothing left of it, finished with the words given.
fn finish(w: &World, words: &str) {
    let reply = ask(w, words);
    assert_eq!(reply, json!({ "finished": true, "chart": CHART_CARD }), "{reply}");
}

#[test]
fn a_chart_is_not_finished_while_a_ticket_of_it_is_open_or_a_vague_line_stands_and_is_finished_when_neither_does() {
    let w = project("chart-finished-steps");
    make(&w);
    let store = ticket(&w, "Which store", true);
    // An open ticket of no chart, which stays open to the end.
    let _of_none = ticket(&w, "Which colour", false);

    // With one ticket of the chart open: not finished, naming that ticket by its name, and the card is as it was.
    let before = bytes(&w);
    let reply = ask(&w, "are we done yet?");
    assert_eq!(reply, json!({ "finished": false, "chart": CHART_CARD, "open_decisions": [{ "id": store, "name": "Which store", "standing": "can be taken now" }], "not_yet_specified": [] }), "{reply}");
    assert_eq!(bytes(&w), before, "the card is not changed");
    assert!(front(&chart_text(&w)).contains("\nstate: open\n"), "{}", chart_text(&w));
    assert_eq!(asked(&w), [json!({ "chart": CHART_CARD, "users_words": "are we done yet?", "finished": false, "open_decisions": ["Which store"], "not_yet_specified": [] })]);

    // The chart stays open: a new ticket can still be written for it, and a vague line added.
    let language = ticket(&w, "Which language", true);
    add_vague(&w, VAGUE);
    let reply = ask(&w, "and now?");
    assert_eq!(reply["finished"], false, "{reply}");
    assert_eq!(reply["open_decisions"], json!([{ "id": store, "name": "Which store", "standing": "can be taken now" }, { "id": language, "name": "Which language", "standing": "can be taken now" }]), "{reply}");
    assert_eq!(reply["not_yet_specified"], json!([VAGUE]), "{reply}");
    assert_eq!(asked(&w).last().unwrap(), &json!({ "chart": CHART_CARD, "users_words": "and now?", "finished": false, "open_decisions": ["Which store", "Which language"], "not_yet_specified": [VAGUE] }));

    // With every ticket of it closed and one vague line: not finished, giving the line.
    close(&w, &store, "Beads");
    close(&w, &language, "Rust");
    let before = bytes(&w);
    let reply = ask(&w, "surely now");
    assert_eq!(reply, json!({ "finished": false, "chart": CHART_CARD, "open_decisions": [], "not_yet_specified": [VAGUE] }), "{reply}");
    assert_eq!(bytes(&w), before, "the card is not changed");
    assert_eq!(asked(&w).last().unwrap(), &json!({ "chart": CHART_CARD, "users_words": "surely now", "finished": false, "open_decisions": [], "not_yet_specified": [VAGUE] }));

    // With the line taken away: finished. The ticket of no chart is still open, and does not keep it from that.
    remove_vague(&w, VAGUE);
    let (open, refused) = call(&w, "open_decision_tickets", &json!({}));
    assert!(!refused, "{open}");
    assert_eq!(open["open"].as_array().map(Vec::len), Some(1), "the ticket of no chart is still open: {open}");
    let (text_before, asked_before, changes_before) = (chart_text(&w), asked(&w).len(), map_changes(&w).len());
    let words = "yes: the \"planning\" is done — fertig";
    let reply = ask(&w, words);
    assert_eq!(reply, json!({ "finished": true, "chart": CHART_CARD }), "{reply}");
    let text = chart_text(&w);
    assert!(front(&text).contains("\nstate: finished\n") && !front(&text).contains("\nstate: open\n"), "{text}");
    // Every other byte of the card but the line of its front matter that says when it was written is as it was.
    assert!(front(&text_before).contains("\nstate: open\n"), "{text_before}");
    assert_eq!(but_stamp(&text), but_stamp(&text_before).replacen("\nstate: open\n", "\nstate: finished\n", 1), "{text}");
    assert_eq!(destination_bytes(&w), DESTINATION.as_bytes());

    // That call added exactly one entry of the asking, and exactly one of a change to the map, each with the words.
    let all = asked(&w);
    assert_eq!(all.len(), asked_before + 1, "{all:?}");
    assert_eq!(all.last().unwrap(), &json!({ "chart": CHART_CARD, "users_words": words, "finished": true, "open_decisions": [], "not_yet_specified": [] }));
    let changes = map_changes(&w);
    assert_eq!(changes.len(), changes_before + 1, "{changes:?}");
    assert_eq!(changes.last().unwrap()["card"], CHART_CARD, "{changes:?}");
    assert_eq!(changes.last().unwrap()["users_words"], words, "{changes:?}");
}

#[test]
fn the_users_word_that_they_are_done_is_recorded_and_does_not_make_the_chart_finished() {
    let w = project("chart-finished-word");
    make(&w);
    let id = ticket(&w, "Which store", true);
    let words = "we are done, the planning is \"finished\"";
    let reply = ask(&w, words);
    assert_eq!(reply["finished"], false, "{reply}");
    let all = asked(&w);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0], json!({ "chart": CHART_CARD, "users_words": words, "finished": false, "open_decisions": ["Which store"], "not_yet_specified": [] }));
    let now = where_am_i(&w);
    assert_eq!(now["chart"], json!({ "card": CHART_CARD, "name": NAME, "destination": DESTINATION, "not_yet_specified": 0 }), "{now}");

    // Each refusal is marked as one, says why in its words, changes nothing and leaves no such entry.
    let before = bytes(&w);
    let strict = "the call was not carried out, and nothing was changed: `users_words` must be a string, and was given as ";
    let refusals: [(Value, String); 6] = [
        (json!({}), NO_WORDS.to_string()),
        (json!({ "users_words": "" }), NO_WORDS.to_string()),
        (json!({ "users_words": " \t" }), NO_WORDS.to_string()),
        (json!({ "users_words": 7 }), format!("{strict}a number")),
        (json!({ "users_words": ["done"] }), format!("{strict}a list")),
        (json!({ "users_words": true }), format!("{strict}true or false")),
    ];
    for (args, why) in refusals {
        let (reply, refused) = call(&w, FINISH_CHART, &args);
        assert!(refused, "{args}: {reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert_eq!(reply["why"], why.as_str(), "{args}");
        assert_eq!(asked(&w).len(), 1, "{args} left no entry");
        assert_eq!(bytes(&w), before, "{args} left the card as it was");
    }

    // A store that cannot be asked: refused in the store's words. The ticket is closed first, so that a store
    // taken for one that holds nothing would have the chart finished.
    close(&w, &id, "Beads");
    let before = bytes(&w);
    *w.store.fail.lock().unwrap() = Some(MADE_TO_FAIL.to_string());
    let (reply, refused) = call(&w, FINISH_CHART, &json!({ "users_words": words }));
    assert!(refused, "{reply}");
    assert_eq!(reply["refused"], true, "{reply}");
    assert!(reply["why"].as_str().unwrap().contains(MADE_TO_FAIL), "{reply}");
    assert!(reply.get("finished").is_none(), "{reply}");
    assert_eq!(asked(&w).len(), 1, "it left no entry");
    assert_eq!(bytes(&w), before, "the card is as it was");
    *w.store.fail.lock().unwrap() = None;

    // With no chart at all it is refused, and no entry is made.
    let none = project("chart-finished-word-no-chart");
    let (reply, refused) = call(&none, FINISH_CHART, &json!({ "users_words": words }));
    assert!(refused, "{reply}");
    assert_eq!(reply["refused"], true, "{reply}");
    assert_eq!(reply["why"], NO_CHART, "{reply}");
    assert!(asked(&none).is_empty() && map_changes(&none).is_empty());
}

#[test]
fn finishing_a_chart_the_maps_checks_turn_away_leaves_it_open() {
    let w = project("chart-finished-turned-away");
    make(&w);
    let cmd = PathBuf::from(std::env::var("SYSTEMROOT").expect("SYSTEMROOT is set")).join("System32").join("cmd.exe");
    lock(&w.shared).settings["map_checks"] = json!([{ "name": "never met", "program": cmd.to_string_lossy(), "args": ["/C", "exit 1"] }]);
    let before = bytes(&w);
    let words = "that is all of it, we are done";
    let (reply, refused) = call(&w, FINISH_CHART, &json!({ "users_words": words }));
    assert!(!refused, "{reply}");
    assert!(reply.get("refused").is_none(), "{reply}");
    assert_eq!(reply["finished"], false, "{reply}");
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(reply["checks_not_met"].as_array().map(Vec::len), Some(1), "{reply}");
    assert_eq!(bytes(&w), before, "the card is as it was");
    assert!(front(&chart_text(&w)).contains("\nstate: open\n"), "{}", chart_text(&w));
    let now = where_am_i(&w);
    assert_eq!(now["chart"], json!({ "card": CHART_CARD, "name": NAME, "destination": DESTINATION, "not_yet_specified": 0 }), "{now}");
    assert_eq!(asked(&w), [json!({ "chart": CHART_CARD, "users_words": words, "finished": false, "open_decisions": [], "not_yet_specified": [] })]);

    // With the map's checks met again, the same call says it is finished.
    lock(&w.shared).settings["map_checks"] = json!([]);
    let reply = ask(&w, words);
    assert_eq!(reply, json!({ "finished": true, "chart": CHART_CARD }), "{reply}");
    assert!(front(&chart_text(&w)).contains("\nstate: finished\n"), "{}", chart_text(&w));
    assert_eq!(asked(&w).len(), 2);
}

#[test]
fn once_the_first_chart_is_finished_a_second_is_made() {
    let w = project("chart-finished-second");
    make(&w);
    let second = json!({ "name": SECOND_NAME, "destination": SECOND_DESTINATION, "users_words": "yes, the player next" });
    let (reply, refused) = call(&w, MAKE_CHART, &second);
    assert!(refused, "{reply}");
    assert_eq!(reply["why"], SECOND_REFUSED, "{reply}");
    assert_eq!(charts(&w).len(), 1);

    finish(&w, "we are done with the first");
    let first = bytes(&w);
    let (reply, refused) = call(&w, MAKE_CHART, &second);
    assert!(!refused, "{reply}");
    assert_eq!(reply, json!({ "made": true, "chart": { "card": SECOND_CARD, "name": SECOND_NAME, "destination": SECOND_DESTINATION } }), "{reply}");

    // The map holds two cards of type Chart, one finished and one open, and the first is where and as it was.
    let all = charts(&w);
    assert_eq!(all.len(), 2, "{all:?}");
    assert_eq!(all.iter().filter(|text| front(text).contains("\nstate: finished\n")).count(), 1, "{all:?}");
    assert_eq!(all.iter().filter(|text| front(text).contains("\nstate: open\n")).count(), 1, "{all:?}");
    assert_eq!(bytes(&w), first, "the first card stays as it was");
    assert!(front(&chart_text(&w)).contains("\nstate: finished\n"));
    assert!(front(&String::from_utf8(bytes_of(&w, SECOND_CARD)).unwrap()).contains("\nstate: open\n"));

    // A ticket written for the chart now belongs to the second.
    let id = ticket(&w, "Which codec", true);
    let (read, refused) = call(&w, "read_decision_ticket", &json!({ "ticket": id }));
    assert!(!refused, "{read}");
    assert_eq!(read["chart"], SECOND_CARD, "{read}");
    // And asking about the open chart is asking about the second: the first is left as it is.
    let reply = ask(&w, "done again?");
    assert_eq!(reply, json!({ "finished": false, "chart": SECOND_CARD, "open_decisions": [{ "id": id, "name": "Which codec", "standing": "can be taken now" }], "not_yet_specified": [] }), "{reply}");
    assert_eq!(bytes(&w), first);

    // The second is finished in its turn. A line of its destination that starts as the line of its state does is
    // left as it is: only the front matter is changed.
    close(&w, &id, "The free one");
    let reply = ask(&w, "now the second is done");
    assert_eq!(reply, json!({ "finished": true, "chart": SECOND_CARD }), "{reply}");
    let text = String::from_utf8(bytes_of(&w, SECOND_CARD)).unwrap();
    assert!(front(&text).contains("
state: finished
"), "{text}");
    assert!(text.contains(&format!("
# Destination

{SECOND_DESTINATION}

# Decisions so far
")), "{text}");
    assert!(where_am_i(&w)["chart"].is_null());
    assert_eq!(bytes(&w), first);
}

#[test]
fn with_no_chart_open_the_charts_tools_are_refused() {
    let w = project("chart-finished-refused");
    make(&w);
    add_vague(&w, VAGUE);
    remove_vague(&w, VAGUE);
    finish(&w, "we are done");
    let (before, asked_before, changes_before) = (bytes(&w), asked(&w).len(), map_changes(&w).len());
    let refusals: [(&str, Value, &str); 5] = [
        (READ_CHART, json!({}), NO_CHART),
        (ADD_LINE, json!({ "under": NOT_YET_SPECIFIED, "line": "A line", "users_words": WORDS }), NO_CHART),
        (REMOVE_LINE, json!({ "line": VAGUE, "users_words": WORDS }), NO_CHART),
        (FINISH_CHART, json!({ "users_words": "done, again" }), NO_CHART),
        (WRITE_TICKET, json!({ "name": "Too late", "question": "Which one?", "cards": ["/project.md"], "users_words": "yes, ask that", "for_chart": true }), TICKET_WITH_NO_CHART),
    ];
    for (tool, args, why) in refusals {
        let (reply, refused) = call(&w, tool, &args);
        assert!(refused, "{tool} is refused: {reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert_eq!(reply["why"], why, "{tool}");
        assert_eq!(bytes(&w), before, "{tool} left the finished card as it was");
        assert_eq!((asked(&w).len(), map_changes(&w).len()), (asked_before, changes_before), "{tool} left no entry");
    }
    let (open, refused) = call(&w, "open_decision_tickets", &json!({}));
    assert!(!refused, "{open}");
    assert_eq!(open["open"], json!([]), "no ticket was written");
}

/// A second Gate over a world's project folder and its ticket store, which holds nothing of the first in memory:
/// it is made afresh from the folder, with the first's settings, and reads the record the folder holds.
fn second_gate(first: &World) -> World {
    let settings = lock(&first.shared).settings.clone();
    let mut gate = Gate::new(Ledger::open(&first.project.join(".cope").join("gate")).unwrap(), first.project.clone(), settings);
    gate.tickets = first.store.clone();
    cope_gate::wire(&mut gate);
    let shared: Shared = Arc::new((Mutex::new(gate), Condvar::new()));
    World { shared, store: first.store.clone(), project: first.project.clone() }
}

#[test]
fn where_am_i_names_no_chart_when_the_only_one_is_finished_also_on_a_gate_started_again() {
    let first = project("chart-finished-where");
    make(&first);
    assert_eq!(where_am_i(&first)["chart"]["card"], CHART_CARD);
    finish(&first, "we are done");
    let on_first = where_am_i(&first);
    assert!(on_first.as_object().unwrap().contains_key("chart") && on_first["chart"].is_null(), "{on_first}");

    let second = second_gate(&first);
    assert!(!Arc::ptr_eq(&first.shared, &second.shared), "it is another Gate");
    let on_second = where_am_i(&second);
    assert!(on_second.as_object().unwrap().contains_key("chart") && on_second["chart"].is_null(), "{on_second}");
    let (reply, refused) = call(&second, READ_CHART, &json!({}));
    assert!(refused && reply["why"] == NO_CHART, "{reply}");

    // After a second chart is made, both name the second, with its destination word for word. It is made on the
    // Gate that was started again, and the first is asked last: two Gates that write to one record in turn leave
    // a record a third could not open, so nothing is written after the first has answered.
    let (reply, refused) = call(&second, MAKE_CHART, &json!({ "name": SECOND_NAME, "destination": SECOND_DESTINATION, "users_words": "yes, the player next" }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
    let chart = json!({ "card": SECOND_CARD, "name": SECOND_NAME, "destination": SECOND_DESTINATION, "not_yet_specified": 0 });
    assert_eq!(where_am_i(&second)["chart"], chart);
    assert_eq!(where_am_i(&first)["chart"], chart);
}

/// The first program `where.exe` finds by a name that ends cleanly when run with the arguments given.
fn found(name: &str, args: &[&str]) -> String {
    let out = Command::new("where.exe").arg(name).output().unwrap_or_else(|e| panic!("where.exe could not be run to find {name}: {e}"));
    let all = String::from_utf8_lossy(&out.stdout).to_string();
    all.lines().map(str::trim).filter(|at| !at.is_empty()).find(|at| Command::new(at).args(args).output().is_ok_and(|ran| ran.status.success()))
        .map(String::from).unwrap_or_else(|| panic!("no {name} that runs {args:?} cleanly was found among: {all:?}. This test needs one, and does not pass without it"))
}

#[test]
fn a_chart_is_marked_finished_through_the_okf_checker_as_a_set_up_project_runs_it() {
    let python = found("python", &["-c", "import yaml"]);
    let node = found("node", &["--version"]);
    let tool = |name: &str| repo().join("tools").join("okf").join(name).to_string_lossy().to_string();
    let w = project_with("chart-finished-okf", json!({
        "map_checks": [{ "name": "okf", "program": python, "args": [tool("check.py"), "{bundle}"] }],
        "after_map_change": [{ "name": "index", "program": node, "args": [tool("index.mjs"), "{bundle}"] }],
    }));
    make(&w);
    let index_at = w.project.join("map").join("charts").join("index.md");
    let index = fs::read_to_string(&index_at).expect("the index of the charts is on the map");
    let first_line = format!("* [{NAME}](chart-1.md) - {DESCRIPTION}");
    assert!(index.lines().any(|l| l == first_line), "{index}");

    // A second change, tried against a map that holds that index, and a third.
    add_vague(&w, VAGUE);
    remove_vague(&w, VAGUE);

    let reply = ask(&w, "we are done");
    assert_eq!(reply, json!({ "finished": true, "chart": CHART_CARD }), "{reply}");
    assert!(front(&chart_text(&w)).contains("\nstate: finished\n"), "{}", chart_text(&w));

    // A second chart, of another name, is then made, and the index holds one entry line for each of the two.
    let (reply, refused) = call(&w, MAKE_CHART, &json!({ "name": SECOND_NAME, "destination": SECOND_DESTINATION, "users_words": "yes, the player next" }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
    assert_eq!(reply["chart"]["card"], SECOND_CARD, "{reply}");
    let index = fs::read_to_string(&index_at).unwrap();
    let second_line = format!("* [{SECOND_NAME}](chart-2.md) - {DESCRIPTION}");
    for line in [first_line.as_str(), second_line.as_str()] {
        assert_eq!(index.lines().filter(|l| *l == line).count(), 1, "one entry line for it: {line}\n{index}");
    }
    assert_eq!(index.lines().filter(|l| l.starts_with("* [")).count(), 2, "{index}");
}

#[test]
fn the_tool_that_says_a_chart_is_finished_is_listed_and_named_in_the_orcs_instructions() {
    let w = project("chart-finished-listed");
    let listing = tools(&w).into_iter().find(|t| t["name"] == FINISH_CHART).expect("the list holds finish_chart");
    assert_eq!(listing["description"], FINISH_CHART_DOES);
    assert_eq!(listing["inputSchema"]["required"], json!(["users_words"]), "{listing}");
    let given: Vec<String> = listing["inputSchema"]["properties"].as_object().unwrap().keys().cloned().collect();
    assert_eq!(given, ["users_words"], "it takes one argument: {listing}");
    assert_eq!(listing["inputSchema"]["properties"]["users_words"]["type"], "string", "{listing}");

    let instructions = fs::read_to_string(repo().join("plugin").join("commands").join("cope.md")).unwrap();
    let lines: Vec<&str> = instructions.lines().filter(|line| line.starts_with("- **The chart.**")).collect();
    assert_eq!(lines.len(), 1, "exactly one line of the instructions starts with the chart's bullet");
    for sentence in SENTENCES {
        assert!(lines[0].contains(sentence), "the line of the chart holds: {sentence}");
        assert_eq!(instructions.matches(sentence).count(), 1, "it is in the instructions once: {sentence}");
    }
    // They stand in their order, in the place of what was taken out: straight after the sentence before it, and
    // they end the line.
    assert!(lines[0].ends_with(&format!("{STANDS_AFTER} {}", SENTENCES.join(" "))), "{}", lines[0]);
    for gone in TAKEN_OUT {
        assert!(!lines[0].contains(gone), "the line of the chart no longer holds: {gone}");
    }
    assert!(!instructions.contains(TAKEN_OUT[0]), "the instructions no longer hold: {}", TAKEN_OUT[0]);
    assert!(!lines[0].contains("cannot yet"), "the line of the chart says of nothing that the Gate cannot yet do it: {}", lines[0]);

    let binding = fs::read_to_string(repo().join("map").join("bindings").join("desk.md")).unwrap();
    let files = binding.lines().find(|l| l.starts_with("files: [")).expect("the binding card lists its files");
    assert!(files.trim_start_matches("files: [").trim_end_matches(']').split(", ").any(|one| one == BOUND_FILE), "{files}");
    assert!(binding.lines().any(|l| l == BOUND_LINE), "{binding}");
}
