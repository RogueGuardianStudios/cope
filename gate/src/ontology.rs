//! A project's map read as an ontology: its parts, how they are connected, and the stories that walk them.
//!
//! This is the check that says whether a map holds together, for any project. It reads the cards and nothing
//! else, and it decides nothing about what a project should be made of: that is the user's. It says two kinds of
//! thing and keeps them apart. A problem is something the cards say that cannot be so, such as a story that takes
//! a step no connection allows; a change that would leave one is not made. What is open is something nobody has
//! decided yet, such as a part with no behaviours; it stops nothing, and it is what the Orc takes to the user next.
//!
//! The form it reads is the one the page draws:
//!
//!   - a part is a card of type Node, and says which part it is part of. One card is part of nothing: the project;
//!   - a part's card holds the connections between its own parts, as a table under "Connections" with the
//!     columns Id, From, To and Carries. An end that is not one of its parts is something outside it;
//!   - a story is a card of type Story that says which part it walks, with its steps as a table under "Steps"
//!     with the columns Who and Does;
//!   - a journey is a card of type Journey, with its steps as a table under "Steps" that has the column Opens into:
//!     the stories a step opens into, each as a link to its card.

use crate::cards;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// One card, as far as the ontology goes.
pub struct Card {
    pub path: String,
    /// Its OKF type: Node, Story, and so on.
    pub kind: String,
    pub title: String,
    pub part_of: Option<String>,
    pub owned_by: Option<String>,
    /// How the card came to be, where it was not decided in conversation: `extracted` from the code and not
    /// yet reviewed, or `reviewed` once the user has gone over it.
    pub found: Option<String>,
    pub body: String,
}

pub struct Connection {
    pub id: String,
    pub from: String,
    pub to: String,
    pub carries: String,
}

pub struct Step {
    pub who: String,
    pub does: String,
}

/// What reading a map found.
#[derive(Default)]
pub struct Found {
    /// What cannot be so. A change that would leave one of these is not made.
    pub problems: Vec<String>,
    /// What nobody has decided yet. It stops nothing.
    pub open: Vec<String>,
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Every card of a bundle.
pub fn read(bundle: &Path) -> Vec<Card> {
    let mut found = Vec::new();
    cards::walk(bundle, bundle, &mut found);
    found
        .into_iter()
        .map(|(path, text)| {
            let (f, body) = cards::front(&text);
            let get = |k: &str| f.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(String::from);
            Card { path, kind: get("type").unwrap_or_default(), title: get("title").unwrap_or_default(), part_of: get("part_of").map(|p| cards::name(&p)), owned_by: get("owned_by").map(|p| cards::name(&p)), found: get("found"), body }
        })
        .collect()
}

/// The lines of one section of a card's body, or nothing where it has no such section.
fn section<'a>(body: &'a str, name: &str) -> Option<Vec<&'a str>> {
    let lines: Vec<&str> = body.lines().collect();
    let start = lines.iter().position(|l| l.trim() == format!("# {name}"))?;
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    Some(lines[start + 1..end].to_vec())
}

/// The rows of the table in a section, cell by cell. The first row is its heading.
pub(crate) fn table(body: &str, name: &str) -> Vec<Vec<String>> {
    section(body, name)
        .unwrap_or_default()
        .iter()
        .map(|l| l.trim())
        .filter(|l| l.starts_with('|'))
        .map(|l| {
            let inner = l.strip_prefix('|').unwrap_or(l);
            let inner = inner.strip_suffix('|').unwrap_or(inner);
            inner.split('|').map(|c| c.trim().to_string()).collect::<Vec<_>>()
        })
        // The line of dashes under a heading is not a row.
        .filter(|cells| !cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':')))
        .collect()
}

fn column(head: &[String], name: &str) -> Option<usize> {
    head.iter().position(|c| c.eq_ignore_ascii_case(name))
}

fn cell(row: &[String], at: Option<usize>) -> String {
    at.and_then(|i| row.get(i)).cloned().unwrap_or_default()
}

/// The connections a card holds, between its own parts and to what is outside it.
pub fn connections(body: &str) -> Vec<Connection> {
    let rows = table(body, "Connections");
    let Some(head) = rows.first() else { return Vec::new() };
    let (Some(from), Some(to)) = (column(head, "from"), column(head, "to")) else { return Vec::new() };
    let (id, carries) = (column(head, "id"), column(head, "carries"));
    rows[1..].iter().map(|r| Connection { id: cell(r, id), from: cell(r, Some(from)), to: cell(r, Some(to)), carries: cell(r, carries) }).collect()
}

/// The steps of a story.
pub fn steps(body: &str) -> Vec<Step> {
    let rows = table(body, "Steps");
    let Some(head) = rows.first() else { return Vec::new() };
    let (Some(who), Some(does)) = (column(head, "who"), column(head, "does")) else { return Vec::new() };
    rows[1..].iter().map(|r| Step { who: cell(r, Some(who)), does: cell(r, Some(does)) }).collect()
}

/// The steps of a journey: each by its number in the table, with the cards of the stories it opens into, as the
/// links in its cell under Opens into give them.
pub fn journey_steps(body: &str) -> Vec<(String, Vec<String>)> {
    let rows = table(body, "Steps");
    let Some(head) = rows.first() else { return Vec::new() };
    let Some(opens) = column(head, "opens into") else { return Vec::new() };
    let number = column(head, "#");
    rows[1..]
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut places = Vec::new();
            let held = cell(r, Some(opens));
            let mut rest = held.as_str();
            while let Some(at) = rest.find("](") {
                let Some(end) = rest[at + 2..].find(')') else { break };
                places.push(cards::name(&rest[at + 2..at + 2 + end]));
                rest = &rest[at + 2 + end + 1..];
            }
            (Some(cell(r, number)).filter(|n| !n.is_empty()).unwrap_or_else(|| (i + 1).to_string()), places)
        })
        .collect()
}

fn bullets(body: &str, name: &str) -> Vec<String> {
    section(body, name).unwrap_or_default().iter().filter_map(|l| l.trim().strip_prefix("- ")).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

fn joins(conns: &[Connection], a: &str, b: &str) -> bool {
    conns.iter().any(|c| (same(&c.from, a) && same(&c.to, b)) || (same(&c.from, b) && same(&c.to, a)))
}

// carries out: librarian:names-the-part-between
/// What is connected to both of two things that no connection joins. A story's hand-off between the two may have
/// gone through one of these, as a step of its own.
fn between(conns: &[Connection], a: &str, b: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for end in conns.iter().flat_map(|c| [&c.from, &c.to]) {
        if !same(end, a) && !same(end, b) && joins(conns, end, a) && joins(conns, end, b) && !out.iter().any(|o| same(o, end)) {
            out.push(end.trim().to_string());
        }
    }
    out
}

// carries out: librarian:map-holds-together, librarian:says-what-is-open
/// Read the cards of a bundle as an ontology, and say what cannot be so and what is still open.
pub fn check(bundle: &Path) -> Found {
    let cards = read(bundle);
    let mut found = found_in(&cards);
    found.problems.extend(ties_to_no_part(bundle, &cards));
    found
}

/// A tie card whose part is not there: the card, the part it names and every file it ties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeadTie {
    pub card: String,
    pub part: String,
    pub files: Vec<String>,
}

/// Each tie card of a bundle whose part is not at the place it names. A tie is a card of type Binding, and names
/// its part's card under `node`.
pub fn dead_ties(bundle: &Path) -> Vec<DeadTie> {
    let cards = read(bundle);
    dead_ties_in(bundle, &cards)
}

fn dead_ties_in(bundle: &Path, cards: &[Card]) -> Vec<DeadTie> {
    let mut texts = Vec::new();
    cards::walk(bundle, bundle, &mut texts);
    let mut dead = Vec::new();
    for (path, text) in texts {
        let (f, _) = cards::front(&text);
        if f.get("type").and_then(|v| v.as_str()) != Some("Binding") {
            continue;
        }
        let Some(part) = f.get("node").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(cards::name) else { continue };
        if !cards.iter().any(|c| c.kind == "Node" && c.path == part) {
            let files = f.get("files").and_then(|v| v.as_str()).unwrap_or("").trim_matches(|c| c == '[' || c == ']').split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            dead.push(DeadTie { card: path, part, files });
        }
    }
    dead
}

fn ties_to_no_part(bundle: &Path, cards: &[Card]) -> Vec<String> {
    dead_ties_in(bundle, cards)
        .into_iter()
        .map(|d| {
            let files = if d.files.is_empty() { "It ties no file.".to_string() } else { format!("The files it ties: {}.", d.files.join(", ")) };
            format!("The card at {} ties files to {}, and there is no such part. {files}", d.card, d.part)
        })
        .collect()
}

fn found_in(cards: &[Card]) -> Found {
    let mut found = Found::default();
    let nodes: Vec<&Card> = cards.iter().filter(|c| c.kind == "Node").collect();
    let by_path: BTreeMap<&str, &Card> = nodes.iter().map(|c| (c.path.as_str(), *c)).collect();
    let name = |c: &Card| if c.title.is_empty() { c.path.clone() } else { c.title.clone() };

    // One card is the whole project, and every other part says what it is part of.
    let roots: Vec<&Card> = nodes.iter().copied().filter(|c| c.part_of.is_none()).collect();
    if nodes.is_empty() {
        found.problems.push("The map has no card for the project.".into());
    } else if roots.is_empty() {
        found.problems.push("No card is the whole project: every part says it is part of another.".into());
    } else if roots.len() > 1 {
        found.problems.push(format!("More than one card is part of nothing: {}. One card is the whole project, and every other part says what it is part of.", roots.iter().map(|c| name(c)).collect::<Vec<_>>().join(", ")));
    }

    let mut kids: BTreeMap<&str, Vec<&Card>> = BTreeMap::new();
    for n in &nodes {
        if n.title.is_empty() {
            found.problems.push(format!("The card at {} has no title. Connections and stories name a part by its title.", n.path));
        }
        if section(&n.body, "Purpose").unwrap_or_default().iter().all(|l| l.trim().is_empty()) {
            found.problems.push(format!("{} does not say what it is for.", name(n)));
        }
        if let Some(parent) = n.part_of.as_deref() {
            match by_path.get(parent) {
                Some(_) => kids.entry(parent).or_default().push(n),
                None => found.problems.push(format!("{} says it is part of {parent}, and there is no such part.", name(n))),
            }
            // A part that is, some levels up, part of itself.
            let (mut at, mut seen) = (Some(parent), 0);
            while let Some(p) = at {
                if p == n.path || seen > nodes.len() {
                    found.problems.push(format!("{} is, some levels up, part of itself.", name(n)));
                    break;
                }
                seen += 1;
                at = by_path.get(p).and_then(|c| c.part_of.as_deref());
            }
        }
    }

    let stories: Vec<&Card> = cards.iter().filter(|c| c.kind == "Story").collect();
    // Where in what is open the line about journeys goes, if no journey is written: straight after the project's
    // own line about its behaviours, and first where the project's card gave no such line.
    let mut after_the_projects_behaviours = 0;
    for n in &nodes {
        let mine: Vec<&Card> = kids.get(n.path.as_str()).cloned().unwrap_or_default();
        let is_part = |w: &str| mine.iter().any(|k| same(&k.title, w));
        let mut titles = HashSet::new();
        for k in &mine {
            if !k.title.is_empty() && !titles.insert(k.title.trim().to_lowercase()) {
                found.problems.push(format!("{} has two parts called {}. A part is named by its title, so each needs its own.", name(n), k.title));
            }
        }

        // Its connections: each is named, has two ends, says what it carries, and touches one of its parts.
        let conns = connections(&n.body);
        if conns.is_empty() && table(&n.body, "Connections").len() > 1 {
            found.problems.push(format!("The connections of {} cannot be read: the table needs the columns Id, From, To and Carries.", name(n)));
        }
        let mut ids = HashSet::new();
        for c in &conns {
            let called = if c.id.is_empty() { format!("A connection of {}", name(n)) } else { format!("{} of {}", c.id, name(n)) };
            if c.id.is_empty() {
                found.problems.push(format!("{} has a connection with no name.", name(n)));
            } else if !ids.insert(c.id.trim().to_lowercase()) {
                found.problems.push(format!("{} has two connections called {}.", name(n), c.id));
            }
            if c.from.is_empty() || c.to.is_empty() {
                found.problems.push(format!("{called} does not say both of its ends."));
            } else if same(&c.from, &c.to) {
                found.problems.push(format!("{called} joins {} to itself.", c.from));
            } else if !is_part(&c.from) && !is_part(&c.to) {
                found.problems.push(format!("{called} joins {} and {}, and neither is a part of {}. A connection is kept on the card of the part both its ends are in.", c.from, c.to, name(n)));
            }
            if c.carries.is_empty() {
                found.problems.push(format!("{called} does not say what it carries."));
            }
        }

        // Its stories: every step is taken by something there, and every hand-off follows a connection.
        let walks: Vec<&Card> = stories.iter().copied().filter(|s| s.owned_by.as_deref() == Some(n.path.as_str())).collect();
        let known = |w: &str| is_part(w) || conns.iter().any(|c| same(&c.from, w) || same(&c.to, w));
        let mut walked = HashSet::new();
        for s in &walks {
            let taken = steps(&s.body);
            if taken.is_empty() {
                found.problems.push(format!("The story {} has no steps that can be read: it needs a table under Steps with the columns Who and Does.", name(s)));
            }
            for (i, st) in taken.iter().enumerate() {
                let at = format!("The story {}, step {}", name(s), i + 1);
                if st.who.is_empty() {
                    found.problems.push(format!("{at}: nobody is named as taking it."));
                } else if !known(&st.who) {
                    found.problems.push(format!("{at}: {} is not a part of {}, nor anything its connections reach.", st.who, name(n)));
                } else {
                    walked.insert(st.who.trim().to_lowercase());
                }
                if st.does.is_empty() {
                    found.problems.push(format!("{at}: it does not say what is done."));
                }
                if i > 0 {
                    let before = &taken[i - 1].who;
                    if !same(before, &st.who) && known(before) && known(&st.who) && !joins(&conns, before, &st.who) {
                        let or_else = "a connection is missing, or the story takes a step the map does not allow.";
                        let what_then = match between(&conns, before, &st.who).as_slice() {
                            [] => format!("Either {or_else}"),
                            [one] => format!("Both are connected to {one}. Where the hand-off goes through {one}, {one} takes a step of its own between them. Otherwise {or_else}"),
                            many => format!("Both are connected to each of {}. Where the hand-off goes through one of those, it takes a step of its own between them. Otherwise {or_else}", many.join(", ")),
                        };
                        found.problems.push(format!("{at}: nothing connects {before} and {} in {}. {what_then}", st.who, name(n)));
                    }
                }
            }
        }

        // What nobody has decided yet.
        if section(&n.body, "Purpose").unwrap_or_default().iter().any(|l| l.trim().starts_with("Not yet said.")) {
            found.open.push(format!("Nobody has said yet what {} is for.", name(n)));
        }
        if n.found.as_deref() == Some("extracted") {
            found.open.push(format!("{} was extracted from the code, and nobody has reviewed it yet.", name(n)));
        }
        if bullets(&n.body, "Behaviours").is_empty() {
            found.open.push(format!("{} has no behaviours yet.", name(n)));
            if roots.first().is_some_and(|top| std::ptr::eq(*top, *n)) {
                after_the_projects_behaviours = found.open.len();
            }
        }
        // Stories the user asked for, in rough words, that are not yet written as steps through the parts.
        let wanted = bullets(&n.body, "Stories wanted").len();
        if wanted > walks.len() {
            let left = wanted - walks.len();
            found.open.push(format!("{left} of the {wanted} stories wanted for {} {} not yet written as steps.", name(n), if left == 1 { "is" } else { "are" }));
        }
        if mine.is_empty() {
            if n.part_of.is_none() {
                found.open.push(format!("Nothing is decided yet about what {} is made of.", name(n)));
            }
            continue;
        }
        if mine.len() == 1 {
            found.open.push(format!("{} has one part, {}. One part is not yet a level: is there more, or is that the whole of it?", name(n), name(mine[0])));
        }
        for k in &mine {
            if !conns.iter().any(|c| same(&c.from, &k.title) || same(&c.to, &k.title)) {
                found.open.push(format!("{} is connected to nothing in {}.", name(k), name(n)));
            }
        }
        if walks.is_empty() {
            if wanted == 0 {
                found.open.push(format!("No story walks {} yet.", name(n)));
            }
        } else {
            for k in &mine {
                if !walked.contains(&k.title.trim().to_lowercase()) {
                    found.open.push(format!("No story of {} passes through {}.", name(n), name(k)));
                }
            }
        }
    }
    for s in &stories {
        match s.owned_by.as_deref() {
            None => found.problems.push(format!("The story {} does not say which part it walks.", name(s))),
            Some(p) if !by_path.contains_key(p) => found.problems.push(format!("The story {} says it walks {p}, and there is no such part.", name(s))),
            _ => {}
        }
    }
    // A map with parts and no journey says so. The order is the walk's: the goal, who and what matters as the
    // project's own behaviours, then the journeys, then the stories with their parts.
    if !nodes.is_empty() && !cards.iter().any(|c| c.kind == "Journey") {
        found.open.insert(after_the_projects_behaviours, "No journey is written yet.".to_string());
    }
    // The journeys: a step opens into stories that are on the map. Journeys are written before their stories, so a
    // step that opens into none is open, and is no problem.
    for j in cards.iter().filter(|c| c.kind == "Journey") {
        for (number, places) in journey_steps(&j.body) {
            let at = format!("The journey {}, step {number}", name(j));
            if places.is_empty() {
                found.open.push(format!("{at} opens into no story yet."));
            }
            for place in places {
                if !stories.iter().any(|s| s.path == place) {
                    found.problems.push(format!("{at}: it opens into {place}, and no story is at that place on the map."));
                }
            }
        }
    }
    found
}

/// What the map holds, level by level, with what is wrong and what is open. This is what the Orc is told.
pub fn standing(bundle: &Path) -> Value {
    let cards = read(bundle);
    let mut found = found_in(&cards);
    found.problems.extend(ties_to_no_part(bundle, &cards));
    let nodes: Vec<&Card> = cards.iter().filter(|c| c.kind == "Node").collect();
    let levels: Vec<Value> = nodes
        .iter()
        .map(|n| {
            json!({
                "card": n.path, "title": n.title, "part_of": n.part_of,
                "parts": nodes.iter().filter(|k| k.part_of.as_deref() == Some(n.path.as_str())).map(|k| json!({ "title": k.title, "card": k.path })).collect::<Vec<_>>(),
                "connections": connections(&n.body).iter().map(|c| format!("{}: {} to {}, carrying {}", c.id, c.from, c.to, c.carries)).collect::<Vec<_>>(),
                "behaviours": bullets(&n.body, "Behaviours").len(),
                "stories": cards.iter().filter(|s| s.kind == "Story" && s.owned_by.as_deref() == Some(n.path.as_str())).map(|s| json!({ "title": s.title, "card": s.path })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "holds_together": found.problems.is_empty(),
        "problems": found.problems,
        "still_open": found.open,
        "levels": levels,
        "journeys": cards.iter().filter(|c| c.kind == "Journey").count(),
        "note": "A problem is something the cards say that cannot be so. What is still open is what nobody has decided yet: take it to the user, one thing at a time. You may suggest; only what the user agrees is written.",
    })
}

/// What a person running the check from the command line is told.
pub fn said(found: &Found) -> String {
    let mut out = Vec::new();
    if found.problems.is_empty() {
        out.push("The map holds together.".to_string());
    } else {
        out.push(format!("PROBLEMS ({}):", found.problems.len()));
        out.extend(found.problems.iter().map(|p| format!("- {p}")));
    }
    if !found.open.is_empty() {
        out.push(format!("Still open ({}):", found.open.len()));
        out.extend(found.open.iter().map(|p| format!("- {p}")));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(path: &str, title: &str, part_of: Option<&str>, body: &str) -> Card {
        Card { path: path.into(), kind: "Node".into(), title: title.into(), part_of: part_of.map(String::from), owned_by: None, found: None, body: body.into() }
    }
    fn story(title: &str, owner: &str, rows: &[(&str, &str)]) -> Card {
        let steps = rows.iter().enumerate().map(|(i, (w, d))| format!("| {} | {w} | {d} |", i + 1)).collect::<Vec<_>>().join("\n");
        Card { path: format!("/stories/{}.md", title.to_lowercase().replace(' ', "-")), kind: "Story".into(), title: title.into(), part_of: None, owned_by: Some(owner.into()), found: None, body: format!("\n# Purpose\n\nWalk it.\n\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n{steps}\n") }
    }
    const CONNS: &str = "\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |\n";
    fn journey(title: &str, body: &str) -> Card {
        Card { path: format!("/journeys/{}.md", title.to_lowercase().replace(' ', "-")), kind: "Journey".into(), title: title.into(), part_of: None, owned_by: None, found: None, body: body.into() }
    }
    fn game() -> Vec<Card> {
        vec![
            node("/project.md", "Game", None, &format!("\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n{CONNS}")),
            node("/input.md", "Input", Some("/project.md"), "\n# Purpose\n\nTurns key presses into requests.\n\n# Behaviours\n\n- Reads a key within one frame.\n"),
            node("/inventory.md", "Inventory", Some("/project.md"), "\n# Purpose\n\nHolds what the player carries.\n\n# Behaviours\n\n- Holds at most 20 items.\n"),
            story("Picking up an item", "/project.md", &[("Player", "Presses the pick-up key"), ("Input", "Turns it into a request"), ("Inventory", "Adds the item")]),
        ]
    }

    // shows: librarian:map-holds-together
    #[test]
    fn a_map_whose_parts_connections_and_stories_agree_holds_together_with_nothing_open() {
        // With a journey whose step opens into its story: a map with no journey says so, and that is open.
        let mut cards = game();
        cards.push(journey("Playing a round", "\n# Purpose\n\nWhat the player does in one round.\n\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n| 1 | Presses the pick-up key | The item in her bag | [Picking up an item](/stories/picking-up-an-item.md) |\n"));
        let found = found_in(&cards);
        assert!(found.problems.is_empty(), "{:?}", found.problems);
        assert!(found.open.is_empty(), "{:?}", found.open);
    }

    // shows: librarian:says-what-is-open
    #[test]
    fn a_map_with_no_journey_says_so_after_the_top_cards_own_behaviours_line_until_a_journey_is_written() {
        let just_set_up = || node("/project.md", "Game", None, "\n# Purpose\n\nA small game.\n\n# Behaviours\n\n");
        // (1) A project just set up: the line stands straight after the top card's own line about its behaviours.
        assert_eq!(found_in(&[just_set_up()]).open, ["Game has no behaviours yet.", "No journey is written yet.", "Nothing is decided yet about what Game is made of."]);
        // (2) The top card has a behaviour, so it gives no such line: the line stands first.
        let found = found_in(&[node("/project.md", "Game", None, "\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n")]);
        assert_eq!(found.open, ["No journey is written yet.", "Nothing is decided yet about what Game is made of."]);
        // (3) A part gone through before the top card: its line stays before the top card's, and so before this one.
        let found = found_in(&[node("/input.md", "Input", Some("/project.md"), "\n# Purpose\n\nTurns key presses into requests.\n"), node("/project.md", "Game", None, "\n# Purpose\n\nA small game.\n")]);
        assert_eq!(found.open, [
            "Input has no behaviours yet.",
            "Game has no behaviours yet.",
            "No journey is written yet.",
            "Game has one part, Input. One part is not yet a level: is there more, or is that the whole of it?",
            "Input is connected to nothing in Game.",
            "No story walks Game yet.",
        ]);
        // (4) Once a journey is written the line is gone.
        let found = found_in(&[just_set_up(), journey("Playing a round", "\n# Purpose\n\nWhat the player does in one round.\n")]);
        assert_eq!(found.open, ["Game has no behaviours yet.", "Nothing is decided yet about what Game is made of."]);
        // (5) No cards at all: nothing is open.
        assert!(found_in(&[]).open.is_empty());
    }

    // shows: librarian:map-holds-together, librarian:names-the-part-between
    #[test]
    fn a_story_that_takes_a_step_no_connection_allows_is_a_problem() {
        let mut cards = game();
        cards[3] = story("Picking up an item", "/project.md", &[("Player", "Presses the pick-up key"), ("Inventory", "Adds the item")]);
        let found = found_in(&cards);
        assert_eq!(found.problems.len(), 1, "{:?}", found.problems);
        assert!(found.problems[0].contains("nothing connects Player and Inventory"), "{}", found.problems[0]);
        // Both are connected to Input, and the Gate says so: the hand-off may have gone through it.
        assert!(found.problems[0].contains("Both are connected to Input. Where the hand-off goes through Input, Input takes a step of its own between them."), "{}", found.problems[0]);
        // Where nothing is connected to both, it says only that the map does not allow it.
        assert!(between(&connections(&cards[0].body), "Player", "Nobody").is_empty());
    }

    // shows: librarian:map-holds-together
    #[test]
    fn what_the_cards_say_that_cannot_be_so_is_each_a_problem() {
        // A step taken by something that is not there.
        let mut cards = game();
        cards[3] = story("Saving", "/project.md", &[("Input", "Asks to save"), ("Disk", "Writes the file")]);
        assert!(found_in(&cards).problems.iter().any(|p| p.contains("Disk is not a part of Game")));
        // A connection between two things that are not its parts, one with no name, and one that carries nothing.
        let mut cards = game();
        cards[0].body = cards[0].body.replace("| C2 | Input | Inventory | A request to pick up or drop |", "| C2 | Shop | Bank | Coins |\n|  | Input | Inventory | A request |\n| C4 | Input | Inventory |  |");
        let problems = found_in(&cards).problems;
        assert!(problems.iter().any(|p| p.contains("C2 of Game joins Shop and Bank, and neither is a part of Game")), "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("has a connection with no name")), "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("C4 of Game does not say what it carries")), "{problems:?}");
        // A part of a part that is not there, two parts of one name, a part with no purpose, and two projects.
        let mut cards = game();
        cards.push(node("/audio.md", "Audio", Some("/sound.md"), "\n# Purpose\n\nPlays sounds.\n"));
        cards.push(node("/input2.md", "input", Some("/project.md"), "\n# Purpose\n\n\n"));
        cards.push(node("/other.md", "Other", None, "\n# Purpose\n\nAnother project.\n"));
        let problems = found_in(&cards).problems;
        for want in ["Audio says it is part of /sound.md, and there is no such part", "Game has two parts called input", "input does not say what it is for", "More than one card is part of nothing: Game, Other"] {
            assert!(problems.iter().any(|p| p.contains(want)), "wanted {want:?} in {problems:?}");
        }
        // A story that walks nothing that is there.
        let mut cards = game();
        cards[3].owned_by = Some("/nowhere.md".into());
        assert!(found_in(&cards).problems.iter().any(|p| p.contains("says it walks /nowhere.md, and there is no such part")));
    }

    // shows: librarian:says-what-is-open
    #[test]
    fn what_nobody_has_decided_yet_is_open_and_is_no_problem() {
        // A project just set up: one card, with its purpose and nothing else.
        let found = found_in(&[node("/project.md", "Game", None, "\n# Purpose\n\nA small game.\n\n# Behaviours\n\n")]);
        assert!(found.problems.is_empty(), "{:?}", found.problems);
        assert_eq!(found.open, ["Game has no behaviours yet.", "No journey is written yet.", "Nothing is decided yet about what Game is made of."]);

        // Part way: two parts, one connected, no story yet. Each change on the way can be made.
        let mut cards = game();
        cards.truncate(3);
        cards[0].body = cards[0].body.replace("| C2 | Input | Inventory | A request to pick up or drop |\n", "");
        cards[2].body = "\n# Purpose\n\nHolds what the player carries.\n".into();
        let found = found_in(&cards);
        assert!(found.problems.is_empty(), "{:?}", found.problems);
        assert_eq!(found.open, ["No journey is written yet.", "Inventory is connected to nothing in Game.", "No story walks Game yet.", "Inventory has no behaviours yet."]);

        // A story that leaves a part out.
        let mut cards = game();
        cards[3] = story("Pressing a key", "/project.md", &[("Player", "Presses a key"), ("Input", "Reads it")]);
        assert_eq!(found_in(&cards).open, ["No journey is written yet.", "No story of Game passes through Inventory."]);
    }

    // shows: librarian:says-what-is-open
    #[test]
    fn stories_wanted_in_rough_words_are_open_until_each_is_written_as_steps() {
        // Stories come before the parts: a project with its goal and two stories wanted, and nothing else.
        let wanted = "\n# Purpose\n\nA small game.\n\n# Behaviours\n\n- Runs at 60 frames a second.\n\n# Stories wanted\n\n- The player picks up an item.\n- The player tries to pick up an item with a full bag.\n";
        let found = found_in(&[node("/project.md", "Game", None, wanted)]);
        assert!(found.problems.is_empty(), "{:?}", found.problems);
        assert_eq!(found.open, ["No journey is written yet.", "2 of the 2 stories wanted for Game are not yet written as steps.", "Nothing is decided yet about what Game is made of."]);
        // With the parts in and one of the two walked, one is still owed, and nothing says no story walks it.
        let mut cards = game();
        cards[0].body.push_str("\n# Stories wanted\n\n- The player picks up an item.\n- The player tries to pick up an item with a full bag.\n");
        assert_eq!(found_in(&cards).open, ["No journey is written yet.", "1 of the 2 stories wanted for Game is not yet written as steps."]);
    }
}
