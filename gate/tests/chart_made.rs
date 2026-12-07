//! A chart is a card on the project's map that the Gate makes and keeps: spec 05, the chart's behaviours 5, 7, 8
//! and 10, each in its first cut.
//!
//! Each test drives a Gate by a script, one call of the Orc's tools at a time, on a made-up project whose map
//! holds one card for the whole project, which the Gate checks itself, and whose tickets are kept in memory.
//! Nothing here reaches inside the Gate: what is read is the reply, the card on the map, the record, the Gate's
//! list of tools, the Orc's instructions and the binding cards. No card of the map gives these as behaviours with
//! a name, so no marker says which behaviour a test shows.

mod common;
use common::book::{call, put, recorded, tools};
use common::world::{world_with, World};
use cope_gate::gate::lock;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

// The names this plan fixes, each written once.
const MAKE_CHART: &str = "make_chart";
const WRITE_TICKET: &str = "write_decision_ticket";
const READ_TICKET: &str = "read_decision_ticket";
const OPEN_TICKETS: &str = "open_decision_tickets";
const CLOSE_TICKET: &str = "close_decision_ticket";
const WHERE_AM_I: &str = "where_am_i";
const CREATE_CARD: &str = "create_card";
const CHANGE_CARD: &str = "change_card";
const FOR_CHART: &str = "for_chart";
const MAP_CHANGE: &str = "map change";
const TICKET_WRITTEN: &str = "decision ticket written";
const CHART_CARD: &str = "/charts/chart-1.md";

const NAME: &str = "The \"first\" chart: a (try) | one";
const DESTINATION: &str = "Ship the editor: \"quoted\" | bar  two spaces é.\r\n\r\nNot the player:\n  # not a heading\ngenerated: by hand";
const WORDS: &str = "yes, that is where it is heading";
const DESCRIPTION: &str = "A chart: where one piece of planning is heading, what has been decided, what is still too vague to ask, and what was ruled out.";
/// The card's text after the line that closes its front matter, as it is when the chart is made.
const BODY: &str = "\n# Destination\n\nShip the editor: \"quoted\" | bar  two spaces é.\r\n\r\nNot the player:\n  # not a heading\ngenerated: by hand\n\n# Decisions so far\n\n# Not yet specified\n\n# Out of scope\n";

const NOT_MADE: &str = "the chart was not made: ";
const NOT_WITH_CREATE_CARD: &str = "a chart is made with make_chart, and not with create_card: the Gate keeps one chart open at a time";
const NOT_WITH_CHANGE_CARD: &str = "a chart is changed only through the Gate's own tools for a chart, and not with change_card. Nothing was changed";
const GOES_ON: &str = " (the answer goes on: read the ticket)";

const MAKE_CHART_DOES: &str = "Make the chart of one piece of planning, once the user has agreed its destination. The Gate keeps it as a card with four parts: Destination, Decisions so far, Not yet specified and Out of scope. Open decisions are not listed on it: they are the open decision tickets. Only one chart is open at a time: a second is refused until the first is finished. One with no name, no destination or no words of the user's is refused, and nothing is written.";
const FOR_CHART_SAYS: &str = "True where the ticket is written for the chart that is open. You never say which chart: only one is open at a time. Left out, the ticket belongs to no chart. With no chart open, a ticket written for the chart is refused";
const WHERE_AM_I_SAYS: &str = "It names the chart that is not finished, with its destination.";

/// The six sentences that remain of those the Orc's instructions gained on the line of the chart.
const SENTENCES: [&str; 6] = [
    "Where the method calls for a chart, make it with `make_chart`, once the user has agreed the destination: give its `name`, its `destination` and, in `users_words`, the user's words agreeing to the destination, unchanged.",
    "Only one chart is open at a time: a second is refused until the first is finished.",
    "A chart's card is made and changed only through the Gate's tools for a chart: `create_card` refuses the type Chart, and `change_card` refuses a chart's card.",
    "Write a decision ticket of the chart with `for_chart` set to true in `write_decision_ticket`: you never say which chart, and a ticket that is not for the chart leaves `for_chart` out.",
    "When a decision ticket of the chart is closed, the Gate writes its line under 'Decisions so far' itself, from the ticket's name and its answer: you have no step of your own for it.",
    "`where_am_i` names the chart that is not finished, with its destination, and marks each open decision ticket that belongs to it.",
];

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

fn on_map(w: &World, card: &str) -> PathBuf {
    w.project.join("map").join(card.trim_start_matches('/'))
}

/// The bytes of the chart's card, as the file holds them.
fn bytes(w: &World) -> Vec<u8> {
    fs::read(on_map(w, CHART_CARD)).unwrap()
}

fn chart_text(w: &World) -> String {
    String::from_utf8(bytes(w)).unwrap()
}

/// The card's text after the line that closes its front matter.
fn body(text: &str) -> &str {
    let close = text.find("\n---\n").expect("the card has front matter");
    &text[close + 5..]
}

/// How many cards of type Chart the folder `charts` holds.
fn charts(w: &World) -> usize {
    let Ok(read) = fs::read_dir(w.project.join("map").join("charts")) else { return 0 };
    read.flatten().filter(|e| fs::read_to_string(e.path()).is_ok_and(|text| text.contains("\ntype: Chart\n") || text.starts_with("---\ntype: Chart\n"))).count()
}

fn map_changes(w: &World) -> usize {
    recorded(w, MAP_CHANGE).len()
}

fn chart_args(name: &str, destination: &str, words: &str) -> Value {
    json!({ "name": name, "destination": destination, "users_words": words })
}

/// Make the chart every test starts from.
fn make(w: &World) -> Value {
    let (reply, refused) = call(w, MAKE_CHART, &chart_args(NAME, DESTINATION, WORDS));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
    reply
}

/// Write a decision ticket, for the chart or for none. Returns its id.
fn ticket(w: &World, name: &str, for_chart: bool) -> String {
    let mut args = json!({ "name": name, "question": format!("What about {name}?"), "cards": ["/project.md"], "users_words": "yes, ask that" });
    if for_chart {
        args[FOR_CHART] = json!(true);
    }
    let (reply, refused) = call(w, WRITE_TICKET, &args);
    assert!(!refused, "{reply}");
    assert_eq!(reply["written"], true, "{reply}");
    reply["decision_ticket"]["id"].as_str().unwrap().to_string()
}

fn close(w: &World, id: &str, answer: &str) -> Value {
    let (reply, refused) = call(w, CLOSE_TICKET, &json!({ "ticket": id, "answer": answer }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["closed"], true, "{reply}");
    reply
}

fn read(w: &World, id: &str) -> Value {
    let (reply, refused) = call(w, READ_TICKET, &json!({ "ticket": id }));
    assert!(!refused, "{reply}");
    reply
}

fn open_tickets(w: &World) -> Vec<Value> {
    let (reply, refused) = call(w, OPEN_TICKETS, &json!({}));
    assert!(!refused, "{reply}");
    reply["open"].as_array().cloned().unwrap()
}

fn where_am_i(w: &World) -> Value {
    let (reply, refused) = call(w, WHERE_AM_I, &json!({}));
    assert!(!refused, "{reply}");
    reply
}

fn keys(of: &Value) -> Vec<String> {
    let mut keys: Vec<String> = of.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    keys
}

fn listing(w: &World, tool: &str) -> Value {
    tools(w).into_iter().find(|t| t["name"] == tool).unwrap_or_else(|| panic!("the list holds {tool}"))
}

#[test]
fn a_chart_is_made_with_its_four_parts_and_read_back_and_each_refusal_changes_nothing() {
    let w = project("chart-made");
    let before = map_changes(&w);
    let reply = make(&w);
    assert_eq!(reply["chart"], json!({ "card": CHART_CARD, "name": NAME, "destination": DESTINATION }), "{reply}");
    assert_eq!(charts(&w), 1, "exactly one card of type Chart is under charts");

    // Read back with the tool that reads a card, its text is exactly the text the plan gives.
    let (read, refused) = call(&w, "card", &json!({ "path": CHART_CARD }));
    assert!(!refused, "{read}");
    let text = read["text"].as_str().unwrap();
    assert_eq!(text, chart_text(&w), "the tool gives the file as it is");
    let front = format!("---\ntype: Chart\ntitle: \"The \\\"first\\\" chart: a (try) | one\"\ndescription: \"{DESCRIPTION}\"\nstate: open\nstatus: draft\ngenerated: {{ by: cope-gate/{}, at: ", env!("CARGO_PKG_VERSION"));
    assert!(text.starts_with(&front), "{text}");
    let stamp = &text[front.len()..text.find("\n---\n").unwrap()];
    assert!(stamp.ends_with(" }") && !stamp.contains('\n') && stamp.len() > 12, "the time, and the end of the line: {stamp:?}");
    assert_eq!(body(text), BODY, "{text}");

    // The record holds exactly one more entry of a change to the map, for this card, in the user's words.
    let changes = recorded(&w, MAP_CHANGE);
    assert_eq!(changes.len(), before + 1, "{changes:?}");
    let entry = changes.last().unwrap();
    assert_eq!(entry["card"], CHART_CARD, "{entry}");
    assert_eq!(entry["users_words"], WORDS, "{entry}");
    assert!(entry.to_string().contains(json!(DESTINATION).to_string().trim_matches('"')), "the entry holds the destination character for character: {entry}");

    let (stands, refused) = call(&w, "map_standing", &json!({}));
    assert!(!refused, "{stands}");
    assert_eq!(stands["holds_together"], true, "{stands}");
    assert_eq!(stands["problems"], json!([]), "{stands}");

    // Each refusal is marked as one, says why in its words, and changes nothing.
    let second = format!("{NOT_MADE}the chart \"{NAME}\" ({CHART_CARD}) is not finished, and only one chart is open at a time");
    let refusals: [(Value, &str); 11] = [
        (chart_args("", "Somewhere", WORDS), "it has no name"),
        (chart_args("Second", "  ", WORDS), "it has no destination"),
        (chart_args("Second", "Somewhere", ""), "it comes with no words of the user's agreeing to its destination"),
        (chart_args("Second", "Somewhere", WORDS), second.as_str()),
        (chart_args("Two\nlines", "Somewhere", WORDS), "its name must be on one line"),
        (chart_args("Two\r\nlines", "Somewhere", WORDS), "its name must be on one line"),
        (chart_args("Two\u{2028}lines", "Somewhere", WORDS), "its name must be on one line"),
        (chart_args("A [bracket", "Somewhere", WORDS), "its name holds [ or ], which the index of the map cannot carry"),
        (chart_args("A bracket]", "Somewhere", WORDS), "its name holds [ or ], which the index of the map cannot carry"),
        (chart_args("Second", "Somewhere\n# Decisions so far", WORDS), "a line of its destination starts with #, which the card would read as a heading"),
        (chart_args("Second", "#x", WORDS), "a line of its destination starts with #, which the card would read as a heading"),
    ];
    let (cards_before, changes_before, bytes_before) = (charts(&w), map_changes(&w), bytes(&w));
    for (args, words) in refusals {
        let (reply, refused) = call(&w, MAKE_CHART, &args);
        assert!(refused, "{args} is refused: {reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        let why = reply["why"].as_str().unwrap();
        assert!(why.starts_with(NOT_MADE) && why.contains(words), "{args}: {why}");
        assert_eq!((charts(&w), map_changes(&w)), (cards_before, changes_before), "{args} changed nothing");
        assert_eq!(bytes(&w), bytes_before);
    }
    // An argument of the wrong shape is refused by the strict reader, in its words, and changes nothing.
    let (reply, refused) = call(&w, MAKE_CHART, &json!({ "name": 7, "destination": "Somewhere", "users_words": WORDS }));
    assert!(refused, "{reply}");
    assert_eq!(reply["refused"], true, "{reply}");
    assert_eq!(reply["why"], "the call was not carried out, and nothing was changed: `name` must be a string, and was given as a number", "{reply}");
    assert_eq!((charts(&w), map_changes(&w)), (cards_before, changes_before), "a name of the wrong shape changed nothing");
    // Every reason is given at once.
    let w = project("chart-made-all-at-once");
    let (reply, refused) = call(&w, MAKE_CHART, &chart_args("", "", ""));
    assert!(refused, "{reply}");
    assert_eq!(reply["why"], format!("{NOT_MADE}it has no name; it has no destination; it comes with no words of the user's agreeing to its destination"));
    assert_eq!((charts(&w), map_changes(&w)), (0, 0));
}

#[test]
fn a_card_of_type_chart_is_not_made_with_create_card() {
    let w = project("chart-not-create-card");
    for card in ["/charts/chart-1.md", "/notes/a-chart.md"] {
        let args = json!({ "card": card, "type": "Chart", "title": "A chart by hand", "description": "A chart nobody made with the chart's tool.", "purpose": "To be a chart.", "users_words": WORDS });
        let (reply, refused) = call(&w, CREATE_CARD, &args);
        assert!(refused, "{reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert!(reply["why"].as_str().unwrap().contains(NOT_WITH_CREATE_CARD), "{reply}");
        assert!(!on_map(&w, card).exists(), "no card is written at {card}");
        assert_eq!(map_changes(&w), 0);
    }
}

#[test]
fn a_charts_card_is_not_changed_with_change_card() {
    let w = project("chart-not-change-card");
    make(&w);
    let id = ticket(&w, "Which store", true);
    close(&w, &id, "Beads");
    assert!(chart_text(&w).contains("# Decisions so far\n\n- Which store: Beads\n"), "{}", chart_text(&w));
    let (bytes_before, changes_before) = (bytes(&w), map_changes(&w));
    let steps = [
        json!({ "op": "add_line", "section": "Out of scope", "new": "The player" }),
        json!({ "op": "add_line", "section": "Not yet specified", "new": "How it is sold" }),
        json!({ "op": "remove_line", "section": "Decisions so far", "old": "Which store: Beads" }),
        json!({ "op": "set_text", "section": "Destination", "new": "Somewhere else" }),
        json!({ "op": "set_front", "key": "title", "new": "Another name" }),
    ];
    for step in steps {
        let (reply, refused) = call(&w, CHANGE_CARD, &json!({ "card": CHART_CARD, "steps": [step], "users_words": WORDS }));
        assert!(refused, "{step} is refused: {reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert!(reply["why"].as_str().unwrap().contains(NOT_WITH_CHANGE_CARD), "{reply}");
        assert_eq!(bytes(&w), bytes_before, "{step} left the card's bytes as they were");
        assert_eq!(map_changes(&w), changes_before, "{step} made no entry of a change");
    }
    // Every other card is changed as it always was.
    let (reply, refused) = call(&w, CHANGE_CARD, &json!({ "card": "/project.md", "steps": [{ "op": "add_line", "section": "Behaviours", "new": "Keeps the score." }], "users_words": WORDS }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["applied"], true, "{reply}");
}

#[test]
fn a_decision_ticket_written_for_the_chart_belongs_to_it_and_one_for_a_chart_when_none_is_open_is_refused() {
    let w = project("chart-ticket-belongs");
    let asked = |name: &str, for_chart: Value| json!({ "name": name, "question": "Which one?", "cards": ["/project.md"], "users_words": "yes, ask that", FOR_CHART: for_chart });
    // With no chart, a ticket for the chart is refused, and nothing is written.
    let (reply, refused) = call(&w, WRITE_TICKET, &asked("Too early", json!(true)));
    assert!(refused, "{reply}");
    assert_eq!(reply["why"], "the decision ticket was not written: it is written for the chart, and no chart is open", "{reply}");
    assert!(open_tickets(&w).is_empty() && recorded(&w, TICKET_WRITTEN).is_empty());

    make(&w);
    let of_chart = ticket(&w, "Which store", true);
    let of_none = ticket(&w, "Which colour", false);
    assert_eq!(read(&w, &of_chart)["chart"], CHART_CARD);
    assert!(read(&w, &of_none).get("chart").is_none(), "{}", read(&w, &of_none));

    let written = recorded(&w, TICKET_WRITTEN);
    assert_eq!(written.len(), 2, "{written:?}");
    assert_eq!(written[0]["chart"], CHART_CARD, "{}", written[0]);
    assert!(written[1].get("chart").is_none(), "{}", written[1]);

    let open = open_tickets(&w);
    let entry = |id: &str| open.iter().find(|t| t["id"] == id).cloned().unwrap();
    assert_eq!(entry(&of_chart)["chart"], CHART_CARD, "{open:?}");
    assert!(entry(&of_none).get("chart").is_none(), "{open:?}");

    // Given as anything but true or false, it is refused in the strict reader's form.
    let (reply, refused) = call(&w, WRITE_TICKET, &asked("Which shape", json!("yes")));
    assert!(refused, "{reply}");
    assert_eq!(reply["refused"], true, "{reply}");
    assert_eq!(reply["why"], "the call was not carried out, and nothing was changed: `for_chart` must be true or false, and was given as a string", "{reply}");
    assert_eq!(open_tickets(&w).len(), 2, "no ticket is written");
    assert_eq!(recorded(&w, TICKET_WRITTEN).len(), 2);
}

#[test]
fn closing_a_decision_ticket_of_the_chart_writes_its_line_under_decisions_so_far() {
    let w = project("chart-line-of-a-close");
    make(&w);
    let (of_chart, of_none) = (ticket(&w, "Do we need tickets", true), ticket(&w, "Which colour", false));
    let answer = "ok so we need Decision Teckets then";
    let changes_before = map_changes(&w);
    let reply = close(&w, &of_chart, answer);
    // The line is one change to the map, on the chart's card, with the answer, whole, as the user's words.
    let changes = recorded(&w, MAP_CHANGE);
    assert_eq!(changes.len(), changes_before + 1, "{changes:?}");
    assert_eq!(changes.last().unwrap()["card"], CHART_CARD, "{changes:?}");
    assert_eq!(changes.last().unwrap()["users_words"], answer, "{changes:?}");
    let line = format!("Do we need tickets: {answer}");
    assert_eq!(reply["chart_line"], json!({ "chart": CHART_CARD, "written": true, "line": line }), "{reply}");

    let text = chart_text(&w);
    // One line under 'Decisions so far'; the other three parts as they were.
    let expected = format!("\n# Destination\n\n{DESTINATION}\n\n# Decisions so far\n\n- {line}\n\n# Not yet specified\n\n# Out of scope\n");
    assert_eq!(body(&text), expected, "{text}");
    // The destination, read from the card's bytes, is the one the chart was made with, byte for byte.
    let all = bytes(&w);
    let (from, to) = (b"# Destination\n\n".as_slice(), b"\n\n# Decisions so far\n".as_slice());
    let start = all.windows(from.len()).position(|at| at == from).unwrap() + from.len();
    let end = start + all[start..].windows(to.len()).position(|at| at == to).unwrap();
    assert_eq!(&all[start..end], DESTINATION.as_bytes());
    assert!(text.contains("\ngenerated: by hand\n"), "its own line that starts generated: still stands");
    assert!(text.starts_with("---\ntype: Chart\ntitle: \"The \\\"first\\\" chart: a (try) | one\"\n"), "{text}");

    // Closing a ticket of no chart says nothing of a chart and leaves the card as it was.
    let (before, changes_before) = (bytes(&w), map_changes(&w));
    let reply = close(&w, &of_none, "blue");
    assert!(reply.get("chart_line").is_none(), "{reply}");
    assert_eq!(bytes(&w), before);
    assert_eq!(map_changes(&w), changes_before, "nothing about a chart is recorded");
}

#[test]
fn an_answer_or_a_name_of_more_than_one_line_is_written_as_its_first_line_and_the_ticket_keeps_it_whole() {
    let w = project("chart-line-cut");
    make(&w);
    let cases = [
        ("Which store", "Beads, for now.\nWe look again after the first release.", "Which store: Beads, for now. (the answer goes on: read the ticket)"),
        ("Which\nlanguage", "Rust", "Which: Rust (the answer goes on: read the ticket)"),
        ("How wide", "\r\n  Two spaces first\r\nand more", "How wide:   Two spaces first (the answer goes on: read the ticket)"),
    ];
    for (name, answer, line) in cases {
        assert!(line.ends_with(GOES_ON));
        let id = ticket(&w, name, true);
        let reply = close(&w, &id, answer);
        assert_eq!(reply["chart_line"], json!({ "chart": CHART_CARD, "written": true, "line": line }), "{reply}");
        // The change that wrote the line has the whole answer, every line of it, as the user's words.
        let changes = recorded(&w, MAP_CHANGE);
        assert_eq!(changes.last().unwrap()["users_words"], answer, "{changes:?}");
        // The ticket keeps its name and its answer whole.
        let whole = read(&w, &id);
        assert_eq!(whole["name"], name, "{whole}");
        assert_eq!(whole["answer"], answer, "{whole}");
    }
    let text = chart_text(&w);
    let (from, to) = (text.find("# Decisions so far\n").unwrap(), text.find("# Not yet specified\n").unwrap());
    assert_eq!(&text[from..to], "# Decisions so far\n\n- Which store: Beads, for now. (the answer goes on: read the ticket)\n- Which: Rust (the answer goes on: read the ticket)\n- How wide:   Two spaces first (the answer goes on: read the ticket)\n\n", "{text}");
}

// A line break alone, at the start, at the end, or with blank pieces around it, does not make a name or an answer of
// more than one line: only a second piece that is not blank does. The lines are the fix ticket's, each a literal.
#[test]
fn a_line_break_with_nothing_after_it_does_not_make_an_answer_or_a_name_go_on() {
    let w = project("chart-line-break-alone");
    make(&w);
    let cases = [
        ("One line", "Beads, for now.", "One line: Beads, for now."),
        ("Ends in a break", "Beads, for now.\n", "Ends in a break: Beads, for now."),
        ("Ends in a Windows break", "Beads, for now.\r\n", "Ends in a Windows break: Beads, for now."),
        ("Blank lines after", "Beads, for now.\n\n  \r\n\n", "Blank lines after: Beads, for now."),
        ("Two lines", "Beads, for now.\nWe look again later.", "Two lines: Beads, for now. (the answer goes on: read the ticket)"),
        ("Blank first", "\nBeads, for now.", "Blank first: Beads, for now."),
        ("Blank first then two", "\n\nBeads, for now.\n\nWe look again later.\n", "Blank first then two: Beads, for now. (the answer goes on: read the ticket)"),
        ("Name ends in a break\n", "Rust", "Name ends in a break: Rust"),
        ("Name with blank lines after\n\n  \r\n", "Rust", "Name with blank lines after: Rust"),
        ("\nName after a blank line", "Rust", "Name after a blank line: Rust"),
        ("Name of two\nlines", "Rust", "Name of two: Rust (the answer goes on: read the ticket)"),
        ("Both end in a break\n", "Rust\n", "Both end in a break: Rust"),
    ];
    for (name, answer, line) in cases {
        let id = ticket(&w, name, true);
        let reply = close(&w, &id, answer);
        assert_eq!(reply["chart_line"], json!({ "chart": CHART_CARD, "written": true, "line": line }), "{name:?} closed with {answer:?}: {reply}");
        // The change that wrote the line has the whole answer, its line breaks with it, as the user's words.
        let changes = recorded(&w, MAP_CHANGE);
        assert_eq!(changes.last().unwrap()["users_words"], answer, "{changes:?}");
        // The ticket keeps its name and its answer whole.
        let whole = read(&w, &id);
        assert_eq!(whole["name"], name, "{whole}");
        assert_eq!(whole["answer"], answer, "{whole}");
    }
    let text = chart_text(&w);
    let (from, to) = (text.find("# Decisions so far\n").unwrap(), text.find("# Not yet specified\n").unwrap());
    let lines: String = cases.iter().map(|(_, _, line)| format!("- {line}\n")).collect();
    assert_eq!(&text[from..to], format!("# Decisions so far\n\n{lines}\n"), "{text}");
}

#[test]
fn where_am_i_names_the_chart_that_is_not_finished_and_marks_its_open_decision_tickets() {
    let w = project("chart-where-am-i");
    let before = where_am_i(&w);
    assert!(before.as_object().unwrap().contains_key("chart") && before["chart"].is_null(), "{before}");

    make(&w);
    let (of_chart, of_none) = (ticket(&w, "Which store", true), ticket(&w, "Which colour", false));
    let now = where_am_i(&w);
    assert_eq!(now["chart"], json!({ "card": CHART_CARD, "name": NAME, "destination": DESTINATION, "not_yet_specified": 0 }), "{now}");
    let open = now["open_decision_tickets"].as_array().cloned().unwrap();
    let entry = |id: &str| open.iter().find(|t| t["id"] == id).cloned().unwrap();
    assert_eq!(entry(&of_chart)["chart"], CHART_CARD, "{open:?}");
    assert_eq!(keys(&entry(&of_chart)), ["chart", "id", "name", "standing", "still_waits_on"]);
    assert_eq!(keys(&entry(&of_none)), ["id", "name", "standing", "still_waits_on"], "one of no chart has exactly the keys it has today");
}

/// The first program `where.exe` finds by a name that ends cleanly when run with the arguments given.
fn found(name: &str, args: &[&str]) -> String {
    let out = Command::new("where.exe").arg(name).output().unwrap_or_else(|e| panic!("where.exe could not be run to find {name}: {e}"));
    let all = String::from_utf8_lossy(&out.stdout).to_string();
    all.lines().map(str::trim).filter(|at| !at.is_empty()).find(|at| Command::new(at).args(args).output().is_ok_and(|ran| ran.status.success()))
        .map(String::from).unwrap_or_else(|| panic!("no {name} that runs {args:?} cleanly was found among: {all:?}. This test needs one, and does not pass without it"))
}

#[test]
fn a_chart_is_kept_through_the_okf_checker_as_a_set_up_project_runs_it() {
    let python = found("python", &["-c", "import yaml"]);
    let node = found("node", &["--version"]);
    let tool = |name: &str| repo().join("tools").join("okf").join(name).to_string_lossy().to_string();
    let w = project_with("chart-okf", json!({
        "map_checks": [{ "name": "okf", "program": python, "args": [tool("check.py"), "{bundle}"] }],
        "after_map_change": [{ "name": "index", "program": node, "args": [tool("index.mjs"), "{bundle}"] }],
    }));
    let (reply, refused) = call(&w, MAKE_CHART, &chart_args(NAME, DESTINATION, WORDS));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
    let index = fs::read_to_string(on_map(&w, "/charts/index.md")).expect("the index of the charts is on the map");
    let line = format!("* [{NAME}](chart-1.md) - {DESCRIPTION}");
    assert!(index.lines().any(|l| l == line), "{index}");

    // A second change, tried against a map that holds that index, and a third.
    for (name, answer) in [("Which store", "Beads"), ("Which language", "Rust")] {
        let id = ticket(&w, name, true);
        let reply = close(&w, &id, answer);
        assert_eq!(reply["chart_line"]["written"], true, "{reply}");
    }
    assert!(chart_text(&w).contains("# Decisions so far\n\n- Which store: Beads\n- Which language: Rust\n\n# Not yet specified\n"), "{}", chart_text(&w));
}

#[test]
fn a_chart_the_maps_checks_turn_away_is_not_made() {
    let w = project("chart-turned-away");
    let cmd = PathBuf::from(std::env::var("SYSTEMROOT").expect("SYSTEMROOT is set")).join("System32").join("cmd.exe");
    lock(&w.shared).settings["map_checks"] = json!([{ "name": "never met", "program": cmd.to_string_lossy(), "args": ["/C", "exit 1"] }]);
    let (reply, refused) = call(&w, MAKE_CHART, &chart_args(NAME, DESTINATION, WORDS));
    assert!(!refused, "{reply}");
    assert!(reply.get("refused").is_none(), "{reply}");
    assert_eq!(reply["made"], false, "{reply}");
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(reply["checks_not_met"].as_array().map(Vec::len), Some(1), "{reply}");
    assert!(!on_map(&w, CHART_CARD).exists());
    assert!(where_am_i(&w)["chart"].is_null());

    lock(&w.shared).settings["map_checks"] = json!([]);
    let reply = make(&w);
    assert_eq!(reply["chart"]["card"], CHART_CARD, "{reply}");
}

#[test]
fn the_tools_that_make_a_chart_are_listed_and_named_in_the_orcs_instructions() {
    let w = project("chart-listed");
    let make_chart = listing(&w, MAKE_CHART);
    assert_eq!(make_chart["description"], MAKE_CHART_DOES);
    assert_eq!(make_chart["inputSchema"]["required"], json!(["name", "destination", "users_words"]));
    let given: Vec<String> = make_chart["inputSchema"]["properties"].as_object().unwrap().keys().cloned().collect();
    assert_eq!(given.len(), 3, "{given:?}");
    for argument in ["name", "destination", "users_words"] {
        assert_eq!(make_chart["inputSchema"]["properties"][argument]["type"], "string", "{make_chart}");
    }
    let write = listing(&w, WRITE_TICKET);
    assert_eq!(write["inputSchema"]["properties"][FOR_CHART], json!({ "type": "boolean", "description": FOR_CHART_SAYS }), "{write}");
    assert_eq!(write["inputSchema"]["required"], json!(["name", "question", "cards", "users_words"]), "it is not required");
    assert!(listing(&w, WHERE_AM_I)["description"].as_str().unwrap().ends_with(WHERE_AM_I_SAYS));

    let instructions = fs::read_to_string(repo().join("plugin").join("commands").join("cope.md")).unwrap();
    let lines: Vec<&str> = instructions.lines().filter(|line| line.starts_with("- **The chart.**")).collect();
    assert_eq!(lines.len(), 1, "exactly one line of the instructions starts with the chart's bullet");
    for sentence in SENTENCES {
        assert!(lines[0].contains(sentence), "the line of the chart holds: {sentence}");
    }
    let starts: Vec<usize> = SENTENCES.iter().map(|sentence| lines[0].find(sentence).expect("the sentence is on the line")).collect();
    assert!(starts.windows(2).all(|pair| pair[0] < pair[1]), "the six stand in their order on the line: {starts:?}");
    for gone in ["The Gate cannot yet keep a chart", "Where the method calls for a chart, tell the user so.", "The decision tickets are kept all the same.", "The Gate cannot yet write a line under 'Not yet specified' or 'Out of scope', and it cannot yet say that a chart is finished, so a second chart cannot yet be made. Where the method calls for one of those, tell the user so."] {
        assert!(!instructions.contains(gone), "the instructions no longer hold: {gone}");
    }

    // The two new files are tied to their parts on the binding cards: among the files, and on a line of their own.
    let bound = [
        ("desk.md", "gate/tests/chart_made.rs", "- `gate/tests/chart_made.rs`: A chart made through the Orc's tools on a made-up project, a decision ticket written for it and closed, its line on the chart, and the chart named in \"where am I\"."),
        ("librarian.md", "gate/src/chart.rs", "- `gate/src/chart.rs`: The chart kept as a card on the project's map: made with its four parts, found as the one that is not finished, and given the line of a decision ticket that closes."),
    ];
    for (card, file, line) in bound {
        let binding = fs::read_to_string(repo().join("map").join("bindings").join(card)).unwrap();
        let files = binding.lines().find(|l| l.starts_with("files: [")).expect("the binding card lists its files");
        assert!(files.trim_start_matches("files: [").trim_end_matches(']').split(", ").any(|one| one == file), "{files}");
        assert!(binding.lines().any(|l| l == line), "{binding}");
    }
}
