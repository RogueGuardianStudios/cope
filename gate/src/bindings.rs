//! Bindings: which files realise which part of a project's map.
//!
//! A binding is a fact and not a decision, so no agent writes one and nobody is asked to agree it. When a ticket
//! lands, the Gate knows which files a builder wrote and which parts of the map the ticket concerned, and ties the
//! one to the other. A ticket that concerned several parts ties each of its files to all of them: the Gate does
//! not say more finely than the ticket did which part a file realises. In a small project one file may well
//! realise several parts.
//!
//! A binding is a card of type Binding under `bindings/`, one for each part, naming the part and its files.

use crate::cards;
use crate::gate::{strings, Gate};
use crate::names::{kinds, senders};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The key of a Binding card that says which realisation its tie belongs to. A project's own ties say `own`, or
/// nothing; a reference tie says `reference`.
const REALISATION: &str = "realisation";

/// The realisation of a reference tie: where a part lives in the original a port is made from. The original is
/// never written to, and no check, count or comparison of the project's map against its code counts such a tie.
pub const REFERENCE: &str = "reference";

/// One card that ties a part to files.
struct Tie {
    node: String,
    files: Vec<String>,
    reference: bool,
    state: Option<String>,
}

fn all(bundle: &Path) -> Vec<Tie> {
    let mut found = Vec::new();
    cards::walk(bundle, bundle, &mut found);
    let mut out = Vec::new();
    for (_, text) in found {
        let (f, _) = cards::front(&text);
        if f.get("type").and_then(|v| v.as_str()) != Some("Binding") {
            continue;
        }
        let Some(node) = f.get("node").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) else { continue };
        let files: Vec<String> = f.get("files").and_then(|v| v.as_str()).unwrap_or("").trim_matches(|c| c == '[' || c == ']').split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
        let reference = f.get(REALISATION).and_then(|v| v.as_str()).is_some_and(|r| r.trim() == REFERENCE);
        let state = f.get("state").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(String::from);
        out.push(Tie { node: cards::name(node), files, reference, state });
    }
    out
}

/// The files each part is tied to, by the part's card: the project's own ties only. A reference tie names files of
/// the original, so every check, count and comparison of the map against the project's code, all of which read the
/// ties here, leaves it out, and no file of the project is ever set against it.
pub fn read(bundle: &Path) -> BTreeMap<String, Vec<String>> {
    all(bundle).into_iter().filter(|t| !t.reference).map(|t| (t.node, t.files)).collect()
}

/// The reference ties: for each part, its files in the original a port is made from.
pub fn references(bundle: &Path) -> BTreeMap<String, Vec<String>> {
    all(bundle).into_iter().filter(|t| t.reference).map(|t| (t.node, t.files)).collect()
}

/// A project's own ties with the state of each, by the part's card: what a port carries over as reference ties.
pub(crate) fn own_with_state(bundle: &Path) -> BTreeMap<String, (Vec<String>, String)> {
    all(bundle).into_iter().filter(|t| !t.reference).map(|t| (t.node, (t.files, t.state.unwrap_or_else(|| "unverified".into())))).collect()
}

/// Where a part's reference tie is kept: apart from its own tie, so that tying the port's own files never touches it.
pub(crate) fn reference_card_of(node: &str) -> String {
    format!("bindings/{REFERENCE}/{}.md", node.trim_start_matches('/').trim_end_matches(".md").replace('/', "-"))
}

/// The card of a part's reference tie: its files in the original `original`, with the state they had there.
pub(crate) fn reference_text_of(node: &str, title: &str, files: &[String], state: &str, original: &str, by: &str) -> String {
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    format!(
        "---\ntype: Binding\ntitle: {}\ndescription: {}\nnode: {node}\n{REALISATION}: {REFERENCE}\nfiles: [{}]\nstate: {state}\nstatus: draft\ngenerated: {{ by: {by}, at: {} }}\n---\n\n# Realises\n\n[{title}]({node})\n\n# Files in the original\n\n{}\n\n# Reference\n\nA reference tie: where this part lives in {original}, the original this project is made from. These files are the original's and not this project's. No check, count or comparison of this project's map against its code counts them; the part's own ties are on its own card.\n",
        quoted(&format!("{title}, in the original")),
        quoted(&format!("Where {title} lives in {original}, the original.")),
        files.join(", "),
        crate::clock::iso_now(),
        files.iter().map(|f| format!("- `{f}`")).collect::<Vec<_>>().join("\n"),
    )
}

/// Where a part's binding is kept: one card for each part, named for the part's own card.
pub(crate) fn card_of(node: &str) -> String {
    format!("bindings/{}.md", node.trim_start_matches('/').trim_end_matches(".md").replace('/', "-"))
}

pub(crate) fn text_of(node: &str, title: &str, files: &[String], by: &str) -> String {
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    format!(
        "---\ntype: Binding\ntitle: {}\ndescription: {}\nnode: {node}\nfiles: [{}]\nstate: unverified\nstatus: draft\ngenerated: {{ by: {by}, at: {} }}\n---\n\n# Realises\n\n[{title}]({node})\n\n# Files\n\n{}\n",
        quoted(&format!("{title}, in the code")),
        quoted(&format!("The files that realise {title}, as landed work has tied them.")),
        files.join(", "),
        crate::clock::iso_now(),
        files.iter().map(|f| format!("- `{f}`")).collect::<Vec<_>>().join("\n"),
    )
}

/// The parts of the map among a ticket's pointers, each as its card and its title.
fn parts(bundle: &Path, ticket: &Value) -> Vec<(String, String)> {
    strings(&ticket["pointers"])
        .iter()
        .filter_map(|p| {
            let name = cards::name(p);
            let (f, _) = cards::front(&cards::read(&bundle.to_path_buf(), &name).ok()?);
            if f.get("type").and_then(|v| v.as_str()) != Some("Node") {
                return None;
            }
            Some((name.clone(), f.get("title").and_then(|v| v.as_str()).filter(|t| !t.is_empty()).unwrap_or(&name).to_string()))
        })
        .collect()
}

// carries out: librarian:ties-landed-files-to-parts
/// Tie the files a landed ticket changed to the parts of the map it concerned. `landed` is where the landed work
/// is kept, so that a file the ticket removed is taken out of the bindings. Returns what was tied, to be told to
/// the Orc with the landing.
pub fn after_landing(gate: &mut Gate, ticket_name: &str, ticket: &Value, changed: &[String], landed: &Path) -> Value {
    if gate.settings["ontology_check"] != true {
        return Value::Null;
    }
    // A card is read by the exact form of the folder, as the Guard checks it; a file is written by the plain one.
    let Ok(exact) = cards::bundle(gate) else { return json!({ "tied": false, "why": "the project has no cards" }) };
    let bundle = crate::paths::plain(&exact);
    let cards_folder = format!("{}/", gate.settings["cards"].as_str().unwrap_or("map").trim_matches('/'));
    let files: Vec<String> = changed.iter().filter(|f| !f.starts_with(&cards_folder)).cloned().collect();
    let parts = parts(&exact, ticket);
    if parts.is_empty() {
        let _ = gate.ledger.add(senders::LIBRARY, kinds::FILES_BOUND, json!({ "ticket": ticket_name, "parts": [], "files": files }));
        return json!({ "tied": false, "files": files, "why": "The ticket names no part of the map, so its files are tied to none. They show as tied to no part until the user says which part each realises." });
    }
    let (there, gone): (Vec<String>, Vec<String>) = files.iter().cloned().partition(|f| landed.join(f).is_file());
    let now = read(&bundle);
    let by = format!("cope-gate/{}", env!("CARGO_PKG_VERSION"));
    let mut written: Vec<(std::path::PathBuf, Option<String>)> = Vec::new();
    for (node, title) in &parts {
        let mut mine = now.get(node).cloned().unwrap_or_default();
        mine.retain(|f| !gone.contains(f));
        for f in &there {
            if !mine.contains(f) {
                mine.push(f.clone());
            }
        }
        mine.sort();
        if now.get(node) == Some(&mine) {
            continue;
        }
        let at = bundle.join(card_of(node));
        let before = fs::read_to_string(&at).ok();
        if at.parent().map(fs::create_dir_all).is_some_and(|r| r.is_ok()) && fs::write(&at, text_of(node, title, &mine, &by)).is_ok() {
            written.push((at, before));
        }
    }
    // A file a ticket removed is taken out of every other part's binding too.
    for (node, mine) in &now {
        if parts.iter().any(|(p, _)| p == node) || !mine.iter().any(|f| gone.contains(f)) {
            continue;
        }
        let kept: Vec<String> = mine.iter().filter(|f| !gone.contains(f)).cloned().collect();
        let at = bundle.join(card_of(node));
        let before = fs::read_to_string(&at).ok();
        let title = cards::read(&exact, node).ok().map(|t| cards::front(&t).0).and_then(|f| f.get("title").and_then(|v| v.as_str()).map(String::from)).unwrap_or_else(|| node.clone());
        if fs::write(&at, text_of(node, &title, &kept, &by)).is_ok() {
            written.push((at, before));
        }
    }
    // The cards are written by the Gate and not agreed by anyone, so the map's own checks are run on them. If
    // they are not met, the cards are put back as they were: a binding must never leave the map unsound.
    if !written.is_empty() {
        let spare = gate.ledger.dir.join("scratch");
        let failed = match crate::mapchange::tools(gate, "map_checks", &bundle, &spare) {
            Ok(results) => results.iter().filter(|r| r["exit_code"] != 0).cloned().collect::<Vec<_>>(),
            Err(e) => vec![json!({ "why": e })],
        };
        if !failed.is_empty() || !crate::ontology::check(&bundle).problems.is_empty() {
            for (at, before) in &written {
                let _ = match before {
                    Some(text) => fs::write(at, text),
                    None => fs::remove_file(at),
                };
            }
            return json!({ "tied": false, "files": files, "why": "The bindings could not be written without the map's checks failing, so the map was left as it was.", "checks_not_met": failed });
        }
        let _ = crate::mapchange::tools(gate, "after_map_change", &bundle, &spare);
    }
    let _ = gate.ledger.add(senders::LIBRARY, kinds::FILES_BOUND, json!({ "ticket": ticket_name, "parts": parts.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(), "files": there, "removed": gone }));
    json!({
        "tied": true,
        "parts": parts.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>(),
        "files": there,
        "removed": gone,
        "note": if parts.len() > 1 { "The ticket concerned more than one part, so each of its files is tied to all of them. Which part a file realises is not said more finely than the ticket said it." } else { "" },
    })
}

/// Tie files to a part on the user's word, taking them from whichever part had them. This is how what a
/// proposed map got wrong about a file is put right. `words` is what the user said.
pub fn tie(shared: &crate::gate::Shared, part: &str, names: &[String], words: &str) -> Result<Value, String> {
    if words.trim().is_empty() {
        return Err("files are tied to a part by hand on the user's own word, and none was given".into());
    }
    let mut gate = crate::gate::lock(shared);
    let exact = cards::bundle(&gate)?;
    let bundle = crate::paths::plain(&exact);
    let part = cards::name(part);
    let (f, _) = cards::front(&cards::read(&exact, &part)?);
    if f.get("type").and_then(|v| v.as_str()) != Some("Node") {
        return Err(format!("{part} is not a part of the map"));
    }
    let title = f.get("title").and_then(|v| v.as_str()).filter(|t| !t.is_empty()).unwrap_or(&part).to_string();
    let all = crate::taxonomy::files(&gate.project, &gate.settings);
    let mut files: Vec<String> = Vec::new();
    for name in names {
        let found = crate::scan::named(&all, name);
        if found.is_empty() {
            return Err(format!("the project holds no file or folder called {name}"));
        }
        files.extend(found.into_iter().cloned());
    }
    files.sort();
    files.dedup();
    let now = read(&bundle);
    let by = format!("cope-gate/{}", env!("CARGO_PKG_VERSION"));
    let mut taken: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (node, mine) in &now {
        if node == &part || !mine.iter().any(|f| files.contains(f)) {
            continue;
        }
        let kept: Vec<String> = mine.iter().filter(|f| !files.contains(f)).cloned().collect();
        let other = cards::read(&exact, node).ok().map(|t| cards::front(&t).0).and_then(|f| f.get("title").and_then(|v| v.as_str()).map(String::from)).unwrap_or_else(|| node.clone());
        taken.insert(other.clone(), mine.iter().filter(|f| files.contains(f)).cloned().collect());
        fs::write(bundle.join(card_of(node)), text_of(node, &other, &kept, &by)).map_err(|e| e.to_string())?;
    }
    let mut mine = now.get(&part).cloned().unwrap_or_default();
    mine.extend(files.iter().cloned());
    mine.sort();
    mine.dedup();
    let at = bundle.join(card_of(&part));
    at.parent().map(fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
    fs::write(&at, text_of(&part, &title, &mine, &by)).map_err(|e| e.to_string())?;
    let spare = gate.ledger.dir.join("scratch");
    let _ = crate::mapchange::tools(&mut gate, "after_map_change", &bundle, &spare);
    let _ = gate.ledger.add(senders::LIBRARY, kinds::FILES_BOUND, json!({ "part": part, "files": files, "taken_from": taken, "users_words": words }));
    let (project, settings) = (gate.project.clone(), gate.settings.clone());
    drop(gate);
    Ok(json!({ "tied": true, "part": title, "files": files, "taken_from": taken, "against_the_code": crate::conformance::of(&project, &settings)? }))
}

/// The kind of entry of the record that holds a list of the ties to a part that is not there, as the Orc was given it:
/// its number is what a call that removes them names as `shown`.
pub const DEAD_TIES_LISTED: &str = "dead ties listed";

/// The kind of entry of the record that holds the removal of the ties to a part that is not there: the user's words,
/// the `shown` they were given against, and each card removed with the files it tied.
pub const DEAD_TIES_REMOVED: &str = "dead ties removed";

/// What the removal would take now: every tie card whose part is not there, by its card, with its part and its files.
fn dead_list(bundle: &Path) -> Value {
    let mut dead = crate::ontology::dead_ties(bundle);
    dead.sort_by(|a, b| a.card.cmp(&b.card));
    json!(dead.iter().map(|d| json!({ "card": d.card, "part": d.part, "files": d.files })).collect::<Vec<_>>())
}

/// The list put on the record under a number of its own, and given back with it as `shown`.
fn list_shown(gate: &mut Gate, list: Value, why: Option<String>) -> Result<Value, String> {
    let n = gate.ledger.add(senders::LIBRARY, DEAD_TIES_LISTED, json!({ "ties": list })).map_err(|e| format!("the list could not be recorded: {e}. Nothing was removed"))?;
    let mut said = json!({
        "removed": false, "shown": n, "count": list.as_array().map_or(0, Vec::len), "dead_ties": list,
        "note": "Nothing was removed and no card was changed. Show the user this list, whole, before asking for their word; then call again with their words and `shown` set to this number.",
    });
    if let Some(why) = why {
        said["why"] = json!(why);
    }
    Ok(said)
}

/// The act that removes every tie to a part that is not there, on the user's words. Asked without them it lists each
/// such tie card with its files, changes nothing, and puts the list on the record under a number, which comes back as
/// `shown`. Asked with them it removes the cards only where `shown` names a list of dead ties on the record, found by
/// its number, whose cards and files are what would go now; otherwise it removes nothing and gives the list again,
/// under a new number, saying why. The removal is written only if it adds no fault the map did not already have.
pub fn remove_dead_ties(shared: &crate::gate::Shared, words: Option<&str>, shown: Option<u64>) -> Result<Value, String> {
    let mut gate = crate::gate::lock(shared);
    let bundle = crate::paths::plain(&cards::bundle(&gate)?);
    let list = dead_list(&bundle);
    let Some(words) = words.filter(|w| !w.trim().is_empty()) else {
        return list_shown(&mut gate, list, None);
    };
    let ties = list.as_array().cloned().unwrap_or_default();
    if ties.is_empty() {
        return list_shown(&mut gate, list, Some("no tie is to a part that is not there. Nothing was removed".into()));
    }
    let seen = shown.is_some_and(|n| gate.ledger.entry(n).is_some_and(|e| e["kind"] == DEAD_TIES_LISTED && e["body"]["ties"] == list));
    if !seen {
        let why = match shown {
            None => "the user's yes names no list that was shown: show the user this list, whole, and give its number as `shown` with their words. Nothing was removed".to_string(),
            Some(n) => format!("{n} is not the number of a list of dead ties, or what would go has changed since it was shown: show the user this list, whole, and give its number as `shown` with their words. Nothing was removed"),
        };
        return list_shown(&mut gate, list, Some(why));
    }
    let going: Vec<String> = ties.iter().filter_map(|t| t["card"].as_str().map(String::from)).collect();
    let set: Vec<(&str, crate::mapchange::What)> = going.iter().map(|c| (c.as_str(), crate::mapchange::What::Remove)).collect();
    let mut said = crate::mapchange::change_set_held_adding_no_fault(&mut gate, &set, words)?;
    said["removed"] = json!(said["applied"] == true);
    if said["applied"] == true {
        let _ = gate.ledger.add(senders::LIBRARY, DEAD_TIES_REMOVED, json!({ "users_words": words, "shown": shown, "ties": list }));
        said["ties_removed"] = list;
        said["note"] = json!("The tie cards are off the map. Any file they tied is now tied to no part.");
    }
    Ok(said)
}

/// The files of a project's work that are tied to no part of its map.
pub fn tied_to_none(bundle: &Path, files: &[String]) -> Vec<String> {
    let tied = read(bundle);
    files.iter().filter(|f| !tied.values().any(|mine| mine.contains(f))).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::Shared;
    use crate::ledger::Ledger;
    use std::sync::{Arc, Condvar, Mutex};

    fn project(name: &str) -> (std::path::PathBuf, Shared) {
        let project = std::env::temp_dir().join(format!("cope-bindings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&project);
        fs::create_dir_all(project.join("map")).unwrap();
        fs::create_dir_all(project.join("work").join("tests")).unwrap();
        let card = |title: &str, part_of: &str| format!("---\ntype: Node\ntitle: \"{title}\"\ndescription: \"{title}.\"\n{part_of}state: sketched\nstatus: draft\n---\n\n# Purpose\n\n{title}.\n");
        fs::write(project.join("map").join("project.md"), card("Game", "")).unwrap();
        fs::write(project.join("map").join("input.md"), card("Input", "part_of: /project.md\n")).unwrap();
        fs::write(project.join("map").join("inventory.md"), card("Inventory", "part_of: /project.md\n")).unwrap();
        fs::write(project.join("map").join("spec.md"), "---\ntype: Spec\ntitle: \"The spec\"\ndescription: \"A spec.\"\n---\n\n# Purpose\n\nA spec.\n").unwrap();
        let ledger = Ledger::open(&project.join(".cope").join("gate")).unwrap();
        let gate = Gate::new(ledger, project.clone(), json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [], "command_environment": [] }));
        (project, Arc::new((Mutex::new(gate), Condvar::new())))
    }

    // shows: librarian:ties-landed-files-to-parts
    #[test]
    fn files_that_land_are_tied_to_the_parts_their_ticket_concerned() {
        let (project, shared) = project("landed");
        let work = project.join("work");
        for f in ["input.py", "tests/test_input.py", "shared.py"] {
            fs::write(work.join(f), "x").unwrap();
        }
        let mut gate = crate::gate::lock(&shared);
        // A ticket for one part: its files are that part's. The spec it points to is no part, and is not tied.
        let one = json!({ "pointers": ["/spec.md", "/input.md"] });
        let said = after_landing(&mut gate, "t-1", &one, &["input.py".to_string(), "tests/test_input.py".to_string(), "map/input.md".to_string()], &work);
        assert_eq!(said["parts"], json!(["Input"]), "{said}");
        assert_eq!(said["files"], json!(["input.py", "tests/test_input.py"]), "a card is not a file of the work: {said}");
        let card = fs::read_to_string(project.join("map").join("bindings").join("input.md")).unwrap();
        assert!(card.contains("node: /input.md\nfiles: [input.py, tests/test_input.py]\n") && card.contains("[Input](/input.md)") && card.contains("- `tests/test_input.py`"), "{card}");
        // A ticket for two parts: its file is tied to both, and the Gate says it did not say more finely.
        let two = json!({ "pointers": ["/input.md", "/inventory.md"] });
        let said = after_landing(&mut gate, "t-2", &two, &["shared.py".to_string()], &work);
        assert!(said["note"].as_str().unwrap().contains("tied to all of them"), "{said}");
        let tied = read(&project.join("map"));
        assert_eq!(tied["/input.md"], ["input.py", "shared.py", "tests/test_input.py"]);
        assert_eq!(tied["/inventory.md"], ["shared.py"]);
        // A ticket that removes a file takes it out of every part's binding.
        fs::remove_file(work.join("shared.py")).unwrap();
        let said = after_landing(&mut gate, "t-3", &json!({ "pointers": ["/inventory.md"] }), &["shared.py".to_string()], &work);
        assert_eq!(said["removed"], json!(["shared.py"]), "{said}");
        let tied = read(&project.join("map"));
        assert_eq!(tied["/input.md"], ["input.py", "tests/test_input.py"]);
        assert!(tied["/inventory.md"].is_empty());
        // A ticket that names no part ties nothing, and says so.
        fs::write(work.join("loose.py"), "x").unwrap();
        let said = after_landing(&mut gate, "t-4", &json!({ "pointers": ["/spec.md"] }), &["loose.py".to_string()], &work);
        assert_eq!(said["tied"], false, "{said}");
        assert_eq!(tied_to_none(&project.join("map"), &["input.py".to_string(), "loose.py".to_string()]), ["loose.py"]);
        // The map still holds together with the bindings in it, and each tying is in the record.
        assert!(crate::ontology::check(&project.join("map")).problems.is_empty());
        assert_eq!(gate.ledger.entries().iter().filter(|e| e["kind"] == kinds::FILES_BOUND).count(), 4);
        drop(gate);
        let _ = fs::remove_dir_all(&project);
    }
}
