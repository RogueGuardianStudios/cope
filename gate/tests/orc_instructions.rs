//! The Orc's instructions name no tool the Gate does not have: spec 05, "The Orc's instructions follow the walk",
//! the automatic half of its check.
//!
//! The test reads the instructions as the plugin ships them, and the Orc's list of tools as a Gate driven by a
//! script gives it. Every word the instructions give in backticks must be found in that list, as a tool's name,
//! as the name of an argument of some tool, or as a step word the listing of the tool that changes a card gives.
//! A word that is none of those must be in the list of words that are not tools, which is spelled out below.
//! Nothing here reaches inside the Gate.

mod common;
use common::book::tools;
use common::world::world_with;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The words the instructions give in backticks that are not tools, each under its kind. No other kind of word
/// may be put here, and the test fails if a word here could be a tool's name misspelt.
const NOT_TOOLS: [(&str, &[&str]); 9] = [
    ("an outcome word", &["landed", "rounds used up", "stopped", "failed", "agreed", "not agreed", "not ready"]),
    ("a pattern's name", &["build", "plan", "retro", "find-out", "web-research"]),
    ("a role's name", &["spec-writer", "mapper", "machine-reader", "web-reader"]),
    ("a slot's name", &["planner", "amender"]),
    ("a layer's name", &["shipped"]),
    ("a PlayBook's name", &["charting", "grilling"]),
    ("a card's path", &["/index.md", "/facts/first-contact.md"]),
    ("a card's type", &["Node", "Story"]),
    ("the heading of a card's section", &["Behaviours", "People with a stake", "Stories wanted"]),
];

/// The tools for decision tickets, and the one that starts a piece of the Orc's own work.
const MUST_BE_NAMED: [&str; 12] = ["write_decision_ticket", "read_decision_ticket", "open_decision_tickets", "take_up_decision_ticket", "put_down_decision_ticket", "close_decision_ticket", "start_work", "make_chart", "read_chart", "add_chart_line", "remove_chart_line", "finish_chart"];

/// Every word a text gives in backticks.
fn in_backticks(text: &str) -> BTreeSet<String> {
    text.split('`').skip(1).step_by(2).map(str::to_string).collect()
}

/// The name of every argument under one listing, however deep: each key of each `properties` in it.
fn arguments(listing: &Value, out: &mut BTreeSet<String>) {
    match listing {
        Value::Object(keys) => {
            for (key, held) in keys {
                if key == "properties" {
                    out.extend(held.as_object().into_iter().flatten().map(|(name, _)| name.clone()));
                }
                arguments(held, out);
            }
        }
        Value::Array(held) => held.iter().for_each(|one| arguments(one, out)),
        _ => {}
    }
}

/// Whether one word is another with one letter changed, added or left out.
fn one_letter_apart(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (short, long) = if a.len() <= b.len() { (&a, &b) } else { (&b, &a) };
    match long.len() - short.len() {
        0 => short.iter().zip(long.iter()).filter(|(x, y)| x != y).count() == 1,
        1 => (0..long.len()).any(|left_out| long.iter().enumerate().filter(|(at, _)| *at != left_out).map(|(_, c)| c).eq(short.iter())),
        _ => false,
    }
}

// The helper itself, on known cases: a test that leans on it must not pass because it says no to everything.
#[test]
fn one_letter_changed_added_or_left_out_is_told_from_the_same_word_and_from_two_letters() {
    for (a, b) in [("land", "lard"), ("land", "lands"), ("land", "and"), ("start_work", "startwork"), ("taxonomy", "taxonony")] {
        assert!(one_letter_apart(a, b) && one_letter_apart(b, a), "{a} and {b} are one letter apart");
    }
    for (a, b) in [("land", "land"), ("land", "plan"), ("landed", "handled"), ("card", "cards!"), ("", "ab")] {
        assert!(!one_letter_apart(a, b) && !one_letter_apart(b, a), "{a} and {b} are not one letter apart");
    }
}

// The spec's behaviour 14: "a test reads the instructions and the Gate's list of tools and finds every tool named
// in the one in the other." No card of the map gives this as a behaviour with a name, so no marker says which
// behaviour it shows.
#[test]
fn every_tool_the_orcs_instructions_name_is_in_the_gates_list_of_tools() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let instructions = std::fs::read_to_string(repo.join("plugin").join("commands").join("cope.md")).unwrap();
    let named = in_backticks(&instructions);
    assert!(named.len() > 20, "the instructions were read, and give words in backticks: {named:?}");

    let w = world_with("orc-instructions", json!({}));
    let listing = tools(&w);
    let names: BTreeSet<String> = listing.iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    assert!(names.len() > 20, "the Gate's list of tools was read: {names:?}");
    let mut args = BTreeSet::new();
    listing.iter().for_each(|t| arguments(&t["inputSchema"], &mut args));
    // The step words, as the listing of the tool that changes a card gives them for a step's `op`.
    let change = listing.iter().find(|t| t["name"] == "change_card").expect("the list holds change_card");
    let said = change["inputSchema"]["properties"]["steps"]["items"]["properties"]["op"]["description"].as_str().expect("its listing says which steps there are");
    let steps: BTreeSet<String> = said.split(|c: char| c == ',' || c.is_whitespace()).filter(|word| !word.is_empty() && *word != "or").map(str::to_string).collect();
    assert!(steps.contains("add_line") && steps.contains("reviewed") && steps.contains("rename") && steps.len() == 10, "{steps:?}");

    // The list of words that are not tools cannot let a misnamed tool through.
    for (kind, words) in NOT_TOOLS {
        for word in words {
            assert!(!word.contains('_'), "{word:?} is listed as {kind} and has an underscore in it, as a tool's name has");
            assert!(!names.contains(*word), "{word:?} is listed as {kind} and is a tool's name");
            for name in &names {
                assert!(!one_letter_apart(word, name), "{word:?} is listed as {kind} and is the tool's name {name} with one letter changed, added or left out");
            }
        }
    }

    // The tools for decision tickets, and the one that starts the Orc's own work, are in both.
    for must in MUST_BE_NAMED {
        assert!(names.contains(must), "the Gate's list of tools holds {must}: {names:?}");
        assert!(named.contains(must), "the Orc's instructions name {must}");
    }

    // Every word the instructions give in backticks is a tool, an argument of one, a step word, or listed above.
    let not_tools: BTreeSet<&str> = NOT_TOOLS.iter().flat_map(|(_, words)| words.iter().copied()).collect();
    let unknown: Vec<&String> = named.iter().filter(|word| !(names.contains(*word) || args.contains(*word) || steps.contains(*word) || not_tools.contains(word.as_str()))).collect();
    assert!(unknown.is_empty(), "the Orc's instructions give in backticks what is neither a tool, an argument of a tool, a step of change_card, nor a word listed as not a tool: {unknown:?}");
}

// What the review of the whole of charting's part one found in the instructions, put right: each sentence is on the
// line of its own bullet, word for word, and the last line says which of the three first. The words are the fix
// ticket's. No card of the map gives this as a behaviour with a name, so no marker says which behaviour it shows.
#[test]
fn the_orcs_instructions_hold_what_the_review_of_part_one_put_right() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let instructions = std::fs::read_to_string(repo.join("plugin").join("commands").join("cope.md")).unwrap();
    let on_the_line_of = [
        ("- **Say which of the three the folder is.**", "Say it once, at the start of a sitting: when you call `where_am_i` again, after `set_up` or at any other time, do not say again which of the three the folder is."),
        ("- **Mapping code that is already there.**", "Do not do it where the user corrected the folder to a new project, unless they ask for the code to be mapped."),
        ("- **Then charting.**", "Agree the destination with the user before you start charting: for a new project it is its agreed spec."),
        ("- **Then the spec is written.**", "The Gate has no readiness test yet. Where the method calls for one, tell the user so, call `map_standing` and tell the user what it lists as open; the `spec-writer` reports `not ready` where a decision is missing."),
        ("- **A part gets a spec of its own only where the whole one is too coarse to cut tickets from.**", "Once the thin version has landed, ask which part to work on first."),
        ("- **Any decision of the user's that is not on the map starts a grilling, whether or not a chart exists.**", "Where going wide finds nothing open, the journeys, the parts and the behaviours are agreed with the user and written directly, with `create_card` or `change_card` as any change to the map is, and no grilling is started for them: a grilling starts only where a question comes up that the user has to weigh."),
    ];
    for (bullet, sentence) in on_the_line_of {
        let lines: Vec<&str> = instructions.lines().filter(|line| line.starts_with(bullet)).collect();
        assert_eq!(lines.len(), 1, "one line of the instructions starts with {bullet}");
        assert!(lines[0].contains(sentence), "the line starting {bullet} holds: {sentence}");
    }
    let last = instructions.lines().filter(|line| !line.trim().is_empty()).last().expect("the instructions have a line");
    assert_eq!(last, "Begin by calling `where_am_i`. Tell the user first which of the three the Gate found, and then, in a few lines, where the project stands and what is waiting on them.");
    assert!(!instructions.contains("Begin by calling `where_am_i` and telling the user"), "the old last line is gone");
}

// What the review of the whole of charting's part two found in the instructions, put right: six sentences, each on
// the line of its own bullet, word for word, straight after the sentence it stands after, and each in the whole
// instructions once. The words are the fix ticket's. No card of the map gives this as a behaviour with a name, so no
// marker says which behaviour it shows.
#[test]
fn the_orcs_instructions_hold_what_the_review_of_part_two_put_right() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let instructions = std::fs::read_to_string(repo.join("plugin").join("commands").join("cope.md")).unwrap();
    // The bullet, the sentence the new ones stand after, and the new sentences in their order.
    let on_the_line_of: [(&str, &str, &[&str]); 4] = [
        (
            "- **Then the spec is written.**",
            "It is asked for only when no decision is open and nothing is left too vague to ask.",
            &["Where a chart is open, ask the user whether the charting is done, and when they say it is, call `finish_chart` with their words in `users_words`: ask for the spec only once the Gate says the chart is finished."],
        ),
        (
            "- **Decision tickets.**",
            "give the cards it came from, and in `waits_on` what it waits on.",
            &[
                "While a chart is open, write every decision ticket of that piece of planning with `for_chart` set to true, also one a grilling leaves open at its confirmation.",
                "A ticket cannot be given to a chart after it is written: one written without `for_chart` belongs to no chart for good, and the chart can be finished while it is still open.",
            ],
        ),
        (
            "- **The chart.**",
            "and `change_card` refuses a chart's card.",
            &[
                "Those tools correct nothing that is written on a chart: its name, its destination, a line under 'Decisions so far' and a line under 'Out of scope' stay as they were written, and a chart cannot be dropped.",
                "A chart made in error is ended by finishing it: close each of its open decision tickets with the answer in the user's own words, take away each line under 'Not yet specified' once the user has ruled it out, and call `finish_chart` with their words.",
            ],
        ),
        (
            "- **The chart.**",
            "Once the user has said how the line is to read, put it on with `add_chart_line`: give `under` as Decisions so far, the `line`, and the user's words in `users_words`.",
            &["Put it on before you call `finish_chart`, also where the user has already said the charting is done: a finished chart takes no more lines, so a line not on it by then is never on it."],
        ),
    ];
    let mut sentences = 0;
    for (bullet, after, new) in on_the_line_of {
        let lines: Vec<&str> = instructions.lines().filter(|line| line.starts_with(bullet)).collect();
        assert_eq!(lines.len(), 1, "one line of the instructions starts with {bullet}");
        let piece = format!("{after} {} ", new.join(" "));
        assert!(lines[0].contains(&piece), "the line starting {bullet} holds, as one piece of text: {piece:?}");
        for sentence in new {
            assert_eq!(instructions.matches(sentence).count(), 1, "the instructions hold exactly once: {sentence}");
            sentences += 1;
        }
    }
    assert_eq!(sentences, 6, "six sentences were looked for");
}
