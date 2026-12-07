//! The map held up against the code: where what the map says the parts pass to each other and what the code
//! does agree, and where they do not.
//!
//! Two facts are put together, and neither is an agent's reading. The bindings say which files are which part.
//! What uses what says which file depends on which. Lifted from files to parts, that gives what each part's code
//! depends on, and it is compared with the connections the map holds, a level at a time:
//!
//!   - confirmed: the map joins two parts, and the code of one uses the code of the other;
//!   - in the code and not on the map: one part's code uses another's, and no connection joins them;
//!   - on the map and not in the code: a connection joins two parts, and neither's code uses the other's.
//!
//! This decides nothing. A dependency with no connection may be a connection nobody wrote down, or code that
//! reaches where it should not; a connection with no code may be work not yet done, or something passed in a
//! way the reading cannot see. A person says which. It is the comparison Murphy, Notkin and Sullivan call a
//! reflexion model.

use crate::ontology::{self, Card};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The part of `level` that a card is, or is somewhere inside. Nothing where the card is not under that level.
fn child_of<'a>(by_path: &BTreeMap<&'a str, &'a Card>, level: &str, card: &'a str) -> Option<&'a str> {
    let (mut at, mut steps) = (card, 0);
    loop {
        let parent = by_path.get(at)?.part_of.as_deref()?;
        if parent == level {
            return Some(at);
        }
        steps += 1;
        if steps > by_path.len() {
            return None;
        }
        at = by_path.get(parent).map(|c| c.path.as_str())?;
    }
}

// carries out: librarian:holds-map-against-code, librarian:sees-uses-through-files-tied-to-no-part
/// Compare a project's map with its code. `tied` is the files each part is tied to, by the part's card, and
/// `uses` is each file with a file it uses.
pub fn compare(cards: &[Card], tied: &BTreeMap<String, Vec<String>>, uses: &[(String, String)]) -> Value {
    let nodes: Vec<&Card> = cards.iter().filter(|c| c.kind == "Node").collect();
    let by_path: BTreeMap<&str, &Card> = nodes.iter().map(|c| (c.path.as_str(), *c)).collect();
    let title = |path: &str| by_path.get(path).map(|c| c.title.clone()).unwrap_or_else(|| path.to_string());
    // Each file, and the parts it is tied to.
    let mut parts_of: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (node, files) in tied {
        if let Some(card) = by_path.get(node.as_str()) {
            for f in files {
                parts_of.entry(f.as_str()).or_default().push(card.path.as_str());
            }
        }
    }
    // A file tied to no part, such as one that only gathers others, passes on what it uses: a file that uses it
    // is taken to use what it uses, and the comparison says which file it went through.
    let mut passes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (a, b) in uses {
        if !parts_of.contains_key(a.as_str()) {
            passes.entry(a.as_str()).or_default().push(b.as_str());
        }
    }
    let mut seen_uses: Vec<(&str, &str, String)> = Vec::new();
    for (a, b) in uses {
        if !parts_of.contains_key(a.as_str()) {
            continue;
        }
        if parts_of.contains_key(b.as_str()) {
            seen_uses.push((a.as_str(), b.as_str(), format!("{a} uses {b}")));
            continue;
        }
        let (mut reached, mut next) = (BTreeSet::from([b.as_str()]), vec![b.as_str()]);
        while let Some(at) = next.pop() {
            for to in passes.get(at).into_iter().flatten() {
                if parts_of.contains_key(to) {
                    seen_uses.push((a.as_str(), to, format!("{a} uses {to}, through {b}")));
                } else if reached.insert(to) {
                    next.push(to);
                }
            }
        }
    }
    let mut levels = Vec::new();
    for level in &nodes {
        let kids: Vec<&Card> = nodes.iter().copied().filter(|k| k.part_of.as_deref() == Some(level.path.as_str())).collect();
        if kids.len() < 2 {
            continue;
        }
        // Which of this level's parts each file belongs to.
        let here = |file: &str| -> BTreeSet<&str> { parts_of.get(file).into_iter().flatten().filter_map(|n| child_of(&by_path, &level.path, n)).collect() };
        // What each part's code uses of another part's code, with a few of the files that show it.
        let mut code: BTreeMap<(&str, &str), Vec<String>> = BTreeMap::new();
        for (a, b, said) in &seen_uses {
            let (from, to) = (here(a), here(b));
            for x in &from {
                for y in &to {
                    // A file tied to both parts shows nothing of how the two talk.
                    if x != y && !from.contains(y) && !to.contains(x) {
                        code.entry((*x, *y)).or_default().push(said.clone());
                    }
                }
            }
        }
        // Parts that share every file between them: the code cannot show how they talk at all.
        let files_of = |part: &str| -> BTreeSet<&str> { parts_of.iter().filter(|(f, _)| here(f).contains(part)).map(|(f, _)| *f).collect() };
        let is_kid = |name: &str| kids.iter().find(|k| same(&k.title, name)).map(|k| k.path.as_str());
        let uses_either_way = |x: &str, y: &str| code.contains_key(&(x, y)) || code.contains_key(&(y, x));
        let said = |x: &str, y: &str| {
            let shown = |a: &str, b: &str| code.get(&(a, b)).map(|ev| format!("{} uses {} in {} place{}, such as: {}", title(a), title(b), ev.len(), if ev.len() == 1 { "" } else { "s" }, ev.iter().take(2).cloned().collect::<Vec<_>>().join("; ")));
            [shown(x, y), shown(y, x)].into_iter().flatten().collect::<Vec<_>>()
        };
        let (mut confirmed, mut not_in_code, mut cannot_be_seen, mut joined) = (Vec::new(), Vec::new(), Vec::new(), BTreeSet::new());
        for c in ontology::connections(&level.body) {
            let (Some(x), Some(y)) = (is_kid(&c.from), is_kid(&c.to)) else { continue };
            joined.insert(if x < y { (x, y) } else { (y, x) });
            let line = format!("{}: {} to {}, carrying {}", c.id, c.from, c.to, c.carries);
            if uses_either_way(x, y) {
                confirmed.push(json!({ "connection": line, "code": said(x, y) }));
            } else if !files_of(x).is_empty() && files_of(x) == files_of(y) {
                cannot_be_seen.push(json!({ "connection": line, "why": format!("{} and {} are tied to the same files, so the code cannot show how they talk", title(x), title(y)) }));
            } else if files_of(x).is_empty() || files_of(y).is_empty() {
                cannot_be_seen.push(json!({ "connection": line, "why": format!("{} has no files tied to it yet", title(if files_of(x).is_empty() { x } else { y })) }));
            } else {
                not_in_code.push(json!({ "connection": line }));
            }
        }
        let mut not_on_map = Vec::new();
        let mut seen = BTreeSet::new();
        for (x, y) in code.keys() {
            let pair = if x < y { (*x, *y) } else { (*y, *x) };
            if !joined.contains(&pair) && seen.insert(pair) {
                not_on_map.push(json!({ "parts": [title(pair.0), title(pair.1)], "code": said(pair.0, pair.1) }));
            }
        }
        levels.push(json!({
            "level": level.title, "card": level.path,
            "confirmed": confirmed,
            "in_the_code_and_not_on_the_map": not_on_map,
            "on_the_map_and_not_in_the_code": not_in_code,
            "cannot_be_seen_in_the_code": cannot_be_seen,
        }));
    }
    let count = |key: &str| levels.iter().map(|l| l[key].as_array().map(Vec::len).unwrap_or(0)).sum::<usize>();
    json!({
        "confirmed": count("confirmed"),
        "in_the_code_and_not_on_the_map": count("in_the_code_and_not_on_the_map"),
        "on_the_map_and_not_in_the_code": count("on_the_map_and_not_in_the_code"),
        "cannot_be_seen_in_the_code": count("cannot_be_seen_in_the_code"),
        "levels": levels,
        "note": "This decides nothing. A dependency with no connection may be a connection nobody wrote down, or code that reaches where it should not. A connection with no code may be work not yet done, or something passed in a way reading the files cannot see. The user says which. Connections to something outside the project are not looked at.",
    })
}

/// The map of a project compared with its code as it stands now.
pub fn of(project: &Path, settings: &Value) -> Result<Value, String> {
    let bundle = project.join(settings["cards"].as_str().unwrap_or("map"));
    let (units, _) = crate::guidance::units(project, settings)?;
    let files = crate::taxonomy::files(project, settings);
    let on = crate::taxonomy::stands_on(&units, settings, &files);
    let found = crate::uses::of(&crate::taxonomy::work_root(project), &files, &on);
    let mut v = compare(&ontology::read(&bundle), &crate::bindings::read(&bundle), &found.edges);
    v["read"] = json!({ "files": files.len(), "files_read_for_what_they_use": found.read, "uses": found.edges.len(), "files_no_workbook_says_how_to_read": found.not_read.len() });
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(path: &str, title: &str, part_of: Option<&str>, body: &str) -> Card {
        Card { path: path.into(), kind: "Node".into(), title: title.into(), part_of: part_of.map(String::from), owned_by: None, found: None, body: body.into() }
    }
    fn game() -> Vec<Card> {
        vec![
            node("/project.md", "Game", None, "\n# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up |\n| C3 | Inventory | Save | The items to keep |\n| C4 | Input | Audio | A click |\n"),
            node("/input.md", "Input", Some("/project.md"), ""),
            node("/inventory.md", "Inventory", Some("/project.md"), ""),
            node("/save.md", "Save", Some("/project.md"), ""),
            node("/audio.md", "Audio", Some("/project.md"), ""),
            node("/inventory/stack.md", "Stack", Some("/inventory.md"), ""),
        ]
    }
    fn tied(pairs: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        pairs.iter().map(|(n, f)| (n.to_string(), f.iter().map(|s| s.to_string()).collect())).collect()
    }
    fn uses(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    // shows: librarian:holds-map-against-code
    #[test]
    fn the_map_and_the_code_are_compared_a_level_at_a_time_and_each_difference_is_named() {
        let tied = tied(&[
            ("/input.md", &["input.py"]),
            // A file tied to a part inside Inventory counts as Inventory's at the level above.
            ("/inventory/stack.md", &["stack.py"]),
            ("/save.md", &["save.py"]),
        ]);
        let found = compare(&game(), &tied, &uses(&[("input.py", "stack.py"), ("save.py", "input.py"), ("input.py", "notes.txt")]));
        let top = &found["levels"][0];
        assert_eq!(top["level"], "Game");
        // C2 is on the map and in the code.
        assert_eq!(top["confirmed"].as_array().unwrap().len(), 1, "{top}");
        assert!(top["confirmed"][0]["connection"].as_str().unwrap().starts_with("C2: Input to Inventory"));
        assert!(top["confirmed"][0]["code"][0].as_str().unwrap().contains("Input uses Inventory in 1 place, such as: input.py uses stack.py"), "{top}");
        // Save's code uses Input's, and no connection joins the two.
        assert_eq!(top["in_the_code_and_not_on_the_map"][0]["parts"], json!(["Input", "Save"]), "{top}");
        // C3 joins Inventory and Save, and neither's code uses the other's.
        assert!(top["on_the_map_and_not_in_the_code"][0]["connection"].as_str().unwrap().starts_with("C3: Inventory to Save"), "{top}");
        // C4 reaches a part with no files yet, and C1 an end outside the project: neither is called a difference.
        assert!(top["cannot_be_seen_in_the_code"][0]["why"].as_str().unwrap().contains("Audio has no files tied to it yet"), "{top}");
        assert_eq!((found["confirmed"].clone(), found["in_the_code_and_not_on_the_map"].clone(), found["on_the_map_and_not_in_the_code"].clone(), found["cannot_be_seen_in_the_code"].clone()), (json!(1), json!(1), json!(1), json!(1)));
    }

    // shows: librarian:sees-uses-through-files-tied-to-no-part
    #[test]
    fn a_use_that_goes_through_a_file_tied_to_no_part_is_seen_and_the_file_it_went_through_is_named() {
        // all.h gathers the others and is no part's code. Save reaches Input only through it.
        let tied = tied(&[("/input.md", &["input.h"]), ("/save.md", &["save.c"])]);
        let found = compare(&game(), &tied, &uses(&[("save.c", "all.h"), ("all.h", "more.h"), ("more.h", "input.h"), ("more.h", "all.h")]));
        let top = &found["levels"][0];
        assert_eq!(top["in_the_code_and_not_on_the_map"][0]["parts"], json!(["Input", "Save"]), "{top}");
        assert!(top["in_the_code_and_not_on_the_map"][0]["code"][0].as_str().unwrap().contains("save.c uses input.h, through all.h"), "{top}");
    }

    // shows: librarian:holds-map-against-code
    #[test]
    fn parts_that_share_their_files_are_said_to_be_beyond_what_the_code_can_show() {
        // A small project where one file holds two parts: the comparison says so, and does not call it a difference.
        let tied = tied(&[("/input.md", &["todo.py"]), ("/inventory.md", &["todo.py"]), ("/save.md", &["save.py"])]);
        let found = compare(&game(), &tied, &uses(&[("todo.py", "save.py")]));
        let top = &found["levels"][0];
        assert!(top["cannot_be_seen_in_the_code"].as_array().unwrap().iter().any(|c| c["why"].as_str().unwrap().contains("Input and Inventory are tied to the same files")), "{top}");
        assert!(top["confirmed"].as_array().unwrap().iter().any(|c| c["connection"].as_str().unwrap().starts_with("C3: Inventory to Save")), "{top}");
        // Input's file uses Save's as well, since it is the same file, and that is in the code and not on the map.
        assert_eq!(top["in_the_code_and_not_on_the_map"][0]["parts"], json!(["Input", "Save"]), "{top}");
    }
}
