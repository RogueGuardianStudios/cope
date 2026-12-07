//! What the frontend reads. Every answer here is made from what is kept at the moment it is asked for: the
//! cards, the tickets, the log, the settings. Nothing is held for the page, and nothing here changes anything.

use crate::names::{kinds};
use crate::gate::Gate;
use crate::{cards, dispatch, engine, land, net, orc, playbook, setup};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::cards::{front, walk};

/// Every card of the project's map, without its text: what a list, a graph or a wiki's contents needs.
pub fn all_cards(gate: &Gate) -> Value {
    let Ok(bundle) = cards::bundle(gate) else { return json!({ "cards": [], "why": "the project has no cards folder" }) };
    let mut found = Vec::new();
    walk(&bundle, &bundle, &mut found);
    // The parts of a map brought in that have no tie of their own yet (spec 07, C7).
    let waiting: Vec<String> = crate::bringin::not_yet_ported(&bundle).into_iter().map(|(card, _)| card).collect();
    let list: Vec<Value> = found
        .iter()
        .map(|(path, text)| {
            let (f, body) = front(text);
            let get = |k: &str| f.get(k).cloned().unwrap_or(Value::Null);
            let verified = f.get("verified").and_then(|v| v.as_str()).unwrap_or("");
            // OKF's trust tiers: nobody has confirmed it, a process has, or a person has.
            let trust = if verified.contains("human:") { "human-reviewed" } else if verified.is_empty() { "unverified" } else { "machine-confirmed" };
            json!({
                "path": path, "type": get("type"), "title": get("title"), "description": get("description"),
                "status": f.get("status").cloned().unwrap_or(json!("stable")), "state": get("state"), "trust": trust,
                "kind": get("kind"), "nature": get("nature"), "level": get("level"), "part_of": get("part_of"),
                "links": cards::links(&body),
                "not_yet_ported": waiting.contains(path),
            })
        })
        .collect();
    json!({ "cards": list })
}

pub fn one_card(gate: &Gate, path: &str) -> Result<Value, String> {
    let bundle = cards::bundle(gate)?;
    let name = cards::name(path);
    let text = cards::read(&bundle, &name)?;
    let (f, body) = front(&text);
    Ok(json!({ "path": name, "front": f, "body": body }))
}

fn guidance(gate: &Gate) -> Value {
    let Ok((book, _)) = playbook::in_force(&gate.project, &gate.settings) else { return Value::Null };
    let (f, _) = front(&fs::read_to_string(book.join("PLAYBOOK.md")).unwrap_or_default());
    let mut roles = Vec::new();
    if let Ok(read) = fs::read_dir(&book) {
        let mut branches: Vec<_> = read.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        branches.sort();
        for branch in branches {
            let mut files: Vec<_> = fs::read_dir(&branch).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default();
            files.sort();
            for file in files {
                let (rf, _) = front(&fs::read_to_string(&file).unwrap_or_default());
                if let Some(role) = rf.get("role").and_then(|v| v.as_str()) {
                    roles.push(json!({ "role": role, "branch": branch.file_name().unwrap().to_string_lossy(), "tier": rf.get("tier"), "writing": rf.get("writing"), "worktree": rf.get("worktree") }));
                }
            }
        }
    }
    json!({
        "playbook": { "name": f.get("name"), "version": f.get("version"), "roles": roles },
    })
}

/// The role in a slot, as its agent profile, what it returns, and the hash its guidance is known by. A task names
/// its guidance by the same hash, so what a Runner was given can be matched to what the PlayBook says now.
fn role_of(book: &Path, role: &str) -> Value {
    match playbook::load(book, role) {
        Ok(r) => {
            let mut v = json!({
                "role": r.name, "session": r.session, "needs": r.needs, "guidance_hash": dispatch::words_hash(&r.guidance),
                "refused": playbook::refused(&r).map(|(rule, why)| format!("{rule}: {why}")),
            });
            v.as_object_mut().unwrap().extend(role_facts(&r));
            v
        }
        Err(why) => json!({ "role": role, "why": why }),
    }
}

/// A role's own facts, under the keys and in the shapes both the slot's role and one role's words give: its tier, what
/// it may write (`writing`, `worktree`), its tools and what it returns. Made from the loaded role, nothing else read.
fn role_facts(r: &playbook::Role) -> Map<String, Value> {
    match json!({ "tier": r.tier, "writing": r.writing, "worktree": r.worktree, "tools": r.tools, "returns": r.returns }) {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

/// The project's PlayBook as the page draws it: each agent pattern, what reading it as a net found, the role in
/// each slot, and the work that has moved through it. The work is read from the tokens in the log, so a step is
/// shown whether or not the Gate still holds it.
pub fn playbooks(gate: &Gate) -> Value {
    let Ok((book, _)) = playbook::in_force(&gate.project, &gate.settings) else { return json!({ "patterns": [], "kept": [], "why": "the settings name no PlayBook" }) };
    let (f, _) = front(&fs::read_to_string(book.join("PLAYBOOK.md")).unwrap_or_default());

    // Every step there has been, oldest first, with its tokens in the order they were written. The tokens are read
    // from the index views of the token entries: no byte of the record is read.
    let mut order: Vec<String> = Vec::new();
    let mut trails: HashMap<String, Vec<Value>> = HashMap::new();
    for e in gate.ledger.select_views(&crate::ledger::Query::all().kind(kinds::TOKEN)) {
        let Some(step) = e["session"].as_str() else { continue };
        if !trails.contains_key(step) {
            order.push(step.to_string());
        }
        // A view holds every field of a token but its details, which is what the page draws.
        let mut token = e["body"].clone();
        token["n"] = e["n"].clone();
        token["when"] = e["when"].clone();
        trails.entry(step.to_string()).or_default().push(token);
    }
    let steps_of = |pattern: &str| -> Vec<Value> {
        order.iter().filter(|s| trails[*s][0]["pattern"] == pattern).map(|s| {
            let trail = &trails[s];
            let last = &trail[trail.len() - 1];
            // A step that waits for the user's word stands on the words it waits on, as its last token says.
            let outcome = if last["then"]["wait"].is_string() { last["then"]["wait"].clone() } else { last["then"]["end"].clone() };
            let held = gate.runs.get(s);
            // Where the work is: what the Gate holds says. Where it holds nothing, what the last token set going.
            let working = match held {
                Some(run) => json!(run.waiting),
                None if !outcome.is_null() => json!([]),
                None if last["then"]["resume"].is_string() => json!([last["then"]["resume"]]),
                None => last["then"]["start"].clone(),
            };
            json!({
                "step": s, "ticket": trail[0]["ticket"], "pattern_hash": trail[0]["pattern_hash"], "outcome": outcome, "why": last["why"],
                "working": working, "sessions": held.map(|run| json!(run.sessions)).unwrap_or_else(|| last["sessions"].clone()),
                "rounds_left": held.map(|run| json!(run.counts)).unwrap_or_else(|| last["rounds_left"].clone()),
                // Under way by its tokens, and not held: the Gate was started again and has not read it back.
                "not_held": outcome.is_null() && held.is_none(),
                "tokens": trail,
            })
        }).collect()
    };

    let patterns: Vec<Value> = engine::names(&book).iter().map(|name| {
        let (card, _) = front(&fs::read_to_string(book.join("patterns").join(format!("{name}.md"))).unwrap_or_default());
        let mut p = json!({ "name": name, "title": card.get("title"), "description": card.get("description"), "steps": steps_of(name) });
        match engine::read_file(&book, name) {
            Err(why) => {
                p["sound"] = json!(false);
                p["problems"] = json!([why]);
            }
            Ok(def) => {
                let mut problems = engine::check(&def);
                if problems.is_empty() {
                    // Well formed, so it can be read as a net, and drawn as one.
                    let reading = net::read(&def);
                    p["states"] = json!(reading.states);
                    p["ends"] = json!(reading.ends);
                    p["longest"] = json!(reading.longest);
                    problems = reading.problems;
                }
                p["sound"] = json!(problems.is_empty());
                p["problems"] = json!(problems);
                p["hash"] = json!(engine::hash_of(&def));
                p["counts"] = def["counts"].as_object().into_iter().flatten().map(|(count, key)| (count.clone(), json!({ "setting": key, "value": key.as_str().map(|k| gate.settings[k].clone()) }))).collect::<Map<String, Value>>().into();
                p["roles"] = def["slots"].as_object().into_iter().flatten().filter_map(|(slot, s)| s["role"].as_str().map(|role| (slot.clone(), role_of(&book, role)))).collect::<Map<String, Value>>().into();
                p["def"] = def;
            }
        }
        p
    }).collect();
    json!({ "playbook": { "name": f.get("name"), "version": f.get("version") }, "patterns": patterns })
}

/// Every role of the PlayBook in force as the Dispatcher would load it (the layers laid, by `in_force` and `load`'s
/// own reading): each card of the PlayBook that says it is a role, whether a pattern's slot names it or none does, and
/// each role a slot names. Each role card is read once, and nothing else but the pattern cards for their slots. Sorted
/// by name. Made from what is kept, with no hold on the Gate.
fn all_roles(project: &Path, settings: &Value) -> Vec<(String, Result<playbook::Role, String>)> {
    let Ok((book, _)) = playbook::in_force(project, settings) else { return Vec::new() };
    let mut roles = playbook::roles(&book);
    for pattern in engine::names(&book) {
        let Ok(def) = engine::read_file(&book, &pattern) else { continue };
        for (_, slot) in def["slots"].as_object().into_iter().flatten() {
            if let Some(role) = slot["role"].as_str().filter(|r| !roles.iter().any(|(n, _)| n == r)) {
                roles.push((role.to_string(), playbook::load(&book, role)));
            }
        }
    }
    roles.sort_by(|a, b| a.0.cmp(&b.0));
    roles
}

/// The list of roles the PlayBook answer holds: `[ { role, guidance_hash } | { role, why } ]`, with no role's words.
pub fn role_list(project: &Path, settings: &Value) -> Value {
    all_roles(project, settings).into_iter().map(|(name, r)| match r {
        Ok(r) => json!({ "role": name, "guidance_hash": dispatch::words_hash(&r.guidance) }),
        Err(why) => json!({ "role": name, "why": why }),
    }).collect::<Vec<Value>>().into()
}

/// The stages of the First Contact of the PlayBook in force, as `firstcontact::procedure` reads them to run First Contact
/// (the same reading, the same order): `{ "stages": [ { name, role } ] }`, `role` null for a stage that names none, or
/// `{ "why": words }` in the words First Contact gives when started and the PlayBook cannot give it. No card text.
/// Made from what is kept, with no hold on the Gate.
pub fn first_contact_stages(project: &Path, settings: &Value) -> Value {
    let read = playbook::in_force(project, settings).and_then(|(book, _)| crate::firstcontact::procedure(&book));
    match read {
        Ok(def) => {
            let stages: Vec<Value> = def["stages"].as_array().into_iter().flatten().map(|s| json!({ "name": s["name"], "role": s["role"].as_str().filter(|r| !r.is_empty()) })).collect();
            json!({ "stages": stages })
        }
        Err(why) => json!({ "why": why }),
    }
}

/// One role's words, as the Dispatcher hands them to a Runner, found by equality with a name in the list above, and
/// the hash they are known by. A name that is no role of the list is refused and nothing is read for it.
pub fn role_words(project: &Path, settings: &Value, asked: &str) -> Result<Value, String> {
    if asked.is_empty() || asked.contains(['/', '\\', ':', '\0']) || asked.contains("..") {
        return Err("a role is asked for by its name, and a name is not a path".to_string());
    }
    let all = all_roles(project, settings);
    let (name, found) = all.into_iter().find(|(n, _)| n == asked).ok_or_else(|| format!("there is no role called {:?} in the PlayBook in force", crate::page::shown(asked)))?;
    match found {
        Ok(r) => {
            let mut v = json!({ "role": name, "words": r.guidance, "guidance_hash": dispatch::words_hash(&r.guidance) });
            v.as_object_mut().unwrap().extend(role_facts(&r));
            Ok(v)
        }
        Err(why) => Ok(json!({ "role": name, "why": why })),
    }
}

/// Every PlayBook there is, as the page lists it: each one's front card and the places of its cards, and no card's
/// text, and in words what is wrong where two folders give the same PlayBook name (else null). Made from what the
/// project and the settings are, with no hold on the Gate: the folders beside the PlayBook the settings name are
/// listed and each front card is read once. Nothing is copied. A front card or a card a layer supplies is the one
/// listed, as the Orc is given it when work is started.
pub fn kept_playbooks(project: &Path, settings: &Value) -> (Vec<Value>, Value) {
    let all = playbook::kept(project, settings).unwrap_or_default();
    let list = all.iter().map(|k| {
        // A front card may write a value in double quotes, as a description is; the quotes are not part of the words.
        let said = |key: &str| k.front.get(key).filter(|v| !v.is_empty()).map(|v| v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(v).to_string());
        json!({
            "name": k.name, "version": said("version"), "state": said("state"), "description": said("description"),
            "method": k.method, "named_by_settings": k.named_by_settings, "cards": k.places,
        })
    }).collect();
    let mut twice: Vec<String> = Vec::new();
    for k in &all {
        if all.iter().filter(|o| o.name == k.name).count() > 1 && !twice.contains(&k.name) {
            twice.push(k.name.clone());
        }
    }
    let note = if twice.is_empty() { Value::Null } else { json!(format!("More than one folder gives the PlayBook name {}, so a card of it is not read until each has its own name.", twice.join(", "))) };
    (list, note)
}

/// One card of one PlayBook, by its place, with the layers laid as when the Orc starts work by that PlayBook. The
/// PlayBook is found by its name among those listed and the card by its place among the places listed for it: no path
/// is made from what was asked for, and nothing is read until both are found. Two folders that give one name are
/// refused, and neither is read. Made with no hold on the Gate.
pub fn playbook_card(project: &Path, settings: &Value, playbook_name: &str, place: &str) -> Result<Value, String> {
    let all = playbook::kept(project, settings)?;
    let found: Vec<&playbook::Kept> = all.iter().filter(|k| k.name == playbook_name && !k.name.is_empty()).collect();
    let book = match found.as_slice() {
        [one] => one,
        [] => return Err(format!("there is no PlayBook called {:?}. Those there are: {}", crate::page::shown(playbook_name), all.iter().map(|k| k.name.as_str()).collect::<Vec<_>>().join(", "))),
        _ => return Err(format!("more than one folder gives the PlayBook name {:?}, so no card of it is read until each has its own name", crate::page::shown(playbook_name))),
    };
    let card = book.places.iter().find(|p| p.as_str() == place).ok_or_else(|| format!("the {} PlayBook has no card at {:?}. A card is asked for by its place in the PlayBook, as the list of its cards gives it", book.name, crate::page::shown(place)))?;
    let (laid, _) = playbook::named(project, settings, &book.name)?;
    let text = fs::read_to_string(laid.join(card)).map_err(|e| format!("the card could not be read: {e}"))?;
    let version = book.front.get("version").filter(|v| !v.is_empty());
    Ok(json!({ "playbook": book.name, "version": version, "card": card, "text": text }))
}

/// The projects COPE has been started on, kept at the user's COPE base.
pub fn remember(project: &Path, goal: &Value) {
    let Some(file) = setup::base().map(|b| b.join("projects.json")) else { return };
    let mut list: Vec<Value> = fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let here = project.to_string_lossy().to_string();
    list.retain(|p| p["path"].as_str().map(|s| !s.eq_ignore_ascii_case(&here)).unwrap_or(false));
    list.insert(0, json!({ "path": here, "name": project.file_name().map(|n| n.to_string_lossy().to_string()), "goal": goal, "last_started": crate::clock::iso_now() }));
    let _ = fs::write(&file, serde_json::to_string_pretty(&list).unwrap_or_default());
}

fn projects(gate: &Gate) -> Vec<Value> {
    let here = gate.project.to_string_lossy().to_string();
    let list: Vec<Value> = setup::base().and_then(|b| fs::read_to_string(b.join("projects.json")).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    list.into_iter().map(|mut p| { p["this_one"] = json!(p["path"].as_str().map(|s| s.eq_ignore_ascii_case(&here)).unwrap_or(false)); p }).collect()
}

/// Everything the page shows that is not a card: where things stand, the plan, the guidance, the projects.
pub fn state(gate: &Gate) -> Value {
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "name": gate.project.file_name().map(|n| n.to_string_lossy().to_string()),
        "situation": orc::situation(gate),
        // Each open decision ticket's question, type and cards by its id, beside `situation`'s list and not in it.
        // Where the store cannot be read it is null, and `situation` says so.
        "decision_questions": crate::decisions::open_questions(gate).ok(),
        "standing": land::standing(gate).unwrap_or(Value::Null),
        "tickets": gate.tickets.list().unwrap_or_default(),
        "tickets_could_not_be_read": gate.tickets.list().err(),
        "guidance": guidance(gate),
        // Every setting the project's file holds, each key with its value, grants as the commands themselves. A setting
        // the file does not hold is not in it. The old `guidance` part stays beside it while the page still draws from it.
        "settings": if gate.settings.is_object() { gate.settings.clone() } else { json!({}) },
        "projects": projects(gate),
        "has_map_page": gate.settings["page"]["program"].is_string(),
    })
}

/// Where things stand, in brief: what the Orc is told, and what has landed and is not yet in the project.
pub fn standing_now(gate: &Gate) -> Value {
    json!({ "situation": orc::situation(gate), "standing": land::standing(gate).unwrap_or(Value::Null) })
}

/// The newest entries of the record, each cut down to what a list shows. Read from what the Ledger holds in memory:
/// the short lines of its newest 300, the index views of those, and a count. No byte of the record is read.
pub fn record(gate: &Gate) -> Value {
    use crate::ledger::Query;
    let total = gate.ledger.select_count(&Query::all());
    let shorts = gate.ledger.short_lines();
    let newest = gate.ledger.select_views(&Query::all().newest(shorts.len()));
    // Spec 07, B6: an entry that holds a report not yet screened, or a screener's task, is named as withheld, with
    // nothing of it. It is judged from the index views of the tasks, which hold who was given the program's own
    // tools and who screens whom, and from the views of the entries listed.
    let mut judged = gate.ledger.select_views(&Query::all().kind(kinds::TASK));
    judged.extend(newest.iter().filter(|v| v["kind"] != kinds::TASK).cloned());
    let shown: std::collections::HashSet<u64> = crate::research::without_unscreened(&judged).iter().filter_map(|v| v["n"].as_u64()).collect();
    let list: Vec<Value> = newest.iter().rev().zip(shorts.iter()).map(|(e, short)| {
        let held = !shown.contains(&short.n);
        let brief = if held { crate::names::WITHHELD_UNSCREENED.to_string() } else { short.brief.clone() };
        json!({ "n": e["n"], "when": e["when"], "session": e["session"], "kind": e["kind"], "brief": brief })
    }).collect();
    json!({ "total": total, "entries": list })
}

/// One entry of the record by its number, for the page's side panel. `asked` is the text the number is asked as.
/// The entry is read whole through the index: its own line and its side files, with large texts put back as the
/// Ledger puts them back for every whole-entry read. An entry the record list would name as withheld (a report not yet
/// screened, or a screener's task, spec 07 B6) is judged the same way, from the index views, and is sent as
/// `withheld` with nothing of it, and is not read. `before` and `after` are the numbers of the entries next to it in
/// the same session (null where there is none), from the views, which read no byte of the record.
pub fn record_entry(gate: &Gate, asked: &str) -> Result<Value, String> {
    use crate::ledger::Query;
    let n: u64 = asked.trim().parse().map_err(|_| format!("the record entry is asked for by its number, and {asked:?} is not a number"))?;
    let view = gate.ledger.index_view(n).ok_or_else(|| format!("the record has no entry {n}. It has {} entries", gate.ledger.select_count(&Query::all())))?;
    let session = view["session"].as_str().unwrap_or("");
    let mine = gate.ledger.select_views(&Query::all().session(session));
    let at = mine.iter().position(|v| v["n"].as_u64() == Some(n));
    let number = |i: Option<usize>| i.and_then(|i| mine.get(i)).map_or(Value::Null, |v| v["n"].clone());
    let (before, after) = (number(at.and_then(|i| i.checked_sub(1))), number(at.map(|i| i + 1)));
    let mut judged = gate.ledger.select_views(&Query::all().kind(kinds::TASK));
    if view["kind"] != kinds::TASK {
        judged.push(view.clone());
    }
    let held = !crate::research::without_unscreened(&judged).iter().any(|v| v["n"].as_u64() == Some(n));
    if held {
        return Ok(json!({ "n": n, "when": view["when"], "session": view["session"], "kind": view["kind"], "withheld": crate::names::WITHHELD_UNSCREENED, "before": before, "after": after }));
    }
    let entry = gate.ledger.entry(n).ok_or_else(|| format!("the record has no entry {n} that can be read"))?;
    Ok(json!({ "n": n, "when": entry["when"], "session": entry["session"], "kind": entry["kind"], "body": entry["body"], "before": before, "after": after }))
}
