//! The vocabulary's three entries: spec 07, "The first pass of fixes from the walk", C8, "The cards are brought into
//! line".
//!
//! The test reads a file of the repository as text, as `readme.rs` reads the README, and looks for what the spec says
//! it holds: the vocabulary card, `map/vocabulary.md`, holds each of the three names with its meaning, word for word
//! as the spec gives them, capital letters apart. It runs nothing.

use std::fs;
use std::path::PathBuf;

/// The top of the repository: the folder above the Gate's.
fn top() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn vocabulary() -> String {
    fs::read_to_string(top().join("map").join("vocabulary.md")).expect("map/vocabulary.md is in the repository")
}

/// The rows of the card's table of terms, each as its cells with the spaces round them taken off.
fn rows(card: &str) -> Vec<Vec<String>> {
    card.lines()
        .map(str::trim)
        .filter(|line| line.starts_with('|') && line.ends_with('|'))
        .map(|line| line.trim_matches('|').split('|').map(|cell| cell.trim().to_string()).collect())
        .collect()
}

/// The three entries, word for word as the spec gives them.
const ENTRIES: [(&str, &str); 3] = [
    ("Bringing in a map", "Copying another project's whole map into a project with no parts yet."),
    ("Brought in", "The mark on a card that came from another project's map, with the project, the day and the commit."),
    ("Reference tie", "Where a part lives in the original's code; it is not counted as the project's own tie."),
];

#[test]
fn the_vocabulary_holds_each_of_the_three_names_with_its_meaning_word_for_word() {
    let card = vocabulary();
    let rows = rows(&card);
    for (name, meaning) in ENTRIES {
        let row = rows
            .iter()
            .find(|row| row.first().is_some_and(|term| term.to_lowercase() == name.to_lowercase()))
            .unwrap_or_else(|| panic!("the vocabulary has no entry: {name}"));
        let means = row.get(1).unwrap_or_else(|| panic!("the entry {name} has no meaning"));
        assert_eq!(means.to_lowercase(), meaning.to_lowercase(), "the entry {name} does not mean, word for word: {meaning}");
    }
}

// Each entry stands in the table of terms, beside the terms already there, and in the card's form: a term, what it
// means and what it follows.
#[test]
fn each_of_the_three_entries_stands_in_the_table_of_terms_in_the_cards_form() {
    let card = vocabulary().replace("\r\n", "\n");
    let terms = card.split("\n# Terms\n").nth(1).expect("the vocabulary has a part named Terms");
    let terms = terms.split("\n# ").next().unwrap();
    let rows = rows(terms);
    assert_eq!(rows.first().map(|row| row.join("|")), Some("Term|Means|Follows".to_string()), "the table of terms keeps its heading");
    for (name, _) in ENTRIES {
        let row = rows
            .iter()
            .find(|row| row.first().is_some_and(|term| term.to_lowercase() == name.to_lowercase()))
            .unwrap_or_else(|| panic!("the table of terms has no entry: {name}"));
        assert_eq!(row.len(), 3, "the entry {name} has a term, a meaning and what it follows: {row:?}");
        assert!(!row[2].is_empty(), "the entry {name} says what it follows");
    }
}
