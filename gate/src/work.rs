//! The Desk's part in a piece of the Orc's own work: starting it by a PlayBook the Orc names.
//!
//! The Gate knows no PlayBook by name. Which one the work is done by is what the Orc names, and it is found by
//! that name. Which of its cards is its method is what its own front card says. The Gate reads the method as
//! words to hand back, and nothing on it as data.

use crate::gate::Gate;
use crate::names::{kinds, senders};
use crate::{cards, playbook};
use serde_json::{json, Value};
use std::fs;

/// What is given to have a piece of the Orc's own work started.
pub struct Asked<'a> {
    /// The name the PlayBook gives itself.
    pub playbook: &'a str,
    /// What the work is about.
    pub about: &'a str,
    /// What must be settled for it to be done.
    pub must_be_settled: &'a str,
    /// The cards it starts from, which may be none.
    pub cards: &'a [String],
}

// carries out: desk:starts-the-orcs-work-by-a-playbook
/// Start a piece of the Orc's own work by the PlayBook it names. Everything is looked at before anything is
/// recorded: a PlayBook that is not there, one that does not say which card is its method, and a card named that
/// is not on the map are each refused, and nothing is recorded as started. A start is one entry in the record.
/// The reply holds the name the work goes by from then on, the PlayBook's method word for word with its version,
/// each card named, whole, and what `one_link_on` gives of the cards those link to.
pub fn start(gate: &mut Gate, asked: &Asked) -> Result<Value, String> {
    let blank = |said: &str| said.trim().is_empty();
    let mut against: Vec<&str> = Vec::new();
    if blank(asked.playbook) {
        against.push("no PlayBook is named");
    }
    if blank(asked.about) {
        against.push("it does not say what the work is about");
    }
    if blank(asked.must_be_settled) {
        against.push("it does not say what must be settled");
    }
    if !against.is_empty() {
        return Err(format!("the work was not started: {}", against.join("; ")));
    }
    // The PlayBook, by the name it gives itself, and the card its front card names as its method.
    let (book, _) = playbook::named(&gate.project, &gate.settings, asked.playbook)?;
    let said = playbook::says(&book, "method").ok_or_else(|| format!("the work was not started: the PlayBook {} does not say on its front card which of its cards is its method, under `method`", asked.playbook))?;
    let method_at = playbook::card_of(&book, &said).map_err(|why| format!("the work was not started: the PlayBook {} names {said} as its method, and {why}", asked.playbook))?;
    let method = fs::read_to_string(book.join(&method_at)).map_err(|e| format!("the work was not started: the method of the PlayBook {}, {method_at}, could not be read: {e}", asked.playbook))?;
    let by = json!({ "name": asked.playbook, "version": playbook::says(&book, "version") });
    // The cards the Orc named, each of which must be on the map. One named twice is one card.
    let mut named: Vec<(String, String)> = Vec::new();
    let (mut pointers, mut nowhere) = (Vec::new(), Vec::new());
    if !asked.cards.is_empty() {
        let bundle = cards::bundle(gate)?;
        let mut not_there: Vec<String> = Vec::new();
        for given in asked.cards {
            let path = cards::name(given);
            if named.iter().any(|(at, _)| at == &path) {
                continue;
            }
            match cards::read(&bundle, &path) {
                Ok(text) => named.push((path, text)),
                Err(why) => not_there.push(why),
            }
        }
        if !not_there.is_empty() {
            return Err(format!("the work was not started, since every card it starts from must be on the map: {}", not_there.join("; ")));
        }
        (pointers, nowhere) = one_link_on(&bundle, &named);
    }
    // The start is recorded, and the work is named by how many have been started: under the one hold of the Gate
    // this is handed, no two starts are given one name.
    let work = format!("work-{}", gate.ledger.select_count(&crate::ledger::Query::all().kind(kinds::WORK_STARTED)) + 1);
    let entry = json!({
        "work": work, "about": asked.about, "must_be_settled": asked.must_be_settled,
        "starts_from": { "cards": named.iter().map(|(at, _)| at.as_str()).collect::<Vec<_>>() },
        "playbook": by,
    });
    gate.ledger.add(senders::GATE, kinds::WORK_STARTED, entry).map_err(|e| format!("the start could not be recorded, so the work was not started: {e}"))?;
    Ok(json!({
        "started": true, "work": work, "playbook": by, "method": method,
        "cards": named.iter().map(|(at, text)| json!({ "card": at, "text": text })).collect::<Vec<_>>(),
        "pointers": pointers, "links_that_led_nowhere": nowhere,
    }))
}

// carries out: desk:starts-the-orcs-work-by-a-playbook
/// The cards one link on from the cards named, each as a pointer: where the card is, its title and what it is
/// about, as its front matter gives them, and not its text. A card that was named is handed back whole, and is no
/// pointer. A link that leads to no card on the map gives no pointer: it is given apart, with the card it is on.
/// No card is looked for by its words, and no link of a card that is only pointed to is followed.
fn one_link_on(bundle: &std::path::PathBuf, named: &[(String, String)]) -> (Vec<Value>, Vec<Value>) {
    let (mut pointers, mut nowhere): (Vec<Value>, Vec<Value>) = (Vec::new(), Vec::new());
    for (on, text) in named {
        for link in cards::links(text) {
            let at = cards::name(&link);
            if named.iter().any(|(whole, _)| whole == &at) || pointers.iter().any(|pointer| pointer["card"] == at.as_str()) {
                continue;
            }
            match cards::read(bundle, &at) {
                Ok(linked) => {
                    let (front, _) = cards::front(&linked);
                    pointers.push(json!({ "card": at, "title": front.get("title"), "description": front.get("description") }));
                }
                Err(_) => nowhere.push(json!({ "on": on, "link": link })),
            }
        }
    }
    (pointers, nowhere)
}
