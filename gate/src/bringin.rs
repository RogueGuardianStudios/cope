//! What a brought-in map carries (spec 07, "The first pass of fixes from the walk", C3 and C5). From another
//! project's folder of cards it works out the set to carry into a port. It reads and decides, and writes nothing:
//! what it gives is handed to the one copying step (`copying`), which tries and writes.
//!
//! Carried: the parts with their purposes, the connections, the behaviours, the stories and the project's
//! journeys. Not carried: the code graph and the other facts cards, the taxonomy, specs, charts, tickets, the
//! record, the settings, and any other card. The port keeps its own top card, with its own name and goal.
//!
//! `bring` gives the carried set marked (C5): every carried card says which project it came from, the day, and the
//! original's commit where the original is a git repository, under the copying step's own keys; the port's top card
//! is not marked. 'Inferred' and 'reviewed' are kept as they were; a carried behaviour keeps its quote, pointing at
//! the original's file, and reads as from the original, not yet shown here; the names of the Runner sessions that
//! did the extracting are dropped.

use crate::cards;
use std::path::Path;

/// The kinds of card that are carried: a part (which holds its purpose, its behaviours and the connections
/// between its own parts), a story and a journey. Every other kind stays in the original.
const CARRIED: [&str; 3] = ["Node", "Story", "Journey"];

/// A link in a carried card to a card that is not carried, turned into plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turned {
    /// The carried card the link was on, at its place in the port.
    pub card: String,
    /// The card the link pointed to, as the original's map wrote it.
    pub link: String,
    /// The words it was turned into: the linked card's title.
    pub words: String,
}

/// What bringing a map in would carry.
#[derive(Debug, Clone)]
pub struct Carried {
    /// The original's name: the title of its top card.
    pub original: String,
    /// The carried cards, each at its place in the port and with its whole text. The original's top card is not
    /// among them: what it holds for the port is on `top`.
    pub cards: Vec<(String, String)>,
    /// The port's own top card, at its place and with its whole text: the port's name and goal as they were, the
    /// original's goal as one line beside the port's, and the original's top card's behaviours and connections.
    pub top: (String, String),
    /// Every link turned into plain words, with the card it was on.
    pub turned: Vec<Turned>,
    /// Where the carried cards came from, as each of them is marked with it (C5). None where they are not marked.
    pub mark: Option<Mark>,
    /// Each part's tie to the original's files, carried as a reference tie (C4): the card at its place in the port
    /// and its whole text. The port's own ties are not among them: they start empty.
    pub ties: Vec<(String, String)>,
}

/// Where a carried set came from: the original's name, the day it was carried, and the original's commit where the
/// original is a git repository. Each carried card holds it as the last lines of its front matter, written the one
/// way the copying step writes it, and the port's own top card does not.
pub use crate::copying::Mark;

/// The commit the original's project folder is at, where that folder is a git repository of its own. The Gate
/// reads a repository only through git, as it does for a pinned source of guidance.
fn commit_of(project: &Path) -> Option<String> {
    let same = |a: &str| std::fs::canonicalize(a.trim()).ok().zip(std::fs::canonicalize(project).ok()).is_some_and(|(x, y)| x == y);
    let top = crate::git::output(project, &[], &["rev-parse", "--show-toplevel"]).ok()?;
    if !same(&top) {
        return None;
    }
    let head = crate::git::output(project, &[], &["rev-parse", "HEAD"]).ok()?.trim().to_string();
    (!head.is_empty() && !head.contains(['\n', '\r'])).then_some(head)
}

/// What bringing in the map of the project in `original_project`, whose folder of cards is `original`, would carry
/// into the port whose folder of cards is `port` (C3), with every carried card marked with where it came from
/// (C5). Both projects are read, and nothing is written in either.
pub fn bring(original_project: &Path, original: &Path, port: &Path) -> Result<Carried, String> {
    let mut c = carry(original, port)?;
    // The original's name is the mark on every carried card, so it is on one line, as the copying step asks of it.
    if c.original.trim().is_empty() || c.original.contains(['\n', '\r']) {
        return Err("the original's name, the title of its card for the project, is not on one line, so where the cards came from cannot be marked on them".into());
    }
    let mark = Mark { project: c.original.clone(), on: crate::clock::iso_now()[..10].to_string(), commit: commit_of(original_project) };
    for (place, text) in c.cards.iter_mut() {
        let kept = without_sessions(&from_the_original(text, &[]));
        *text = mark.on_card(&kept).ok_or_else(|| format!("{place} has no front matter, so where it came from cannot be marked on it"))?;
    }
    for (place, text) in c.ties.iter_mut() {
        *text = mark.on_card(text).ok_or_else(|| format!("{place} has no front matter, so where it came from cannot be marked on it"))?;
    }
    // The port's top card is its own and is not marked. The behaviours it was handed are from the original; the
    // ones it held already are its own.
    let ours = read_all(port);
    let own: Vec<String> = section(&top_of(&ours, "the port's")?.text, "Behaviours").unwrap_or_default().lines().filter(|l| l.trim_start().starts_with("- ")).map(String::from).collect();
    c.top.1 = without_sessions(&from_the_original(&c.top.1, &own));
    c.mark = Some(mark);
    Ok(c)
}

/// The look at another project's map (C1, C2): the original's name and what bringing its map in would carry,
/// counted from the carried set `bring` gives, with how many links to cards that are not carried would be turned
/// into plain words. It holds no card's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counts {
    pub original: String,
    pub parts: usize,
    pub connections: usize,
    pub behaviours: usize,
    pub stories: usize,
    pub journeys: usize,
    pub links_turned: usize,
}

/// The counts of a carried set. The parts are the carried cards of parts, the original's top card being the project
/// and not a part; the connections are the rows of the Connections tables of those cards and of what the original's
/// top card handed the port's; the behaviours are those marked as from the original, on the carried parts and on the
/// port's top card, so the port's own are not counted.
pub fn counts(c: &Carried) -> Counts {
    let kind = |t: &str| cards::front(t).0.get("type").and_then(|v| v.as_str()).map(|k| k.trim().to_string()).unwrap_or_default();
    let of = |k: &str| c.cards.iter().filter(|(_, t)| kind(t) == k).count();
    let parts: Vec<&str> = c.cards.iter().filter(|(_, t)| kind(t) == "Node").map(|(_, t)| t.as_str()).chain([c.top.1.as_str()]).collect();
    let connections = parts.iter().map(|t| crate::ontology::connections(&cards::front(t).1).len()).sum();
    let behaviours = parts.iter().map(|t| section(t, "Behaviours").unwrap_or_default().lines().filter(|l| l.trim_start().starts_with("- ") && l.trim_end().ends_with(NOT_YET_SHOWN)).count()).sum();
    Counts { original: c.original.clone(), parts: of("Node"), connections, behaviours, stories: of("Story"), journeys: of("Journey"), links_turned: c.turned.len() }
}

/// Why a folder given as the original cannot be looked at, if it cannot: it must be a whole path on this machine,
/// and not on the network, to a folder that is there and is not the port's own project.
fn not_a_folder_to_look_at(port_project: &Path, original: &str) -> Option<String> {
    let at = Path::new(original);
    if original.trim().is_empty() || !at.is_absolute() || ["\\\\", "//", "\\/", "/\\"].iter().any(|two| original.starts_with(two)) {
        return Some(format!("the original's folder is given as a whole path on this machine and not on the network, and {original:?} is not one"));
    }
    let Ok(real) = std::fs::canonicalize(at).map_err(|_| ()).and_then(|r| if r.is_dir() { Ok(r) } else { Err(()) }) else {
        return Some(format!("there is no folder at {original}"));
    };
    if std::fs::canonicalize(port_project).is_ok_and(|p| p == real) {
        return Some(format!("{original} is this project itself, and not another project"));
    }
    None
}

/// Where the original has no map: the words the reply holds.
fn no_map(original: &str, why: &str) -> serde_json::Value {
    serde_json::json!({
        "original_folder": original,
        "has_a_map": false,
        "why": format!("The project at {original} has no map: {why}. Nothing was read into this project and nothing was written anywhere. Tell the user to run COPE in {original} first, so that it has a map, and then to look again from here."),
    })
}

/// Look at the map of the project in the folder `original`, from the port whose project is `port_project` with the
/// settings `port_settings` (C1, C2). The Gate reads the original's settings and its folder of cards itself, read
/// only, and the port's folder of cards, and writes nothing anywhere. The reply is the original's name and the six
/// counts, or, where the original has no map, the words that say so. A folder that cannot be looked at is refused.
pub fn look(port_project: &Path, port_settings: &serde_json::Value, original: &str) -> Result<serde_json::Value, String> {
    let (carried, _) = match carried_from(port_project, port_settings, original)? {
        Ok(found) => found,
        Err(no) => return Ok(no),
    };
    let n = counts(&carried);
    Ok(serde_json::json!({
        "original": n.original,
        "parts": n.parts,
        "connections": n.connections,
        "behaviours": n.behaviours,
        "stories": n.stories,
        "journeys": n.journeys,
        "links_turned_into_words": n.links_turned,
        "next": "Nothing was written. Show the user these counts and ask for their word before the map is brought in.",
    }))
}

/// What bringing in the map of the project in the folder `original` would carry into the port, with the port's
/// folder of cards; or, where the original has no map, the words that say so. A folder that cannot be looked at is
/// refused. Both projects are read, and nothing is written in either.
fn carried_from(port_project: &Path, port_settings: &serde_json::Value, original: &str) -> Result<Result<(Carried, std::path::PathBuf), serde_json::Value>, String> {
    if let Some(why) = not_a_folder_to_look_at(port_project, original) {
        return Err(format!("{why}. Nothing was read and nothing was written"));
    }
    let root = std::fs::canonicalize(original).map_err(|e| e.to_string())?;
    let Some(settings) = std::fs::read_to_string(root.join(".cope").join("settings.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else {
        return Ok(Err(no_map(original, "it is not set up for COPE")));
    };
    let name = settings["cards"].as_str().unwrap_or("map");
    // The original's folder of cards is the one its settings name, inside it.
    let Some(theirs) = std::fs::canonicalize(root.join(name)).ok().filter(|c| c.is_dir() && c.starts_with(&root)) else {
        return Ok(Err(no_map(original, &format!("its settings name the folder of cards {name}, and there is no such folder in it"))));
    };
    let ours = port_project.join(port_settings["cards"].as_str().ok_or("the port's settings do not say where its cards are")?);
    match bring(&root, &theirs, &ours) {
        Ok(c) => Ok(Ok((c, ours))),
        Err(why) if why.starts_with("the original's map has no card for the project") => Ok(Err(no_map(original, "its folder of cards holds no card for the project"))),
        Err(why) => Err(format!("the original's map could not be looked at: {why}. Nothing was written")),
    }
}

/// Bring the whole map of the project in the folder `original` into this project, the port, on the user's words
/// `words` (C1, C3, C6). Without the words it is refused and nothing is read. It goes only into a project with no
/// parts yet, and only once. The carried cards, marked, and the port's own top card go through the one copying step
/// as one tried act: if the map's checks fail on the copy, the fault is the original map's own, nothing is written,
/// and the reply says what failed and that it is put right in the original's own project. Nothing is written in the
/// original's project. The record keeps the original, the day, and every link turned into plain words with the card
/// it was on, and no card's text. The original's folder becomes the project's source folder (C7): it is judged as a
/// source folder before anything is written, and a folder refused is refused here with nothing written; the setting
/// is written through the act that writes a setting only once the cards are written, so a failed try writes none.
pub fn bring_in(shared: &crate::gate::Shared, original: &str, words: Option<&str>) -> Result<serde_json::Value, String> {
    use crate::names::{kinds, senders};
    let Some(words) = words.filter(|w| !w.trim().is_empty()) else {
        return Err("a map is brought in only on the user's own words agreeing to it, and none were given. Nothing was read and nothing was written".into());
    };
    // The folders are read with the Gate let go of, as the look reads them.
    let (project, settings) = {
        let g = crate::gate::lock(shared);
        (g.project.clone(), g.settings.clone())
    };
    let (carried, ours) = match carried_from(&project, &settings, original)? {
        Ok(found) => found,
        Err(no) => return Err(no["why"].as_str().unwrap_or("the original has no map").to_string()),
    };
    // The original's folder is to be the project's source folder (C7, B10): it is judged first, as the act that writes
    // the setting judges it, so a folder that act would refuse is refused here, in its words, and nothing is written.
    if let Some(why) = crate::settings::source_folder_refused(&project, original) {
        return Err(format!("the original's folder cannot be this project's source folder, so the map was not brought in: {why}"));
    }
    let mut g = crate::gate::lock(shared);
    if g.ledger.select_count(&crate::ledger::Query::all().kind(kinds::MAP_BROUGHT_IN)) > 0 {
        return Err("a map has already been brought into this project, and a port has one original: a map is brought in only once, and only whole. Nothing was written".into());
    }
    let parts: Vec<String> = read_all(&ours).into_iter().filter(|c| c.kind == "Node" && c.part_of.is_some()).map(|c| c.title).collect();
    if !parts.is_empty() {
        return Err(format!("this project has parts already ({}): a map is brought in only whole, into a project with no parts yet. Nothing was written", parts.join(", ")));
    }
    let mark = carried.mark.clone().ok_or("the carried cards are not marked")?;
    // The reference ties go in the same tried act as the cards they tie.
    let set: Vec<(&str, &str)> = carried.cards.iter().chain(carried.ties.iter()).map(|(place, text)| (place.as_str(), text.as_str())).collect();
    // The port's top card goes in the same act, with no mark, where bringing in changes it.
    let (top, top_text) = (&carried.top.0, &carried.top.1);
    let unchanged = std::fs::read_to_string(ours.join(top.trim_start_matches('/'))).is_ok_and(|now| &now == top_text);
    let own: Vec<(&str, &str)> = if unchanged { Vec::new() } else { vec![(top.as_str(), top_text.as_str())] };
    let from = crate::copying::Source { project: &carried.original, commit: mark.commit.as_deref() };
    let reply = crate::copying::copy_in_with_held(&mut g, &set, &own, &from, words)?;
    let turned: Vec<serde_json::Value> = carried.turned.iter().map(|t| serde_json::json!({ "card": t.card, "link": t.link, "words": t.words })).collect();
    if reply["applied"] != true {
        return Ok(serde_json::json!({
            "applied": false,
            "original": carried.original,
            "why": format!("The original's own map does not pass the map's checks, so it was not brought in and nothing was written in this project. What failed is under checks_not_met. It is put right in the original's own project, by running COPE in {original}, and then brought in again from here: this project does not repair the original's map."),
            "checks_not_met": reply["checks_not_met"],
        }));
    }
    let tied: Vec<String> = carried.ties.iter().filter_map(|(_, t)| cards::front(t).0.get("node").and_then(|v| v.as_str()).map(|n| cards::name(n.trim()))).collect();
    g.ledger.add(senders::LIBRARY, kinds::MAP_BROUGHT_IN, serde_json::json!({ "original": carried.original, "folder": original, "on": mark.on, "commit": mark.commit, "links_turned": turned, "reference_ties": tied })).map_err(|e| e.to_string())?;
    let n = counts(&carried);
    drop(g);
    // Only once the cards are written is the source folder written, through the act that writes a setting, on the
    // same words. A project whose settings file is not there has no setting to write.
    let source_folder = if project.join(".cope").join("settings.json").is_file() {
        match crate::settings::write(shared, crate::names::SOURCE_FOLDER, &serde_json::json!(original), Some(words)) {
            Ok(written) => written["written"].clone(),
            Err(why) => serde_json::json!({ "written": false, "why": why }),
        }
    } else {
        serde_json::json!({ "written": false, "why": "this project has no settings file, so no source folder was written" })
    };
    Ok(serde_json::json!({
        "applied": true,
        "original": carried.original,
        "on": mark.on,
        "commit": mark.commit,
        "parts": n.parts, "connections": n.connections, "behaviours": n.behaviours, "stories": n.stories, "journeys": n.journeys,
        "links_turned": turned,
        "reference_ties": tied,
        "checks_met": reply["checks_met"],
        "source_folder": source_folder,
        "next": "The map is brought in, and from now on the copy is this project's own: changing it does not touch the original, and nothing flows in later.",
    }))
}

/// The parts of the map in the folder of cards `bundle` that are not yet ported (C7): each part, the project's own
/// card aside, that has a reference tie and no tie of its own with a file in it, by its card and its title. Being
/// not yet ported is neither a fault nor missing code: it is where a port stands until its own files are tied.
pub fn not_yet_ported(bundle: &Path) -> Vec<(String, String)> {
    let own = crate::bindings::read(bundle);
    let parts = read_all(bundle);
    crate::bindings::references(bundle)
        .into_keys()
        .filter(|node| own.get(node).is_none_or(|files| files.is_empty()))
        .filter_map(|node| parts.iter().find(|c| c.place == node && c.kind == "Node" && c.part_of.is_some()).map(|c| (node.clone(), if c.title.is_empty() { node.clone() } else { c.title.clone() })))
        .collect()
}

/// What 'where am I' and the page say of a map brought in (C7), from the record `entries` and the folder of cards
/// `bundle`: the original's name, its folder, the day, and the parts not yet ported by card and title. Names, the day
/// and counts only, never a card's text. Null where no map was brought in.
pub fn seen(entries: &[serde_json::Value], bundle: Option<&Path>) -> serde_json::Value {
    let Some(e) = entries.iter().find(|e| e["kind"] == crate::names::kinds::MAP_BROUGHT_IN) else { return serde_json::Value::Null };
    let b = &e["body"];
    let waiting: Vec<serde_json::Value> = bundle.map(not_yet_ported).unwrap_or_default().into_iter().map(|(card, title)| serde_json::json!({ "card": card, "title": title })).collect();
    serde_json::json!({
        "original": b["original"],
        "folder": b["folder"],
        "on": b["on"],
        "not_yet_ported_count": waiting.len(),
        "not_yet_ported": waiting,
        "note": "Each part listed is not yet ported: it has a tie to the original's files and none yet to this project's own. That is where a port stands, not a fault, and not missing code.",
    })
}

/// What a carried behaviour is followed by: it was shown in the original, and the port's own work has not shown it.
const NOT_YET_SHOWN: &str = "From the original, not yet shown here.";

/// A card's text with each of its behaviours, but those in `own`, read as from the original: its quote points at
/// the original's file, and it says it is not yet shown here. Nothing else of the card changes.
fn from_the_original(text: &str, own: &[String]) -> String {
    let crlf = text.contains("\r\n");
    let plain = text.replace("\r\n", "\n");
    if section(&plain, "Behaviours").is_none() {
        return text.to_string();
    }
    let out = with_section(&plain, "Behaviours", |held| {
        held.lines()
            .map(|l| {
                if !l.trim_start().starts_with("- ") || own.iter().any(|o| o == l) {
                    return l.to_string();
                }
                format!("{} {NOT_YET_SHOWN}", l.trim_end().replacen(" Shown by `", " Shown in the original by `", 1))
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    // The section is given back as it was laid out, its last line ending where the card's did.
    let out = if plain.ends_with('\n') { out } else { out.trim_end_matches('\n').to_string() };
    if crlf {
        out.replace('\n', "\r\n")
    } else {
        out
    }
}

/// A card's text with the name of every Runner session in it said as "a Runner". A session's name is the one the
/// Gate gives it, a name and a number joined by a dash, and the cards say who extracted or checked a thing by it.
fn without_sessions(text: &str) -> String {
    let is_name = |w: &str| {
        let (head, number) = match w.rsplit_once('-') {
            Some(two) => two,
            None => return false,
        };
        !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) && head.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
    };
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("by ") {
        let starts_a_word = rest[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = &rest[at + 3..];
        let len = after.find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).unwrap_or(after.len());
        let word = &after[..len];
        // A word followed by a dot and a digit is a version, not a session.
        let version = after[len..].strip_prefix('.').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        if starts_a_word && is_name(word) && !version {
            out.push_str(&rest[..at + 3]);
            out.push_str("a Runner");
            rest = &after[len..];
        } else {
            out.push_str(&rest[..at + 3]);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// One card read from a folder of cards.
struct Read {
    place: String,
    text: String,
    kind: String,
    title: String,
    part_of: Option<String>,
}

fn read_all(folder: &Path) -> Vec<Read> {
    let mut found = Vec::new();
    cards::walk(folder, folder, &mut found);
    found
        .into_iter()
        .map(|(place, text)| {
            let (f, _) = cards::front(&text);
            let get = |k: &str| f.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(String::from);
            Read { kind: get("type").unwrap_or_default(), title: get("title").unwrap_or_default(), part_of: get("part_of").map(|p| cards::name(&p)), place, text }
        })
        .collect()
}

/// The one card of a folder that is a part of nothing: the project.
fn top_of<'a>(all: &'a [Read], whose: &str) -> Result<&'a Read, String> {
    let tops: Vec<&Read> = all.iter().filter(|c| c.kind == "Node" && c.part_of.is_none()).collect();
    match tops.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("{whose} map has no card for the project")),
        _ => Err(format!("{whose} map has more than one card that is part of nothing")),
    }
}

/// The lines of one section of a body, heading left out, or nothing where there is no such section.
fn section(text: &str, name: &str) -> Option<String> {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|l| l.trim() == format!("# {name}"))?;
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    Some(lines[start + 1..end].join("\n"))
}

/// The text with one section's lines (heading left out) put in place of what they were. Where there is no such
/// section it is added at the end. The text is in plain line endings.
fn with_section(text: &str, name: &str, change: impl FnOnce(&str) -> String) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines.iter().position(|l| l.trim() == format!("# {name}")) else {
        return format!("{}\n\n# {name}\n{}\n", text.trim_end(), change("").trim_end());
    };
    let end = lines[start + 1..].iter().position(|l| l.starts_with("# ")).map(|p| start + 1 + p).unwrap_or(lines.len());
    let held = lines[start + 1..end].join("\n");
    let mut out: Vec<String> = lines[..=start].iter().map(|l| l.to_string()).collect();
    out.push(change(&held).trim_end().to_string());
    if end < lines.len() {
        out.push(String::new());
        out.extend(lines[end..].iter().map(|l| l.to_string()));
    }
    format!("{}\n", out.join("\n"))
}

/// What becomes of one link of a carried card.
enum Link {
    Keep,
    /// A link to another place, for a card that stands in the place of the one linked.
    To(String),
    /// No link: these words in its place.
    Words(String),
}

/// A card's text with each link to another card decided again: the links in its words, written `[words](/place.md)`,
/// and the places named in its front matter. With it, each link turned into words, as the place and the words.
fn relink(text: &str, decide: &dyn Fn(&str) -> Link) -> (String, Vec<(String, String)>) {
    let mut turned = Vec::new();
    let crlf = text.contains("\r\n");
    let text = text.replace("\r\n", "\n");
    let (front, body) = match text.strip_prefix("---\n").and_then(|rest| rest.find("\n---\n").map(|end| (&rest[..end], &rest[end + 5..]))) {
        Some((front, body)) => (Some(front), body),
        None => (None, text.as_str()),
    };
    let mut out = String::new();
    if let Some(front) = front {
        out.push_str("---\n");
        let mut word = String::new();
        let put_word = |word: &mut String, out: &mut String, turned: &mut Vec<(String, String)>| {
            if word.starts_with('/') && word.ends_with(".md") {
                match decide(word) {
                    Link::Keep => out.push_str(word),
                    Link::To(place) => out.push_str(&place),
                    // In front matter the words are written quoted, as a value is.
                    Link::Words(words) => {
                        out.push_str(&serde_json::Value::String(words.clone()).to_string());
                        turned.push((word.clone(), words));
                    }
                }
            } else {
                out.push_str(word);
            }
            word.clear();
        };
        for ch in front.chars() {
            if ch.is_whitespace() || matches!(ch, ',' | '[' | ']' | '{' | '}') {
                put_word(&mut word, &mut out, &mut turned);
                out.push(ch);
            } else {
                word.push(ch);
            }
        }
        put_word(&mut word, &mut out, &mut turned);
        out.push_str("\n---\n");
    }
    let mut rest = body;
    while let Some(at) = rest.find("](") {
        let Some(len) = rest[at + 2..].find(')') else { break };
        let target = &rest[at + 2..at + 2 + len];
        let (place, anchor) = target.split_once('#').map(|(p, a)| (p, Some(a))).unwrap_or((target, None));
        let open = rest[..at].rfind(['[', '\n']).filter(|&o| rest.as_bytes()[o] == b'[');
        let after = at + 2 + len + 1;
        match (open, place.starts_with('/') && place.ends_with(".md")) {
            (Some(open), true) => {
                out.push_str(&rest[..open]);
                let words = &rest[open + 1..at];
                match decide(place) {
                    Link::Keep => out.push_str(&rest[open..after]),
                    Link::To(to) => out.push_str(&format!("[{words}]({to}{})", anchor.map(|a| format!("#{a}")).unwrap_or_default())),
                    Link::Words(title) => {
                        out.push_str(&title);
                        turned.push((place.to_string(), title));
                    }
                }
            }
            _ => out.push_str(&rest[..after]),
        }
        rest = &rest[after..];
    }
    out.push_str(rest);
    (if crlf { out.replace('\n', "\r\n") } else { out }, turned)
}

/// Work out what bringing in the map in the folder of cards `original` would carry into the port whose folder of
/// cards is `port`. Both are read, and nothing is written.
pub fn carry(original: &Path, port: &Path) -> Result<Carried, String> {
    let theirs = read_all(original);
    let ours = read_all(port);
    let their_top = top_of(&theirs, "the original's")?;
    let our_top = top_of(&ours, "the port's")?;

    let carries = |c: &Read| CARRIED.contains(&c.kind.as_str()) && c.place != their_top.place;
    // A link to the original's top card is a link to the port's, which stands in its place. A link to a carried
    // card is kept. A link to a card that is not carried is that card's title in plain words. A link to a card
    // the original does not have, or to one with no title, is left as it is written.
    let decide = |place: &str| {
        if place == their_top.place {
            return Link::To(our_top.place.clone());
        }
        match theirs.iter().find(|c| c.place == place) {
            Some(c) if !carries(c) && !c.title.is_empty() => Link::Words(c.title.clone()),
            _ => Link::Keep,
        }
    };
    let mut turned = Vec::new();
    let mut turn = |on: &str, text: &str| {
        let (text, links) = relink(text, &decide);
        turned.extend(links.into_iter().map(|(link, words)| Turned { card: on.to_string(), link, words }));
        text
    };

    let mut carried = Vec::new();
    for c in theirs.iter().filter(|c| carries(c)) {
        carried.push((c.place.clone(), turn(&c.place, &c.text)));
    }

    // What the original's top card hands to the port's: its goal, its behaviours and its connections, with their
    // links decided as a carried card's are.
    let their_top_text = their_top.text.replace("\r\n", "\n");
    let handed = |name: &str| section(&their_top_text, name).unwrap_or_default();
    let (goal, behaviours, connections) = (turn(&our_top.place, &handed("Purpose")), turn(&our_top.place, &handed("Behaviours")), section(&their_top_text, "Connections").map(|c| turn(&our_top.place, &c)));

    // The port's top card, in plain line endings while it is worked on and in its own after.
    let crlf = our_top.text.contains("\r\n");
    let mut top = our_top.text.replace("\r\n", "\n");
    let goal: Vec<String> = goal.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    if !goal.is_empty() {
        let line = format!("The original's goal ({}): {}", their_top.title, goal.join(" "));
        top = with_section(&top, "Purpose", |held| format!("{}\n\n{line}\n", held.trim_end()));
    }
    let behaviours: Vec<String> = behaviours.lines().filter(|l| l.trim_start().starts_with("- ")).map(String::from).collect();
    if !behaviours.is_empty() {
        top = with_section(&top, "Behaviours", |held| {
            // Words that none is decided yet give way; behaviours the port has decided stay first.
            if !held.lines().any(|l| l.trim_start().starts_with("- ")) {
                format!("\n{}\n", behaviours.join("\n"))
            } else {
                format!("{}\n{}\n", held.trim_end(), behaviours.join("\n"))
            }
        });
    }
    if let Some(conns) = connections {
        top = format!("{}\n\n# Connections\n{}\n", top.trim_end(), conns.trim_end());
    }
    if crlf {
        top = top.replace('\n', "\r\n");
    }

    // Each part's tie to the original's own files comes over as a reference tie (C4): a carried part's at its own
    // place, and the original's top card's as the port's top card's, which stands in its place. A tie to a card that
    // is not carried stays in the original, and so do the original's own reference ties.
    let by = format!("cope-gate/{}", env!("CARGO_PKG_VERSION"));
    let mut ties = Vec::new();
    for (node, (files, state)) in crate::bindings::own_with_state(original) {
        let (place, title) = if node == their_top.place {
            (our_top.place.clone(), our_top.title.clone())
        } else {
            match theirs.iter().find(|c| c.place == node && c.kind == "Node" && carries(c)) {
                Some(c) => (c.place.clone(), if c.title.is_empty() { c.place.clone() } else { c.title.clone() }),
                None => continue,
            }
        };
        if files.is_empty() {
            continue;
        }
        ties.push((format!("/{}", crate::bindings::reference_card_of(&place)), crate::bindings::reference_text_of(&place, &title, &files, &state, &their_top.title, &by)));
    }
    Ok(Carried { original: their_top.title.clone(), cards: carried, top: (our_top.place.clone(), top), turned, mark: None, ties })
}
