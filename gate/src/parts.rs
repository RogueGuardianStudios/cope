//! Acts on the parts of a project's map, as a whole: a part is named by its title wherever it is used, so a
//! change to its title is made everywhere at once (spec 07, D2).
//!
//! A title names a part among the parts beside it. Where a card's connection or a story's step names something
//! that is not one of the parts of the card it is read from, the name is looked for among the parts one level up,
//! and so on to the project: the first part found with that title is the one it names. That is how the rename
//! finds what names the part, and leaves alone what names another part of the same title somewhere else.

use crate::gate::{Gate, Shared};
use crate::names::{kinds, senders, standings, states};
use crate::{cards, mapchange, ontology};
use serde_json::{json, Value};
use std::fs;

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Which part a name in a Connections cell or a story step's Who means, read from the card `from` (for a story, its
/// owner): the part of that title among the parts of `from`, then among the parts one level up, and so on to the
/// project. The first part found is the one it names; where none is found, it names no part of the map.
pub(crate) fn part_named<'a>(map: &'a [ontology::Card], from: &str, said: &str) -> Option<&'a ontology::Card> {
    let nodes: Vec<&ontology::Card> = map.iter().filter(|c| c.kind == "Node").collect();
    let mut at = Some(cards::name(from));
    let mut seen = 0;
    while let Some(scope) = at {
        if let Some(found) = nodes.iter().find(|k| k.part_of.as_deref() == Some(scope.as_str()) && same(&k.title, said)) {
            return Some(found);
        }
        seen += 1;
        if seen > nodes.len() {
            return None;
        }
        at = nodes.iter().find(|k| k.path == scope).and_then(|k| k.part_of.clone());
    }
    None
}

/// One name on the map that means a part: an end of a connection in a Connections table, or the Who of a story's step.
struct Cell {
    /// The card it is on.
    card: String,
    /// Where it is, as the Orc is told: the connection by its name and card, or the step by its number and card.
    at: String,
    /// The card it is read from: the card it is on, or for a story, the part it walks.
    from: String,
    /// The name, as it is written.
    said: String,
}

/// Every such name on the map, card by card in the map's order and on each card in the order it is written.
fn cells(map: &[ontology::Card]) -> Vec<Cell> {
    let mut out = Vec::new();
    for c in map {
        if c.kind == "Node" {
            for k in ontology::connections(&c.body) {
                let at = if k.id.is_empty() { format!("a connection on {}", c.path) } else { format!("{} on {}", k.id, c.path) };
                for said in [k.from, k.to] {
                    out.push(Cell { card: c.path.clone(), at: at.clone(), from: c.path.clone(), said });
                }
            }
        }
        if let (true, Some(owner)) = (c.kind == "Story", c.owned_by.as_deref()) {
            for (i, s) in ontology::steps(&c.body).into_iter().enumerate() {
                out.push(Cell { card: c.path.clone(), at: format!("step {} of {}", i + 1, c.path), from: owner.to_string(), said: s.who });
            }
        }
    }
    out.retain(|c| !c.said.trim().is_empty());
    out
}

/// A copy of a card of the map, as the map would hold it after an act.
fn copy_of(c: &ontology::Card) -> ontology::Card {
    ontology::Card { path: c.path.clone(), kind: c.kind.clone(), title: c.title.clone(), part_of: c.part_of.clone(), owned_by: c.owned_by.clone(), found: c.found.clone(), body: c.body.clone() }
}

/// The one check renaming and moving a part share: after the act, every end of a connection and every story step's
/// Who on the map names the same part it named before, read with `part_named` on the map as it is and as it would be
/// after; a name the act itself changes must name the part acted on. Where any would come to name another part, or
/// no part, the act is refused, naming each card, where on it, and the part it would name.
fn names_keep_their_meaning(before: &[ontology::Card], after: &[ontology::Card], acted: &str) -> Result<(), String> {
    let (was, now) = (cells(before), cells(after));
    if was.len() != now.len() {
        return Err("the act would change how many names of parts the map holds. Nothing was changed".into());
    }
    let mut wrong = Vec::new();
    for (b, a) in was.iter().zip(&now) {
        let then = part_named(before, &b.from, &b.said).map(|k| k.path.clone());
        let then_on = part_named(after, &a.from, &a.said).map(|k| k.path.clone());
        let must = if b.said == a.said { then.clone() } else { Some(acted.to_string()) };
        if then_on != must {
            let part = |p: &Option<String>| p.clone().unwrap_or_else(|| "no part of the map".into());
            wrong.push(format!("{} (on the card {}), {}, would name {} instead of {}", a.at, a.card, a.said.trim(), part(&then_on), part(&must)));
        }
    }
    if wrong.is_empty() {
        return Ok(());
    }
    Err(format!("the act would make a name on the map come to mean another part: {}. Nothing was changed", wrong.join("; ")))
}

/// Whether a step changes a card's title: the step for renaming a part, or the older one that sets the title.
fn sets_title(step: &Value) -> bool {
    step["op"] == "rename" || (step["op"] == "set_front" && step["key"].as_str().map(str::trim) == Some("title"))
}

/// The cells of a table in one section of a card that are under the named columns, where `names` says they name
/// the part, each written as `new`. Everything else on the card is left as it is, byte for byte.
fn rename_cells(text: &str, section: &str, columns: &[&str], names: &dyn Fn(&str) -> bool, new: &str) -> String {
    let mut lines: Vec<String> = text.replace("\r\n", "\n").split('\n').map(String::from).collect();
    let Some(start) = lines.iter().position(|l| l.trim() == format!("# {section}")) else { return lines.join("\n") };
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    let rows: Vec<usize> = (start + 1..end).filter(|i| lines[*i].trim_start().starts_with('|')).collect();
    let Some(head) = rows.first() else { return lines.join("\n") };
    let heading: Vec<String> = lines[*head].split('|').map(|c| c.trim().to_lowercase()).collect();
    let at: Vec<usize> = columns.iter().filter_map(|c| heading.iter().position(|h| h == c)).collect();
    for i in &rows[1..] {
        let mut cells: Vec<String> = lines[*i].split('|').map(String::from).collect();
        let mut changed = false;
        for c in &at {
            if cells.get(*c).is_some_and(|cell| !cell.trim().is_empty() && names(cell.trim())) {
                cells[*c] = format!(" {new} ");
                changed = true;
            }
        }
        if changed {
            lines[*i] = cells.join("|");
        }
    }
    lines.join("\n")
}

/// The act that moves a part to sit inside a different part (spec 07, D3). Its card stays where it is: only what it
/// says it is part of changes, so its inner parts, its stories and its ties go with it unchanged.
pub fn move_part(shared: &Shared, card: &str, into: &str, words: &str) -> Result<Value, String> {
    let mut gate = crate::gate::lock(&shared);
    move_part_held(&mut gate, card, into, words)
}

fn move_part_held(gate: &mut Gate, card: &str, into: &str, words: &str) -> Result<Value, String> {
    let (name, into) = (cards::name(card), cards::name(into));
    let bundle = crate::paths::plain(&cards::bundle(gate)?);
    let map = ontology::read(&bundle);
    let nodes: Vec<&ontology::Card> = map.iter().filter(|c| c.kind == "Node").collect();
    let part = nodes.iter().find(|c| c.path == name).ok_or_else(|| format!("{name} is not a part of the map. Nothing was changed"))?;
    let Some(was) = part.part_of.clone() else {
        return Err(format!("{name} is the project's own card, and the project's own card cannot be moved. Nothing was changed"));
    };
    let target = nodes.iter().find(|c| c.path == into).ok_or_else(|| format!("{into} is not a part of the map, so nothing can be moved into it. Nothing was changed"))?;
    // Into itself, or into a part inside it: the place it would go, read upwards, reaches the part.
    let (mut at, mut seen) = (Some(target.path.clone()), 0);
    while let Some(p) = at {
        if p == name {
            return Err(format!("{name} cannot be moved into itself or into a part inside it, and {into} is {}. Nothing was changed", if into == name { "the part itself" } else { "inside it" }));
        }
        seen += 1;
        if seen > nodes.len() {
            break;
        }
        at = nodes.iter().find(|k| k.path == p).and_then(|k| k.part_of.clone());
    }
    if was == into {
        return Err(format!("{name} is already part of {into}: the change would leave the card as it is"));
    }
    if let Some(beside) = nodes.iter().find(|c| c.path != name && c.part_of.as_deref() == Some(into.as_str()) && same(&c.title, &part.title)) {
        return Err(format!("{} is already the title of {}, a part of {into}, so the move would put it beside a part with the same title. Two parts beside each other cannot share a title. Nothing was changed", part.title, beside.path));
    }
    // What still names it where it is: each is cleared first.
    let naming: Vec<String> = cells(&map).into_iter().filter(|c| part_named(&map, &c.from, &c.said).is_some_and(|k| k.path == name)).map(|c| c.at).collect();
    if !naming.is_empty() {
        return Err(format!("{name} is still named where it is, and is moved only once nothing names it there: {}. Change or remove those first. Nothing was changed", naming.join("; ")));
    }
    let after: Vec<ontology::Card> = map.iter().map(|c| ontology::Card { part_of: if c.path == name { Some(into.clone()) } else { c.part_of.clone() }, ..copy_of(c) }).collect();
    names_keep_their_meaning(&map, &after, &name)?;
    let text = fs::read_to_string(bundle.join(name.trim_start_matches('/'))).map_err(|e| format!("{name} could not be read: {e}"))?.replace("\r\n", "\n");
    // Only the front matter's line: the lines between the opening `---` and the one that closes it.
    let mut moved: Vec<String> = text.split('\n').map(String::from).collect();
    let end = if moved.first().map(String::as_str) == Some("---") { moved[1..].iter().position(|l| l == "---").map(|p| p + 1).unwrap_or(0) } else { 0 };
    if let Some(at) = (1..end).find(|i| moved[*i].starts_with("part_of:")) {
        moved[at] = format!("part_of: {into}");
    }
    let moved = mapchange::stamped(&moved.join("\n"));
    let mut said = mapchange::change_set_held(gate, &[(name.as_str(), mapchange::What::WholeText(&moved))], words)?;
    if said["applied"] == true {
        let _ = gate.ledger.add(senders::LIBRARY, kinds::PART_MOVED, json!({ "card": name, "was_part_of": was, "now_part_of": into, "users_words": words }));
        said["moved"] = json!({ "card": name, "was_part_of": was, "now_part_of": into, "note": "The card's file stays where it is." });
    }
    Ok(said)
}

/// The act that removes a part (spec 07, D1), tried first. Asked without the user's words, it writes one record entry
/// and returns what the removal would take: the counts (parts, inner parts, stories, files that would be tied to no part)
/// with their lists, every connection between a part that would go and one that stays, and each journey step whose
/// link into a story that would go would be taken out; and, with its list, each thing that would refuse the removal.
/// With the user's words, it makes that removal, where nothing refuses it and `shown` names the try the user was
/// shown of this same part, with what would go now the same as what it showed.
pub fn remove_part(shared: &Shared, card: &str, words: Option<&str>, shown: Option<u64>) -> Result<Value, String> {
    let Some(words) = words.filter(|w| !w.trim().is_empty()) else {
        let (bundle, store) = {
            let gate = crate::gate::lock(&shared);
            (crate::paths::plain(&cards::bundle(&gate)?), gate.tickets.clone())
        };
        let tried = try_removal(&bundle, &store, &cards::name(card))?;
        return shown_to_the_user(&mut crate::gate::lock(&shared), tried);
    };
    // On the user's words the try is made again under the one hold the removal is made under, so that what is
    // removed is what the try finds at that moment, and that is held against the try the user was shown.
    let mut gate = crate::gate::lock(&shared);
    let (bundle, store) = (crate::paths::plain(&cards::bundle(&gate)?), gate.tickets.clone());
    let tried = try_removal(&bundle, &store, &cards::name(card))?;
    remove_held(&mut gate, &bundle, tried, words, shown)
}

/// What the removal takes, as the try gave it: what its reply and the record list as what went.
const WHAT_GOES: [&str; 9] = ["part", "counts", "parts", "inner_parts", "stories", "ties", "files_untied", "connections", "journey_links"];

/// What a try says would go, and what would refuse it: what the user is shown, and what a yes is held against.
fn what_was_tried(tried: &Value) -> Value {
    let mut what = json!({});
    for key in WHAT_GOES.iter().chain(&["would_be_refused"]) {
        what[*key] = tried[*key].clone();
    }
    what
}

/// A try, put on the record under a number of its own, which is given back with it as `shown`.
fn shown_to_the_user(gate: &mut Gate, mut tried: Value) -> Result<Value, String> {
    let n = gate.ledger.add(senders::LIBRARY, kinds::PART_REMOVAL_TRIED, json!({ "part": tried["part"], "what": what_was_tried(&tried) })).map_err(|e| format!("the try could not be recorded: {e}. Nothing was changed"))?;
    tried["shown"] = json!(n);
    Ok(tried)
}

/// The removal on the user's words, of what the try says it takes, on a Gate that is held. It is refused, with the
/// lists, where the try says it would be. Where `shown` names no try of this part on the record, or one whose lists
/// differ from what would go now, nothing is removed and the new try is returned, with its own number. Otherwise the
/// going cards are taken off whole, the listed rows are taken out of the cards that stay, and the listed links are
/// taken out of the journeys, all as one set of changes, tried on a copy and written only if the map's checks are
/// met. Landed tickets, specs and the record are not touched.
fn remove_held(gate: &mut Gate, bundle: &std::path::Path, tried: Value, words: &str, shown: Option<u64>) -> Result<Value, String> {
    let part = tried["part"].as_str().unwrap_or("").to_string();
    let refusals = tried["would_be_refused"].as_array().cloned().unwrap_or_default();
    if !refusals.is_empty() {
        let each: Vec<String> = refusals.iter().map(|r| format!("{} ({})", r["why"].as_str().unwrap_or(""), r["list"])).collect();
        return Err(format!("the removal of {part} is refused: {}. Nothing was removed", each.join("; ")));
    }
    let what = what_was_tried(&tried);
    let seen = shown.is_some_and(|n| gate.ledger.entry(n).is_some_and(|e| e["kind"] == kinds::PART_REMOVAL_TRIED && e["body"]["part"] == part.as_str() && e["body"]["what"] == what));
    if !seen {
        let mut again = shown_to_the_user(gate, tried)?;
        again["why"] = json!(match shown {
            None => "the user's yes names no try that was shown: show the user this try, whole, and give its number as `shown` with their words. Nothing was removed".to_string(),
            Some(n) => format!("{n} is not the number of a try of removing {part}, or what would go has changed since it was shown: show the user this try, whole, and give its number as `shown` with their words. Nothing was removed"),
        });
        return Ok(again);
    }
    let tried = &tried;
    let mut going: Vec<String> = Vec::new();
    for key in ["parts", "stories", "ties"] {
        going.extend(crate::gate::strings(&tried[key]));
    }
    // The cards that stay and change: each with the rows of its connections and the journey links that go.
    let mut rows: Vec<(String, Vec<usize>)> = Vec::new();
    for k in tried["connections"].as_array().into_iter().flatten() {
        let (card, row) = (k["card"].as_str().unwrap_or("").to_string(), k["row"].as_u64().unwrap_or(0) as usize);
        if going.contains(&card) {
            continue;
        }
        match rows.iter_mut().find(|(c, _)| *c == card) {
            Some((_, r)) => r.push(row),
            None => rows.push((card, vec![row])),
        }
    }
    let mut links: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for j in tried["journey_links"].as_array().into_iter().flatten() {
        let (journey, step, story) = (j["journey"].as_str().unwrap_or("").to_string(), j["step"].as_str().unwrap_or("").to_string(), j["story"].as_str().unwrap_or("").to_string());
        match links.iter_mut().find(|(c, _)| *c == journey) {
            Some((_, l)) => l.push((step, story)),
            None => links.push((journey, vec![(step, story)])),
        }
    }
    let mut changed: Vec<(String, String)> = Vec::new();
    let mut staying: Vec<String> = rows.iter().map(|(c, _)| c.clone()).collect();
    staying.extend(links.iter().map(|(c, _)| c.clone()).filter(|c| !rows.iter().any(|(r, _)| r == c)));
    for card in staying {
        let before = fs::read_to_string(bundle.join(card.trim_start_matches('/'))).map_err(|e| format!("{card} could not be read: {e}. Nothing was removed"))?.replace("\r\n", "\n");
        let mut text = before.clone();
        if let Some((_, r)) = rows.iter().find(|(c, _)| *c == card) {
            text = without_rows(&text, r);
        }
        if let Some((_, l)) = links.iter().find(|(c, _)| *c == card) {
            text = without_links(&text, l);
        }
        if text != before {
            changed.push((card, mapchange::stamped(&text)));
        }
    }
    let mut set: Vec<(&str, mapchange::What)> = going.iter().map(|c| (c.as_str(), mapchange::What::Remove)).collect();
    set.extend(changed.iter().map(|(c, text)| (c.as_str(), mapchange::What::WholeText(text.as_str()))));
    let mut said = mapchange::change_set_held(gate, &set, words)?;
    let mut went = json!({});
    for key in WHAT_GOES {
        went[key] = tried[key].clone();
    }
    said["removed"] = json!(said["applied"] == true);
    if said["applied"] == true {
        let _ = gate.ledger.add(senders::LIBRARY, kinds::PART_REMOVED, json!({ "card": part, "users_words": words, "what_went": went }));
        said["what_went"] = went;
    }
    Ok(said)
}

/// The rows of a table in one section of a card, by their line on the card, the heading and its line of dashes left
/// out: the first of them is row 1, as a card's connections are counted.
fn table_rows(lines: &[String], section: &str) -> Vec<usize> {
    let Some(start) = lines.iter().position(|l| l.trim() == format!("# {section}")) else { return Vec::new() };
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    let dashes = |l: &str| {
        let inner = l.trim().trim_start_matches('|').trim_end_matches('|');
        inner.split('|').all(|c| !c.trim().is_empty() && c.trim().chars().all(|ch| ch == '-' || ch == ':'))
    };
    let all: Vec<usize> = (start + 1..end).filter(|i| lines[*i].trim_start().starts_with('|') && !dashes(&lines[*i])).collect();
    all.into_iter().skip(1).collect()
}

/// A card's text with the named rows of its connections taken out, and everything else as it is.
fn without_rows(text: &str, rows: &[usize]) -> String {
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    let at = table_rows(&lines, "Connections");
    let mut gone: Vec<usize> = rows.iter().filter_map(|r| r.checked_sub(1).and_then(|r| at.get(r).copied())).collect();
    gone.sort_unstable();
    gone.dedup();
    for i in gone.into_iter().rev() {
        lines.remove(i);
    }
    lines.join("\n")
}

/// A journey's text with the named links taken out of the cells under Opens into: each by the step's number and the
/// story's card. The step stays, and so does every other word of its cell, other links among them.
fn without_links(text: &str, links: &[(String, String)]) -> String {
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    let Some(start) = lines.iter().position(|l| l.trim() == "# Steps") else { return text.to_string() };
    let Some(head) = lines[start + 1..].iter().position(|l| l.trim_start().starts_with('|')).map(|p| start + 1 + p) else { return text.to_string() };
    let Some(column) = lines[head].split('|').position(|c| c.trim().eq_ignore_ascii_case("Opens into")) else { return text.to_string() };
    let number = lines[head].split('|').position(|c| c.trim() == "#");
    for (n, i) in table_rows(&lines, "Steps").into_iter().enumerate() {
        let mut cells: Vec<String> = lines[i].split('|').map(String::from).collect();
        let step = number.and_then(|c| cells.get(c)).map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).unwrap_or_else(|| (n + 1).to_string());
        let going: Vec<&String> = links.iter().filter(|(s, _)| *s == step).map(|(_, story)| story).collect();
        if going.is_empty() || column >= cells.len() {
            continue;
        }
        // Each link into a story that goes is cut out of the cell, with the one comma that parted it from the link
        // before it or after it; every other word of the cell stays as it is written.
        let mut cell = cells[column].clone();
        let mut from = 0;
        while let Some(mid) = cell[from..].find("](").map(|p| from + p) {
            let (Some(open), Some(end)) = (cell[from..mid].rfind('[').map(|p| from + p), cell[mid + 2..].find(')').map(|p| mid + 2 + p)) else {
                from = mid + 2;
                continue;
            };
            if !going.iter().any(|s| **s == cards::name(&cell[mid + 2..end])) {
                from = end + 1;
                continue;
            }
            let (mut left, mut right) = (cell[..open].trim_end().to_string(), cell[end + 1..].trim_start().to_string());
            if left.ends_with(',') {
                left.pop();
            } else if let Some(r) = right.strip_prefix(',') {
                right = r.trim_start().to_string();
            }
            from = left.len();
            cell = match (left.trim().is_empty(), right.trim().is_empty()) {
                (true, true) => " ".to_string(),
                (_, true) => format!("{left} "),
                (true, false) => format!(" {right}"),
                (false, false) => format!("{left} {right}"),
            };
            from = from.min(cell.len());
        }
        cells[column] = cell;
        lines[i] = cells.join("|");
    }
    lines.join("\n")
}

/// What removing the part at `name` would take, and what would refuse it. Nothing is written.
fn try_removal(bundle: &std::path::Path, store: &crate::tracker::Store, name: &str) -> Result<Value, String> {
    let map = ontology::read(bundle);
    let nodes: Vec<&ontology::Card> = map.iter().filter(|c| c.kind == "Node").collect();
    let part = nodes.iter().find(|c| c.path == name).ok_or_else(|| format!("{name} is not a part of the map. Nothing was changed"))?;
    // The part and every part inside it, at any depth, in the map's order.
    let mut going: Vec<String> = vec![part.path.clone()];
    loop {
        let more: Vec<String> = nodes.iter().filter(|c| !going.contains(&c.path) && c.part_of.as_ref().is_some_and(|p| going.contains(p))).map(|c| c.path.clone()).collect();
        if more.is_empty() {
            break;
        }
        going.extend(more);
    }
    let mut parts: Vec<String> = going.clone();
    parts.sort();
    let inner: Vec<String> = parts.iter().filter(|p| **p != part.path).cloned().collect();
    let goes = |p: &str| going.iter().any(|g| g == p);
    let mut stories: Vec<String> = map.iter().filter(|c| c.kind == "Story" && c.owned_by.as_deref().is_some_and(goes)).map(|c| c.path.clone()).collect();
    stories.sort();
    // The ties of the parts that go, and the files tied to no part once they go.
    let mut found = Vec::new();
    cards::walk(bundle, bundle, &mut found);
    let mut ties: Vec<String> = found
        .iter()
        .filter(|(_, text)| {
            let (f, _) = cards::front(text);
            f.get("type").and_then(|v| v.as_str()) == Some("Binding") && f.get("node").and_then(|v| v.as_str()).is_some_and(|n| goes(&cards::name(n.trim())))
        })
        .map(|(path, _)| path.clone())
        .collect();
    ties.sort();
    let tied = crate::bindings::read(bundle);
    let kept: Vec<&String> = tied.iter().filter(|(p, _)| !goes(p)).flat_map(|(_, f)| f).collect();
    let mut untied: Vec<String> = tied.iter().filter(|(p, _)| goes(p)).flat_map(|(_, f)| f.clone()).filter(|f| !kept.contains(&f)).collect();
    untied.sort();
    untied.dedup();
    // Every connection the removal would take: one on a card that stays with an end that means a part that goes, and
    // one written on a card that goes with an end that means a part that stays. Each by its card, its row in the
    // table, its id where it has one, and its two ends, so that no two rows are ever one entry.
    let mut connections: Vec<Value> = Vec::new();
    for c in map.iter().filter(|c| c.kind == "Node") {
        let here_goes = goes(&c.path);
        for (row, k) in ontology::connections(&c.body).into_iter().enumerate() {
            if [&k.from, &k.to].iter().any(|end| part_named(&map, &c.path, end).is_some_and(|p| goes(&p.path) != here_goes)) {
                connections.push(json!({ "card": c.path, "row": row + 1, "id": k.id, "from": k.from, "to": k.to }));
            }
        }
    }
    connections.sort_by_key(|k| (k["card"].as_str().unwrap_or("").to_string(), k["row"].as_u64().unwrap_or(0)));
    // The steps of stories that belong to a part that stays and pass through a part that goes.
    let mut passing: Vec<String> = Vec::new();
    for c in cells(&map).into_iter().filter(|c| !goes(&c.card) && !stories.contains(&c.card) && map.iter().any(|k| k.path == c.card && k.kind == "Story")) {
        if part_named(&map, &c.from, &c.said).is_some_and(|k| goes(&k.path)) && !passing.contains(&c.at) {
            passing.push(c.at);
        }
    }
    let mut journey_links = Vec::new();
    for j in map.iter().filter(|c| c.kind == "Journey") {
        for (step, into) in ontology::journey_steps(&j.body) {
            for story in into.iter().filter(|s| stories.contains(s)) {
                journey_links.push(json!({ "journey": j.path, "step": step, "story": story }));
            }
        }
    }
    let mut would_be_refused = Vec::new();
    if !passing.is_empty() {
        would_be_refused.push(json!({ "about": "stories", "why": "a story that belongs to a part that stays still passes through a part that would go. The user changes or removes that story first", "list": passing }));
    }
    // The tickets that point at a card that would go (a part, a story or a tie) and are neither landed nor withdrawn:
    // tickets that build by their pointers, and decision tickets, which are neither until they are settled, by the
    // cards they came from. A pointer to a section of a card, after a '#', points at that card. A store that could
    // not be asked is not taken for one that holds none.
    let every_going: Vec<&String> = parts.iter().chain(&stories).chain(&ties).collect();
    let at_going = |cards_of: &Value| -> Vec<String> {
        let mut at: Vec<String> = crate::gate::strings(cards_of).iter().map(|c| cards::name(c.split('#').next().unwrap_or(""))).filter(|c| every_going.contains(&c)).collect();
        at.dedup();
        at
    };
    let mut open = Vec::new();
    for t in store.list().map_err(|e| format!("the tickets could not be read, so the try cannot say whether one points at the part: {e}. Nothing was changed"))? {
        let state = t["state"].as_str().unwrap_or("");
        let points_at = at_going(&t["pointers"]);
        if state != states::LANDED && state != states::WITHDRAWN && !points_at.is_empty() {
            open.push(json!({ "ticket": t["name"], "title": t["title"], "state": state, "points_at": points_at }));
        }
    }
    for t in store.decisions().map_err(|e| format!("the decision tickets could not be read, so the try cannot say whether one points at the part: {e}. Nothing was changed"))? {
        let points_at = at_going(&t["cards"]);
        if t["standing"] != standings::SETTLED && !points_at.is_empty() {
            open.push(json!({ "ticket": t["id"], "title": t["name"], "state": t["standing"], "decision": true, "points_at": points_at }));
        }
    }
    open.sort_by_key(|t| t["ticket"].as_str().unwrap_or("").to_string());
    if !open.is_empty() {
        would_be_refused.push(json!({ "about": "tickets", "why": "a ticket that is neither landed nor withdrawn, a decision ticket among them, points at a card that would go: a part, a story or a tie", "list": open }));
    }
    if part.part_of.is_none() {
        would_be_refused.push(json!({ "about": "project", "why": "this is the project's own card, and the project's own card cannot be removed", "list": [part.path] }));
    }
    Ok(json!({
        "removed": false,
        "part": part.path,
        "counts": { "parts": parts.len(), "inner_parts": inner.len(), "stories": stories.len(), "files_untied": untied.len() },
        "parts": parts, "inner_parts": inner, "stories": stories, "ties": ties, "files_untied": untied,
        "connections": connections, "journey_links": journey_links,
        "would_be_refused": would_be_refused,
        "note": "This is the try: nothing was written. Show the user the counts and the lists, whole, before their word.",
    }))
}

/// A change to one card, as the Orc's step that changes a card asks for it. Where it changes the title of a part,
/// by the step for renaming or by the older one that sets the title, it is the act that renames the part; anything
/// else is the change to one card it always was.
pub fn change_card(shared: &Shared, card: &str, steps: &Value, words: &str) -> Result<Value, String> {
    let mut gate = crate::gate::lock(&shared);
    change_card_held(&mut gate, card, steps, words)
}

fn change_card_held(gate: &mut Gate, card: &str, steps: &Value, words: &str) -> Result<Value, String> {
    let all = steps.as_array().cloned().unwrap_or_default();
    let renames: Vec<&Value> = all.iter().filter(|s| sets_title(s)).collect();
    let name = cards::name(card);
    let bundle = crate::paths::plain(&cards::bundle(gate)?);
    let map = ontology::read(&bundle);
    let part = map.iter().find(|c| c.kind == "Node" && c.path == name);
    let (Some(part), Some(step)) = (part, renames.first()) else {
        if renames.iter().any(|s| s["op"] == "rename") {
            return Err(format!("rename changes the title of a part, and {name} is not a part of the map. Nothing was changed"));
        }
        return mapchange::change_held(gate, card, mapchange::What::Steps(steps), words);
    };
    if renames.len() > 1 {
        return Err("a part's title is changed once in one change. Nothing was changed".into());
    }
    if words.trim().is_empty() {
        return Err("a change to the map needs the user's own words agreeing to it. The Orc does not change the map on its own account".into());
    }
    let raw = step["new"].as_str().unwrap_or("");
    // One line, and no upright bar: the title is written into the cells of tables.
    if raw.contains(['\n', '\r', '|']) {
        return Err("a part's new title is one line, with no upright bar in it. Nothing was changed".into());
    }
    let new = raw.trim();
    if new.is_empty() {
        return Err("renaming a part needs its new title. Nothing was changed".into());
    }
    let old = part.title.clone();
    if old == new {
        return Err("the change would leave the card as it is".into());
    }
    let nodes: Vec<&ontology::Card> = map.iter().filter(|c| c.kind == "Node").collect();
    if let Some(beside) = nodes.iter().find(|c| c.path != part.path && c.part_of == part.part_of && same(&c.title, new)) {
        return Err(format!("{new} is already the title of {}, a part beside it. Two parts beside each other cannot share a title. Nothing was changed", beside.path));
    }
    let names_the_part = |from: &str, said: &str| part_named(&map, from, said).is_some_and(|k| k.path == part.path);
    let mut set: Vec<(String, String)> = Vec::new();
    for c in &map {
        let rel = c.path.trim_start_matches('/');
        let Ok(before) = fs::read_to_string(bundle.join(rel)) else { continue };
        let mut text = before.replace("\r\n", "\n");
        if c.path == part.path {
            // The part's own card: whatever else was asked of it, then its title.
            for s in all.iter().filter(|s| !sets_title(s)) {
                text = mapchange::apply(&text, s)?;
            }
            text = mapchange::apply(&text, &json!({ "op": "set_front", "key": "title", "new": new }))?;
        }
        if c.kind == "Node" {
            text = rename_cells(&text, "Connections", &["from", "to"], &|said| names_the_part(&c.path, said), new);
        }
        if let (true, Some(owner)) = (c.kind == "Story", c.owned_by.as_deref()) {
            text = rename_cells(&text, "Steps", &["who"], &|said| names_the_part(owner, said), new);
        }
        if text != before.replace("\r\n", "\n") {
            set.push((c.path.clone(), mapchange::stamped(&text)));
        }
    }
    // The map as it would be after the rename: the part's new title, and the cards the rename writes as written.
    let after: Vec<ontology::Card> = map
        .iter()
        .map(|c| {
            let body = set.iter().find(|(at, _)| *at == c.path).map(|(_, text)| cards::front(text).1).unwrap_or_else(|| c.body.clone());
            ontology::Card { title: if c.path == part.path { new.to_string() } else { c.title.clone() }, body, ..copy_of(c) }
        })
        .collect();
    names_keep_their_meaning(&map, &after, &part.path)?;
    let whole: Vec<(&str, mapchange::What)> = set.iter().map(|(at, text)| (at.as_str(), mapchange::What::WholeText(text.as_str()))).collect();
    let mut said = mapchange::change_set_held(gate, &whole, words)?;
    let changed: Vec<&str> = set.iter().map(|(at, _)| at.as_str()).collect();
    if said["applied"] == true {
        let _ = gate.ledger.add(senders::LIBRARY, kinds::PART_RENAMED, json!({ "card": part.path, "old_title": old, "new_title": new, "users_words": words, "cards": changed }));
        said["renamed"] = json!({ "card": part.path, "old_title": old, "new_title": new, "cards": changed, "note": "The card's file keeps its name." });
    }
    Ok(said)
}
