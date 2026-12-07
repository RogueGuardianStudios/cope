//! Lines are added under 'Not yet specified', 'Out of scope' and 'Decisions so far' on the chart that is open, and
//! one is taken away from under 'Not yet specified': spec 05, the chart's behaviour 6, and the count of lines
//! under 'Not yet specified' that behaviour 10 has "where am I" give.
//!
//! Each test drives a Gate by a script, one call of the Orc's tools at a time, on a made-up project whose map
//! holds one card for the whole project, which the Gate checks itself, and whose tickets are kept in memory.
//! Nothing here reaches inside the Gate: what is read is the reply, the card on the map, the record, the Gate's
//! list of tools, the Orc's instructions and the binding card. No card of the map gives these as behaviours with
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
const ADD_LINE: &str = "add_chart_line";
const REMOVE_LINE: &str = "remove_chart_line";
const READ_CHART: &str = "read_chart";
const MAKE_CHART: &str = "make_chart";
const WRITE_TICKET: &str = "write_decision_ticket";
const CLOSE_TICKET: &str = "close_decision_ticket";
const WHERE_AM_I: &str = "where_am_i";
const MAP_CHANGE: &str = "map change";
const CHART_CARD: &str = "/charts/chart-1.md";

const NOT_YET_SPECIFIED: &str = "Not yet specified";
const OUT_OF_SCOPE: &str = "Out of scope";
const DECISIONS_SO_FAR: &str = "Decisions so far";

const NAME: &str = "The \"first\" chart: a (try) | one";
/// The destination `gate/tests/chart_made.rs` uses: a line ended `\r\n`, an empty line, a line with spaces before
/// a hash, and a line starting `generated:`.
const DESTINATION: &str = "Ship the editor: \"quoted\" | bar  two spaces é.\r\n\r\nNot the player:\n  # not a heading\ngenerated: by hand";
const WORDS: &str = "yes, that is where it is heading";
const DESCRIPTION: &str = "A chart: where one piece of planning is heading, what has been decided, what is still too vague to ask, and what was ruled out.";
/// The three parts that hold lines, as the card holds them when the chart is made.
const NO_LINES: &str = "\n\n# Decisions so far\n\n# Not yet specified\n\n# Out of scope\n";

/// Two vague lines. The first holds quotes, a colon and letters outside ASCII.
const VAGUE: &str = "How the \"shop\" is paid for: später, im café — naïve?";
const VAGUER: &str = "Who hosts it";

// The refusals, in the ticket's words.
const NO_CHART: &str = "no chart is open";
const NOT_ONE_OF_THREE: &str = "a line is added under one of three, in exactly these words: Not yet specified, Out of scope, or Decisions so far. Nothing was changed";
const NO_REASON: &str = "a line under Out of scope is added only with its reason, and none was given. Nothing was changed";
const REASON_NOT_TAKEN: &str = "a reason is given only with a line under Out of scope. Nothing was changed";
const NOT_ONE_LINE: &str = "the line and its reason are each given on one line, and the line cannot be empty. Nothing was changed";
const NO_WORDS: &str = "the chart is changed only with the user's own words, and none were given. Nothing was changed";
const STANDS_UNDER_NOT_YET_SPECIFIED: &str = "that line already stands under Not yet specified. Nothing was changed";
const STANDS_UNDER_OUT_OF_SCOPE: &str = "that line already stands under Out of scope. Nothing was changed";
const STANDS_UNDER_DECISIONS_SO_FAR: &str = "that line already stands under Decisions so far. Nothing was changed";
const NO_SUCH_LINE: &str = "the chart has no such line under Not yet specified, word for word. Nothing was changed";

const ADD_LINE_DOES: &str = "Add one line to the chart that is open, on the user's word. Under Not yet specified goes a question that can be seen coming and cannot yet be asked sharply. Under Out of scope goes what was ruled beyond the destination, and only with its reason. Under Decisions so far goes only the line of a closed decision ticket that the Gate said it could not write when the ticket closed. The line is tried against the map's checks before it is kept.";
const REMOVE_LINE_DOES: &str = "Take one line away from under Not yet specified on the chart that is open, on the user's word, once it has become a decision ticket or been ruled out. Give the line as it stands, word for word, without its dash.";

/// The three sentences that remain of those the Orc's instructions gained on the line of the chart.
const SENTENCES: [&str; 3] = [
    "Put a question that is too vague to ask sharply under 'Not yet specified' with `add_chart_line`: give `under` as Not yet specified, the `line`, and the user's words in `users_words`.",
    "Take it away with `remove_chart_line` once it has become a ticket or been ruled out.",
    "Put what is ruled out under 'Out of scope' with `add_chart_line`, giving `under` as Out of scope and its `reason`: the Gate refuses one with no reason.",
];
const BOUND_FILE: &str = "gate/tests/chart_lines.rs";
const BOUND_LINE: &str = "- `gate/tests/chart_lines.rs`: Lines added under Not yet specified and Out of scope on the open chart through the Orc's tools, one taken away, each act one entry in the record with the user's words, and the count of vague lines in \"where am I\".";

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

/// The bytes of the chart's card, as the file holds them.
fn bytes(w: &World) -> Vec<u8> {
    fs::read(w.project.join("map").join(CHART_CARD.trim_start_matches('/'))).unwrap()
}

fn chart_text(w: &World) -> String {
    String::from_utf8(bytes(w)).unwrap()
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

fn map_changes(w: &World) -> usize {
    recorded(w, MAP_CHANGE).len()
}

/// Make the chart every test starts from.
fn make(w: &World) {
    let (reply, refused) = call(w, MAKE_CHART, &json!({ "name": NAME, "destination": DESTINATION, "users_words": WORDS }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["made"], true, "{reply}");
}

fn vague(line: &str, words: &str) -> Value {
    json!({ "under": NOT_YET_SPECIFIED, "line": line, "users_words": words })
}

fn ruled_out(line: &str, reason: &str, words: &str) -> Value {
    json!({ "under": OUT_OF_SCOPE, "line": line, "reason": reason, "users_words": words })
}

/// Add a line, which is kept.
fn add(w: &World, args: &Value) -> Value {
    let (reply, refused) = call(w, ADD_LINE, args);
    assert!(!refused, "{reply}");
    assert_eq!(reply["added"], true, "{reply}");
    reply
}

/// Take a line away from under 'Not yet specified', which is carried out.
fn remove(w: &World, line: &str, words: &str) -> Value {
    let (reply, refused) = call(w, REMOVE_LINE, &json!({ "line": line, "users_words": words }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["removed"], true, "{reply}");
    reply
}

fn read_chart(w: &World) -> Value {
    let (reply, refused) = call(w, READ_CHART, &json!({}));
    assert!(!refused, "{reply}");
    reply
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
fn lines_are_added_under_not_yet_specified_and_one_is_taken_away_and_the_rest_is_unchanged() {
    let w = project("chart-lines-vague");
    make(&w);
    let made = chart_text(&w);
    assert!(made.ends_with(NO_LINES), "{made}");
    let with = |lines: &str| but_stamp(&made).replace("# Not yet specified\n\n# Out of scope\n", &format!("# Not yet specified\n{lines}\n# Out of scope\n"));

    // The first, which holds quotes, a colon and letters outside ASCII, is on the card word for word.
    let reply = add(&w, &vague(VAGUE, "yes, park that one"));
    assert_eq!(reply, json!({ "added": true, "chart": CHART_CARD, "under": NOT_YET_SPECIFIED, "line": VAGUE, "not_yet_specified": [VAGUE], "out_of_scope": [] }), "{reply}");
    let one = chart_text(&w);
    assert!(one.ends_with("\n\n# Decisions so far\n\n# Not yet specified\n\n- How the \"shop\" is paid for: später, im café — naïve?\n\n# Out of scope\n"), "{one}");
    assert_eq!(but_stamp(&one), with("\n- How the \"shop\" is paid for: später, im café — naïve?\n"), "every other byte is as it was");
    assert_eq!(destination_bytes(&w), DESTINATION.as_bytes());

    // The second stands after it.
    let reply = add(&w, &vague(VAGUER, "and that one"));
    assert_eq!(keys(&reply), ["added", "chart", "line", "not_yet_specified", "out_of_scope", "under"]);
    assert_eq!((&reply["line"], &reply["not_yet_specified"], &reply["out_of_scope"]), (&json!(VAGUER), &json!([VAGUE, VAGUER]), &json!([])), "{reply}");
    let two = chart_text(&w);
    assert_eq!(but_stamp(&two), with("\n- How the \"shop\" is paid for: später, im café — naïve?\n- Who hosts it\n"), "every other byte is as it was");
    assert_eq!(destination_bytes(&w), DESTINATION.as_bytes());
    let read = read_chart(&w);
    assert_eq!((&read["not_yet_specified"], &read["out_of_scope"], &read["decisions_so_far"]), (&json!([VAGUE, VAGUER]), &json!([]), &json!([])), "{read}");
    assert_eq!(read["not_yet_specified"], reply["not_yet_specified"], "the reply and the reading give the same list");

    // The first is taken away: it is gone, the second stands, and every other byte is as it was.
    let reply = remove(&w, VAGUE, "that one is a ticket now");
    assert_eq!(reply, json!({ "removed": true, "chart": CHART_CARD, "under": NOT_YET_SPECIFIED, "line": VAGUE, "not_yet_specified": [VAGUER], "out_of_scope": [] }), "{reply}");
    let after = chart_text(&w);
    assert!(!after.contains("shop"), "{after}");
    assert_eq!(but_stamp(&after), with("\n- Who hosts it\n"), "every other byte is as it was");
    assert_eq!(destination_bytes(&w), DESTINATION.as_bytes());
    assert!(after.contains("\ngenerated: by hand\n"), "the destination's own line that starts generated: still stands");
    let read = read_chart(&w);
    assert_eq!((&read["not_yet_specified"], &read["out_of_scope"]), (&reply["not_yet_specified"], &reply["out_of_scope"]), "{read}");
    assert_eq!(read["destination"], DESTINATION, "{read}");

    // The last one taken away, the part is its heading alone again, as it was when the chart was made.
    remove(&w, VAGUER, "ruled out");
    assert_eq!(but_stamp(&chart_text(&w)), but_stamp(&made));
    assert_eq!(read_chart(&w)["not_yet_specified"], json!([]));
}

#[test]
fn a_line_under_out_of_scope_is_added_only_with_its_reason() {
    let w = project("chart-lines-out-of-scope");
    make(&w);
    let made = chart_text(&w);
    let reply = add(&w, &ruled_out("The \"player\": all of it", "Not this year: it costs too much", "no, leave the player out"));
    let written = "The \"player\": all of it (Reason: Not this year: it costs too much)";
    assert_eq!(reply, json!({ "added": true, "chart": CHART_CARD, "under": OUT_OF_SCOPE, "line": written, "not_yet_specified": [], "out_of_scope": [written] }), "{reply}");
    let text = chart_text(&w);
    assert_eq!(but_stamp(&text), format!("{}\n- The \"player\": all of it (Reason: Not this year: it costs too much)\n", but_stamp(&made)), "{text}");
    assert_eq!(read_chart(&w)["out_of_scope"], json!([written]));
    assert_eq!(destination_bytes(&w), DESTINATION.as_bytes());

    // A second stands straight after the first, and the card ends with it.
    add(&w, &ruled_out("Selling it", "Later", "not that either"));
    assert!(chart_text(&w).ends_with("\n# Out of scope\n\n- The \"player\": all of it (Reason: Not this year: it costs too much)\n- Selling it (Reason: Later)\n"), "{}", chart_text(&w));

    // One with no reason, or a blank one, is refused, and the card's bytes are as they were.
    let (before, changes) = (bytes(&w), map_changes(&w));
    for args in [json!({ "under": OUT_OF_SCOPE, "line": "The server", "users_words": "leave it out" }), ruled_out("The server", "", "leave it out"), ruled_out("The server", " \t", "leave it out")] {
        let (reply, refused) = call(&w, ADD_LINE, &args);
        assert!(refused, "{args}: {reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert_eq!(reply["why"], NO_REASON, "{reply}");
        assert_eq!(bytes(&w), before, "{args} left the card as it was");
        assert_eq!(map_changes(&w), changes);
    }
}

#[test]
fn each_act_on_a_charts_lines_is_one_entry_in_the_record_with_the_users_words() {
    let w = project("chart-lines-record");
    make(&w);
    let entry_after = |before: usize, words: &str| {
        let changes = recorded(&w, MAP_CHANGE);
        assert_eq!(changes.len(), before + 1, "exactly one more entry: {changes:?}");
        let entry = changes.last().unwrap();
        assert_eq!(entry["card"], CHART_CARD, "{entry}");
        assert_eq!(entry["users_words"], words, "{entry}");
    };
    let before = map_changes(&w);
    add(&w, &vague(VAGUER, "first words: park the hosting"));
    entry_after(before, "first words: park the hosting");
    add(&w, &ruled_out("The player", "Not this year", "second words: no player"));
    entry_after(before + 1, "second words: no player");
    remove(&w, VAGUER, "third words: hosting is a ticket now");
    entry_after(before + 2, "third words: hosting is a ticket now");

    // A refusal gains none.
    let refusals = [
        (ADD_LINE, json!({ "under": "Somewhere", "line": "A line", "users_words": WORDS })),
        (ADD_LINE, json!({ "under": OUT_OF_SCOPE, "line": "A line", "users_words": WORDS })),
        (ADD_LINE, json!({ "under": NOT_YET_SPECIFIED, "line": "A line", "reason": "A reason", "users_words": WORDS })),
        (ADD_LINE, vague("", WORDS)),
        (ADD_LINE, vague("A line", "")),
        (ADD_LINE, ruled_out("The player", "Not this year", WORDS)),
        (REMOVE_LINE, json!({ "line": "No such line", "users_words": WORDS })),
        (REMOVE_LINE, json!({ "line": VAGUER, "users_words": "" })),
    ];
    for (tool, args) in refusals {
        let (reply, refused) = call(&w, tool, &args);
        assert!(refused, "{tool} {args}: {reply}");
        assert_eq!(map_changes(&w), before + 3, "{tool} {args} left no entry of a change");
    }
    let none = project("chart-lines-record-no-chart");
    for (tool, args) in [(ADD_LINE, vague("A line", WORDS)), (REMOVE_LINE, json!({ "line": "A line", "users_words": WORDS }))] {
        let (reply, refused) = call(&none, tool, &args);
        assert!(refused, "{reply}");
        assert_eq!(map_changes(&none), 0);
    }
}

#[test]
fn what_is_given_wrongly_for_a_charts_line_is_refused_and_a_line_the_maps_checks_turn_away_is_not_kept() {
    // With no chart open, both are refused.
    let none = project("chart-lines-refused-no-chart");
    for (tool, args) in [(ADD_LINE, vague("A line", WORDS)), (ADD_LINE, ruled_out("A line", "A reason", WORDS)), (REMOVE_LINE, json!({ "line": "A line", "users_words": WORDS }))] {
        let (reply, refused) = call(&none, tool, &args);
        assert!(refused, "{reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert_eq!(reply["why"], NO_CHART, "{reply}");
        assert_eq!(map_changes(&none), 0);
    }

    let w = project("chart-lines-refused");
    make(&w);
    add(&w, &vague(VAGUER, WORDS));
    add(&w, &ruled_out("The player", "Not this year", WORDS));
    add(&w, &json!({ "under": DECISIONS_SO_FAR, "line": "Which store: Beads", "users_words": WORDS }));
    let line = |under: Value, line: Value, reason: Value, words: Value| {
        let mut args = json!({});
        for (key, value) in [("under", under), ("line", line), ("reason", reason), ("users_words", words)] {
            if !value.is_null() {
                args[key] = value;
            }
        }
        args
    };
    let taken = |line: Value, words: Value| {
        let mut args = json!({});
        for (key, value) in [("line", line), ("users_words", words)] {
            if !value.is_null() {
                args[key] = value;
            }
        }
        args
    };
    let (nys, oos, dsf, null) = (json!(NOT_YET_SPECIFIED), json!(OUT_OF_SCOPE), json!(DECISIONS_SO_FAR), Value::Null);
    let refusals: Vec<(&str, Value, &str)> = vec![
        // `under` is not one of the three, in exactly their words.
        (ADD_LINE, line(json!("Somewhere"), json!("A line"), null.clone(), json!(WORDS)), NOT_ONE_OF_THREE),
        (ADD_LINE, line(json!("not yet specified"), json!("A line"), null.clone(), json!(WORDS)), NOT_ONE_OF_THREE),
        (ADD_LINE, line(json!("Destination"), json!("A line"), null.clone(), json!(WORDS)), NOT_ONE_OF_THREE),
        (ADD_LINE, line(null.clone(), json!("A line"), null.clone(), json!(WORDS)), NOT_ONE_OF_THREE),
        // Under Out of scope with no reason, or a blank one.
        (ADD_LINE, line(oos.clone(), json!("The server"), null.clone(), json!(WORDS)), NO_REASON),
        (ADD_LINE, line(oos.clone(), json!("The server"), json!("  "), json!(WORDS)), NO_REASON),
        // A reason given with either of the other two.
        (ADD_LINE, line(nys.clone(), json!("A line"), json!("A reason"), json!(WORDS)), REASON_NOT_TAKEN),
        (ADD_LINE, line(dsf.clone(), json!("Which language: Rust"), json!("A reason"), json!(WORDS)), REASON_NOT_TAKEN),
        // No line, a blank one, or a line or a reason with a line break in it.
        (ADD_LINE, line(nys.clone(), null.clone(), null.clone(), json!(WORDS)), NOT_ONE_LINE),
        (ADD_LINE, line(nys.clone(), json!(" \t "), null.clone(), json!(WORDS)), NOT_ONE_LINE),
        (ADD_LINE, line(nys.clone(), json!("Two\nlines"), null.clone(), json!(WORDS)), NOT_ONE_LINE),
        (ADD_LINE, line(dsf.clone(), json!("Two\r\nlines"), null.clone(), json!(WORDS)), NOT_ONE_LINE),
        (ADD_LINE, line(oos.clone(), json!("Two\rlines"), json!("A reason"), json!(WORDS)), NOT_ONE_LINE),
        (ADD_LINE, line(oos.clone(), json!("The server"), json!("A reason\n# Out of scope"), json!(WORDS)), NOT_ONE_LINE),
        (ADD_LINE, line(oos.clone(), null.clone(), json!("A reason"), json!(WORDS)), NOT_ONE_LINE),
        // No words of the user's.
        (ADD_LINE, line(nys.clone(), json!("A line"), null.clone(), null.clone()), NO_WORDS),
        (ADD_LINE, line(nys.clone(), json!("A line"), null.clone(), json!("  ")), NO_WORDS),
        (ADD_LINE, line(oos.clone(), json!("The server"), json!("A reason"), json!("")), NO_WORDS),
        // A line that already stands under that part, as it would be written.
        (ADD_LINE, line(nys.clone(), json!(VAGUER), null.clone(), json!(WORDS)), STANDS_UNDER_NOT_YET_SPECIFIED),
        (ADD_LINE, line(oos.clone(), json!("The player"), json!("Not this year"), json!(WORDS)), STANDS_UNDER_OUT_OF_SCOPE),
        (ADD_LINE, line(dsf.clone(), json!("Which store: Beads"), null.clone(), json!(WORDS)), STANDS_UNDER_DECISIONS_SO_FAR),
        // Taking away: no such line under Not yet specified, word for word. Nothing is taken from another part.
        (REMOVE_LINE, taken(json!("Who hosts"), json!(WORDS)), NO_SUCH_LINE),
        (REMOVE_LINE, taken(json!("- Who hosts it"), json!(WORDS)), NO_SUCH_LINE),
        (REMOVE_LINE, taken(json!("The player (Reason: Not this year)"), json!(WORDS)), NO_SUCH_LINE),
        (REMOVE_LINE, taken(json!("Which store: Beads"), json!(WORDS)), NO_SUCH_LINE),
        (REMOVE_LINE, taken(null.clone(), json!(WORDS)), NOT_ONE_LINE),
        (REMOVE_LINE, taken(json!(""), json!(WORDS)), NOT_ONE_LINE),
        (REMOVE_LINE, taken(json!("Who hosts it\n"), json!(WORDS)), NOT_ONE_LINE),
        (REMOVE_LINE, taken(json!(VAGUER), null.clone()), NO_WORDS),
        (REMOVE_LINE, taken(json!(VAGUER), json!(" ")), NO_WORDS),
        // An argument of the wrong shape is refused by the strict reader, in its words.
        (ADD_LINE, line(nys.clone(), json!(7), null.clone(), json!(WORDS)), "the call was not carried out, and nothing was changed: `line` must be a string, and was given as a number"),
        (ADD_LINE, line(json!(["Not yet specified"]), json!("A line"), null.clone(), json!(WORDS)), "the call was not carried out, and nothing was changed: `under` must be a string, and was given as a list"),
        (ADD_LINE, line(oos.clone(), json!("The server"), json!(true), json!(WORDS)), "the call was not carried out, and nothing was changed: `reason` must be a string, and was given as true or false"),
        (ADD_LINE, line(nys.clone(), json!("A line"), null.clone(), json!({ "said": "yes" })), "the call was not carried out, and nothing was changed: `users_words` must be a string, and was given as an object"),
        (REMOVE_LINE, taken(json!(7), json!(WORDS)), "the call was not carried out, and nothing was changed: `line` must be a string, and was given as a number"),
        (REMOVE_LINE, taken(json!(VAGUER), json!(false)), "the call was not carried out, and nothing was changed: `users_words` must be a string, and was given as true or false"),
    ];
    let (before, changes) = (bytes(&w), map_changes(&w));
    for (tool, args, words) in refusals {
        let (reply, refused) = call(&w, tool, &args);
        assert!(refused, "{tool} {args} is refused: {reply}");
        assert_eq!(reply["refused"], true, "{reply}");
        assert_eq!(reply["why"], words, "{tool} {args}");
        assert_eq!(bytes(&w), before, "{tool} {args} left the card as it was");
        assert_eq!(map_changes(&w), changes, "{tool} {args} left no entry of a change");
    }
    // A line that stands under one part is not one that stands under another: it is added there.
    add(&w, &ruled_out(VAGUER, "Not ours to host", WORDS));
    // And the same line under Out of scope with another reason is another line.
    add(&w, &ruled_out("The player", "Too dear", WORDS));

    // The map's checks are now never met: an add and a taking away are tried, and neither is kept.
    let cmd = PathBuf::from(std::env::var("SYSTEMROOT").expect("SYSTEMROOT is set")).join("System32").join("cmd.exe");
    lock(&w.shared).settings["map_checks"] = json!([{ "name": "never met", "program": cmd.to_string_lossy(), "args": ["/C", "exit 1"] }]);
    let before = bytes(&w);
    for under in [NOT_YET_SPECIFIED, DECISIONS_SO_FAR] {
        let (reply, refused) = call(&w, ADD_LINE, &json!({ "under": under, "line": "How it is sold", "users_words": WORDS }));
        assert!(!refused, "{reply}");
        assert!(reply.get("refused").is_none(), "{reply}");
        assert_eq!(reply["added"], false, "{reply}");
        assert_eq!(reply["applied"], false, "{reply}");
        assert_eq!(reply["checks_not_met"].as_array().map(Vec::len), Some(1), "{reply}");
        assert_eq!(bytes(&w), before, "the card is as it was");
    }
    let (reply, refused) = call(&w, ADD_LINE, &ruled_out("The server", "Later", WORDS));
    assert!(!refused, "{reply}");
    assert_eq!((&reply["added"], &reply["applied"]), (&json!(false), &json!(false)), "{reply}");
    assert_eq!(bytes(&w), before, "the card is as it was");

    let (reply, refused) = call(&w, REMOVE_LINE, &json!({ "line": VAGUER, "users_words": WORDS }));
    assert!(!refused, "{reply}");
    assert!(reply.get("refused").is_none(), "{reply}");
    assert_eq!(reply["removed"], false, "{reply}");
    assert_eq!(reply["applied"], false, "{reply}");
    assert_eq!(reply["checks_not_met"].as_array().map(Vec::len), Some(1), "{reply}");
    assert_eq!(bytes(&w), before, "the card is as it was");
    lock(&w.shared).settings["map_checks"] = json!([]);
    assert_eq!(read_chart(&w)["not_yet_specified"], json!([VAGUER]), "the line still stands");
    assert!(chart_text(&w).contains("# Not yet specified\n\n- Who hosts it\n\n# Out of scope\n"), "{}", chart_text(&w));
}

#[test]
fn a_line_is_put_under_decisions_so_far_with_the_users_words_and_the_charts_form_is_kept() {
    let w = project("chart-lines-decisions");
    make(&w);
    let before = map_changes(&w);
    let words = "yes, put the store's line back";
    let reply = add(&w, &json!({ "under": DECISIONS_SO_FAR, "line": "Which store: Beads, for now.", "users_words": words }));
    assert_eq!(reply, json!({ "added": true, "chart": CHART_CARD, "under": DECISIONS_SO_FAR, "line": "Which store: Beads, for now.", "not_yet_specified": [], "out_of_scope": [] }), "{reply}");
    let part = |text: &str| {
        let (from, to) = (text.find("# Decisions so far\n").unwrap(), text.find("# Not yet specified\n").unwrap());
        text[from..to].to_string()
    };
    assert_eq!(part(&chart_text(&w)), "# Decisions so far\n\n- Which store: Beads, for now.\n\n");
    assert_eq!(read_chart(&w)["decisions_so_far"], json!(["Which store: Beads, for now."]));
    assert_eq!(destination_bytes(&w), DESTINATION.as_bytes());
    let changes = recorded(&w, MAP_CHANGE);
    assert_eq!(changes.len(), before + 1, "{changes:?}");
    assert_eq!(changes.last().unwrap()["users_words"], words, "{changes:?}");
    assert_eq!(changes.last().unwrap()["card"], CHART_CARD, "{changes:?}");

    // A ticket of the chart is then closed: its line stands second, straight after the first.
    let (written, refused) = call(&w, WRITE_TICKET, &json!({ "name": "Which language", "question": "Which language is it written in?", "cards": ["/project.md"], "users_words": "yes, ask that", "for_chart": true }));
    assert!(!refused, "{written}");
    let id = written["decision_ticket"]["id"].as_str().unwrap().to_string();
    let (closed, refused) = call(&w, CLOSE_TICKET, &json!({ "ticket": id, "answer": "Rust" }));
    assert!(!refused, "{closed}");
    assert_eq!(closed["chart_line"]["written"], true, "{closed}");
    assert_eq!(part(&chart_text(&w)), "# Decisions so far\n\n- Which store: Beads, for now.\n- Which language: Rust\n\n");
    assert!(chart_text(&w).ends_with("\n\n# Decisions so far\n\n- Which store: Beads, for now.\n- Which language: Rust\n\n# Not yet specified\n\n# Out of scope\n"), "{}", chart_text(&w));

    let now = where_am_i(&w);
    assert_eq!(now["chart"], json!({ "card": CHART_CARD, "name": NAME, "destination": DESTINATION, "not_yet_specified": 0 }), "{now}");
}

#[test]
fn where_am_i_says_how_many_lines_stand_under_not_yet_specified() {
    let w = project("chart-lines-count");
    make(&w);
    let count = || where_am_i(&w)["chart"]["not_yet_specified"].clone();
    assert_eq!(count(), 0);
    add(&w, &vague(VAGUE, WORDS));
    add(&w, &vague(VAGUER, WORDS));
    assert_eq!(count(), 2);
    remove(&w, VAGUE, WORDS);
    assert_eq!(count(), 1);
    // A line under 'Out of scope' does not change it, and neither does one under 'Decisions so far'.
    add(&w, &ruled_out("The player", "Not this year", WORDS));
    assert_eq!(count(), 1);
    add(&w, &json!({ "under": DECISIONS_SO_FAR, "line": "Which store: Beads", "users_words": WORDS }));
    assert_eq!(count(), 1);
    assert_eq!(where_am_i(&w)["chart"], json!({ "card": CHART_CARD, "name": NAME, "destination": DESTINATION, "not_yet_specified": 1 }));
}

/// The first program `where.exe` finds by a name that ends cleanly when run with the arguments given.
fn found(name: &str, args: &[&str]) -> String {
    let out = Command::new("where.exe").arg(name).output().unwrap_or_else(|e| panic!("where.exe could not be run to find {name}: {e}"));
    let all = String::from_utf8_lossy(&out.stdout).to_string();
    all.lines().map(str::trim).filter(|at| !at.is_empty()).find(|at| Command::new(at).args(args).output().is_ok_and(|ran| ran.status.success()))
        .map(String::from).unwrap_or_else(|| panic!("no {name} that runs {args:?} cleanly was found among: {all:?}. This test needs one, and does not pass without it"))
}

#[test]
fn a_charts_lines_are_kept_through_the_okf_checker_as_a_set_up_project_runs_it() {
    let python = found("python", &["-c", "import yaml"]);
    let node = found("node", &["--version"]);
    let tool = |name: &str| repo().join("tools").join("okf").join(name).to_string_lossy().to_string();
    let w = project_with("chart-lines-okf", json!({
        "map_checks": [{ "name": "okf", "program": python, "args": [tool("check.py"), "{bundle}"] }],
        "after_map_change": [{ "name": "index", "program": node, "args": [tool("index.mjs"), "{bundle}"] }],
    }));
    make(&w);
    let index = fs::read_to_string(w.project.join("map").join("charts").join("index.md")).expect("the index of the charts is on the map");
    let line = format!("* [{NAME}](chart-1.md) - {DESCRIPTION}");
    assert!(index.lines().any(|l| l == line), "{index}");

    // A second change, tried against a map that holds that index, and a third.
    add(&w, &vague(VAGUER, WORDS));
    add(&w, &ruled_out("The player", "Not this year", WORDS));
    assert!(chart_text(&w).ends_with("\n# Not yet specified\n\n- Who hosts it\n\n# Out of scope\n\n- The player (Reason: Not this year)\n"), "{}", chart_text(&w));

    // A vague line that links to a card that is not there is not kept, and the reply names the link.
    let before = bytes(&w);
    let (reply, refused) = call(&w, ADD_LINE, &vague("How it is sold: [see this](/not-there.md)", WORDS));
    assert!(!refused, "{reply}");
    assert_eq!(reply["added"], false, "{reply}");
    assert_eq!(reply["applied"], false, "{reply}");
    assert!(reply["checks_not_met"].to_string().contains("/not-there.md"), "{reply}");
    assert_eq!(bytes(&w), before);
    assert_eq!(read_chart(&w)["not_yet_specified"], json!([VAGUER]));
}

#[test]
fn the_tools_for_a_charts_lines_are_listed_and_named_in_the_orcs_instructions() {
    let w = project("chart-lines-listed");
    let string_arguments = |tool: &Value, arguments: &[&str]| {
        let given: Vec<String> = tool["inputSchema"]["properties"].as_object().unwrap().keys().cloned().collect();
        assert_eq!(given.len(), arguments.len(), "{given:?}");
        for argument in arguments {
            assert_eq!(tool["inputSchema"]["properties"][*argument]["type"], "string", "{tool}");
        }
    };
    let add_line = listing(&w, ADD_LINE);
    assert_eq!(add_line["description"], ADD_LINE_DOES);
    assert_eq!(add_line["inputSchema"]["required"], json!(["under", "line", "users_words"]));
    string_arguments(&add_line, &["under", "line", "reason", "users_words"]);
    let remove_line = listing(&w, REMOVE_LINE);
    assert_eq!(remove_line["description"], REMOVE_LINE_DOES);
    assert_eq!(remove_line["inputSchema"]["required"], json!(["line", "users_words"]));
    string_arguments(&remove_line, &["line", "users_words"]);

    let instructions = fs::read_to_string(repo().join("plugin").join("commands").join("cope.md")).unwrap();
    let lines: Vec<&str> = instructions.lines().filter(|line| line.starts_with("- **The chart.**")).collect();
    assert_eq!(lines.len(), 1, "exactly one line of the instructions starts with the chart's bullet");
    for sentence in SENTENCES {
        assert!(lines[0].contains(sentence), "the line of the chart holds: {sentence}");
    }
    let starts: Vec<usize> = SENTENCES.iter().map(|sentence| lines[0].find(sentence).expect("the sentence is on the line")).collect();
    assert!(starts.windows(2).all(|pair| pair[0] < pair[1]), "the three stand in their order on the line: {starts:?}");
    for sentence in SENTENCES {
        assert_eq!(instructions.matches(sentence).count(), 1, "it is in the instructions once: {sentence}");
    }
    for gone in ["The Gate cannot yet write a line under", "and it cannot yet say that a chart is finished", "Where the method calls for one of those, tell the user so.", "The Gate cannot yet say that a chart is finished, so a second chart cannot yet be made.", "Where the method calls for that, tell the user so."] {
        assert!(!lines[0].contains(gone), "the line of the chart no longer holds: {gone}");
    }

    let binding = fs::read_to_string(repo().join("map").join("bindings").join("desk.md")).unwrap();
    let files = binding.lines().find(|l| l.starts_with("files: [")).expect("the binding card lists its files");
    assert!(files.trim_start_matches("files: [").trim_end_matches(']').split(", ").any(|one| one == BOUND_FILE), "{files}");
    assert!(binding.lines().any(|l| l == BOUND_LINE), "{binding}");
}
