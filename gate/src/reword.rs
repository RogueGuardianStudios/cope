//! Changing a ticket's words on the user's word, which is the approval of the change (spec 07, E2). A ticket's
//! title, what it delivers, its checks, its file paths and the cards it points at can be changed until a Runner has
//! started on it: while it is proposed, waiting or ready, with no Runner's session open on it and none being started
//! on it, as the record shows from the Gate's asking for a Runner until its session is added. What it waits on
//! cannot be changed. The ticket as it would be is put to the same tests the plan's proposing puts a ticket to, the
//! one finder of programs among them, and where one fails nothing is changed. The record keeps the old words, the
//! new words and the user's.

use crate::gate::{lock, strings, Shared};
use crate::names::{kinds, senders, states};
use serde_json::{json, Value};

/// What the Orc asked: the ticket by name, each of the five things it is to have instead where it was given, and the
/// user's words.
pub struct Asked<'a> {
    pub ticket: &'a str,
    pub title: Option<&'a str>,
    pub delivers: Option<&'a str>,
    pub checks: Option<Vec<Value>>,
    pub paths: Option<Vec<String>>,
    pub cards: Option<Vec<String>>,
    pub users_words: Option<&'a str>,
}

/// The askings for a Runner, on `ticket` where one is named and on any where none is, that nothing has followed
/// yet: since the Gate last started, the record holds the asking, no session takes its number in its name, and no
/// entry says its start failed. `sessions` are the names of the sessions the Gate holds, open or closed.
pub(crate) fn being_started(entries: &[Value], sessions: &[String], ticket: Option<&str>) -> Vec<u64> {
    let since = entries.iter().rev().find(|e| e["kind"] == kinds::START).and_then(|e| e["n"].as_u64()).unwrap_or(0);
    let failed: Vec<u64> = entries.iter().filter(|e| e["kind"] == kinds::RUNNER_NOT_STARTED).flat_map(|e| e["body"]["asked"].as_array().cloned().unwrap_or_default()).filter_map(|n| n.as_u64()).collect();
    entries.iter()
        .filter(|e| e["kind"] == kinds::RUNNER_ASKED_FOR && ticket.is_none_or(|t| e["body"]["ticket"] == t))
        .filter_map(|e| e["n"].as_u64())
        .filter(|n| *n > since && !failed.contains(n) && !sessions.iter().any(|id| id.ends_with(&format!("-{n}"))))
        .collect()
}

/// The act. See the top of this file.
pub fn reword(shared: &Shared, asked: &Asked) -> Result<Value, String> {
    let mut g = lock(shared);
    let name = asked.ticket;
    let Some(words) = asked.users_words.filter(|w| !w.trim().is_empty()) else {
        return Err("a ticket's words are changed only on the user's word, which is the approval of the change, and none was given. Nothing was changed".into());
    };
    let all = g.tickets.list()?;
    let Some(old) = all.iter().find(|t| t["name"] == name).cloned() else {
        return Err(format!("{name} is not a ticket that builds, and only such a ticket's words are changed. Nothing was changed"));
    };
    // Only until a Runner has started on it: proposed, waiting or ready, with no Runner's session open on it and none
    // being started on it. The Gate is held from here to the change, so no session is added in between.
    let state = old["state"].as_str().unwrap_or("");
    if ![states::PROPOSED, states::BLOCKED, states::READY].contains(&state) {
        return Err(format!("{name} is {state}, and a ticket's words are changed only until a Runner has started on it. Nothing was changed"));
    }
    let mut on: Vec<String> = g.sessions.values().filter(|s| !s.closed && s.ticket.as_deref() == Some(name)).map(|s| s.id.clone()).collect();
    if !on.is_empty() {
        on.sort();
        return Err(format!("a Runner has started on {name}: {}. A ticket's words are changed only until then. Nothing was changed", on.join(", ")));
    }
    // A Runner being started on it has started too. The Gate's start reads the ticket without holding the Gate, and
    // adds the session and claims the ticket later, so in between only the record says it is under way.
    let ids: Vec<String> = g.sessions.values().map(|s| s.id.clone()).collect();
    let starting = being_started(&g.ledger.select_entries(&crate::ledger::Query::all().kinds(&[kinds::START, kinds::RUNNER_NOT_STARTED, kinds::RUNNER_ASKED_FOR])), &ids, Some(name));
    if !starting.is_empty() {
        return Err(format!("a Runner is being started on {name}, asked for in the record's entry {}. A ticket's words are changed only until a Runner has started on it; once that start has failed, or its session has closed, they can be. Nothing was changed", starting.iter().map(u64::to_string).collect::<Vec<_>>().join(", ")));
    }
    let spec = old["spec"].as_str().unwrap_or("").to_string();
    let title = asked.title.map(str::to_string).unwrap_or_else(|| old["title"].as_str().unwrap_or("").to_string());
    let delivers = asked.delivers.map(str::to_string).unwrap_or_else(|| old["delivers"].as_str().unwrap_or("").to_string());
    let checks = asked.checks.clone().unwrap_or_else(|| old["checks"].as_array().cloned().unwrap_or_default());
    let paths = asked.paths.clone().unwrap_or_else(|| strings(&old["paths"]));
    let pointers: Vec<String> = match &asked.cards {
        Some(cards) => std::iter::once(spec.clone()).chain(cards.iter().filter(|c| c.ends_with(".md") && **c != spec).cloned()).collect(),
        None => strings(&old["pointers"]),
    };
    // The same tests the plan's proposing puts a ticket to, the one finder of programs among them, on the ticket as
    // it would be. What it waits on is not changed and was put to them when it was proposed.
    let settings = g.settings.clone();
    let changed = json!({ "title": title, "delivers": delivers, "checks": checks, "paths": paths, "blocked_by": [] });
    let spec_there = !spec.is_empty() && crate::cards::bundle(&g).is_ok_and(|bundle| crate::cards::read(&bundle, &spec).is_ok());
    let (mut problems, resolved) = crate::plan::check(std::slice::from_ref(&changed), &spec, spec_there, &|program: &str| crate::plan::full_path(&settings, program));
    // No two tickets of one plan have one title. A withdrawn ticket's title is free, as it is for a new plan.
    let trimmed = title.trim();
    if !trimmed.is_empty() && all.iter().any(|t| t["name"] != name && t["plan"] == old["plan"] && t["state"] != states::WITHDRAWN && t["title"].as_str().map(str::trim) == Some(trimmed)) {
        problems.push(format!("\"{trimmed}\": another ticket has the same title"));
    }
    if !problems.is_empty() {
        return Err(format!("the changed ticket does not meet the tests a plan's proposing puts a ticket to, so nothing was changed: {}", problems.join("; ")));
    }
    let resolved = resolved.into_iter().next().unwrap_or_default();
    // COPE's own block on the ticket is told again whole, with what it waits on as it was; then its title and what it
    // delivers. Where the second fails, the block is put back as it was, so nothing is left half changed.
    let block = |checks: &Value, paths: &Value, pointers: &Value| json!({ "checks": checks, "paths": paths, "pointers": pointers, "spec": old["spec"], "plan": old["plan"], "blocked_by": old["blocked_by"] });
    let new_words = json!({ "title": trimmed, "delivers": delivers, "checks": resolved, "paths": paths, "cards": pointers });
    let old_words = json!({ "title": old["title"], "delivers": old["delivers"], "checks": old["checks"], "paths": old["paths"], "cards": old["pointers"] });
    g.tickets.set(name, &block(&new_words["checks"], &new_words["paths"], &new_words["cards"]))?;
    if let Err(why) = g.tickets.reword(name, trimmed, &delivers) {
        let back = g.tickets.set(name, &block(&old["checks"], &old["paths"], &old["pointers"]));
        return Err(format!("{name}'s title and what it delivers could not be changed: {why}. {}", match back {
            Ok(()) => "Its checks, paths and cards were put back as they were, so nothing was changed".to_string(),
            Err(e) => format!("Its checks, paths and cards could not be put back as they were ({e}): they are the new ones"),
        }));
    }
    g.ledger.add(senders::TRACKER, kinds::TICKET_WORDS_CHANGED, json!({ "ticket": name, "users_words": words, "old": old_words, "new": new_words })).map_err(|e| format!("{name} was changed, and the change could not be recorded: {e}"))?;
    Ok(json!({ "changed": true, "ticket": name, "old": old_words, "new": new_words }))
}
