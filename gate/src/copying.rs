//! The one way of copying cards into a map (spec 07, C6). A set of cards is taken, each is marked with where it
//! came from, and the set is put to the map as one tried act: made on a copy of the cards, the map's checks run on
//! that copy, and only if they are met written. If they are not, nothing is written and what failed is said.
//!
//! A card that already carries the mark, as a set worked out elsewhere may be given, is taken as it is and is not
//! marked twice. The map's own cards that the copying changes go into the same tried act with no mark (decision 63).
//!
//! It knows nothing of ports. Bringing in a map is its first use; Domain ontologies use the same step and mark.

use crate::gate::{lock, Gate, Shared};
use crate::mapchange::{change_set_held, What};
use serde_json::{json, Value};

/// Where a set of cards came from: the project, and its commit where it is a git repository. A card not yet marked
/// is marked with the day of the copy, which the step reads from the clock.
pub struct Source<'a> {
    pub project: &'a str,
    pub commit: Option<&'a str>,
}

/// Where a card came from, as it is marked on it: the project, the day, and the commit where there is one. The one
/// way the mark is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub project: String,
    pub on: String,
    pub commit: Option<String>,
}

/// The key of the mark that says which project a card came from. A card holding it is already marked.
const FROM: &str = "copied_from";

impl Mark {
    /// The mark's lines, as they stand at the end of a card's front matter.
    pub fn lines(&self) -> Vec<String> {
        let quoted = |s: &str| Value::String(s.trim().to_string()).to_string();
        let mut lines = vec![format!("{FROM}: {}", quoted(&self.project)), format!("copied_on: {}", quoted(&self.on))];
        if let Some(commit) = &self.commit {
            lines.push(format!("copied_at_commit: {}", quoted(commit)));
        }
        lines
    }

    /// The card's text with the mark as the last lines of its front matter, in the card's own line endings.
    /// Nothing else of it changes. None where the card has no front matter.
    pub fn on_card(&self, text: &str) -> Option<String> {
        let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let first = format!("---{end}");
        let rest = text.strip_prefix(&first)?;
        let close = if rest.starts_with(&first) { 0 } else { rest.find(&format!("{end}---{end}")).map(|at| at + end.len())? };
        let lines: String = self.lines().iter().map(|l| format!("{l}{end}")).collect();
        Some(format!("{first}{}{lines}{}", &rest[..close], &rest[close..]))
    }
}

/// The day a card says it was copied on, where it is marked.
fn day_on(text: &str) -> Option<String> {
    let (front, _) = crate::cards::front(text);
    front.get(FROM)?;
    front.get("copied_on").and_then(|d| d.as_str()).map(|d| d.trim().to_string())
}

/// Copy a set of cards into the map, each given as its place on the map and its whole text. `words` is what the
/// user said.
pub fn copy_in(shared: &Shared, cards: &[(&str, &str)], from: &Source, words: &str) -> Result<Value, String> {
    copy_in_held(&mut lock(shared), cards, from, words)
}

/// The same, with the map's own cards `own` changed in the same tried act, each given as its place and its whole
/// new text, and not marked.
pub fn copy_in_with(shared: &Shared, cards: &[(&str, &str)], own: &[(&str, &str)], from: &Source, words: &str) -> Result<Value, String> {
    copy_in_with_held(&mut lock(shared), cards, own, from, words)
}

/// The same as `copy_in`, on a Gate that is already held.
pub fn copy_in_held(gate: &mut Gate, cards: &[(&str, &str)], from: &Source, words: &str) -> Result<Value, String> {
    copy_in_with_held(gate, cards, &[], from, words)
}

/// The same as `copy_in_with`, on a Gate that is already held.
pub fn copy_in_with_held(gate: &mut Gate, cards: &[(&str, &str)], own: &[(&str, &str)], from: &Source, words: &str) -> Result<Value, String> {
    let one_line = |s: &str| !s.trim().is_empty() && !s.contains(['\n', '\r']);
    if !one_line(from.project) {
        return Err("where the cards came from is named by the project, on one line".into());
    }
    if from.commit.is_some_and(|c| !one_line(c)) {
        return Err("the commit the cards came from is named on one line".into());
    }
    // The day is the one on the cards where they are marked already, and the day of the copy where they are not.
    let day = cards.iter().find_map(|(_, text)| day_on(text)).unwrap_or_else(|| crate::clock::iso_now()[..10].to_string());
    let mark = Mark { project: from.project.trim().to_string(), on: day.clone(), commit: from.commit.map(|c| c.trim().to_string()) };
    let mut marked = Vec::new();
    for (card, text) in cards {
        let name = crate::cards::name(card);
        let text = if crate::cards::front(text).0.contains_key(FROM) {
            text.to_string()
        } else {
            mark.on_card(text).ok_or_else(|| format!("{name} has no front matter, so where it came from cannot be marked on it"))?
        };
        marked.push((name, text));
    }
    marked.extend(own.iter().map(|(card, text)| (crate::cards::name(card), text.to_string())));
    let set: Vec<(&str, What)> = marked.iter().map(|(name, text)| (name.as_str(), What::WholeText(text))).collect();
    let mut reply = change_set_held(gate, &set, words)?;
    reply["copied_from"] = json!({ "project": from.project.trim(), "on": day, "commit": from.commit.map(str::trim) });
    Ok(reply)
}
