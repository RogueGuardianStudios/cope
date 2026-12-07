//! Changing the map. The user and the Orc agree a change in conversation; the Orc puts it to the Gate as a
//! structured change; the Gate applies it to a copy of the cards, has the map's own checks run on the copy, and
//! only if they are met applies it to the cards themselves. No agent's word decides whether a change is sound.
//!
//! The checks are tools named in the settings, each a program and its arguments. `{bundle}` in an argument is
//! the folder of cards being checked, and `{scratch}` a folder the tool may write to.

use crate::names::{kinds, senders};
use crate::cards;
use crate::gate::{strings, Gate, Shared};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use std::process::Command;

fn hash(text: &str) -> String {
    crate::secret::hex(&Sha256::digest(text.as_bytes())[..8])
}

pub(crate) fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() { copy(&e.path(), &target)? } else { fs::copy(e.path(), &target).map(|_| ())? }
    }
    Ok(())
}

/// The lines of one section of a card: from after its heading to before the next.
fn section(lines: &[String], name: &str) -> Result<(usize, usize), String> {
    let start = lines.iter().position(|l| l.trim() == format!("# {name}")).ok_or_else(|| format!("the card has no section called {name}"))?;
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    Ok((start + 1, end))
}

/// The stories a step of a journey opens into, as the cell of its row holds them: each a link to its card. A
/// link's words are the story's title where `titles` knows one for that card, and the card's place where not.
fn story_links(stories: &[String], titles: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let mut links = Vec::new();
    for story in stories {
        let place = cards::name(story);
        if story.trim().is_empty() || place.contains(['|', '(', ')', '[', ']', ' ', '\n', '\r']) {
            return Err(format!("{story:?} is not the card of a story: a story is given by its card, such as /stories/picking-up-an-item.md"));
        }
        let words = titles(&place).filter(|t| !t.trim().is_empty() && !t.contains(['|', '[', ']', '\n', '\r'])).unwrap_or_else(|| place.clone());
        links.push(format!("[{}]({place})", words.trim()));
    }
    Ok(links.join(", "))
}

// carries out: librarian:connections-as-rows
/// Apply one step of a change to a card's text. Each step is small and exact, so that what was agreed is what
/// is written, word for word.
pub(crate) fn apply(text: &str, step: &Value) -> Result<String, String> {
    apply_on(text, step, &|_| None)
}

/// The same, on a map: `titles` gives the title of a card that is on it.
fn apply_on(text: &str, step: &Value, titles: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let get = |k: &str| step[k].as_str().map(str::trim).filter(|s| !s.is_empty());
    let mut lines: Vec<String> = text.replace("\r\n", "\n").split('\n').map(String::from).collect();
    match get("op").unwrap_or("") {
        "add_line" => {
            let name = get("section").ok_or("add_line needs a section")?;
            if name.contains(['\n', '\r']) {
                return Err("add_line needs a section's heading on one line".into());
            }
            // A section the card has not got is made by its first line, whatever its name, at the end of the card.
            if section(&lines, name).is_err() {
                while lines.last().is_some_and(|l| l.trim().is_empty()) {
                    lines.pop();
                }
                lines.extend(["".to_string(), format!("# {name}"), "".to_string()]);
            }
            let (from, to) = section(&lines, name)?;
            let new = format!("- {}", get("new").ok_or("add_line needs the new line")?);
            // "None decided yet" is what a card says before its first line, and not after.
            if let Some(p) = lines[from..to].iter().position(|l| l.trim() == "None decided yet.") {
                lines.remove(from + p);
            }
            let (from, to) = section(&lines, name)?;
            let at = lines[from..to].iter().rposition(|l| l.starts_with("- ")).map(|p| from + p + 1).unwrap_or((from + 1).min(to));
            lines.insert(at.min(lines.len()), new);
        }
        "add_connection" => {
            let cell = |k: &str| get(k).filter(|s| !s.contains(['|', '\n', '\r'])).ok_or_else(|| format!("add_connection needs {k}, on one line and with no upright bar in it"));
            let (a, b, carries) = (cell("from")?.to_string(), cell("to")?.to_string(), cell("carries")?.to_string());
            if section(&lines, "Connections").is_err() {
                while lines.last().is_some_and(|l| l.trim().is_empty()) {
                    lines.pop();
                }
                lines.extend(["".to_string(), "# Connections".to_string(), "".to_string()]);
            }
            let (from, to) = section(&lines, "Connections")?;
            let rows: Vec<usize> = (from..to).filter(|i| lines[*i].trim_start().starts_with('|')).collect();
            // The Gate names it: the next number after the highest there is, so a name is never used twice.
            let next = rows.iter().filter_map(|i| lines[*i].split('|').nth(1).and_then(|c| c.trim().strip_prefix('C')).and_then(|n| n.parse::<u32>().ok())).max().unwrap_or(0) + 1;
            let row = format!("| C{next} | {a} | {b} | {carries} |");
            match rows.last() {
                Some(last) => lines.insert(last + 1, row),
                None => {
                    let at = (from + 1).min(to).min(lines.len());
                    lines.splice(at..at, ["| Id | From | To | Carries |".to_string(), "|---|---|---|---|".to_string(), row]);
                }
            }
        }
        "reviewed" => {
            let at = lines.iter().position(|l| l.trim() == "found: extracted").ok_or("the card is not one that was extracted from the code and is waiting to be reviewed")?;
            lines[at] = "found: reviewed".to_string();
        }
        "remove_connection" => {
            let id = get("id").ok_or("remove_connection needs the connection's name, such as C2")?;
            let (from, to) = section(&lines, "Connections")?;
            let at = (from..to).find(|i| lines[*i].split('|').nth(1).is_some_and(|c| c.trim() == id) && lines[*i].trim_start().starts_with('|')).ok_or("the card has no connection of that name")?;
            lines.remove(at);
        }
        "replace_line" | "remove_line" => {
            let (from, to) = section(&lines, get("section").ok_or("it needs a section")?)?;
            let old = format!("- {}", get("old").ok_or("it needs the line as it is now")?);
            let at = lines[from..to].iter().position(|l| l.trim() == old).map(|p| from + p).ok_or("the card has no such line in that section, word for word")?;
            if step["op"] == "remove_line" {
                lines.remove(at);
            } else {
                lines[at] = format!("- {}", get("new").ok_or("replace_line needs the new line")?);
            }
        }
        "set_text" => {
            let (from, to) = section(&lines, get("section").ok_or("set_text needs a section")?)?;
            let new = get("new").ok_or("set_text needs the new text")?;
            lines.splice(from..to, ["".to_string(), new.to_string(), "".to_string()]);
        }
        "set_front" => {
            let key = get("key").filter(|k| ["title", "description"].contains(k)).ok_or("set_front changes the title or the description, and nothing else")?;
            let at = lines.iter().position(|l| l.starts_with(&format!("{key}:"))).ok_or("the card has no such line in its front matter")?;
            lines[at] = format!("{key}: {}", Value::String(get("new").ok_or("set_front needs the new value")?.to_string()));
        }
        // Which stories one step of a journey opens into. That cell of that row is changed and nothing else: what
        // the user does and what they see stay as they are.
        "open_into" => {
            let number = step["step"].as_u64().map(|n| n.to_string()).or_else(|| get("step").map(String::from)).ok_or("open_into needs step: the number of the journey's step in its table")?;
            let stories = strings(&step["stories"]);
            if stories.is_empty() {
                return Err("open_into needs stories: the cards of the stories the step opens into".into());
            }
            let links = story_links(&stories, titles)?;
            let (from, to) = section(&lines, "Steps")?;
            let rows: Vec<usize> = (from..to).filter(|i| lines[*i].trim_start().starts_with('|')).collect();
            let column = rows.first().and_then(|head| lines[*head].split('|').position(|c| c.trim().eq_ignore_ascii_case("Opens into"))).ok_or("the card is not a journey: it has no table under Steps with the column Opens into")?;
            let at = rows[1..].iter().copied().find(|i| lines[*i].split('|').nth(1).is_some_and(|c| c.trim() == number)).ok_or_else(|| format!("the journey has no step {number}"))?;
            let mut cells: Vec<String> = lines[at].split('|').map(String::from).collect();
            if column + 1 >= cells.len() {
                return Err(format!("step {number} of the journey has no cell under Opens into"));
            }
            cells[column] = format!(" {links} ");
            lines[at] = cells.join("|");
        }
        other => return Err(format!("{other:?} is not a step the Gate knows. The steps are add_line, replace_line, remove_line, set_text, set_front, add_connection, remove_connection, reviewed and open_into. A part's title is changed with rename")),
    }
    Ok(lines.join("\n"))
}

/// A new card, in the form the bundle keeps: OKF front matter, a purpose, and behaviours.
pub(crate) fn new_card(c: &Value, by: &str) -> Result<String, String> {
    new_card_on(c, by, &|_| None)
}

/// The same, on a map: `titles` gives the title of a card that is on it.
fn new_card_on(c: &Value, by: &str, titles: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    // One line each: a field with a line break in it could add fields of its own to the card's front matter.
    let get = |k: &str| c[k].as_str().map(str::trim).filter(|s| !s.is_empty() && !s.contains(['\n', '\r'])).ok_or_else(|| format!("a new card needs its {k}, on one line"));
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    let behaviours = strings(&c["behaviours"]);
    let mut text = format!("---\ntype: {}\ntitle: {}\ndescription: {}\nstate: sketched\n", get("type")?, quoted(get("title")?), quoted(get("description")?));
    if let Some(p) = c["part_of"].as_str().filter(|s| !s.is_empty() && !s.contains(['\n', '\r'])) {
        text.push_str(&format!("part_of: {}\n", cards::name(p)));
    }
    // A story says which part it walks.
    if let Some(p) = c["owned_by"].as_str().filter(|s| !s.is_empty() && !s.contains(['\n', '\r'])) {
        text.push_str(&format!("owned_by: {}\n", cards::name(p)));
    }
    text.push_str(&format!("status: draft\ngenerated: {{ by: {by}, at: {} }}\n---\n\n# Purpose\n\n{}\n", crate::clock::iso_now(), get("purpose")?));
    if !behaviours.is_empty() {
        text.push_str(&format!("\n# Behaviours\n\n{}\n", behaviours.iter().map(|b| format!("- {b}")).collect::<Vec<_>>().join("\n")));
    }
    let steps = c["steps"].as_array().cloned().unwrap_or_default();
    // A journey's steps, in the form COPE's own journeys have: what the user does, what they see, and the stories
    // the step opens into, each as a link to its card. A step may open into none: its story is not written yet.
    if c["type"] == "Journey" {
        let mut rows = Vec::new();
        for (i, s) in steps.iter().enumerate() {
            let cell = |k: &str| s[k].as_str().map(str::trim).filter(|v| !v.is_empty() && !v.contains(['|', '\n', '\r'])).ok_or_else(|| format!("step {} of a journey needs {k}, on one line and with no upright bar in it", i + 1));
            rows.push(format!("| {} | {} | {} | {} |", i + 1, cell("does")?, cell("sees")?, story_links(&strings(&s["opens_into"]), titles)?));
        }
        if rows.is_empty() {
            return Err("a journey needs its steps: what the user does, what they see, and which stories each opens into".into());
        }
        text.push_str(&format!("\n# Steps\n\n| # | The user | And sees | Opens into |\n|---|---|---|---|\n{}\n", rows.join("\n")));
        return Ok(text);
    }
    // A story's steps, each taken by one part: who, and what it does.
    if !steps.is_empty() {
        let mut rows = Vec::new();
        for (i, s) in steps.iter().enumerate() {
            let cell = |k: &str| s[k].as_str().map(str::trim).filter(|v| !v.is_empty() && !v.contains(['|', '\n', '\r'])).ok_or_else(|| format!("step {} needs {k}, on one line and with no upright bar in it", i + 1));
            rows.push(format!("| {} | {} | {} |", i + 1, cell("who")?, cell("does")?));
        }
        text.push_str(&format!("\n# Steps\n\n| # | Who | Does |\n|---|---|---|\n{}\n", rows.join("\n")));
    }
    Ok(text)
}

/// Run the tools named under one key of the settings, on one folder of cards. Returns each raw result.
pub(crate) fn tools(gate: &mut Gate, key: &str, bundle: &Path, scratch: &Path) -> Result<Vec<Value>, String> {
    let keep = strings(&gate.settings["command_environment"]);
    let mut results = Vec::new();
    for t in gate.settings[key].as_array().cloned().unwrap_or_default() {
        let program = t["program"].as_str().unwrap_or("").to_string();
        if !Path::new(&program).is_absolute() {
            return Err(format!("the tool {program:?} is not named by a full path"));
        }
        let args: Vec<String> = strings(&t["args"]).iter().map(|a| a.replace("{bundle}", &bundle.to_string_lossy()).replace("{scratch}", &scratch.to_string_lossy())).collect();
        let out = Command::new(&program).args(&args).current_dir(&gate.project).env_clear().envs(crate::command::environment(&keep)).output().map_err(|e| format!("the tool {program} could not be run: {e}"))?;
        let mut all = out.stdout.clone();
        all.extend_from_slice(&out.stderr);
        // The raw result is kept whole, and it is what counts.
        let (pointer, _, lines) = gate.ledger.keep_output(&all).map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&all).to_string();
        let v = json!({ "tool": t["name"], "exit_code": out.status.code(), "output": pointer, "lines": lines, "said": text.lines().filter(|l| !l.trim().is_empty()).take(25).collect::<Vec<_>>() });
        let _ = gate.ledger.add(senders::LIBRARY, kinds::VERDICT, json!({ "tool": t["name"], "program": program, "args": args, "exit_code": out.status.code(), "output": pointer }));
        results.push(v);
    }
    Ok(results)
}

/// What a change to the map is.
pub enum What<'a> {
    /// Steps on a card that exists.
    Steps(&'a Value),
    /// A new card, from its fields.
    NewCard(&'a Value),
    /// A new card whose whole text is given. Only a spec the user has agreed is kept this way, and only
    /// `plan::keep_spec` makes one: nothing the Orc can call reaches it, since whole text carries the front matter,
    /// and the front matter says who reviewed the card.
    SpecText(&'a str),
    /// The whole new text of a card, made by the Gate's own code and by nothing else: a chart's card, new or
    /// already there, or each card a part's new title is written on (`parts`). It is written as it is given, byte
    /// for byte: no step is applied to it and nothing in it is stamped, since either would change the ends of its
    /// lines.
    WholeText(&'a str),
    /// The card is taken off the map.
    Remove,
}

/// Whether a card's path, from the root of the cards, stays inside them. The Guard's own exactness rules decide:
/// no drive, no way up and out, no link that leads away.
pub fn inside(bundle: &Path, rel: &str) -> bool {
    rel.ends_with(".md") && !rel.ends_with("index.md") && fs::canonicalize(bundle).is_ok_and(|root| crate::guard::exact(&root, rel).is_ok())
}

/// A changed card's text, saying when it last changed and what wrote it, where it has the line for that. It does
/// not say anyone reviewed it.
pub(crate) fn stamped(text: &str) -> String {
    let stamp = format!("generated: {{ by: cope-gate/{}, at: {} }}", env!("CARGO_PKG_VERSION"), crate::clock::iso_now());
    match text.lines().position(|l| l.starts_with("generated:")) {
        Some(_) => text.lines().map(|l| if l.starts_with("generated:") { stamp.clone() } else { l.to_string() }).collect::<Vec<_>>().join("\n") + "\n",
        None => text.to_string(),
    }
}

/// One change to the map. `words` is what the user said.
pub fn change(shared: &Shared, card: &str, what: What, words: &str) -> Result<Value, String> {
    change_held(&mut crate::gate::lock(&shared), card, what, words)
}

/// Several cards changed in one act. `words` is what the user said.
pub fn change_set(shared: &Shared, cards: &[(&str, What)], words: &str) -> Result<Value, String> {
    change_set_held(&mut crate::gate::lock(&shared), cards, words)
}

/// The same change, on a Gate that is already held: for an act that makes a change to the map as a part of what
/// it does, under the one hold it was handed. It is the one-card case of a set.
pub fn change_held(gate: &mut Gate, card: &str, what: What, words: &str) -> Result<Value, String> {
    change_set_held(gate, &[(card, what)], words)
}

/// One card of a set, worked out and not yet written.
struct Made {
    name: String,
    rel: String,
    before: Option<String>,
    /// Its text once the change is made, and nothing where the card is removed.
    after: Option<String>,
    /// What the record keeps of it.
    asked: Value,
}

/// Make one card of a set in a folder of cards: write it as it is to be, or take it away.
fn put(folder: &Path, m: &Made) -> std::io::Result<()> {
    let at = folder.join(&m.rel);
    match &m.after {
        Some(text) => {
            if let Some(parent) = at.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(at, text)
        }
        None => fs::remove_file(at),
    }
}

/// A set of changes, on a Gate that is already held. All of them are made on one copy of the cards, the map's
/// checks are run on that copy, and only if they are met is any of it written: under one entry of the record.
pub fn change_set_held(gate: &mut Gate, cards: &[(&str, What)], words: &str) -> Result<Value, String> {
    change_set_on(gate, cards, words, false)
}

/// The same set, written on one condition in place of the map's checks all being met: that it adds no fault the map
/// did not already have. A fault the map has now stays, and is no reason to refuse; each fault the changed copy has
/// that the map has not (a problem the Gate's own reading of the map finds, or a check of the settings that fails on
/// the copy and did not fail on the map, or fails on it with something new to say) is a reason to write none of
/// the set, and the answer names each one under `would_add`.
pub fn change_set_held_adding_no_fault(gate: &mut Gate, cards: &[(&str, What)], words: &str) -> Result<Value, String> {
    change_set_on(gate, cards, words, true)
}

fn change_set_on(gate: &mut Gate, cards: &[(&str, What)], words: &str, no_new_fault: bool) -> Result<Value, String> {
    if words.trim().is_empty() {
        return Err("a change to the map needs the user's own words agreeing to it. The Orc does not change the map on its own account".into());
    }
    if cards.is_empty() {
        return Err("a change to the map names at least one card".into());
    }
    let one = cards.len() == 1;
    let bundle = cards::bundle(gate)?;
    let bundle = crate::paths::plain(&bundle);
    let by = format!("cope-gate/{}", env!("CARGO_PKG_VERSION"));
    // The title of a card that is on the map: a link to a story is written with the story's title.
    let titles = |card: &str| -> Option<String> {
        let at = cards::name(card).trim_start_matches('/').to_string();
        let text = if inside(&bundle, &at) { fs::read_to_string(bundle.join(&at)).ok()? } else { return None };
        cards::front(&text).0.get("title").and_then(|t| t.as_str()).map(String::from)
    };
    let mut made: Vec<Made> = Vec::new();
    for (card, what) in cards {
        let name = cards::name(card);
        let rel = name.trim_start_matches('/').to_string();
        if !inside(&bundle, &rel) {
            return Err(format!("{name} is not a card of this map that can be changed. An index is written by a tool"));
        }
        if made.iter().any(|m| m.name == name) {
            return Err(format!("{name} is named twice in the one change"));
        }
        let (steps, create): (Option<&Value>, Option<Value>) = match what {
            What::Steps(s) => (Some(*s), None),
            What::NewCard(c) => (None, Some((*c).clone())),
            What::SpecText(text) => (None, Some(json!({ "whole_text": text }))),
            What::WholeText(_) => (None, None),
            What::Remove => (None, None),
        };
        let before = fs::read_to_string(bundle.join(&rel)).ok();
        let after = match (what, &before) {
            (What::WholeText(text), _) => Some(text.to_string()),
            (What::SpecText(text), None) => Some(text.to_string()),
            (What::NewCard(c), None) => Some(new_card_on(c, &by, &titles)?),
            (What::SpecText(_) | What::NewCard(_), Some(_)) => return Err(format!("there is already a card at {name}")),
            (What::Steps(steps), Some(text)) => {
                let mut text = text.clone();
                for step in steps.as_array().cloned().unwrap_or_default() {
                    text = apply_on(&text, &step, &titles)?;
                }
                Some(stamped(&text))
            }
            (What::Remove, Some(_)) => None,
            (What::Steps(_) | What::Remove, None) => return Err(format!("there is no card at {name}")),
        };
        if after.is_some() && after == before {
            return Err(if one { "the change would leave the card as it is".to_string() } else { format!("the change would leave {name} as it is") });
        }
        let mut asked = json!({ "card": name, "steps": steps, "new_card": create });
        // A card whose whole text was made by the Gate is recorded with that text, as it is written.
        if let What::WholeText(text) = what {
            asked["whole_text"] = json!(text);
        }
        if after.is_none() {
            asked["removed"] = json!(true);
        }
        made.push(Made { name, rel, before, after, asked });
    }
    // One entry of the record holds the whole act. A change to one card is recorded as it always was.
    let proposal = if one {
        let mut p = made[0].asked.clone();
        p["users_words"] = json!(words);
        p
    } else {
        json!({ "cards": made.iter().map(|m| m.asked.clone()).collect::<Vec<_>>(), "users_words": words })
    };
    let named = json!(made.iter().map(|m| json!({ "card": m.name })).collect::<Vec<_>>());
    let n = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE, proposal).map_err(|e| e.to_string())?;
    // The changes are made on a copy, all of them, and the map's own checks are run on the copy.
    let scratch = gate.ledger.dir.join("scratch").join(n.to_string());
    let trial = scratch.join("cards");
    copy(&bundle, &trial).map_err(|e| format!("the cards could not be copied: {e}"))?;
    for m in &made {
        put(&trial, m).map_err(|e| e.to_string())?;
    }
    let mut results = tools(gate, "map_checks", &trial, &scratch)?;
    let tool_count = results.len();
    // Where no new fault is the condition: what the map has now, to be set against what the copy has.
    let was = if no_new_fault {
        let problems = if gate.settings["ontology_check"] == true { crate::ontology::check(&bundle).problems } else { Vec::new() };
        Some((problems, tools(gate, "map_checks", &bundle, &scratch)?))
    } else {
        None
    };
    let mut trial_problems: Vec<String> = Vec::new();
    // Whether the map still holds together, where the project's settings ask for that. The Gate reads the copy
    // itself: its parts, their connections and the stories that walk them.
    let mut still_open = Vec::new();
    if gate.settings["ontology_check"] == true {
        let found = crate::ontology::check(&trial);
        trial_problems = found.problems.clone();
        let exit_code = i32::from(!found.problems.is_empty());
        let _ = gate.ledger.add(senders::LIBRARY, kinds::VERDICT, json!({ "tool": "the map holds together", "program": "cope-gate ontology", "exit_code": exit_code, "problems": found.problems, "open": found.open.len() }));
        results.push(json!({ "tool": "the map holds together", "exit_code": exit_code, "said": found.problems }));
        still_open = found.open;
    }
    if results.is_empty() {
        let _ = fs::remove_dir_all(&scratch);
        return Err("the settings name no checks for the map, so no change to it can be shown to be sound".into());
    }
    if let Some((was_problems, was_tools)) = &was {
        let mut adds: Vec<Value> = trial_problems.iter().filter(|p| !was_problems.contains(p)).map(|p| json!({ "tool": "the map holds together", "said": [p] })).collect();
        for r in results[..tool_count].iter().filter(|r| r["exit_code"] != 0) {
            let before = was_tools.iter().find(|w| w["tool"] == r["tool"]).filter(|w| w["exit_code"] != 0);
            let (now, then) = (strings(&r["said"]), before.map(|w| strings(&w["said"])).unwrap_or_default());
            let new: Vec<String> = now.iter().filter(|l| !then.contains(l)).cloned().collect();
            if before.is_none() || !new.is_empty() {
                adds.push(json!({ "tool": r["tool"], "said": if new.is_empty() { now } else { new } }));
            }
        }
        if !adds.is_empty() {
            let _ = fs::remove_dir_all(&scratch);
            let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_REFUSED, json!({ "change": n, "cards": named, "would_add": adds }));
            return Ok(json!({ "applied": false, "cards": named, "why": "the set would add a fault the map did not have. Nothing was changed, on any of the cards.", "would_add": adds }));
        }
        results.retain(|r| r["exit_code"] == 0);
    }
    let failed: Vec<&Value> = if was.is_some() { Vec::new() } else { results.iter().filter(|r| r["exit_code"] != 0).collect() };
    if !failed.is_empty() {
        let _ = fs::remove_dir_all(&scratch);
        if one {
            let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_REFUSED, json!({ "change": n, "card": made[0].name }));
            return Ok(json!({ "applied": false, "card": made[0].name, "why": "the map's checks were not met with this change made. Nothing was changed.", "checks_not_met": failed }));
        }
        let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_REFUSED, json!({ "change": n, "cards": named }));
        return Ok(json!({ "applied": false, "cards": named, "why": "the map's checks were not met with these changes made. Nothing was changed, on any of the cards.", "checks_not_met": failed }));
    }
    // Met: the changes are made to the cards themselves, and the indexes are written again. Should one of them
    // not be written, those written before it are put back as they were, so that none of the act is left behind.
    for (i, m) in made.iter().enumerate() {
        if let Err(e) = put(&bundle, m) {
            for back in &made[..=i] {
                let _ = match &back.before {
                    Some(text) => fs::write(bundle.join(&back.rel), text),
                    None => fs::remove_file(bundle.join(&back.rel)),
                };
            }
            let _ = fs::remove_dir_all(&scratch);
            return Err(e.to_string());
        }
    }
    let _ = fs::remove_dir_all(&scratch);
    let spare = gate.ledger.dir.join("scratch");
    let afterwards = tools(gate, "after_map_change", &bundle, &spare)?;
    let checks_met = results.iter().map(|r| json!({ "tool": r["tool"], "output": r["output"] })).collect::<Vec<_>>();
    let afterwards = afterwards.iter().map(|r| json!({ "tool": r["tool"], "exit_code": r["exit_code"] })).collect::<Vec<_>>();
    let draft = |m: &Made| m.after.as_deref().is_some_and(|text| text.contains("\nstatus: draft\n"));
    if one {
        let m = &made[0];
        let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_APPLIED, json!({ "change": n, "card": m.name, "was": m.before.as_deref().map(hash), "is": m.after.as_deref().map(hash) }));
        let mut said = json!({
            "applied": true, "card": m.name, "new_card": m.before.is_none(),
            "checks_met": checks_met,
            "afterwards": afterwards,
            "still_open": still_open,
            "note": if draft(m) { "The card is still a draft. A change agreed in conversation is not the user reviewing the whole card." } else { "The card is kept as it now stands." },
        });
        if m.after.is_none() {
            said["removed"] = json!(true);
            said["note"] = json!("The card is off the map.");
        }
        return Ok(said);
    }
    let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_APPLIED, json!({ "change": n, "cards": made.iter().map(|m| json!({ "card": m.name, "was": m.before.as_deref().map(hash), "is": m.after.as_deref().map(hash) })).collect::<Vec<_>>() }));
    Ok(json!({
        "applied": true,
        "cards": made.iter().map(|m| json!({ "card": m.name, "new_card": m.before.is_none(), "removed": m.after.is_none() })).collect::<Vec<_>>(),
        "checks_met": checks_met,
        "afterwards": afterwards,
        "still_open": still_open,
        "note": if made.iter().any(draft) { "A card among them is still a draft. A change agreed in conversation is not the user reviewing a whole card." } else { "The cards are kept as they now stand." },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Ledger;
    use std::sync::{Arc, Condvar, Mutex};

    /// A project as setting one up leaves it: one card for the whole of it, checked as an ontology by the Gate.
    fn project(name: &str) -> (std::path::PathBuf, Shared) {
        let project = std::env::temp_dir().join(format!("cope-ontology-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&project);
        fs::create_dir_all(project.join("map")).unwrap();
        fs::write(project.join("map").join("project.md"), "---\ntype: Node\ntitle: \"Game\"\ndescription: \"A small game.\"\nkind: project\nstate: sketched\nstatus: draft\ngenerated: { by: test, at: 2026-11-22T00:00:00Z }\n---\n\n# Purpose\n\nA small game.\n\n# Behaviours\n\nNone decided yet.\n").unwrap();
        let ledger = Ledger::open(&project.join(".cope").join("gate")).unwrap();
        let gate = Gate::new(ledger, project.clone(), json!({ "cards": "map", "ontology_check": true, "map_checks": [], "after_map_change": [], "command_environment": [] }));
        (project, Arc::new((Mutex::new(gate), Condvar::new())))
    }

    // shows: librarian:map-holds-together, librarian:connections-as-rows, librarian:says-what-is-open
    #[test]
    fn a_map_is_worked_out_a_change_at_a_time_and_a_change_that_cannot_be_so_is_not_made() {
        let (project, shared) = project("worked-out");
        let said = "yes, that is right";
        let part = |card: &str, title: &str, purpose: &str| json!({ "card": card, "type": "Node", "title": title, "description": purpose, "part_of": "/project.md", "purpose": purpose });
        for (card, title, purpose) in [("/input.md", "Input", "Turns key presses into requests."), ("/inventory.md", "Inventory", "Holds what the player carries.")] {
            let made = change(&shared, card, What::NewCard(&part(card, title, purpose)), said).unwrap();
            assert_eq!(made["applied"], true, "{made}");
        }
        // A connection between two things that are not parts of the project is not made, and nothing changes.
        let before = fs::read_to_string(project.join("map").join("project.md")).unwrap();
        let no = change(&shared, "/project.md", What::Steps(&json!([{ "op": "add_connection", "from": "Shop", "to": "Bank", "carries": "Coins" }])), said).unwrap();
        assert_eq!(no["applied"], false, "{no}");
        assert!(no["checks_not_met"][0]["said"][0].as_str().unwrap().contains("neither is a part of Game"), "{no}");
        assert_eq!(fs::read_to_string(project.join("map").join("project.md")).unwrap(), before);
        // Two that are. The Gate names each, and the first behaviour takes the place of "None decided yet".
        let steps = json!([
            { "op": "add_connection", "from": "Player", "to": "Input", "carries": "Key presses" },
            { "op": "add_connection", "from": "Input", "to": "Inventory", "carries": "A request to pick up or drop" },
            { "op": "add_line", "section": "Behaviours", "new": "Runs at 60 frames a second." },
        ]);
        let made = change(&shared, "/project.md", What::Steps(&steps), said).unwrap();
        assert_eq!(made["applied"], true, "{made}");
        let card = fs::read_to_string(project.join("map").join("project.md")).unwrap();
        assert!(card.contains("| C1 | Player | Input | Key presses |\n| C2 | Input | Inventory | A request to pick up or drop |"), "{card}");
        assert!(card.contains("# Behaviours\n\n- Runs at 60 frames a second.\n") && !card.contains("None decided yet"), "{card}");
        // What is still open comes back with the change, for the Orc to take to the user.
        assert!(strings(&made["still_open"]).contains(&"No story walks Game yet.".to_string()), "{made}");

        // A story that jumps from the player to the inventory is not kept: no connection allows the step.
        let story = |steps: Value| json!({ "card": "/stories/picking-up.md", "type": "Story", "title": "Picking up an item", "description": "The player picks an item up.", "owned_by": "/project.md", "purpose": "Walk a pick-up from the key press to the inventory.", "steps": steps });
        let jump = story(json!([{ "who": "Player", "does": "Presses the pick-up key" }, { "who": "Inventory", "does": "Adds the item" }]));
        let no = change(&shared, "/stories/picking-up.md", What::NewCard(&jump), said).unwrap();
        assert_eq!(no["applied"], false, "{no}");
        assert!(no["checks_not_met"][0]["said"][0].as_str().unwrap().contains("nothing connects Player and Inventory"), "{no}");
        assert!(!project.join("map").join("stories").join("picking-up.md").exists());
        // The story that goes through Input walks, and is kept.
        let walk = story(json!([{ "who": "Player", "does": "Presses the pick-up key" }, { "who": "Input", "does": "Turns it into a request" }, { "who": "Inventory", "does": "Adds the item" }]));
        let yes = change(&shared, "/stories/picking-up.md", What::NewCard(&walk), said).unwrap();
        assert_eq!(yes["applied"], true, "{yes}");
        assert_eq!(strings(&yes["still_open"]), ["No journey is written yet.", "Input has no behaviours yet.", "Inventory has no behaviours yet."]);
        // Each reading of the map is in the record as a raw result, as a tool's would be.
        let verdicts = crate::gate::lock(&shared).ledger.entries().iter().filter(|e| e["kind"] == kinds::VERDICT && e["body"]["tool"] == "the map holds together").count();
        assert_eq!(verdicts, 6);
        let _ = fs::remove_dir_all(&project);
    }

    // shows: librarian:connections-as-rows
    #[test]
    fn a_connection_is_a_row_the_gate_names_and_a_name_is_never_used_twice() {
        let card = "---\ntype: Node\ntitle: \"Game\"\n---\n\n# Purpose\n\nA small game.\n";
        let add = |text: &str, from: &str, to: &str| apply(text, &json!({ "op": "add_connection", "from": from, "to": to, "carries": "Something" })).unwrap();
        let two = add(&add(card, "A", "B"), "B", "C");
        assert!(two.ends_with("# Connections\n\n| Id | From | To | Carries |\n|---|---|---|---|\n| C1 | A | B | Something |\n| C2 | B | C | Something |"), "{two}");
        let one = apply(&two, &json!({ "op": "remove_connection", "id": "C1" })).unwrap();
        assert!(!one.contains("| C1 |") && one.contains("| C2 | B | C | Something |"));
        assert!(add(&one, "C", "D").contains("| C3 | C | D | Something |"), "the name after the highest there is");
        assert!(apply(&one, &json!({ "op": "remove_connection", "id": "C9" })).is_err());
        assert!(apply(card, &json!({ "op": "add_connection", "from": "A | B", "to": "C", "carries": "x" })).is_err(), "a bar would make a column of its own");
    }

    #[test]
    fn a_card_named_outside_the_map_is_not_one_that_can_be_changed() {
        let map = std::env::temp_dir().join(format!("cope-map-{}", std::process::id()));
        let _ = fs::remove_dir_all(&map);
        fs::create_dir_all(map.join("gate")).unwrap();
        assert!(inside(&map, "gate/guard.md"));
        assert!(inside(&map, "new/place/card.md"), "a card that is not there yet, in a folder that is not there yet");
        for outside in ["C:/Windows/x.md", "c:x.md", "../x.md", "gate/../../x.md", "//server/share/x.md", "gate/index.md", "gate/guard.txt", ""] {
            assert!(!inside(&map, outside), "{outside:?} must be refused");
        }
        let _ = fs::remove_dir_all(&map);
    }
}
