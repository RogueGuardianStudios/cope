//! The mark on a brought-in card, and what stays as it was: spec 07, "The first pass of fixes from the walk", C5.
//! The module is called as code outside it does, on a made-up original project and a port just set up. It reads
//! and decides and writes nothing.

mod common;
use common::book::put;
use common::machine::listing;
use cope_gate::bringin::{bring, Carried};
use cope_gate::git;
use std::fs;
use std::path::PathBuf;

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

struct Two {
    root: PathBuf,
    /// The original's project folder.
    project: PathBuf,
    /// The original's folder of cards.
    original: PathBuf,
    /// The port's folder of cards.
    port: PathBuf,
}

impl Drop for Two {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A made-up original, a physics engine whose map was extracted from its code, with its settings beside the map;
/// and a port just set up, whose map holds its own top card and nothing else.
fn two(name: &str) -> Two {
    let root = std::env::temp_dir().join(format!("cope-test-bringin-mark-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let project = root.join("original");
    let original = project.join("map");
    let o = |at: &str, t: String| put(&original.join(at), &t);
    o("engine.md", text("Node", "Engine", "kind: project\n", "# Purpose\n\nA physics engine for small games.\n\n# Behaviours\n\n- Steps the world 60 times a second. Shown by `src/world.rs` line 4: `pub fn step(&mut self) {`\n\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Physics | Render | Where each body is |\n"));
    o(
        "physics.md",
        text(
            "Node",
            "Physics",
            "part_of: /engine.md\nfound: extracted\nwhose: project\n",
            "# Purpose\n\nMoves bodies.\n\n# Behaviours\n\n- Moves a body within one step. Shown by `src/physics.rs` line 12: `fn move_body(body: &mut Body) {`\n- Never lets a body pass through a wall. Shown by `src/physics.rs` line 30: `if hit(wall) { stop(body); }`\n\n# Standing\n\nExtracted from the code by mapper-7, and not yet reviewed by anyone. What it says of its purpose is that Runner's reading of the files, and no decision of the user's. Its purpose and its behaviours were then read from its code by behaviour-reader-3. Each behaviour quotes the code that shows it, and the Gate found each quote in the file it names.\n\n# Said and not upheld\n\n- Bounces a body off a wall. Not upheld by claim-checker-12: no bounce is in the code.\n\n# Checked\n\nChecked against the code by claim-checker-12, a second Runner, which was given the claims and not how they were come to.\n\n- B1: holds. Moves a body within one step.\n",
        ),
    );
    o("render.md", text("Node", "Render", "part_of: /engine.md\nfound: reviewed\nwhose: project\n", "# Purpose\n\nDraws the bodies.\n\n# Behaviours\n\n- Draws every body each frame.\n"));
    o("stories/moving.md", text("Story", "Moving a body", "owned_by: /engine.md\nfound: extracted\n", "# Purpose\n\nA body is moved and drawn. Extracted from the code by story-finder-4, which saw it in `src/world.rs`, and reviewed by nobody.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Physics | Moves it |\n| 2 | Render | Draws it where it is |\n"));
    o("journeys/playing.md", text("Journey", "Playing a level", "owned_by: /engine.md\n", "# Purpose\n\nWhat a player does in one level.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Pushes a crate | The crate move | [Moving a body](/stories/moving.md) |\n"));
    put(&project.join(".cope").join("settings.json"), "{\"cards\": \"map\"}");
    let port = root.join("port").join("map");
    put(&port.join("project.md"), &text("Node", "Engine port", "kind: project\n", "# Purpose\n\nThe engine, written again in a new language.\n\n# Behaviours\n\nNone decided yet.\n"));
    Two { root, project, original, port }
}

/// The same original, made a git repository the way the shared test world makes one, and its commit.
fn in_git(t: &Two) -> String {
    put(&t.project.join(".gitignore"), ".cope/\n");
    git::run(&t.project, &["init", "-q"]).unwrap();
    git::run(&t.project, &["add", "-A"]).unwrap();
    git::run(&t.project, &["commit", "-q", "-m", "start"]).unwrap();
    git::run(&t.project, &["rev-parse", "HEAD"]).unwrap()
}

fn brought(t: &Two) -> Carried {
    bring(&t.project, &t.original, &t.port).expect("a sound original can be carried")
}

fn front(text: &str) -> &str {
    let rest = text.strip_prefix("---\n").expect("front matter");
    &rest[..rest.find("\n---\n").expect("the end of the front matter") + 1]
}

fn today() -> String {
    cope_gate::clock::iso_now()[..10].to_string()
}

/// The mark is read on every carried card, as the last lines of its front matter, with the day it was carried on.
fn assert_marked(c: &Carried, commit: Option<&str>, before: &str) {
    assert!(!c.cards.is_empty());
    let after = today();
    for (place, card) in &c.cards {
        let f = front(card);
        let day = if f.contains(&format!("copied_on: \"{before}\"\n")) { before.to_string() } else { after.clone() };
        let mut mark = format!("copied_from: \"Engine\"\ncopied_on: \"{day}\"\n");
        if let Some(commit) = commit {
            mark.push_str(&format!("copied_at_commit: \"{commit}\"\n"));
        }
        assert!(f.ends_with(&format!("status: draft\n{mark}")), "{place}: {card}");
        assert_eq!(f.matches("copied_from:").count(), 1, "{place}: {card}");
        if commit.is_none() {
            assert!(!f.contains("copied_at_commit"), "{place}: {card}");
        }
    }
}

// C5: every carried card says which project it came from, the day, and the original's commit where the original is
// a git repository. Nothing is written in either project.
#[test]
fn every_carried_card_is_marked_with_the_original_the_day_and_its_commit_where_it_is_a_git_repository() {
    let t = two("git");
    let commit = in_git(&t);
    assert_eq!(commit.len(), 40, "{commit}");
    let before_files = listing(&t.root);
    let before = today();
    let c = brought(&t);
    assert_eq!(listing(&t.root), before_files);
    assert_marked(&c, Some(&commit), &before);
}

#[test]
fn without_git_in_the_original_every_carried_card_is_marked_with_no_commit() {
    let t = two("nogit");
    let before_files = listing(&t.root);
    let before = today();
    let c = brought(&t);
    assert_eq!(listing(&t.root), before_files);
    assert_marked(&c, None, &before);
}

// The port's own top card is the port's own, and carries no mark.
#[test]
fn the_ports_own_top_card_carries_no_mark() {
    let t = two("top");
    in_git(&t);
    let c = brought(&t);
    assert_eq!(c.top.0, "/project.md");
    assert!(!c.top.1.contains("copied_"), "{}", c.top.1);
    assert!(c.top.1.starts_with("---\ntype: Node\ntitle: \"Engine port\"\ndescription: \"Engine port.\"\nstate: sketched\nkind: project\nstatus: draft\n---\n"), "{}", c.top.1);
}

fn card<'a>(c: &'a Carried, place: &str) -> &'a str {
    &c.cards.iter().find(|(p, _)| p == place).unwrap_or_else(|| panic!("{place} is not carried")).1
}

// C5: 'inferred' and 'reviewed' are kept as they were: a part extracted from the code and reviewed by nobody stays
// so, and a part the user reviewed stays reviewed. Nothing resets either.
#[test]
fn inferred_and_reviewed_are_kept_as_they_were() {
    let t = two("found");
    let c = brought(&t);
    assert!(front(card(&c, "/physics.md")).contains("\nfound: extracted\nwhose: project\n"), "{}", card(&c, "/physics.md"));
    assert!(front(card(&c, "/stories/moving.md")).contains("\nfound: extracted\n"), "{}", card(&c, "/stories/moving.md"));
    assert!(front(card(&c, "/render.md")).contains("\nfound: reviewed\nwhose: project\n"), "{}", card(&c, "/render.md"));
    assert!(card(&c, "/physics.md").contains("and not yet reviewed by anyone."), "{}", card(&c, "/physics.md"));
}

// C5: a behaviour keeps its quote, now pointing at the original's file, and reads as 'from the original, not yet
// shown here'. So does a behaviour the original's top card hands to the port's; the port's own words do not.
#[test]
fn a_carried_behaviour_keeps_its_quote_pointing_at_the_originals_file_and_reads_as_not_yet_shown_here() {
    let t = two("behaviour");
    let c = brought(&t);
    let physics = card(&c, "/physics.md");
    assert!(
        physics.contains("# Behaviours\n\n- Moves a body within one step. Shown in the original by `src/physics.rs` line 12: `fn move_body(body: &mut Body) {` From the original, not yet shown here.\n- Never lets a body pass through a wall. Shown in the original by `src/physics.rs` line 30: `if hit(wall) { stop(body); }` From the original, not yet shown here.\n\n# Standing\n"),
        "{physics}"
    );
    assert!(card(&c, "/render.md").contains("# Behaviours\n\n- Draws every body each frame. From the original, not yet shown here.\n"), "{}", card(&c, "/render.md"));
    assert!(c.top.1.contains("# Behaviours\n\n- Steps the world 60 times a second. Shown in the original by `src/world.rs` line 4: `pub fn step(&mut self) {` From the original, not yet shown here.\n"), "{}", c.top.1);
    assert!(c.top.1.contains("# Purpose\n\nThe engine, written again in a new language.\n"), "{}", c.top.1);
    // What was said and not upheld is not a behaviour, and stays as it was but for the session's name.
    assert!(physics.contains("# Said and not upheld\n\n- Bounces a body off a wall. Not upheld by a Runner: no bounce is in the code.\n"), "{physics}");
}

// C5: the names of the Runner sessions that did the extracting are dropped, from every carried card and from what
// the original's top card hands to the port's.
#[test]
fn no_carried_card_holds_the_name_of_a_session_that_did_the_extracting() {
    let t = two("sessions");
    let top = fs::read_to_string(t.original.join("engine.md")).unwrap().replace("A physics engine for small games.", "A physics engine for small games. Extracted from the code by mapper-7.");
    put(&t.original.join("engine.md"), &top);
    let c = brought(&t);
    let names = ["mapper-7", "behaviour-reader-3", "claim-checker-12", "story-finder-4"];
    let all: Vec<&(String, String)> = c.cards.iter().chain(std::iter::once(&c.top)).collect();
    for (place, text) in &all {
        for name in names {
            assert!(!text.contains(name), "{place} holds {name}: {text}");
        }
    }
    // The words around a name are kept, with the Runner said in its place.
    let physics = card(&c, "/physics.md");
    assert!(physics.contains("Extracted from the code by a Runner, and not yet reviewed by anyone."), "{physics}");
    assert!(physics.contains("were then read from its code by a Runner. Each behaviour"), "{physics}");
    assert!(physics.contains("Checked against the code by a Runner, a second Runner, which was given the claims"), "{physics}");
    assert!(card(&c, "/stories/moving.md").contains("A body is moved and drawn. Extracted from the code by a Runner, which saw it in `src/world.rs`, and reviewed by nobody."), "{}", card(&c, "/stories/moving.md"));
    assert!(c.top.1.contains("The original's goal (Engine): A physics engine for small games. Extracted from the code by a Runner.\n"), "{}", c.top.1);
}

// A behaviour the port's top card already held is the port's own, and is not read as from the original. The marked
// set and the top card still hold together by the Gate's own check of the map.
#[test]
fn the_ports_own_behaviour_stays_its_own_and_the_marked_set_holds_together() {
    let t = two("own");
    let own = fs::read_to_string(t.port.join("project.md")).unwrap().replace("None decided yet.", "- Runs on the new language's own threads.");
    put(&t.port.join("project.md"), &own);
    let c = brought(&t);
    assert!(c.top.1.contains("# Behaviours\n\n- Runs on the new language's own threads.\n- Steps the world 60 times a second. Shown in the original by `src/world.rs` line 4: `pub fn step(&mut self) {` From the original, not yet shown here.\n"), "{}", c.top.1);
    let copy = t.root.join("copy");
    put(&copy.join("project.md"), &c.top.1);
    for (p, text) in &c.cards {
        put(&copy.join(p.trim_start_matches('/')), text);
    }
    let found = cope_gate::ontology::check(&copy);
    assert!(found.problems.is_empty(), "{:?}", found.problems);
}
