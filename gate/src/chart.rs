//! The chart: where one piece of planning is heading, kept as a card on the project's map that the Gate makes and
//! keeps. It has four parts, each under a heading of its own: the destination, the decisions so far, what is not
//! yet specified, and what is out of scope. Open decisions are not listed on it: they are the open decision
//! tickets.
//!
//! A chart's card is read here from the file's own bytes, and never through the reader of a card's front matter,
//! which changes the ends of lines. Each act that writes the card again makes its whole new text here and hands
//! that to the trial of a change to the map: it changes the one line it adds and, inside the front matter only,
//! the line that says when the card was written, and leaves every other byte as it was. So a destination is kept
//! byte for byte, whatever its lines end with and whatever its lines say.

use crate::cards;
use crate::gate::Gate;
use crate::mapchange::{self, What};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The folder of the map the charts are kept in. They are kept nowhere else, and looked for nowhere else.
const FOLDER: &str = "charts";
/// The type a chart's card gives in its front matter.
const TYPE: &str = "Chart";
/// What every chart's card says it is.
const DESCRIPTION: &str = "A chart: where one piece of planning is heading, what has been decided, what is still too vague to ask, and what was ruled out.";
/// The state of a chart that is no longer open.
const FINISHED: &str = "finished";
/// The four parts, by their headings, in the order the card holds them.
const DESTINATION: &str = "Destination";
const DECISIONS_SO_FAR: &str = "Decisions so far";
const NOT_YET_SPECIFIED: &str = "Not yet specified";
const OUT_OF_SCOPE: &str = "Out of scope";
/// The parts that hold lines, in the order the card holds them.
const PARTS_OF_LINES: [&str; 3] = [DECISIONS_SO_FAR, NOT_YET_SPECIFIED, OUT_OF_SCOPE];
/// What ends the line of a closed ticket whose name or answer is of more than one line: one where a second piece
/// that is not blank comes after the first. A line break alone does not make it so.
const GOES_ON: &str = " (the answer goes on: read the ticket)";
/// The characters that end a line of an index of the map, as the map's checker reads one.
const ENDS_A_LINE: [char; 10] = ['\n', '\r', '\u{000B}', '\u{000C}', '\u{001C}', '\u{001D}', '\u{001E}', '\u{0085}', '\u{2028}', '\u{2029}'];

/// A chart as it stands on the map.
pub struct Chart {
    /// Its card, from the root of the cards.
    pub card: String,
    /// The name it was made with.
    pub name: String,
    /// Its destination, character for character.
    pub destination: String,
    /// How many lines stand under 'Not yet specified'.
    pub not_yet_specified: usize,
}

/// A card's front matter and what comes after the line that closes it, as the file holds them.
fn front(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;
    Some((&rest[..end], &rest[end + 5..]))
}

/// What one line of a card's front matter gives for a key.
fn given<'a>(front: &'a str, key: &str) -> Option<&'a str> {
    front.split('\n').find_map(|line| line.strip_prefix(key).and_then(|rest| rest.strip_prefix(':'))).map(str::trim)
}

/// Whether a card's text is a chart's: its front matter says so.
fn is_a_chart(text: &str) -> bool {
    front(text).is_some_and(|(front, _)| given(front, "type") == Some(TYPE))
}

/// The folder of the project's cards, where the settings name one and it is there.
fn bundle(gate: &Gate) -> Option<PathBuf> {
    gate.settings["cards"].as_str()?;
    cards::bundle(gate).ok()
}

/// Every chart on a map: each card of type Chart in the folder of the charts, with its text as the file holds it.
fn charts(bundle: &Path) -> Vec<(String, String)> {
    let Ok(read) = fs::read_dir(bundle.join(FOLDER)) else { return Vec::new() };
    let mut found: Vec<(String, String)> = read.flatten().filter_map(|entry| {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.ends_with(".md") || name == "index.md" || !entry.path().is_file() {
            return None;
        }
        let text = String::from_utf8(fs::read(entry.path()).ok()?).ok()?;
        is_a_chart(&text).then(|| (format!("/{FOLDER}/{name}"), text))
    }).collect();
    found.sort();
    found
}

/// Where the parts that hold lines begin in a chart's text: at the line break that ends the empty line before
/// the first heading after the destination. No line of a destination starts with `#`, so the first line after
/// the destination's heading that does is that heading.
fn after_destination(text: &str) -> Option<(usize, usize)> {
    let (front, body) = front(text)?;
    let heading = format!("\n# {DESTINATION}\n\n");
    let from = 4 + front.len() + 5 + body.strip_prefix(heading.as_str()).map(|_| heading.len())?;
    let to = from + text[from..].find("\n#")?;
    Some((from, to))
}

/// The destination of a chart, read from its text: every byte after the destination's heading and its empty line
/// up to, and not holding, the empty line that stands straight before the next heading.
fn destination(text: &str) -> Option<&str> {
    let (from, to) = after_destination(text)?;
    text[from..to].strip_suffix('\n')
}

/// Where what one part holds under its heading begins and ends in a chart's text. A part with no line holds
/// nothing; one with lines holds an empty line and then each line.
fn part(text: &str, name: &str) -> Option<(usize, usize)> {
    let (_, tail) = after_destination(text)?;
    let heading = format!("\n# {name}\n");
    let from = tail + text[tail..].find(&heading)? + heading.len();
    let next = PARTS_OF_LINES.iter().skip_while(|one| **one != name).skip(1).find_map(|one| text[from - 1..].find(&format!("\n# {one}\n")).map(|at| from - 1 + at));
    Some((from, next.unwrap_or(text.len()).max(from)))
}

/// How many lines stand under one part of a chart.
fn lines_under(text: &str, name: &str) -> usize {
    part(text, name).map(|(from, to)| text[from..to].split('\n').filter(|line| line.starts_with("- ")).count()).unwrap_or(0)
}

/// A chart's text with one line added under one part, after the lines that are there, and every other byte as it
/// was.
fn with_line(text: &str, name: &str, line: &str) -> Option<String> {
    let (from, to) = part(text, name)?;
    let (at, added) = if from == to { (from, format!("\n- {line}\n")) } else { (to, format!("- {line}\n")) };
    Some(format!("{}{added}{}", &text[..at], &text[at..]))
}

/// A chart's text with the line of its front matter that says when it was written, and by what, set to now. Only
/// the front matter is looked at: a line of the destination that starts the same way is left as it is.
fn stamped(text: &str) -> Option<String> {
    let (front, _) = front(text)?;
    let stamp = stamp();
    let again: Vec<&str> = front.split('\n').map(|line| if line.starts_with("generated:") { stamp.as_str() } else { line }).collect();
    Some(format!("---\n{}{}", again.join("\n"), &text[4 + front.len()..]))
}

/// The line of a card's front matter that says when it was written, and by what, as the Gate's other cards give it.
fn stamp() -> String {
    format!("generated: {{ by: cope-gate/{}, at: {} }}", env!("CARGO_PKG_VERSION"), crate::clock::iso_now())
}

/// The whole text of a new chart's card: its front matter, the destination as given, and three parts with no line.
fn new_text(name: &str, destination: &str) -> String {
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    format!("---\ntype: {TYPE}\ntitle: {}\ndescription: {}\nstate: open\nstatus: draft\n{}\n---\n\n# {DESTINATION}\n\n{destination}\n\n# {DECISIONS_SO_FAR}\n\n# {NOT_YET_SPECIFIED}\n\n# {OUT_OF_SCOPE}\n", quoted(name), quoted(DESCRIPTION), stamp())
}

/// The card of the chart that is open, and its text as the file holds it.
fn open_as_kept(gate: &Gate) -> Option<(String, String)> {
    charts(&bundle(gate)?).into_iter().find(|(_, text)| front(text).is_some_and(|(front, _)| given(front, "state") != Some(FINISHED)))
}

/// The name a chart was made with, read from its text.
fn name(text: &str) -> String {
    let title = front(text).and_then(|(front, _)| given(front, "title")).unwrap_or("");
    serde_json::from_str::<String>(title).unwrap_or_else(|_| title.to_string())
}

/// The lines that stand under one part of a chart, each without its dash, in order.
fn lines_of<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    part(text, name).map(|(from, to)| text[from..to].split('\n').filter_map(|line| line.strip_prefix("- ")).collect()).unwrap_or_default()
}

/// The chart that is open, read whole: its card, its name, its destination character for character, the lines
/// under each of its parts without their dashes, that it is not finished, and its open decisions. Those are not
/// written on the chart: they are the open decision tickets that belong to it, each with how it stands. With no
/// chart open it is refused, and where the store cannot be asked it is refused in the store's words. Nothing is
/// written.
pub fn read(gate: &Gate) -> Result<Value, String> {
    let (card, text) = open_as_kept(gate).ok_or(NO_CHART)?;
    let open_decisions = crate::decisions::open_of_chart(gate, &card)?;
    Ok(json!({
        "card": card,
        "name": name(&text),
        "destination": destination(&text).unwrap_or(""),
        "decisions_so_far": lines_of(&text, DECISIONS_SO_FAR),
        "not_yet_specified": lines_of(&text, NOT_YET_SPECIFIED),
        "out_of_scope": lines_of(&text, OUT_OF_SCOPE),
        "finished": false,
        "open_decisions": open_decisions,
    }))
}

/// The chart that is open: the card of type Chart in the folder of the charts whose state is not finished. A
/// project whose settings name no cards folder, or whose map has no such folder, has none, and that is no error.
pub fn open(gate: &Gate) -> Option<Chart> {
    let (card, text) = open_as_kept(gate)?;
    Some(Chart {
        card,
        name: name(&text),
        destination: destination(&text).unwrap_or("").to_string(),
        not_yet_specified: lines_under(&text, NOT_YET_SPECIFIED),
    })
}

/// Whether a card, as it stands on the map, is a chart's: open or finished.
pub fn is_chart(gate: &Gate, card: &str) -> bool {
    let rel = cards::name(card).trim_start_matches('/').to_string();
    bundle(gate).filter(|bundle| mapchange::inside(bundle, &rel)).and_then(|bundle| fs::read(bundle.join(&rel)).ok()).is_some_and(|bytes| is_a_chart(&String::from_utf8_lossy(&bytes)))
}

/// Make the chart of one piece of planning, with the user's words agreeing to its destination. It is written
/// through the trial of a change to the map, so it is kept only if the map's checks are met with it there. One
/// that cannot be kept as a chart is refused for every reason there is at once, and nothing is written. Only one
/// chart is open at a time.
pub fn make(gate: &mut Gate, name: &str, destination: &str, users_words: &str) -> Result<Value, String> {
    let blank = |s: &str| s.trim().is_empty();
    let mut against: Vec<String> = Vec::new();
    if blank(name) {
        against.push("it has no name".into());
    }
    if blank(destination) {
        against.push("it has no destination".into());
    }
    if blank(users_words) {
        against.push("it comes with no words of the user's agreeing to its destination".into());
    }
    if name.contains(ENDS_A_LINE) {
        against.push("its name must be on one line".into());
    }
    if name.contains(['[', ']']) {
        against.push("its name holds [ or ], which the index of the map cannot carry".into());
    }
    if destination.split('\n').any(|line| line.starts_with('#')) {
        against.push("a line of its destination starts with #, which the card would read as a heading".into());
    }
    if let Some(open) = open(gate) {
        against.push(format!("the chart \"{}\" ({}) is not finished, and only one chart is open at a time", open.name, open.card));
    }
    if !against.is_empty() {
        return Err(format!("the chart was not made: {}", against.join("; ")));
    }
    // The next number after the charts there are.
    let folder = cards::bundle(gate)?;
    let card = format!("/{FOLDER}/chart-{}.md", charts(&folder).len() + 1);
    if folder.join(card.trim_start_matches('/')).exists() {
        return Err(format!("the chart was not made: there is already a card at {card}, and it is not a chart"));
    }
    let mut said = mapchange::change_held(gate, &card, What::WholeText(&new_text(name, destination)), users_words)?;
    if said["applied"] == true {
        return Ok(json!({ "made": true, "chart": { "card": card, "name": name, "destination": destination } }));
    }
    said["made"] = json!(false);
    Ok(said)
}

/// What an act on a chart's lines is refused with where no chart is open.
const NO_CHART: &str = "no chart is open";
/// What it is refused with where the line or its reason is not one line, or the line is empty.
const NOT_ONE_LINE: &str = "the line and its reason are each given on one line, and the line cannot be empty. Nothing was changed";
/// What it is refused with where it comes with no words of the user's.
const NO_WORDS: &str = "the chart is changed only with the user's own words, and none were given. Nothing was changed";

/// A chart's text with one line taken away from under one part, and every other byte as it was. The line is
/// given without its dash and found word for word. Where it was the only line of its part, the empty line that
/// stood before it goes with it, so that the part is its heading alone, as it was before its first line.
fn without_line(text: &str, name: &str, line: &str) -> Option<String> {
    let (from, to) = part(text, name)?;
    let wanted = format!("- {line}");
    let mut at = from;
    for piece in text[from..to].split_inclusive('\n') {
        if piece.strip_suffix('\n') == Some(wanted.as_str()) {
            let rest = format!("{}{}", &text[from..at], &text[at + piece.len()..to]);
            return Some(format!("{}{}{}", &text[..from], if rest == "\n" { "" } else { rest.as_str() }, &text[to..]));
        }
        at += piece.len();
    }
    None
}

/// What an act on a chart's lines gives back: where the change was made, that it was, the chart's card, the part,
/// the line as it is written without its dash, and the lines under what is not yet specified and what is out of
/// scope as they now stand. Where the map's checks were not met, the reply of a change not made, saying it was not.
fn line_changed(mut said: Value, done: &str, card: &str, under: &str, line: &str, now: &str) -> Value {
    if said["applied"] == true {
        return json!({ done: true, "chart": card, "under": under, "line": line, "not_yet_specified": lines_of(now, NOT_YET_SPECIFIED), "out_of_scope": lines_of(now, OUT_OF_SCOPE) });
    }
    said[done] = json!(false);
    said
}

/// Add one line to the chart that is open, on the user's word, at the end of one of its three parts that hold
/// lines. A line under what is out of scope is written with its reason, and is refused without one; a reason is
/// refused with either other part. Line and reason are kept word for word. A line that already stands under that
/// part, as it would be written, is refused. The card is written again through the trial of a change to the map,
/// with the user's words as the words of the change, so the line is kept only if the map's checks are met with it
/// there. A refusal changes nothing and leaves no entry of a change.
pub fn add_line(gate: &mut Gate, under: &str, line: &str, reason: &str, users_words: &str) -> Result<Value, String> {
    let blank = |s: &str| s.trim().is_empty();
    let (card, text) = open_as_kept(gate).ok_or(NO_CHART)?;
    if !PARTS_OF_LINES.contains(&under) {
        return Err(format!("a line is added under one of three, in exactly these words: {NOT_YET_SPECIFIED}, {OUT_OF_SCOPE}, or {DECISIONS_SO_FAR}. Nothing was changed"));
    }
    if under == OUT_OF_SCOPE && blank(reason) {
        return Err(format!("a line under {OUT_OF_SCOPE} is added only with its reason, and none was given. Nothing was changed"));
    }
    if under != OUT_OF_SCOPE && !blank(reason) {
        return Err(format!("a reason is given only with a line under {OUT_OF_SCOPE}. Nothing was changed"));
    }
    if blank(line) || line.contains(ENDS_A_LINE) || reason.contains(ENDS_A_LINE) {
        return Err(NOT_ONE_LINE.into());
    }
    if blank(users_words) {
        return Err(NO_WORDS.into());
    }
    let written = if under == OUT_OF_SCOPE { format!("{line} (Reason: {reason})") } else { line.to_string() };
    if lines_of(&text, under).contains(&written.as_str()) {
        return Err(format!("that line already stands under {under}. Nothing was changed"));
    }
    let after = stamped(&text).and_then(|text| with_line(&text, under, &written)).ok_or_else(|| format!("the chart at {card} has no part called {under}"))?;
    let said = mapchange::change_held(gate, &card, What::WholeText(&after), users_words)?;
    Ok(line_changed(said, "added", &card, under, &written, &after))
}

/// Take one line away from under what is not yet specified on the chart that is open, on the user's word. The
/// line is given as it stands, word for word, without its dash. Nothing is taken away from any other part. The
/// card is written again through the trial of a change to the map, with the user's words as the words of the
/// change. A refusal changes nothing and leaves no entry of a change.
pub fn remove_line(gate: &mut Gate, line: &str, users_words: &str) -> Result<Value, String> {
    let blank = |s: &str| s.trim().is_empty();
    let (card, text) = open_as_kept(gate).ok_or(NO_CHART)?;
    if blank(line) || line.contains(ENDS_A_LINE) {
        return Err(NOT_ONE_LINE.into());
    }
    if blank(users_words) {
        return Err(NO_WORDS.into());
    }
    let after = stamped(&text).and_then(|text| without_line(&text, NOT_YET_SPECIFIED, line)).ok_or_else(|| format!("the chart has no such line under {NOT_YET_SPECIFIED}, word for word. Nothing was changed"))?;
    let said = mapchange::change_held(gate, &card, What::WholeText(&after), users_words)?;
    Ok(line_changed(said, "removed", &card, NOT_YET_SPECIFIED, line, &after))
}

/// A chart's text with the line of its front matter that gives its state saying it is finished. Only the front
/// matter is looked at: a line of the destination that starts the same way is left as it is.
fn as_finished(text: &str) -> Option<String> {
    let (front, _) = front(text)?;
    let state = format!("state: {FINISHED}");
    front.split('\n').any(|line| line.starts_with("state:")).then_some(())?;
    let again: Vec<&str> = front.split('\n').map(|line| if line.starts_with("state:") { state.as_str() } else { line }).collect();
    Some(format!("---\n{}{}", again.join("\n"), &text[4 + front.len()..]))
}

/// What asking whether a chart is finished is refused with where it comes with no words of the user's.
const NO_WORDS_OF_BEING_DONE: &str = "the Gate is asked whether a chart is finished only with the user's own words, and none were given";

/// Say whether the chart that is open is finished, asked with the user's words that the planning is done. It is
/// finished only when no decision ticket that belongs to it is open and nothing stands under what is not yet
/// specified. Until both hold the reply says what is left, and the card is not changed. Once both hold, the
/// card's state is changed to finished through the trial of a change to the map, with the user's words as the
/// words of the change, and every byte of the card but that line and the line that says when it was written is
/// as it was. Where the map's checks are not met with it so, the card is unchanged and the chart stays open.
/// Either way the asking is one entry in the record with the user's words unchanged, apart from whether the chart
/// is finished: the user's word alone does not make it so. With no chart open, with no words, or where the store
/// cannot be asked, it is refused, nothing is changed and no entry is made.
pub fn finish(gate: &mut Gate, users_words: &str) -> Result<Value, String> {
    let (card, text) = open_as_kept(gate).ok_or(NO_CHART)?;
    if users_words.trim().is_empty() {
        return Err(NO_WORDS_OF_BEING_DONE.into());
    }
    let open_decisions = crate::decisions::open_of_chart(gate, &card)?;
    let vague = lines_of(&text, NOT_YET_SPECIFIED);
    let nothing_left = open_decisions.is_empty() && vague.is_empty();
    let said = if nothing_left {
        let after = stamped(&text).and_then(|text| as_finished(&text)).ok_or_else(|| format!("the chart at {card} does not say what state it is in"))?;
        let mut said = mapchange::change_held(gate, &card, What::WholeText(&after), users_words)?;
        if said["applied"] == true {
            json!({ "finished": true, "chart": card })
        } else {
            said["finished"] = json!(false);
            said
        }
    } else {
        let left: Vec<Value> = open_decisions.iter().map(|d| json!({ "id": d["id"], "name": d["name"], "standing": d["standing"] })).collect();
        json!({ "finished": false, "chart": card, "open_decisions": left, "not_yet_specified": vague })
    };
    let names: Vec<&Value> = open_decisions.iter().map(|d| &d["name"]).collect();
    let _ = gate.ledger.add(crate::names::senders::LIBRARY, crate::names::kinds::CHART_FINISH_ASKED, json!({ "chart": card, "users_words": users_words, "finished": said["finished"], "open_decisions": names, "not_yet_specified": vague }));
    Ok(said)
}

/// The first line of a text, and whether the text is of more than one line. The text is split at every `\n` and
/// every `\r`; a piece is blank where it is empty or holds only white space. The first line is the first piece that
/// is not blank, as it is and with its own spaces, or the empty text where there is none. The text is of more than
/// one line only where a second piece that is not blank comes after that one: a line break alone, at the start, at
/// the end, or with blank pieces around it, does not make it so.
fn first_line(text: &str) -> (&str, bool) {
    let mut not_blank = text.split(['\n', '\r']).filter(|piece| !piece.trim().is_empty());
    (not_blank.next().unwrap_or(""), not_blank.next().is_some())
}

/// A decision ticket of a chart has closed: its line is added under 'Decisions so far' on that chart's card,
/// through the trial of a change to the map, with the answer, whole, as the user's words of the change. The line
/// is the ticket's name and its answer, each read by the rule of `first_line`. Where either is of more than one
/// line, a second piece that is not blank after its first, its first line stands for it and the line says, once,
/// that the answer goes on; a line break alone does not make it say so. What is given back is what the reply of the close holds about
/// the line: the chart's card, whether the line was written, the line without its dash, and why where it was not.
pub fn line_of_a_close(gate: &mut Gate, card: &str, name: &str, answer: &str) -> Value {
    let ((name, name_cut), (said, answer_cut)) = (first_line(name), first_line(answer));
    let line = format!("{name}: {said}{}", if name_cut || answer_cut { GOES_ON } else { "" });
    let written = (|| -> Result<Value, String> {
        let rel = cards::name(card).trim_start_matches('/').to_string();
        let folder = cards::bundle(gate)?;
        if !mapchange::inside(&folder, &rel) {
            return Err(format!("{card} is not a card of this map"));
        }
        let text = fs::read(folder.join(&rel)).ok().and_then(|bytes| String::from_utf8(bytes).ok()).ok_or_else(|| format!("{CARD_NOT_READ}: {card}"))?;
        if !is_a_chart(&text) {
            return Err(format!("the card at {card} is not a chart"));
        }
        let after = stamped(&text).and_then(|text| with_line(&text, DECISIONS_SO_FAR, &line)).ok_or_else(|| format!("the chart at {card} has no part called {DECISIONS_SO_FAR}"))?;
        mapchange::change_held(gate, card, What::WholeText(&after), answer)
    })();
    match written {
        Ok(made) if made["applied"] == true => json!({ "chart": card, "written": true, "line": line }),
        Ok(not_made) => json!({ "chart": card, "written": false, "line": line, "why": format!("{CHECKS_NOT_MET}: {}", what_the_checks_said(&not_made["checks_not_met"])) }),
        Err(why) => json!({ "chart": card, "written": false, "line": line, "why": why }),
    }
}

/// What the reason starts with where the map's checks turned the line of a closed ticket away.
const CHECKS_NOT_MET: &str = "the map's checks were not met with the line added, so it was not written";
/// What it starts with where the chart's card is gone or cannot be read.
const CARD_NOT_READ: &str = "the chart's card could not be read, so the line was not written";

/// What the checks that were not met said, on one line: each by its name with how it ended, and what it said
/// where it said anything.
fn what_the_checks_said(not_met: &Value) -> String {
    let one = |check: &Value| {
        let name = check["tool"].as_str().unwrap_or("a check");
        let ended = check["exit_code"].as_i64().map_or("ended with no code".to_string(), |code| format!("ended with {code}"));
        let said: Vec<String> = check["said"].as_array().into_iter().flatten().map(|line| line.as_str().map_or_else(|| line.to_string(), String::from)).collect();
        if said.is_empty() { format!("{name} {ended}") } else { format!("{name} {ended}, and said: {}", said.join(" / ")) }
    };
    not_met.as_array().into_iter().flatten().map(one).collect::<Vec<_>>().join("; ")
}
