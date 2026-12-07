//! The Tracker's acts on decision tickets: what is done with an open question that is kept beside the tickets
//! that build.
//!
//! Each act is handed the Gate itself, already held, so that the Orc's tools and the Gate's own code call the
//! same thing, with the same refusals and the same entries in the record. One that writes is handed the Gate to
//! change. One that only reads is handed it by shared reference, and writes nothing.
//!
//! A ticket is named in a call by the id the store gave it. Everything an act gives back holds the ticket's name
//! beside that id, so that nobody has to call a ticket by a bare id.

use crate::gate::Gate;
use crate::names::{decision_types, kinds, senders, standings};
use crate::tracker::is_decision;
use serde_json::{json, Value};

/// What is given to have a decision ticket written.
pub struct Asked<'a> {
    /// The words a person calls it by.
    pub name: &'a str,
    /// The one question, stated sharply.
    pub question: &'a str,
    /// The type asked for. Where none is asked for, it is of the one type there is.
    pub kind: Option<&'a str>,
    /// The cards it came from, in the order they are to be kept.
    pub cards: &'a [String],
    /// The ids of the tickets it waits on, decision tickets or tickets that build.
    pub waits_on: &'a [String],
    /// The user's words agreeing to it, unchanged.
    pub users_words: &'a str,
}

// carries out: tracker:decision-tickets
/// One decision ticket, whole, by the id the store gave it: its name, its question, its type, the cards it came
/// from in the order given, what it waits on, where it stands, and its answer once it is settled. What it waits
/// on is given with each one's name beside its id: a decision ticket's name, or the title of a ticket that
/// builds. An id nobody knows is refused, and so is a ticket that builds, each in words of its own.
pub fn read(gate: &Gate, id: &str) -> Result<Value, String> {
    let found = gate.tickets.get(id)?;
    if !is_decision(&found) {
        return Err(format!("\"{}\" ({id}) is a ticket that builds, and not a decision ticket", found["title"].as_str().unwrap_or("")));
    }
    let (builds, decided) = (gate.tickets.list()?, gate.tickets.decisions()?);
    let name_of = |on: &Value| builds.iter().find(|t| t["name"] == *on).map(|t| t["title"].clone()).or_else(|| decided.iter().find(|d| d["id"] == *on).map(|d| d["name"].clone()));
    let mut whole = json!({
        "id": found["id"], "name": found["name"], "question": found["question"], "type": found["type"], "cards": found["cards"],
        "waits_on": found["waits_on"].as_array().into_iter().flatten().map(|on| json!({ "id": on, "name": name_of(on) })).collect::<Vec<_>>(),
        "standing": found["standing"],
    });
    if let Some(answer) = found.get("answer") {
        whole["answer"] = answer.clone();
    }
    // Only a ticket that belongs to a chart says so, by the chart's card.
    if let Some(chart) = found.get("chart") {
        whole["chart"] = chart.clone();
    }
    Ok(whole)
}

/// What a ticket of either kind is called, by its id, as the store's two readings of many gave them: the title of
/// a ticket that builds, or a decision ticket's name.
fn called(builds: &[Value], decided: &[Value], id: &Value) -> Value {
    builds.iter().find(|t| t["name"] == *id).map(|t| t["title"].clone()).or_else(|| decided.iter().find(|d| d["id"] == *id).map(|d| d["name"].clone())).unwrap_or(Value::Null)
}

// carries out: tracker:decision-tickets
/// Every open decision ticket with how it stands: it can be taken now, it is waiting, or it is taken up. Those
/// that can be taken now are also given apart, in `can_be_taken_now`. One that is waiting is given with what
/// still holds it, each by id and by name, under `still_waits_on`: the store's own word for it, and not the
/// `waits_on` of a ticket read whole, which is everything it was written as waiting on. Settled ones are not in
/// it. Nothing is written. The store is asked only through its two readings of many and never for one ticket:
/// this is read every few seconds, and asking Beads for one ticket empties what it keeps.
pub fn can_be_taken_now(gate: &Gate) -> Result<Value, String> {
    let (builds, decided) = (gate.tickets.list()?, gate.tickets.decisions()?);
    let open: Vec<Value> = decided.iter().filter(|d| d["standing"] != standings::SETTLED).map(|d| {
        let mut entry = json!({
            "id": d["id"], "name": d["name"], "standing": d["standing"],
            "still_waits_on": d["still_waits_on"].as_array().into_iter().flatten().map(|on| json!({ "id": on, "name": called(&builds, &decided, on) })).collect::<Vec<_>>(),
        });
        // Only a ticket that belongs to a chart says so, by the chart's card.
        if let Some(chart) = d.get("chart") {
            entry["chart"] = chart.clone();
        }
        entry
    }).collect();
    let now: Vec<Value> = open.iter().filter(|d| d["standing"] == standings::CAN_BE_TAKEN_NOW).map(|d| json!({ "id": d["id"], "name": d["name"] })).collect();
    Ok(json!({ "can_be_taken_now": now, "open": open }))
}

/// What the page is given beside the open decision tickets: for each one that is not settled, by its id, its
/// question, its type and the cards it came from in their order. It is made from the store's one reading of many
/// decision tickets, as `can_be_taken_now` is, and the store is never asked for a single ticket. It is apart from
/// `can_be_taken_now`, whose answer it does not change. Nothing is written.
pub fn open_questions(gate: &Gate) -> Result<Value, String> {
    let decided = gate.tickets.decisions()?;
    let mut by_id = serde_json::Map::new();
    for d in decided.iter().filter(|d| d["standing"] != standings::SETTLED) {
        by_id.insert(d["id"].as_str().unwrap_or("").to_string(), json!({ "question": d["question"], "type": d["type"], "cards": d["cards"] }));
    }
    Ok(Value::Object(by_id))
}

/// The open decision tickets that belong to one chart, by the chart's card: exactly those of the open ones whose
/// `chart` is that card, each with its id, its name, how it stands and what still holds it, as the list of open
/// decision tickets gives them and in that list's order. A settled one is not among them, and neither is a ticket
/// of no chart or of another. Nothing is written, and the store is asked only through its two readings of many.
pub fn open_of_chart(gate: &Gate, chart: &str) -> Result<Vec<Value>, String> {
    let all = can_be_taken_now(gate)?;
    Ok(all["open"].as_array().into_iter().flatten().filter(|d| d["chart"] == chart)
        .map(|d| json!({ "id": d["id"], "name": d["name"], "standing": d["standing"], "still_waits_on": d["still_waits_on"] })).collect())
}

/// The decision ticket an act is asked to change, as the store gives it when asked afresh. An id nobody knows is
/// refused in the store's words, and a ticket that builds as not a decision ticket.
fn asked_for(gate: &Gate, id: &str) -> Result<Value, String> {
    let found = gate.tickets.get(id)?;
    if !is_decision(&found) {
        return Err(format!("\"{}\" ({id}) is a ticket that builds, and not a decision ticket", found["title"].as_str().unwrap_or("")));
    }
    Ok(found)
}

/// How a refusal calls a decision ticket: by its name, with its id beside it.
fn by_name(ticket: &Value) -> String {
    format!("the decision ticket \"{}\" ({})", ticket["name"].as_str().unwrap_or(""), ticket["id"].as_str().unwrap_or(""))
}

// carries out: tracker:decision-tickets
/// A step that was taken with a decision ticket is an entry in the record from the Tracker, of a kind of its own,
/// naming the ticket and its question. Where the step was taken with words of the user's, the entry holds them
/// unchanged, under the name given. It is written once the store holds the step, so a refused act leaves none.
fn recorded(gate: &mut Gate, kind: &str, step: &str, ticket: &Value, words: Option<(&str, &str)>) -> Result<(), String> {
    let mut entry = json!({ "ticket": ticket["id"], "name": ticket["name"], "question": ticket["question"] });
    if let Some((under, said)) = words {
        entry[under] = json!(said);
    }
    gate.ledger.add(senders::TRACKER, kind, entry).map(|_| ()).map_err(|e| format!("{} was {step}, and the record could not be given its entry: {e}", by_name(ticket)))
}

// carries out: tracker:decision-tickets
/// What the reply of an act holds as its `decision_ticket`, once the store holds the act's step and the record
/// its entry: the ticket as `read` gives it. Where it cannot be read back, the step stands all the same and the
/// act is no refusal, since asked again it would be refused as already done. The reply then holds exactly the
/// ticket's `id`, its `name`, and the store's words as `could_not_be_read_back`, and no standing that was not
/// read. The usual reply has no such key, which is how a caller tells the two apart.
fn read_back(gate: &Gate, id: &str, name: &Value) -> Value {
    read(gate, id).unwrap_or_else(|why| json!({ "id": id, "name": name, "could_not_be_read_back": why }))
}

// carries out: tracker:decision-tickets
/// Take up a decision ticket that can be taken now, so that nothing else does. The looking and the taking are
/// under the one hold of the Gate this is handed. One that is waiting, one already taken up, one that is settled,
/// an id nobody knows and a ticket that builds are each refused in words of their own, and nothing is changed.
/// The reply holds the ticket as `read` gives it, or as `read_back` does where it cannot be read back.
pub fn take_up(gate: &mut Gate, id: &str) -> Result<Value, String> {
    let found = asked_for(gate, id)?;
    match found["standing"].as_str().unwrap_or("") {
        standings::CAN_BE_TAKEN_NOW => {}
        standings::WAITING => {
            let (builds, decided) = (gate.tickets.list()?, gate.tickets.decisions()?);
            let on: Vec<String> = found["still_waits_on"].as_array().into_iter().flatten().map(|on| format!("\"{}\" ({})", called(&builds, &decided, on).as_str().unwrap_or(""), on.as_str().unwrap_or(""))).collect();
            return Err(format!("{} is waiting on {}, and cannot be taken up while it waits", by_name(&found), on.join(" and ")));
        }
        standings::TAKEN_UP => return Err(format!("{} is already taken up, and stays so until it is closed or put down", by_name(&found))),
        standings::SETTLED => return Err(format!("{} is settled, and cannot be taken up", by_name(&found))),
        other => return Err(format!("{} stands as {other:?}, which is not one that can be taken now", by_name(&found))),
    }
    gate.tickets.claim(id)?;
    recorded(gate, kinds::DECISION_TICKET_TAKEN_UP, "taken up", &found, None)?;
    Ok(json!({ "taken_up": true, "decision_ticket": read_back(gate, id, &found["name"]) }))
}

// carries out: tracker:decision-tickets
/// Put down a decision ticket that is taken up, with the user's words saying so, unchanged. It can then be taken
/// now again, and taken up afresh. One that is not taken up is refused. With no words of the user's it is refused
/// and stays taken up. The reply holds the ticket as `read` gives it, or as `read_back` does where it cannot be
/// read back.
pub fn put_down(gate: &mut Gate, id: &str, users_words: &str) -> Result<Value, String> {
    let found = asked_for(gate, id)?;
    if found["standing"] != standings::TAKEN_UP {
        return Err(format!("{} is not taken up, so there is nothing to put down", by_name(&found)));
    }
    if users_words.trim().is_empty() {
        return Err(format!("{} is put down only with the user's words saying so, and none were given. It stays taken up", by_name(&found)));
    }
    gate.tickets.put_down(id)?;
    recorded(gate, kinds::DECISION_TICKET_PUT_DOWN, "put down", &found, Some(("users_words", users_words)))?;
    Ok(json!({ "put_down": true, "decision_ticket": read_back(gate, id, &found["name"]) }))
}

// carries out: tracker:decision-tickets
/// Close a decision ticket with the answer in the user's words, which is kept on it unchanged. Any open one is
/// closed, whether it is waiting, taken up, or neither. One already settled is refused here, before the store is
/// asked, since Beads does not refuse a second close. With no answer it is refused. Neither changes anything.
/// The reply holds the ticket as `read` gives it, or as `read_back` does where it cannot be read back.
pub fn close(gate: &mut Gate, id: &str, answer: &str) -> Result<Value, String> {
    let found = asked_for(gate, id)?;
    if found["standing"] == standings::SETTLED {
        return Err(format!("{} is already settled, and the answer it was closed with stands", by_name(&found)));
    }
    if answer.trim().is_empty() {
        return Err(format!("{} is closed only with the answer in the user's words, and none was given", by_name(&found)));
    }
    // A forced close: the store's own record was told what the ticket waits on when it was written, so the store
    // refuses a plain close of one that still waits, and any open one may be closed.
    gate.tickets.close_decision(id, answer)?;
    recorded(gate, kinds::DECISION_TICKET_CLOSED, "closed", &found, Some(("answer", answer)))?;
    let mut said = json!({ "closed": true, "decision_ticket": read_back(gate, id, &found["name"]) });
    // A ticket that belongs to a chart leaves its line there, now that the store holds the close and the record
    // its entry. The close stands whether or not the line could be written, and the reply says which. For a
    // ticket of no chart nothing about any chart is read, written or recorded.
    if let Some(chart) = found.get("chart").and_then(|c| c.as_str()) {
        let line = crate::chart::line_of_a_close(gate, chart, found["name"].as_str().unwrap_or(""), answer);
        // A line that was not written is an entry in the record, so that it is not lost with the reply.
        if line["written"] != true {
            let _ = gate.ledger.add(senders::TRACKER, kinds::CHART_LINE_NOT_WRITTEN, json!({ "ticket": found["id"], "name": found["name"], "chart": chart, "line": line["line"], "why": line["why"] }));
        }
        said["chart_line"] = line;
    }
    Ok(said)
}

// carries out: tracker:decision-tickets
/// Write one decision ticket. It is open from the moment it is written, belongs to no plan and needs no
/// approval. One that cannot be kept is refused, nothing of it is written, and the refusal says why. A write is
/// an entry in the record that holds the user's words unchanged; a refused one leaves none. The reply holds the
/// ticket as `read` gives it, or as `read_back` does where it cannot be read back. Once it is written the store
/// is told what it waits on, and the reply and the entry say which wait the store could not be told of.
pub fn write(gate: &mut Gate, asked: &Asked) -> Result<Value, String> {
    write_for(gate, asked, false)
}

/// Write one decision ticket as `write` does, and, where `for_chart` is so, as belonging to the chart that is
/// open. Nobody says which chart: only one is open at a time. With none open, a ticket written for the chart is
/// refused with every other reason there is, and nothing is written. The chart's card is kept with the ticket in
/// the same act of the store, and the ticket then gives it as `chart` wherever it is read, as its entry in the
/// record does. A ticket of no chart is written, read and recorded exactly as `write` always has.
pub fn write_for(gate: &mut Gate, asked: &Asked, for_chart: bool) -> Result<Value, String> {
    // Everything is looked at before anything is written, and what is refused is refused for every reason there
    // is, each said in words of its own. A store that cannot be asked is not taken for one that holds nothing.
    let (builds, decided) = (gate.tickets.list()?, gate.tickets.decisions()?);
    let blank = |s: &str| s.trim().is_empty();
    let mut against: Vec<String> = Vec::new();
    if blank(asked.name) {
        against.push("it has no name".into());
    }
    if blank(asked.question) {
        against.push("it has no question".into());
    }
    if blank(asked.users_words) {
        against.push("it comes with no words of the user's agreeing to it".into());
    }
    if asked.cards.iter().all(|c| blank(c)) {
        against.push("it is given no cards, and a decision ticket holds the cards it came from".into());
    }
    if let Some(open) = decided.iter().find(|d| d["standing"] != standings::SETTLED && d["name"] == asked.name) {
        against.push(format!("the decision ticket \"{}\" ({}) is still open, and no two open decision tickets have the same name", asked.name, open["id"].as_str().unwrap_or("")));
    }
    if let Some(other) = asked.kind.filter(|k| *k != decision_types::CONVERSATION) {
        against.push(format!("it asks for the type {other:?}, and a decision ticket can only be of the type {}", decision_types::CONVERSATION));
    }
    for on in asked.waits_on {
        if !builds.iter().any(|t| t["name"] == on.as_str()) && !decided.iter().any(|d| d["id"] == on.as_str()) {
            against.push(format!("it waits on {on:?}, which is not a ticket in the store"));
        }
    }
    let chart = if for_chart { crate::chart::open(gate).map(|chart| chart.card) } else { None };
    if for_chart && chart.is_none() {
        against.push("it is written for the chart, and no chart is open".into());
    }
    if !against.is_empty() {
        return Err(format!("the decision ticket was not written: {}", against.join("; ")));
    }
    let kind = asked.kind.unwrap_or(decision_types::CONVERSATION);
    let id = match &chart {
        Some(chart) => gate.tickets.write_decision_of_chart(asked.name, asked.question, kind, asked.cards, asked.waits_on, chart)?,
        None => gate.tickets.write_decision(asked.name, asked.question, kind, asked.cards, asked.waits_on)?,
    };
    // The store's own record is told each ticket this one waits on, through `blocks`, now that the store has
    // given it an id: as it is told for a ticket that builds. The ticket is written by now. So where the store
    // cannot be told of a wait, the write is no refusal. The ticket stands and still waits, since that is worked
    // out from COPE's own fields on it; the store is told of the others; and nothing is undone or tried again.
    // Which waits the store was not told of is said in the reply and in the entry in the record, under
    // `store_not_told_of`: a list with the `id`, the `name` and the `why` of each, the `why` being the store's
    // words. Neither has that key where every wait was told.
    let mut not_told: Vec<Value> = Vec::new();
    for on in asked.waits_on {
        if let Err(why) = gate.tickets.blocks(&id, on) {
            not_told.push(json!({ "id": on, "name": called(&builds, &decided, &json!(on)), "why": why }));
        }
    }
    // The write is in the record, with the user's words as they were given. Only where the store could not be
    // told of a wait does the entry say so, under `store_not_told_of`.
    let mut entry = json!({ "ticket": id, "name": asked.name, "question": asked.question, "cards": asked.cards, "waits_on": asked.waits_on, "users_words": asked.users_words });
    if !not_told.is_empty() {
        entry["store_not_told_of"] = json!(not_told);
    }
    if let Some(chart) = &chart {
        entry["chart"] = json!(chart);
    }
    gate.ledger.add(senders::TRACKER, kinds::DECISION_TICKET_WRITTEN, entry)
        .map_err(|e| format!("the decision ticket \"{}\" ({id}) was written, and the record could not be given its entry: {e}", asked.name))?;
    // The reply is the ticket as it is read whole, so that it holds a name beside every id in it. The ticket is
    // written by now, so the act is done whether or not it can be read back. As in the record, it says which
    // waits the store could not be told of only where there are any.
    let mut said = json!({ "written": true, "decision_ticket": read_back(gate, &id, &json!(asked.name)) });
    if !not_told.is_empty() {
        said["store_not_told_of"] = json!(not_told);
    }
    Ok(said)
}
