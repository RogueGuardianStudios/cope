//! The chart's line when a decision ticket closes, on every way the close can go: spec 05, the chart's
//! behaviour 8.
//!
//! Each test drives a Gate on a made-up project whose map holds one card for the whole project, which the Gate
//! checks itself, and whose tickets are kept in memory. A ticket is closed as the Orc closes it, one call of its
//! tools at a time, and once as the Gate's own code closes one, by the Tracker's act on the Gate as it is held.
//! Nothing here reaches inside the Gate: what is read is the reply, the card on the map, the record, the Gate's
//! list of tools, the Orc's instructions and the binding card.

mod common;
use common::book::{call, put, recorded, tools};
use common::world::{world_with, World};
use cope_gate::decisions;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, senders, standings};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

const MAKE_CHART: &str = "make_chart";
const READ_CHART: &str = "read_chart";
const ADD_LINE: &str = "add_chart_line";
const WRITE_TICKET: &str = "write_decision_ticket";
const READ_TICKET: &str = "read_decision_ticket";
const TAKE_UP: &str = "take_up_decision_ticket";
const CLOSE_TICKET: &str = "close_decision_ticket";
const WHERE_AM_I: &str = "where_am_i";
const MAP_CHANGE: &str = "map change";
const TICKET_CLOSED: &str = "decision ticket closed";
const NOT_WRITTEN: &str = "chart line not written";
const CHART_CARD: &str = "/charts/chart-1.md";
const DECISIONS_SO_FAR: &str = "Decisions so far";
const NOT_YET_SPECIFIED: &str = "Not yet specified";
const WORDS: &str = "yes, that is where it is heading";

/// What the `why` of a line that was not written starts with, for each of the two ways it can be so.
const CHECKS_NOT_MET: &str = "the map's checks were not met with the line added, so it was not written";
const CARD_NOT_READ: &str = "the chart's card could not be read, so the line was not written";

/// The two sentences the Orc's instructions gain, and the sentence they stand straight after.
const STANDS_AFTER: &str = "you have no step of your own for it.";
const SETTLED_ALL_THE_SAME: &str = "Where the reply to `close_decision_ticket` says the line was not written, the ticket is settled all the same: tell the user why, in the Gate's words.";
const PUT_IT_ON: &str = "Once the user has said how the line is to read, put it on with `add_chart_line`: give `under` as Decisions so far, the `line`, and the user's words in `users_words`.";
const CHANGE_CARD_REFUSES: &str = "and `change_card` refuses a chart's card.";
const CLOSE_SAYS: &str = "Where the ticket belongs to the chart, the Gate writes its line on the chart itself, and the reply says so, or says why the line was not written.";
const BOUND_FILE: &str = "gate/tests/chart_line_on_close.rs";
const BOUND_LINE: &str = "- `gate/tests/chart_line_on_close.rs`: The chart's line when a decision ticket closes: written whichever way the ticket closes, not written for a refused close or a ticket of no chart, and where it cannot be written the close stands and the reply and the record say why.";

const PROJECT_CARD: &str = "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n";

/// A made-up project: one card for the whole of it, checked by the Gate itself, with a chart open.
fn project(name: &str) -> World {
    let w = world_with(name, json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [] }));
    put(&w.project.join("map").join("project.md"), PROJECT_CARD);
    let (reply, refused) = call(&w, MAKE_CHART, &json!({ "name": "The first chart", "destination": "Ship the editor.", "users_words": WORDS }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
    w
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn card_file(w: &World) -> PathBuf {
    w.project.join("map").join(CHART_CARD.trim_start_matches('/'))
}

/// The bytes of the chart's card, as the file holds them.
fn bytes(w: &World) -> Vec<u8> {
    fs::read(card_file(w)).unwrap()
}

fn chart_text(w: &World) -> String {
    String::from_utf8(bytes(w)).unwrap()
}

/// The lines that stand under 'Decisions so far' on the card, each as the file holds it, with its dash.
fn decided(w: &World) -> Vec<String> {
    let text = chart_text(w);
    let (from, to) = (text.find("# Decisions so far\n").unwrap(), text.find("# Not yet specified\n").unwrap());
    text[from..to].lines().filter(|line| line.starts_with("- ")).map(String::from).collect()
}

fn map_changes(w: &World) -> usize {
    recorded(w, MAP_CHANGE).len()
}

/// Write a decision ticket, for the chart or for none, waiting on what is given. Returns its id.
fn ticket(w: &World, name: &str, for_chart: bool, waits_on: &[&str]) -> String {
    let mut args = json!({ "name": name, "question": format!("What about {name}?"), "cards": ["/project.md"], "waits_on": waits_on, "users_words": "yes, ask that" });
    if for_chart {
        args["for_chart"] = json!(true);
    }
    let (reply, refused) = call(w, WRITE_TICKET, &args);
    assert!(!refused, "{reply}");
    assert_eq!(reply["written"], true, "{reply}");
    reply["decision_ticket"]["id"].as_str().unwrap().to_string()
}

/// Close a ticket as the Orc closes it. The close is no refusal.
fn close(w: &World, id: &str, answer: &str) -> Value {
    let (reply, refused) = call(w, CLOSE_TICKET, &json!({ "ticket": id, "answer": answer }));
    assert!(!refused, "{reply}");
    assert!(reply.get("refused").is_none(), "{reply}");
    assert_eq!(reply["closed"], true, "{reply}");
    reply
}

fn read(w: &World, id: &str) -> Value {
    let (reply, refused) = call(w, READ_TICKET, &json!({ "ticket": id }));
    assert!(!refused, "{reply}");
    reply
}

fn read_chart(w: &World) -> Value {
    let (reply, refused) = call(w, READ_CHART, &json!({}));
    assert!(!refused, "{reply}");
    reply
}

fn keys(of: &Value) -> Vec<String> {
    let mut keys: Vec<String> = of.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    keys
}

/// Who each entry is from and of what kind, from one place in the record on.
fn trail(w: &World, from: usize) -> Vec<(String, String)> {
    w.entries()[from..].iter().map(|e| (e["session"].as_str().unwrap().to_string(), e["kind"].as_str().unwrap().to_string())).collect()
}

/// The record's entries that say a line was not written: who each is from, and what it holds.
fn not_written(w: &World) -> Vec<(String, Value)> {
    w.entries().into_iter().filter(|e| e["kind"] == NOT_WRITTEN).map(|e| (e["session"].as_str().unwrap().to_string(), e["body"].clone())).collect()
}

/// Make the map's checks of the Gate, as it is held, one program that ends with a code other than 0.
fn checks_never_met(w: &World) {
    let cmd = PathBuf::from(std::env::var("SYSTEMROOT").expect("SYSTEMROOT is set")).join("System32").join("cmd.exe");
    lock(&w.shared).settings["map_checks"] = json!([{ "name": "never met", "program": cmd.to_string_lossy(), "args": ["/C", "exit 1"] }]);
}

/// What holds wherever a line could not be written: the ticket stands as settled with its answer, the reply is
/// the close's with exactly the four things about the line, and the record holds exactly one entry of the kind,
/// from the Tracker, with the ticket's id, its name, the chart's card, and the reply's line and reason.
fn the_close_stands(w: &World, reply: &Value, id: &str, name: &str, answer: &str, why: &str) {
    assert_eq!(kinds::CHART_LINE_NOT_WRITTEN, NOT_WRITTEN);
    let whole = read(w, id);
    assert_eq!(whole["standing"], standings::SETTLED, "{whole}");
    assert_eq!(whole["answer"], answer, "{whole}");
    assert_eq!(keys(reply), ["chart_line", "closed", "decision_ticket"], "{reply}");
    assert_eq!(reply["closed"], true, "{reply}");
    assert_eq!(reply["decision_ticket"], whole, "the reply holds the ticket as it is read");
    let line = format!("{name}: {answer}");
    assert_eq!(reply["chart_line"], json!({ "chart": CHART_CARD, "written": false, "line": line, "why": why }), "{reply}");
    assert_eq!(not_written(w), vec![(senders::TRACKER.to_string(), json!({ "ticket": id, "name": name, "chart": CHART_CARD, "line": line, "why": why }))]);
}

#[test]
fn a_charts_ticket_closed_by_the_tracker_itself_or_while_waiting_or_taken_up_has_its_line_written() {
    let w = project("line-on-close-every-way");
    let other = ticket(&w, "Which colour", false, &[]);
    let by_tracker = ticket(&w, "Do we need tickets", true, &[]);
    let waiting = ticket(&w, "Which store", true, &[&other]);
    let taken_up = ticket(&w, "Which language", true, &[]);
    assert_eq!(decided(&w).len(), 0);

    // Closed by the Gate's own code: the Tracker's act, on the Gate as it is held. The answer holds a spelling slip.
    let slip = "ok so we need Decision Teckets then";
    let said = decisions::close(&mut lock(&w.shared), &by_tracker, slip).unwrap();
    assert_eq!(said["chart_line"], json!({ "chart": CHART_CARD, "written": true, "line": format!("Do we need tickets: {slip}") }), "{said}");
    assert_eq!(decided(&w), [format!("- Do we need tickets: {slip}")]);

    // Closed while it waits on another.
    assert_eq!(read(&w, &waiting)["standing"], standings::WAITING);
    let said = close(&w, &waiting, "Beads, for now.");
    assert_eq!(said["chart_line"], json!({ "chart": CHART_CARD, "written": true, "line": "Which store: Beads, for now." }), "{said}");
    assert_eq!(decided(&w), [format!("- Do we need tickets: {slip}"), "- Which store: Beads, for now.".to_string()]);

    // Closed after it was taken up.
    let (taken, refused) = call(&w, TAKE_UP, &json!({ "ticket": taken_up }));
    assert!(!refused, "{taken}");
    assert_eq!(read(&w, &taken_up)["standing"], standings::TAKEN_UP);
    let said = close(&w, &taken_up, "Rust");
    assert_eq!(said["chart_line"], json!({ "chart": CHART_CARD, "written": true, "line": "Which language: Rust" }), "{said}");
    assert_eq!(decided(&w), [format!("- Do we need tickets: {slip}"), "- Which store: Beads, for now.".to_string(), "- Which language: Rust".to_string()]);

    // No line holds a ticket's id, and nothing says a line was not written.
    for id in [&by_tracker, &waiting, &taken_up] {
        assert!(!chart_text(&w).contains(id.as_str()), "the card does not hold {id}");
    }
    assert!(not_written(&w).is_empty());
}

#[test]
fn a_refused_close_and_a_second_close_write_no_line() {
    let w = project("line-on-close-refused");
    let id = ticket(&w, "Which store", true, &[]);
    let builds = w.ticket("never-run", &[]);
    let refused_leaves = |args: Value, lines: usize| {
        let (before, changes_before) = (bytes(&w), map_changes(&w));
        let (reply, refused) = call(&w, CLOSE_TICKET, &args);
        assert!(refused, "{args} is refused: {reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert_eq!(decided(&w).len(), lines);
        assert_eq!(bytes(&w), before, "{args} left the card's bytes as they were");
        assert_eq!(map_changes(&w), changes_before, "{args} made no entry of a change");
    };
    // No answer, an id nobody knows, and a ticket that builds.
    refused_leaves(json!({ "ticket": id, "answer": "  " }), 0);
    refused_leaves(json!({ "ticket": "nobody-knows-this-one", "answer": "Beads" }), 0);
    refused_leaves(json!({ "ticket": builds, "answer": "Beads" }), 0);
    // A good close.
    let said = close(&w, &id, "Beads");
    assert_eq!(said["chart_line"]["written"], true, "{said}");
    assert_eq!(decided(&w), ["- Which store: Beads"]);
    // A second close of the same ticket.
    refused_leaves(json!({ "ticket": id, "answer": "Dolt" }), 1);
    assert_eq!(decided(&w), ["- Which store: Beads"]);
    assert!(not_written(&w).is_empty());
}

#[test]
fn closing_a_ticket_of_no_chart_leaves_the_chart_byte_for_byte_as_it_was() {
    let w = project("line-on-close-no-chart");
    let id = ticket(&w, "Which colour", false, &[]);
    let (before, from) = (bytes(&w), w.entries().len());
    let reply = close(&w, &id, "blue");
    assert!(reply.get("chart_line").is_none(), "{reply}");
    assert_eq!(keys(&reply), ["closed", "decision_ticket"], "{reply}");
    assert_eq!(bytes(&w), before);
    let of = |who: &str, kind: &str| (who.to_string(), kind.to_string());
    assert_eq!(trail(&w, from), vec![of(senders::ORC, kinds::CALL), of(senders::TRACKER, TICKET_CLOSED), of(senders::ORC, kinds::RESULT)]);
}

#[test]
fn where_the_maps_checks_turn_the_line_away_the_close_stands_and_the_reply_and_the_record_say_so() {
    let w = project("line-on-close-checks");
    let id = ticket(&w, "Which store", true, &[]);
    checks_never_met(&w);
    let before = bytes(&w);
    let reply = close(&w, &id, "Beads, for now.");
    assert_eq!(bytes(&w), before, "the chart is as it was");
    let why = reply["chart_line"]["why"].as_str().unwrap_or_else(|| panic!("{reply}")).to_string();
    assert!(why.starts_with(CHECKS_NOT_MET), "{why}");
    // What follows is what the checks said: the one that was not met, by its name, and how it ended.
    assert_eq!(why, format!("{CHECKS_NOT_MET}: never met ended with 1"));
    the_close_stands(&w, &reply, &id, "Which store", "Beads, for now.", &why);
}

#[test]
fn where_the_charts_card_is_gone_the_close_stands_and_the_reply_and_the_record_say_so() {
    let w = project("line-on-close-gone");
    let id = ticket(&w, "Which store", true, &[]);
    fs::remove_file(card_file(&w)).unwrap();
    let changes_before = map_changes(&w);
    let reply = close(&w, &id, "Beads, for now.");
    assert!(!card_file(&w).exists(), "no file is at the card's place");
    assert_eq!(map_changes(&w), changes_before, "no change to the map was tried");
    let why = reply["chart_line"]["why"].as_str().unwrap_or_else(|| panic!("{reply}")).to_string();
    assert!(why.starts_with(CARD_NOT_READ), "{why}");
    // What follows is the card's path.
    assert_eq!(why, format!("{CARD_NOT_READ}: {CHART_CARD}"));
    the_close_stands(&w, &reply, &id, "Which store", "Beads, for now.", &why);
}

#[test]
fn a_line_that_was_not_written_is_put_on_with_add_chart_line_and_the_chart_still_reads_rightly() {
    let w = project("line-on-close-put-right");
    let id = ticket(&w, "Which store", true, &[]);
    checks_never_met(&w);
    let reply = close(&w, &id, "Beads, for now.");
    assert_eq!(reply["chart_line"]["written"], false, "{reply}");
    assert_eq!(reply["chart_line"]["line"], "Which store: Beads, for now.", "{reply}");
    assert!(decided(&w).is_empty());
    lock(&w.shared).settings["map_checks"] = json!([]);

    // The line the reply gave is put on, on the user's word.
    let (added, refused) = call(&w, ADD_LINE, &json!({ "under": DECISIONS_SO_FAR, "line": reply["chart_line"]["line"], "users_words": "yes, put it on as it reads" }));
    assert!(!refused, "{added}");
    assert_eq!(added["added"], true, "{added}");
    assert_eq!(read_chart(&w)["decisions_so_far"], json!(["Which store: Beads, for now."]));

    let (added, refused) = call(&w, ADD_LINE, &json!({ "under": NOT_YET_SPECIFIED, "line": "How big a save file may be", "users_words": "yes, note that" }));
    assert!(!refused, "{added}");
    assert_eq!(added["added"], true, "{added}");

    let second = ticket(&w, "Which language", true, &[]);
    let reply = close(&w, &second, "Rust");
    assert_eq!(reply["chart_line"]["written"], true, "{reply}");

    let text = chart_text(&w);
    let (from, to) = (text.find("# Decisions so far\n").unwrap(), text.find("# Out of scope\n").unwrap());
    assert_eq!(&text[from..to], "# Decisions so far\n\n- Which store: Beads, for now.\n- Which language: Rust\n\n# Not yet specified\n\n- How big a save file may be\n\n", "{text}");
    let chart = read_chart(&w);
    assert_eq!(chart["decisions_so_far"], json!(["Which store: Beads, for now.", "Which language: Rust"]), "{chart}");
    assert_eq!(chart["not_yet_specified"], json!(["How big a save file may be"]), "{chart}");
    let (now, refused) = call(&w, WHERE_AM_I, &json!({}));
    assert!(!refused, "{now}");
    assert_eq!(now["chart"]["card"], CHART_CARD, "{now}");
    assert_eq!(now["chart"]["not_yet_specified"], 1, "{now}");
}

#[test]
fn what_to_do_when_the_line_was_not_written_is_in_the_orcs_instructions() {
    let instructions = fs::read_to_string(repo().join("plugin").join("commands").join("cope.md")).unwrap();
    let lines: Vec<&str> = instructions.lines().filter(|line| line.starts_with("- **The chart.**")).collect();
    assert_eq!(lines.len(), 1, "exactly one line of the instructions starts with the chart's bullet");
    // The two new sentences, word for word, one straight after the other, straight after the sentence before them.
    assert!(lines[0].contains(&format!("{STANDS_AFTER} {SETTLED_ALL_THE_SAME} {PUT_IT_ON} ")), "{}", lines[0]);
    for sentence in [SETTLED_ALL_THE_SAME, PUT_IT_ON] {
        assert_eq!(instructions.matches(sentence).count(), 1, "it is in the instructions once: {sentence}");
    }
    // The line names `change_card` once: where it says that tool refuses a chart's card.
    assert_eq!(lines[0].matches("`change_card`").count(), 1, "{}", lines[0]);
    assert_eq!(lines[0].matches("change_card").count(), 1, "{}", lines[0]);
    assert!(lines[0].contains(CHANGE_CARD_REFUSES), "{}", lines[0]);

    let w = project("line-on-close-listed");
    let listed = tools(&w).into_iter().find(|t| t["name"] == CLOSE_TICKET).expect("the list holds the tool that closes a decision ticket");
    assert!(listed["description"].as_str().unwrap().ends_with(&format!(" {CLOSE_SAYS}")), "{listed}");

    let binding = fs::read_to_string(repo().join("map").join("bindings").join("desk.md")).unwrap();
    let files = binding.lines().find(|l| l.starts_with("files: [")).expect("the binding card lists its files");
    assert!(files.trim_start_matches("files: [").trim_end_matches(']').split(", ").any(|one| one == BOUND_FILE), "{files}");
    assert!(binding.lines().any(|l| l == BOUND_LINE), "{binding}");
}
