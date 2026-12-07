//! What a brought-in map carries: spec 07, "The first pass of fixes from the walk", C3. The module is called as
//! code outside it does, on a made-up original holding one of every kind of card and a port just set up. It reads
//! and decides and writes nothing.

mod common;
use common::book::put;
use common::machine::listing;
use cope_gate::bringin::{carry, Carried, Turned};
use std::fs;
use std::path::PathBuf;

fn text(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: \"{title}\"\ndescription: \"{title}.\"\nstate: sketched\n{more}status: draft\n---\n\n{body}")
}

const PHYSICS_PURPOSE: &str = "Moves bodies. It follows [the stepping spec](/specs/stepping.md) and hands its results to [Render](/render.md).";
const MOVING_PURPOSE: &str = "Walk a move, as [the chart](/charts/engine.md) settled it.";
const CONNECTIONS: &str = "# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Game | Physics | Bodies to move |\n| C2 | Physics | Render | Where each body is |\n";

struct Two {
    root: PathBuf,
    original: PathBuf,
    port: PathBuf,
}

impl Drop for Two {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A made-up original, a physics engine whose map holds one of every kind of card, with its record and settings
/// beside the map; and a port just set up, whose map holds its own top card and nothing else. The original's top
/// card is at another place from the port's, so the parts are seen to come under the port's.
fn two(name: &str) -> Two {
    let root = std::env::temp_dir().join(format!("cope-test-bringin-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let original = root.join("original").join("map");
    let o = |at: &str, t: String| put(&original.join(at), &t);
    o("engine.md", text("Node", "Engine", "kind: project\n", &format!("# Purpose\n\nA physics engine for small games.\n\n# Behaviours\n\n- Steps the world 60 times a second.\n\n{CONNECTIONS}")));
    o("physics.md", text("Node", "Physics", "part_of: /engine.md\n", &format!("# Purpose\n\n{PHYSICS_PURPOSE}\n\n# Behaviours\n\n- Moves a body within one step.\n")));
    o("render.md", text("Node", "Render", "part_of: /engine.md\n", "# Purpose\n\nDraws the bodies.\n\n# Behaviours\n\n- Draws every body each frame.\n"));
    o("stories/moving.md", text("Story", "Moving a body", "owned_by: /engine.md\n", &format!("# Purpose\n\n{MOVING_PURPOSE}\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n| 1 | Game | Asks for a body to move |\n| 2 | Physics | Moves it |\n| 3 | Render | Draws it where it is |\n")));
    o("journeys/playing.md", text("Journey", "Playing a level", "owned_by: /engine.md\n", "# Purpose\n\nWhat a player does in one level.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Pushes a crate | The crate move | [Moving a body](/stories/moving.md) |\n"));
    o("specs/stepping.md", text("Spec", "Stepping the world", "", "# Problem\n\nThe world is stepped.\n"));
    o("charts/engine.md", text("Chart", "Charting the engine", "", "# Destination\n\nAn engine.\n"));
    o("taxonomy.md", text("Taxonomy", "Kinds", "", "# Kinds\n\n| Kind | Path |\n|---|---|\n| Source | `src/*.rs` |\n"));
    o("facts/code-graph.md", text("Note", "The code graph", "", "# Purpose\n\nWhat uses what.\n"));
    o("facts/files.md", text("Note", "The files", "", "# Purpose\n\nThe project's files.\n"));
    o("bindings/physics.md", text("Binding", "Physics files", "node: /physics.md\nfiles: [src/physics.rs]\n", "# Files\n\n- src/physics.rs\n"));
    o("research/stepping.md", text("Research record", "How others step a world", "outside_text: true\n", "# Question\n\nHow is a world stepped?\n"));
    o("vocabulary.md", text("Vocabulary", "Words", "", "# Words\n\n- Body: a thing that moves.\n"));
    o("index.md", "# Index\n\n- [Engine](/engine.md)\n".to_string());
    put(&root.join("original").join(".cope").join("settings.json"), "{\"cards\": \"map\"}");
    put(&root.join("original").join(".cope").join("ledger.jsonl"), "{\"n\": 1}\n");
    let port = root.join("port").join("map");
    put(&port.join("project.md"), &text("Node", "Engine port", "kind: project\n", "# Purpose\n\nThe engine, written again in a new language.\n\n# Behaviours\n\nNone decided yet.\n"));
    Two { original, port, root }
}

fn carried(t: &Two) -> Carried {
    carry(&t.original, &t.port).expect("a sound original can be carried")
}

fn card<'a>(c: &'a Carried, place: &str) -> &'a str {
    &c.cards.iter().find(|(p, _)| p == place).unwrap_or_else(|| panic!("{place} is not carried")).1
}

// C3: the parts with their purposes, the connections, the behaviours, the stories and the project's journeys are
// carried; the code graph and the other facts cards, the taxonomy, specs, charts, the record, the settings and any
// other card are not.
#[test]
fn the_carried_set_is_the_parts_stories_and_journeys_and_nothing_else() {
    let t = two("set");
    let before = listing(&t.root);
    let c = carried(&t);
    // It reads and decides and writes nothing, in the original or in the port.
    assert_eq!(listing(&t.root), before);
    let mut places: Vec<&str> = c.cards.iter().map(|(p, _)| p.as_str()).collect();
    places.sort();
    assert_eq!(places, ["/journeys/playing.md", "/physics.md", "/render.md", "/stories/moving.md"]);
    // A part comes with its purpose and its behaviours.
    assert!(card(&c, "/render.md").contains("# Purpose\n\nDraws the bodies.\n"), "{}", card(&c, "/render.md"));
    assert!(card(&c, "/render.md").contains("- Draws every body each frame.\n"));
    assert!(card(&c, "/physics.md").contains("- Moves a body within one step.\n"));
    // The story and the journey come whole in their steps.
    assert!(card(&c, "/stories/moving.md").contains("| 3 | Render | Draws it where it is |"));
    assert!(card(&c, "/journeys/playing.md").contains("| 1 | Pushes a crate | The crate move | [Moving a body](/stories/moving.md) |"));
    // The connections, kept on the original's top card, come onto the port's.
    assert!(c.top.1.contains(CONNECTIONS), "{}", c.top.1);
    // Nothing of the original's record or settings is in any carried card.
    assert!(c.cards.iter().all(|(_, t)| !t.contains("\"cards\": \"map\"") && !t.contains("\"n\": 1")));
}

// C3: the port keeps its own top card with its own name and goal; the original's goal stands on it as one line
// beside the port's, and the original's parts sit under it.
#[test]
fn the_port_keeps_its_own_top_card_with_the_originals_goal_beside_its_own_and_the_parts_under_it() {
    let t = two("top");
    let c = carried(&t);
    assert_eq!(c.original, "Engine");
    let (place, top) = &c.top;
    assert_eq!(place, "/project.md");
    assert!(top.starts_with("---\ntype: Node\ntitle: \"Engine port\"\ndescription: \"Engine port.\"\n"), "{top}");
    assert!(top.contains("# Purpose\n\nThe engine, written again in a new language.\n\nThe original's goal (Engine): A physics engine for small games.\n\n# Behaviours\n"), "{top}");
    // The original's top card's behaviours stand on the port's, in place of its words that none is decided yet.
    assert!(top.contains("# Behaviours\n\n- Steps the world 60 times a second.\n"), "{top}");
    assert!(!top.contains("None decided yet."), "{top}");
    // The parts are under the port's top card, and the story and the journey walk it.
    for part in ["/physics.md", "/render.md"] {
        assert!(card(&c, part).contains("\npart_of: /project.md\n"), "{}", card(&c, part));
    }
    for walk in ["/stories/moving.md", "/journeys/playing.md"] {
        assert!(card(&c, walk).contains("\nowned_by: /project.md\n"), "{}", card(&c, walk));
    }
    let left: Vec<&(String, String)> = c.cards.iter().filter(|(_, t)| t.contains(" /engine.md") || t.contains("(/engine.md")).collect();
    assert!(left.is_empty(), "{left:?}");
    // Put on a copy of the port, the set and the top card hold together by the Gate's own check of the map.
    let copy = t.root.join("copy");
    put(&copy.join("project.md"), top);
    for (p, text) in &c.cards {
        put(&copy.join(p.trim_start_matches('/')), text);
    }
    let found = cope_gate::ontology::check(&copy);
    assert!(found.problems.is_empty(), "{:?}", found.problems);
}

// C3: where a carried card holds a link to a card that is not carried, the link is turned into the linked card's
// title, with no link; the rest of the card's words are left as they were, and links between carried cards are
// kept. The list holds every link so turned, with the card it was on.
#[test]
fn a_link_to_a_card_not_carried_becomes_its_title_and_a_link_between_carried_cards_stays() {
    let t = two("links");
    let c = carried(&t);
    // A part links to a spec and to another part; a story links to a chart.
    assert!(card(&c, "/physics.md").contains("# Purpose\n\nMoves bodies. It follows Stepping the world and hands its results to [Render](/render.md).\n\n# Behaviours\n"), "{}", card(&c, "/physics.md"));
    assert!(card(&c, "/stories/moving.md").contains("# Purpose\n\nWalk a move, as Charting the engine settled it.\n\n# Steps\n"), "{}", card(&c, "/stories/moving.md"));
    // The rest of each card is as it was in the original, but for the top card it now sits under.
    for (place, left) in [("physics.md", PHYSICS_PURPOSE), ("stories/moving.md", MOVING_PURPOSE)] {
        let was = fs::read_to_string(t.original.join(place)).unwrap().replace(left, "").replace("/engine.md", "/project.md");
        let now = card(&c, &format!("/{place}"));
        let turned_line = now.lines().find(|l| l.starts_with("Moves bodies.") || l.starts_with("Walk a move,")).unwrap();
        assert_eq!(now.replace(turned_line, ""), was);
    }
    // The journey's link to the story, both carried, stays a link.
    assert!(card(&c, "/journeys/playing.md").contains("[Moving a body](/stories/moving.md)"));
    assert_eq!(
        c.turned,
        [
            Turned { card: "/physics.md".into(), link: "/specs/stepping.md".into(), words: "Stepping the world".into() },
            Turned { card: "/stories/moving.md".into(), link: "/charts/engine.md".into(), words: "Charting the engine".into() },
        ]
    );
}

// C3, for a link written in a carried card's front matter, and for one in what the original's top card hands to the
// port's: each is turned the same way and listed with the card it is on.
#[test]
fn a_link_in_front_matter_or_on_the_originals_top_card_is_turned_the_same_way() {
    let t = two("front");
    let render = fs::read_to_string(t.original.join("render.md")).unwrap().replace("state: sketched\n", "state: sketched\nsources: [/research/stepping.md, /physics.md]\n");
    put(&t.original.join("render.md"), &render);
    let top = fs::read_to_string(t.original.join("engine.md")).unwrap().replace("A physics engine for small games.", "A physics engine for small games, as [the spec](/specs/stepping.md) says.");
    put(&t.original.join("engine.md"), &top);
    let c = carried(&t);
    assert!(card(&c, "/render.md").contains("\nsources: [\"How others step a world\", /physics.md]\n"), "{}", card(&c, "/render.md"));
    assert!(c.top.1.contains("The original's goal (Engine): A physics engine for small games, as Stepping the world says.\n"), "{}", c.top.1);
    assert_eq!(
        c.turned,
        [
            Turned { card: "/physics.md".into(), link: "/specs/stepping.md".into(), words: "Stepping the world".into() },
            Turned { card: "/render.md".into(), link: "/research/stepping.md".into(), words: "How others step a world".into() },
            Turned { card: "/stories/moving.md".into(), link: "/charts/engine.md".into(), words: "Charting the engine".into() },
            Turned { card: "/project.md".into(), link: "/specs/stepping.md".into(), words: "Stepping the world".into() },
        ]
    );
}
