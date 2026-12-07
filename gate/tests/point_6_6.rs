//! Point 6.6 of the confined-Runner spec, and the one line added to the sketch for reading a private wiki: spec 07,
//! "The first pass of fixes from the walk", behaviour B12.
//!
//! Each test reads a card of the map as text, as `readme.rs` reads the README, and looks for what the spec says it
//! holds. Nothing is run.

use std::fs;
use std::path::PathBuf;

/// The top of the repository: the folder above the Gate's.
fn top() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// A card of the map, by its path under `map`, with its line ends made plain.
fn card(path: &[&str]) -> String {
    let at = path.iter().fold(top().join("map"), |at, part| at.join(part));
    fs::read_to_string(&at).unwrap_or_else(|why| panic!("{}: {why}", at.display())).replace("\r\n", "\n")
}

const POINT_6_6: &str = "6.6. A Runner's own reach outside the machine is settled by the spec The first pass of fixes from the walk. A Runner that builds does not leave the project and has no such tool. A Runner that researches the Internet is given the Claude program's own search tool and page-reading tool, named on its role's card and switched on only where the project's settings allow it, and is given no access to any project's files; a role that asks for both is not started. The Gate itself fetches nothing.";

const WIKI_LINE: &str = "The research Runner now covers public pages.";

#[test]
fn the_confined_runner_spec_holds_the_new_point_6_6_word_for_word_as_its_own_line() {
    let spec = card(&["gate", "specs", "01-starting-a-confined-runner.md"]);
    assert!(spec.lines().any(|line| line == POINT_6_6), "the spec has no line that is, word for word: {POINT_6_6}");
    // It replaces the old point: there is one point 6.6, and the old words are gone.
    assert_eq!(spec.lines().filter(|line| line.starts_with("6.6. ")).count(), 1, "the spec has one point 6.6");
    for gone in ["left for a later revision", "fetched by the Gate on the user's word"] {
        assert!(!spec.contains(gone), "the spec still says: {gone}");
    }
}

#[test]
fn the_story_of_reading_an_outside_source_holds_the_line_that_the_research_runner_now_covers_public_pages() {
    let story = card(&["stories", "26-reading-an-outside-source.md"]);
    assert!(story.lines().any(|line| line == WIKI_LINE), "story 26 has no line that is, word for word: {WIKI_LINE}");
    // It stays a sketch.
    assert!(story.lines().any(|line| line == "state: sketched"), "story 26 is still a sketch");
}

#[test]
fn the_stories_generator_holds_the_line_so_that_the_story_written_from_it_holds_it() {
    let generator = fs::read_to_string(top().join("tools").join("stories").join("generate.mjs")).unwrap();
    let entry = generator.split("{ file: \"26-reading-an-outside-source\"").nth(1).expect("the generator has story 26");
    let entry = entry.split("{ file: ").next().unwrap();
    assert!(entry.contains(WIKI_LINE), "the generator's entry for story 26 does not hold: {WIKI_LINE}");
}
