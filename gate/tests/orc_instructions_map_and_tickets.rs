//! The Orc's instructions for bringing in a map, for the acts on a part, and for the acts on a ticket: spec 07, the
//! Orc's side of C1, C2, D1 to D4, E1 and E2, written after the code.
//!
//! The test reads the instructions as the plugin ships them, and the Orc's list of tools as a Gate driven by a script
//! gives it. Each sentence below must stand, word for word, on the line of its own bullet, and once in the whole
//! instructions. Every word those bullets give in backticks must be a tool of the Gate's, an argument of one, or a
//! step word of the tool that changes a card; and each tool a bullet is said to name must be named there and be in
//! the Gate's list. Nothing here reaches inside the Gate but its public names.

mod common;
use common::book::tools;
use common::world::world_with;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// A bullet of the instructions, by how its line starts; the sentences it holds, in order; and the tools it names.
struct Bullet {
    starts: &'static str,
    sentences: &'static [&'static str],
    tools: &'static [&'static str],
}

const BULLETS: [Bullet; 5] = [
    // C1 and C2: a port's project is set up as its own, the Gate looks at the original, the user sees the counts, and
    // the map is brought in only on their word; a map makes a port easier and is not needed for one.
    Bullet {
        starts: "- **Bringing in a map, for a port.**",
        sentences: &[
            "A map of the original makes a port easier, and is not needed for one.",
            "Where the original is a COPE project with a map, its map is brought in, and is not made again from the original's code.",
            "Where the user says the goal is a port and names the original's folder, set the project up as its own, with `set_up` and the port's own goal in the user's words: it keeps its own name and goal, and the original's goal stands beside them once the map is brought in.",
            "Then ask the Gate to look at the original: call `look_at_map` with the original's folder in `original`.",
            "The Gate reads the original's map itself, read only, writes nothing anywhere, and returns the original's name and how many parts, connections, behaviours, stories and journeys it found, and how many links to cards that are not carried will be turned into plain words.",
            "Show the user those counts and ask for their word.",
            "Bring the map in only on that word: call `bring_in_map` with the same `original` and what they said in `users_words`.",
            "Never call `bring_in_map` before the user has seen what `look_at_map` returned and given their word.",
            "Where the original has no map, nothing is written: suggest to the user running COPE in the original's folder first, and then looking again from here; where the original may only be read, mapping it from outside, read only, is not built yet.",
            "Without a map the port goes on, and is harder.",
            "A map goes only into a project with no parts yet, only whole and only once: a port has one original, and bringing its map in makes the original's folder this project's source folder.",
            "Where the map's checks fail on the copy, nothing is written: tell the user what failed, in the Gate's words, and that it is put right in the original's own project and not in this one.",
            "Once it is brought in, tell the user which links were turned into plain words, and that each carried part shows as 'not yet ported' until a file of this project's own is tied to it, which is not a fault and not missing code.",
        ],
        tools: &["set_up", "look_at_map", "bring_in_map"],
    },
    // D1 to D3: a part is removed only on the user's words, tried first with the counts and lists shown; renamed and
    // moved by the Gate's own acts, with what still names a part cleared before it moves.
    Bullet {
        starts: "- **Removing, renaming and moving a part.**",
        sentences: &[
            "A part is removed only on the user's words, and it is tried first: call `remove_part` with the `part` and no `users_words`, and it removes nothing and changes no card; it writes one numbered record entry, which comes back as `shown`.",
            "Show the user what the try returned, whole: the counts of the parts, the inner parts, the stories and the files that would be tied to no part, and the lists of what would go, the connections and the journey links among them.",
            "Where the try says the removal would be refused, show the user why, with its list: a story of a part that stays and still passes through one that would go is changed or removed first, and a ticket still open on it is landed or withdrawn first; the project's own card is never removed.",
            "On their word, call `remove_part` again with the same `part`, what they said in `users_words`, and in `shown` the number of the try they were shown; where what would go has changed since, nothing is removed and a new try comes back, which is shown to the user in the same way.",
            "A part is renamed on the user's word with `change_card` on its card and the step `rename`, the new title in `new`: its title changes everywhere it is used, on its card, in every Connections table and in every story step that names it, and its card's file keeps its name.",
            "Changing a part's title with the step `set_front` is the same act.",
            "A title that a part beside it already has is refused.",
            "A part is moved to sit inside another part on the user's words with `move_part`, giving the `part`, the part it goes `into` and what they said in `users_words`.",
            "Before a move, clear with the user what still names the part where it is: each connection and each story step that names it is removed or changed first, on the user's word, since the move is refused while one does.",
            "It cannot be moved into itself or into a part inside it, the project's own card cannot be moved, and a move that would put it beside a part with the same title is refused: show the user what the Gate said.",
        ],
        tools: &["remove_part", "change_card", "move_part"],
    },
    // E1: a ticket or a plan is withdrawn only on the user's words, the tickets that wait on it shown first, and the
    // user asked first where it is being built.
    Bullet {
        starts: "- **Withdrawing a ticket or a plan.**",
        sentences: &[
            "A ticket, or a whole plan, is withdrawn only on the user's words, and a ticket that has landed is never withdrawn.",
            "First call `withdraw` with the `ticket`, or the `plan`, and no `users_words`: it withdraws nothing and returns the list of what would go, with any ticket being built and the Runners on it.",
            "Show the user that list, whole, before anything is withdrawn: the tickets that wait on it are withdrawn with it, and so on down.",
            "Where a ticket is being built, ask the user first, plainly: withdrawing it stops its Runners and drops their work.",
            "Then call `withdraw` again with what they said in `users_words` and, in `shown`, the number of the list they were shown; where what would go has changed since, nothing is withdrawn and the new list comes back, which is shown to the user in the same way.",
            "A withdrawn ticket is kept and shows as withdrawn: it frees no ticket that builds, the decision tickets that waited on it are freed as open questions, and the list the try gives names them, which is shown to the user with the rest of the list; it is never built or landed.",
        ],
        tools: &["withdraw"],
    },
    // E2: a ticket's words are changed only on the user's word and only until a Runner has started on it.
    Bullet {
        starts: "- **Changing a ticket's words.**",
        sentences: &[
            "A ticket's words are changed only on the user's word, which is the approval of the change, and only until a Runner has started on it: call `change_ticket` with the `ticket`, what changes, and what they said in `users_words`.",
            "Its `title`, what it `delivers`, its `checks`, its `paths` and the `cards` it points at can be changed; give only what changes.",
            "A ticket being built, one that has landed and one that is withdrawn are refused, and what a ticket waits on is never changed.",
            "The changed ticket is put to the same tests as when its plan was proposed, and where one fails nothing is changed: show the user why, in the Gate's words.",
        ],
        tools: &["change_ticket"],
    },
    // F1 and F2: where the map's check refuses a change for a tie to a part that is not there, the user is first offered
    // re-tying the files; the dead ties are then removed by one act, listed first and removed on the user's word.
    Bullet {
        starts: "- **Ties to a part that is not there.**",
        sentences: &[
            "Where the map's check refuses a change because a tie card names a part that is not there, the Gate's words name the tie card, the part it names and every file it ties.",
            "First offer the user re-tying those files to the part they belong to, on their word, with `tie_files`.",
            "Then remove the dead ties with `remove_dead_ties`: call it with no `users_words`, and it removes nothing and changes no card; it lists every dead tie, each with its card, its part and its files, and writes one numbered record entry, which comes back as `shown`.",
            "Show the user that list, whole, and ask for their word.",
            "On their word, call `remove_dead_ties` again with what they said in `users_words` and, in `shown`, the number of the list they were shown; where the dead ties have changed since, nothing is removed and the new list comes back, which is shown to the user in the same way.",
            "The files left on a removed tie are tied to no part, and a tie to a part that is there is never removed.",
        ],
        tools: &["tie_files", "remove_dead_ties"],
    },
];

fn instructions() -> String {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    std::fs::read_to_string(repo.join("plugin").join("commands").join("cope.md")).unwrap()
}

/// The one line of the instructions that starts a bullet.
fn line_of<'a>(text: &'a str, starts: &str) -> &'a str {
    let lines: Vec<&str> = text.lines().filter(|line| line.starts_with(starts)).collect();
    assert_eq!(lines.len(), 1, "one line of the instructions starts with {starts}");
    lines[0]
}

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

// The sentences of the five bullets, each on the line of its own bullet, in order, as one piece of text from its
// start, and each once in the whole instructions.
#[test]
fn the_orcs_instructions_say_how_to_bring_in_a_map_and_change_parts_and_tickets() {
    let text = instructions();
    let mut found = 0;
    for bullet in &BULLETS {
        let line = line_of(&text, bullet.starts);
        let piece = format!("{} {}", bullet.starts, bullet.sentences.join(" "));
        assert!(line.starts_with(&piece), "the line starting {} holds, as one piece of text from its start: {piece:?}\nit is: {line:?}", bullet.starts);
        for sentence in bullet.sentences {
            assert_eq!(text.matches(sentence).count(), 1, "the instructions hold exactly once: {sentence}");
            found += 1;
        }
    }
    assert_eq!(found, 39, "thirty-nine sentences were looked for");
}

// The look comes before the bringing-in: the bullet names look_at_map before it first names bring_in_map, and the
// user's word stands between them.
#[test]
fn the_look_and_the_users_word_come_before_the_map_is_brought_in() {
    let text = instructions();
    let line = line_of(&text, "- **Bringing in a map, for a port.**");
    let look = line.find("`look_at_map`").expect("the bullet names look_at_map");
    let word = line.find("ask for their word").expect("the bullet asks for the user's word");
    let bring = line.find("`bring_in_map`").expect("the bullet names bring_in_map");
    assert!(look < word && word < bring, "the look, then the user's word, then the bringing-in");
}

// Every tool the five bullets name is in the Gate's list of tools, and every word they give in backticks is a tool,
// an argument of one, or a step word of the tool that changes a card.
#[test]
fn every_tool_the_map_and_ticket_bullets_name_is_in_the_gates_list_of_tools() {
    let text = instructions();
    let w = world_with("orc-instructions-map-and-tickets", json!({}));
    let listing = tools(&w);
    let names: BTreeSet<String> = listing.iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    assert!(names.len() > 20, "the Gate's list of tools was read: {names:?}");
    let mut args = BTreeSet::new();
    listing.iter().for_each(|t| arguments(&t["inputSchema"], &mut args));
    let change = listing.iter().find(|t| t["name"] == "change_card").expect("the list holds change_card");
    let said = change["inputSchema"]["properties"]["steps"]["items"]["properties"]["op"]["description"].as_str().expect("its listing says which steps there are");
    let steps: BTreeSet<String> = said.split(|c: char| c == ',' || c.is_whitespace()).filter(|word| !word.is_empty() && *word != "or").map(str::to_string).collect();
    assert!(steps.contains("rename") && steps.contains("set_front"), "{steps:?}");

    let mut every = BTreeSet::new();
    for bullet in &BULLETS {
        let line = line_of(&text, bullet.starts);
        let named = in_backticks(line);
        for tool in bullet.tools {
            assert!(names.contains(*tool), "the Gate's list of tools holds {tool}: {names:?}");
            assert!(named.contains(*tool), "the line starting {} names {tool}", bullet.starts);
        }
        let unknown: Vec<&String> = named.iter().filter(|word| !(names.contains(*word) || args.contains(*word) || steps.contains(*word))).collect();
        assert!(unknown.is_empty(), "the line starting {} gives in backticks what is neither a tool, an argument of one, nor a step of change_card: {unknown:?}", bullet.starts);
        every.extend(named.into_iter().filter(|word| names.contains(word)));
    }
    let expected: BTreeSet<String> = ["set_up", "look_at_map", "bring_in_map", "remove_part", "change_card", "move_part", "withdraw", "change_ticket", "tie_files", "remove_dead_ties"].iter().map(|s| s.to_string()).collect();
    assert_eq!(every, expected, "the tools the five bullets name, all together");
}

// F3, the remove-part wording: the try writes one numbered record entry, and the words say so in the instructions, in
// the tool's text, and in the comment on the act in parts.rs; the user's word on the exact text is on the record card.
const TRY_IN_TOOL: &str = "Asked without the user's words it removes nothing and changes no card; it writes one numbered record entry, which comes back as `shown`, and returns what the removal would take";
const TRY_IN_INSTRUCTIONS: &str = "and it removes nothing and changes no card; it writes one numbered record entry, which comes back as `shown`.";

#[test]
fn the_instructions_say_the_try_changes_no_card_and_writes_one_record_entry() {
    let text = instructions();
    let line = line_of(&text, "- **Removing, renaming and moving a part.**");
    assert_eq!(line.matches(TRY_IN_INSTRUCTIONS).count(), 1, "the bullet holds the new sentence once");
    assert!(!line.contains("it removes nothing and writes nothing."), "the old sentence is gone");
}

#[test]
fn the_tool_text_of_remove_part_says_the_try_changes_no_card_and_writes_one_record_entry() {
    let w = world_with("orc-remove-part-wording", json!({}));
    let listing = tools(&w);
    let tool = listing.iter().find(|t| t["name"] == "remove_part").expect("the list holds remove_part");
    let said = tool["description"].as_str().unwrap();
    assert!(said.contains(TRY_IN_TOOL), "remove_part's text holds the new words: {said}");
    assert!(!said.contains("removes nothing and writes nothing"), "the old words are gone");
}

#[test]
fn the_comment_on_remove_part_says_the_try_writes_one_record_entry() {
    let source = include_str!("../src/parts.rs");
    let at = source.find("pub fn remove_part").expect("parts.rs holds remove_part");
    let comment: Vec<&str> = source[..at].lines().rev().take_while(|l| l.starts_with("///")).collect();
    let comment = comment.into_iter().rev().collect::<Vec<_>>().join("\n");
    assert!(!comment.contains("it writes nothing"), "the comment no longer says the try writes nothing: {comment}");
    assert!(comment.contains("writes one record entry"), "the comment says the try writes one record entry: {comment}");
}

#[test]
fn the_record_card_holds_both_new_sentences_and_the_users_yes() {
    let card = include_str!("../../map/grillings/2026-11-27-the-second-pass-of-fixes.md");
    assert!(card.contains("# The user's word on the exact text of F3 and the rule of F6"));
    assert!(card.contains(TRY_IN_TOOL), "the card holds the new tool sentence");
    assert!(card.contains(TRY_IN_INSTRUCTIONS), "the card holds the new instructions sentence");
    assert!(card.contains("The user: \"yes to both\"."), "the card holds the user's yes to both");
}

// F4's words: a withdrawn ticket frees no ticket that builds, but frees the decision tickets that waited on it, and
// the try lists them; the instructions and the tool's text both say so, and neither says it frees nothing.
const FREES_IN_TOOL: &str = "it frees no ticket that builds, but the decision tickets that waited on it are freed as open questions, and the try lists them as `decision_tickets`";

#[test]
fn the_instructions_say_a_withdrawn_ticket_frees_the_decision_tickets_that_waited_on_it() {
    let text = instructions();
    let line = line_of(&text, "- **Withdrawing a ticket or a plan.**");
    assert!(line.contains("it frees no ticket that builds, the decision tickets that waited on it are freed as open questions, and the list the try gives names them, which is shown to the user with the rest of the list"), "the bullet holds the new sentence");
    assert!(!line.contains("frees nothing"), "the old words are gone");
}

#[test]
fn the_tool_text_of_withdraw_says_a_withdrawn_ticket_frees_the_decision_tickets_that_waited_on_it() {
    let w = world_with("orc-withdraw-wording", json!({}));
    let listing = tools(&w);
    let tool = listing.iter().find(|t| t["name"] == "withdraw").expect("the list holds withdraw");
    let said = tool["description"].as_str().unwrap();
    assert!(said.contains(FREES_IN_TOOL), "withdraw's text holds the new words: {said}");
    assert!(!said.contains("frees nothing"), "the old words are gone");
}
