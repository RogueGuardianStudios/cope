//! Journey 7 and story 29 say the map is brought in: spec 07, C8, as the user's word changed it.
//!
//! Each test reads a card of the map as text, as `readme.rs` reads the README, and looks for the words the user agreed
//! on 2026-11-26, word for word: a map of the original makes a port easier and is not needed for one; where the
//! original is a COPE project with a map, the port's project brings that map in and extracts none itself; where it has
//! none, the Orc suggests running COPE on the original first, or mapping it from outside, read only; without a map the
//! port goes on, and is harder. The record of the user's word is the ticket's; the words are held here as literals.

use std::fs;
use std::path::PathBuf;

/// The top of the repository: the folder above the Gate's.
fn top() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn card(path: &str) -> String {
    let at = top().join("map").join(path);
    fs::read_to_string(&at).unwrap_or_else(|why| panic!("{}: {why}", at.display())).replace("\r\n", "\n")
}

fn journey() -> String {
    card("journeys/07-porting-a-repo.md")
}

fn story() -> String {
    card("stories/29-setting-up-a-port.md")
}

/// The card holds each of these, word for word.
fn holds(name: &str, text: &str, phrases: &[&str]) {
    for phrase in phrases {
        assert!(text.contains(phrase), "{name} does not say, word for word: {phrase}");
    }
}

/// The lines of a card that begin with this.
fn lines_starting(text: &str, start: &str) -> Vec<String> {
    text.lines().filter(|line| line.starts_with(start)).map(str::to_string).collect()
}

// Journey 7, step 7: walked through the original's map, brought in where the original has one.
#[test]
fn journey_7_step_7_is_walked_through_the_originals_map_brought_in_where_it_has_one() {
    let journey = journey();
    assert_eq!(
        lines_starting(&journey, "| 7 |"),
        ["| 7 | Is walked through the original's map, brought in where the original has one | Its kinds of thing and how they connect, each part marked as from the original and not yet ported | [Setting up a port](/stories/29-setting-up-a-port.md) |"],
        "step 7 of journey 7 is not the agreed row"
    );
    assert!(!journey.contains("Is walked through the map extracted from the original"), "journey 7 still says the map is extracted from the original");
}

// Journey 7, note 8: a map makes a port easier and is not needed; brought in where there is one; the Orc's
// suggestion where there is none; without a map COPE can still port.
#[test]
fn journey_7_note_8_says_a_map_makes_a_port_easier_is_brought_in_and_is_not_needed() {
    let journey = journey();
    holds("journey 7", &journey, &[
        "8. **A map of the original makes a port easier, and is not needed for one.**",
        "Where the original is a COPE project with a map, the port's project brings that map in and does not extract one itself.",
        "Where it has none, the Orc suggests running COPE on the original first, or, where the original may only be read, mapping it from outside, read only.",
        "Without a map COPE can still port; it is harder.",
    ]);
    // The note is one whole line of the card, and nothing is added to it.
    assert_eq!(
        lines_starting(&journey, "8. **A map of the original"),
        ["8. **A map of the original makes a port easier, and is not needed for one.** Where the original is a COPE project with a map, the port's project brings that map in and does not extract one itself. Where it has none, the Orc suggests running COPE on the original first, or, where the original may only be read, mapping it from outside, read only. Without a map COPE can still port; it is harder."],
        "note 8 of journey 7 is not the agreed note"
    );
    // It stands after note 7.
    let seven = journey.find("\n7. **The original's folder is never written to,**").expect("note 7 of journey 7");
    let eight = journey.find("\n8. **A map of the original makes a port easier").unwrap();
    assert!(seven < eight, "note 8 stands after note 7");
}

// The notes of journey 7 are numbered 1 to 11, one of each, in order; the agreed note is 8, and the old notes 8, 9 and
// 10 are now 9, 10 and 11.
#[test]
fn the_notes_of_journey_7_are_numbered_1_to_11_with_one_of_each() {
    let journey = journey();
    let numbers: Vec<u32> = journey
        .lines()
        .filter_map(|line| line.split_once(". ").and_then(|(n, _)| n.parse().ok()))
        .collect();
    assert_eq!(numbers, (1..=11).collect::<Vec<u32>>(), "the notes of journey 7 are not numbered 1 to 11, one of each");
    for (start, note) in [
        ("8. ", "**A map of the original makes a port easier, and is not needed for one.**"),
        ("9. ", "**Each outside tool needs a decision the user is not placed to make alone.**"),
        ("10. ", "**Most of this comes from the code-modernization plugin,**"),
        ("11. ", "**Not walked:**"),
    ] {
        assert_eq!(lines_starting(&journey, &format!("{start}{note}")).len(), 1, "journey 7 has no note {start}{note}");
    }
}

// Story 29: the sentence that said the map is extracted from the reference is replaced by the agreed words.
#[test]
fn story_29_says_the_map_is_brought_in_and_the_port_goes_on_without_one() {
    let story = story();
    holds("story 29", &story, &[
        "Where the original is a COPE project with a map, the port's project brings that map in and does not extract one from the original itself.",
        "Where it has none, the Orc suggests running COPE on the original first, or mapping it from outside, read only, where the original may only be read; without a map the port goes on, and is harder.",
    ]);
    assert!(!story.contains("The map is then extracted from the reference"), "story 29 still says the map is extracted from the reference");
}

// The generator of the stories holds the same words, so that writing the stories again keeps them.
#[test]
fn the_generator_of_the_stories_holds_story_29s_agreed_words() {
    let generator = fs::read_to_string(top().join("tools").join("stories").join("generate.mjs")).unwrap();
    holds("tools/stories/generate.mjs", &generator, &[
        "Where the original is a COPE project with a map, the port's project brings that map in and does not extract one from the original itself. Where it has none, the Orc suggests running COPE on the original first, or mapping it from outside, read only, where the original may only be read; without a map the port goes on, and is harder.",
    ]);
    assert!(!generator.contains("The map is then extracted from the reference"));
}
