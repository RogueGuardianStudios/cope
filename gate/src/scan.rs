//! Mapping what is already there: the facts of an existing repository, and a proposed map made from them.
//!
//! No goal is asked for first. What is in a repository does not depend on what anyone means to do with it.
//!
//! Two steps, kept apart. The first is facts, read by the Gate with no agent's reading in them: the kinds of
//! file, the folders, and what uses what. They are written as a card, so that whoever proposes a map works from
//! the same facts and a person can see them. The second is a proposal, which is a Runner's judgement: the parts,
//! what each is for, the files of each, and how they talk. The Gate checks it against the facts before any of it
//! is written, and what is written is marked as extracted from the code and not yet reviewed by anyone.

use crate::cards;
use crate::gate::{strings, Gate, Shared};
use crate::names::{kinds, senders};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Where the facts are kept, among the cards.
pub const FACTS: &str = "/facts/files-and-uses.md";
/// Where the code graph is kept whole, file by file.
pub const USES: &str = "/facts/uses-by-file.md";
/// Where the types the code declares are kept.
pub const THINGS: &str = "/facts/types-declared.md";

fn folder(file: &str) -> &str {
    file.rsplit_once('/').map(|(d, _)| d).unwrap_or("(the root)")
}

fn cell(s: &str) -> String {
    s.replace('|', "/").replace(['\n', '\r'], " ")
}

// carries out: librarian:writes-the-facts-as-a-card
/// Read the facts of a project's work and write them as a card. Returns a summary, for the Orc.
pub fn facts(gate: &mut Gate) -> Result<Value, String> {
    let (project, settings) = (gate.project.clone(), gate.settings.clone());
    let exact = cards::bundle(gate)?;
    let bundle = crate::paths::plain(&exact);
    let (units, _) = crate::guidance::units(&project, &settings)?;
    let files = crate::taxonomy::files(&project, &settings);
    if files.is_empty() {
        return Err("the project holds no files of work yet, so there are no facts to read".into());
    }
    let on = crate::taxonomy::stands_on(&units, &settings, &files);
    let kinds_there = crate::taxonomy::kinds(&project, &settings, &on);
    let root = crate::taxonomy::work_root(&project);
    let uses = crate::uses::of(&root, &files, &on);

    // Each folder: how many files, of which kinds, and how many lines.
    let mut by_folder: BTreeMap<&str, (usize, BTreeMap<String, usize>, usize)> = BTreeMap::new();
    let mut no_kind = Vec::new();
    for f in &files {
        let kind = crate::taxonomy::kind_of(&kinds_there, f).map(|k| k.kind.clone());
        let lines = if kind.is_some() { fs::read(root.join(f)).map(|b| b.iter().filter(|c| **c == b'\n').count()).unwrap_or(0) } else { 0 };
        let e = by_folder.entry(folder(f)).or_default();
        e.0 += 1;
        e.2 += lines;
        match kind {
            Some(k) => *e.1.entry(k).or_default() += 1,
            None => no_kind.push(f.clone()),
        }
    }
    // What uses what, lifted from files to folders.
    let mut between: BTreeMap<(&str, &str), (usize, String)> = BTreeMap::new();
    for (a, b) in &uses.edges {
        if folder(a) != folder(b) {
            let e = between.entry((folder(a), folder(b))).or_insert((0, format!("{a} uses {b}")));
            e.0 += 1;
        }
    }
    let mut outside: Vec<(&String, &usize)> = uses.outside.iter().collect();
    outside.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));

    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    let mut text = format!(
        "---\ntype: Note\ntitle: {}\ndescription: {}\nstatus: draft\ngenerated: {{ by: cope-gate/{}, at: {} }}\n---\n\n# Purpose\n\nThe facts of this project's files, read by the Gate from the files themselves. No agent's reading is in them. A proposed map is made from these, and is checked against them.\n\nWhat uses what is read from the text of each file and not from a build. It does not see what is decided as the code runs, so nothing may be called unused on its strength.\n",
        quoted("What the code holds"), quoted("Facts read from the project's files by the Gate: the kinds of file, the folders, and what uses what."), env!("CARGO_PKG_VERSION"), crate::clock::iso_now()
    );
    text.push_str(&format!("\n# In all\n\n- {} files of work, {} of them read for what they use.\n- {} uses of one file by another, {} of them between folders.\n- {} files are of no kind.\n", files.len(), uses.read, uses.edges.len(), between.values().map(|v| v.0).sum::<usize>(), no_kind.len()));
    text.push_str("\n# The WorkBooks it stands on\n\n");
    if on.is_empty() {
        text.push_str("None. No WorkBook applies to a file it holds, so its files are of no kind and nothing says how to read what they use.\n");
    }
    for (u, why) in &on {
        text.push_str(&format!("- {}: {why}.\n", u.name));
    }
    text.push_str("\n# Folders\n\n| Folder | Files | Of each kind | Lines |\n|---|---|---|---|\n");
    for (name, (n, kinds_here, lines)) in &by_folder {
        let of_each = if kinds_here.is_empty() { "of no kind".to_string() } else { kinds_here.iter().map(|(k, c)| format!("{k} {c}")).collect::<Vec<_>>().join(", ") };
        text.push_str(&format!("| {} | {n} | {} | {lines} |\n", cell(name), cell(&of_each)));
    }
    text.push_str("\n# What uses what, between folders\n\n");
    if between.is_empty() {
        text.push_str("Nothing in one folder uses anything in another.\n");
    } else {
        text.push_str("| From | Uses | Times | Such as |\n|---|---|---|---|\n");
        for ((a, b), (n, such)) in &between {
            text.push_str(&format!("| {} | {} | {n} | {} |\n", cell(a), cell(b), cell(such)));
        }
    }
    text.push_str("\n# Named and not in the project\n\n");
    if outside.is_empty() {
        text.push_str("Nothing.\n");
    }
    for (name, n) in outside.iter().take(40) {
        text.push_str(&format!("- {} ({n})\n", cell(name)));
    }
    if outside.len() > 40 {
        text.push_str(&format!("- and {} more\n", outside.len() - 40));
    }
    if !no_kind.is_empty() {
        text.push_str(&format!("\n# Files of no kind\n\n{}\n", no_kind.iter().take(60).map(|f| format!("- {}", cell(f))).collect::<Vec<_>>().join("\n")));
        if no_kind.len() > 60 {
            text.push_str(&format!("- and {} more\n", no_kind.len() - 60));
        }
    }
    let at = bundle.join(FACTS.trim_start_matches('/'));
    at.parent().map(fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
    fs::write(&at, &text).map_err(|e| format!("the facts could not be written: {e}"))?;
    let things = crate::things::of(&root, &files, &on);
    let (by_file, declared) = graph_cards(&uses.edges, &things);
    fs::write(bundle.join(USES.trim_start_matches('/')), by_file).map_err(|e| format!("the code graph could not be written: {e}"))?;
    fs::write(bundle.join(THINGS.trim_start_matches('/')), declared).map_err(|e| format!("the types declared could not be written: {e}"))?;
    // The taxonomy is kept as a card too, with whatever kinds of its own the project already has.
    let taxonomy = crate::taxonomy::card_text(&project, &settings, None)?;
    fs::write(bundle.join(crate::taxonomy::CARD), taxonomy).map_err(|e| format!("the taxonomy could not be written: {e}"))?;
    let spare = gate.ledger.dir.join("scratch");
    let _ = crate::mapchange::tools(gate, "after_map_change", &bundle, &spare);
    let _ = gate.ledger.add(senders::LIBRARY, kinds::FACTS_READ, json!({ "card": FACTS, "files": files.len(), "read": uses.read, "uses": uses.edges.len() }));
    Ok(json!({
        "card": FACTS,
        "code_graph": [USES, THINGS],
        "taxonomy": format!("/{}", crate::taxonomy::CARD),
        "files": files.len(),
        "files_read_for_what_they_use": uses.read,
        "uses": uses.edges.len(),
        "types_declared": things.len(),
        "folders": by_folder.len(),
        "stands_on": on.iter().map(|(u, why)| json!({ "name": u.name, "because": why })).collect::<Vec<_>>(),
        "files_of_no_kind": no_kind.len(),
        "note": "These are facts, read from the files. Start a mapper with a pointer to the card to have a map proposed from them.",
    }))
}

// carries out: librarian:keeps-the-code-graph-as-cards
/// The code graph as two cards: every use of one file by another, and every type the code declares with what it
/// says it is a kind of. Both are facts read by the Gate. Nothing in them is an agent's reading.
fn graph_cards(edges: &[(String, String)], things: &[crate::things::Thing]) -> (String, String) {
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    let head = |title: &str, description: &str| format!("---\ntype: Note\ntitle: {}\ndescription: {}\nstatus: draft\ngenerated: {{ by: cope-gate/{}, at: {} }}\n---\n", quoted(title), quoted(description), env!("CARGO_PKG_VERSION"), crate::clock::iso_now());
    let mut by_file: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (a, b) in edges {
        by_file.entry(a.as_str()).or_default().push(b.as_str());
    }
    let mut uses = head("What each file uses", "The code graph, file by file: every use of one file of the project by another, read from the files by the Gate.");
    uses.push_str(&format!("\n# Purpose\n\nThe code graph of this project at the level of files. Each row is one file and the files of the project it uses, read by the Gate from the text of the file, by the way its WorkBook names. No agent's reading is in it.\n\nIt does not say which function calls which, and it does not see what is decided as the code runs or by the build. So nothing may be called unused on its strength.\n\n# Uses\n\n{} uses, by {} files.\n\n", edges.len(), by_file.len()));
    if by_file.is_empty() {
        uses.push_str("No file here was read as using another.\n");
    } else {
        uses.push_str("| File | Uses |\n|---|---|\n");
        for (file, used) in &by_file {
            uses.push_str(&format!("| {} | {} |\n", cell(file), cell(&used.join(", "))));
        }
    }
    let mut declared = head("The types the code declares", "Every class, struct, union and enum the project's files declare, with what each says it is a kind of, read from the files by the Gate.");
    declared.push_str(&format!("\n# Purpose\n\nThe types this project's code declares, and where. Read by the Gate from the text of each file, by the way its WorkBook names, and not by a compiler. A type is here where it is declared with its body. A function is not here, and neither is a type made by a macro.\n\n# Types\n\n{} types.\n\n", things.len()));
    if things.is_empty() {
        declared.push_str("None was read. Either the code declares none, or no WorkBook the project stands on says how a type is declared.\n");
    } else {
        declared.push_str("| Type | What | Is a kind of | Declared in |\n|---|---|---|---|\n");
        for t in things {
            declared.push_str(&format!("| {} | {} | {} | {} line {} |\n", cell(&t.name), t.what, cell(&t.is_a.join(", ")), cell(&t.file), t.line));
        }
    }
    (uses, declared)
}

// carries out: librarian:draws-the-code-graph-itself
/// The code graph for the page, read by the Gate itself: every file of the project's work with its kind and its
/// lines, grouped by the part it is tied to, and every use of one file by another. This is what the page shows
/// where the settings name no tool of the project's own to read its code.
pub fn code_graph(project: &Path, settings: &Value) -> Result<Value, String> {
    let bundle = project.join(settings["cards"].as_str().unwrap_or("map"));
    let (units, _) = crate::guidance::units(project, settings)?;
    let files = crate::taxonomy::files(project, settings);
    if files.is_empty() {
        return Err("The project holds no files of work yet, so there is no code to read.".into());
    }
    let on = crate::taxonomy::stands_on(&units, settings, &files);
    let kinds_there = crate::taxonomy::kinds(project, settings, &on);
    let root = crate::taxonomy::work_root(project);
    let uses = crate::uses::of(&root, &files, &on);
    let cards = crate::ontology::read(&bundle);
    let tied = crate::bindings::read(&bundle);
    let nodes: Vec<&crate::ontology::Card> = cards.iter().filter(|c| c.kind == "Node").collect();
    let depth = |card: &crate::ontology::Card| {
        let (mut at, mut n) = (card, 0usize);
        while let Some(parent) = at.part_of.as_deref().and_then(|p| nodes.iter().find(|k| k.path == p)) {
            n += 1;
            if n > nodes.len() {
                break;
            }
            at = parent;
        }
        n
    };
    // Each file goes with the deepest part it is tied to. A part's files are also its parent's.
    let mut home: BTreeMap<String, (String, String, usize)> = BTreeMap::new();
    for n in &nodes {
        let d = depth(n);
        for f in tied.get(&n.path).into_iter().flatten() {
            if home.get(f).map_or(true, |(_, _, had)| d > *had) {
                home.insert(f.clone(), (n.path.clone(), n.title.clone(), d));
            }
        }
    }
    let whole = nodes.iter().find(|c| c.part_of.is_none()).map(|c| c.path.clone()).unwrap_or_default();
    let mut groups: BTreeMap<(String, String), Vec<Value>> = BTreeMap::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let (mut untied, mut no_kind) = (Vec::new(), Vec::new());
    for f in &files {
        let kind = crate::taxonomy::kind_of(&kinds_there, f).map(|k| k.kind.clone());
        let lines = fs::read(root.join(f)).map(|b| b.iter().filter(|c| **c == b'\n').count()).unwrap_or(0);
        match &kind {
            Some(k) => *by_kind.entry(k.clone()).or_default() += 1,
            None => no_kind.push(f.clone()),
        }
        let key = match home.get(f) {
            Some((path, title, _)) => (path.clone(), title.clone()),
            None => {
                untied.push(f.clone());
                (whole.clone(), "Tied to no part".to_string())
            }
        };
        groups.entry(key).or_default().push(json!({ "file": f, "kind": kind, "lines": lines }));
    }
    let mut kinds_seen: Vec<(String, usize)> = by_kind.into_iter().collect();
    kinds_seen.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let shapes = ["circle", "square", "triangle", "diamond", "ring"];
    let card = if bundle.join(crate::taxonomy::CARD).is_file() { json!(format!("/{}", crate::taxonomy::CARD)) } else { Value::Null };
    let some = |list: &[String]| format!("{}{}", list.iter().take(6).cloned().collect::<Vec<_>>().join(", "), if list.len() > 6 { ", and more" } else { "" });
    let mut problems = Vec::new();
    if !untied.is_empty() && !nodes.is_empty() {
        problems.push(format!("{} files are tied to no part of the map: {}.", untied.len(), some(&untied)));
    }
    if !no_kind.is_empty() {
        problems.push(format!("{} files are of no kind: {}.", no_kind.len(), some(&no_kind)));
    }
    let against = crate::conformance::compare(&cards, &tied, &uses.edges);
    let mut notes = vec![format!("Read by the Gate from the text of the files, by the way each WorkBook names: {} files, {} of them read for what they use, {} uses.", files.len(), uses.read, uses.edges.len())];
    if nodes.len() > 1 {
        notes.push(format!("Of the connections on the map, the code confirms {}. {} are on the map and not seen in the code, and {} uses in the code have no connection on the map.", against["confirmed"], against["on_the_map_and_not_in_the_code"], against["in_the_code_and_not_on_the_map"]));
    }
    for level in against["levels"].as_array().into_iter().flatten() {
        for c in level["on_the_map_and_not_in_the_code"].as_array().into_iter().flatten().take(6) {
            notes.push(format!("In {}, on the map and not seen in the code: {}", level["level"].as_str().unwrap_or(""), c["connection"].as_str().unwrap_or("")));
        }
        for c in level["in_the_code_and_not_on_the_map"].as_array().into_iter().flatten().take(6) {
            notes.push(format!("In {}, in the code with no connection on the map: {} and {}", level["level"].as_str().unwrap_or(""), c["parts"][0].as_str().unwrap_or(""), c["parts"][1].as_str().unwrap_or("")));
        }
    }
    Ok(json!({
        "read_by": "the Gate",
        "kinds": kinds_seen.iter().enumerate().map(|(i, (kind, count))| json!({ "kind": kind, "count": count, "drawn": shapes[i % shapes.len()], "card": card })).collect::<Vec<_>>(),
        "nodes": groups.iter().map(|((node, title), files)| json!({ "node": node, "title": title, "files": files })).collect::<Vec<_>>(),
        "files": uses.edges.iter().map(|(a, b)| json!({ "from": a, "to": b, "test": false })).collect::<Vec<_>>(),
        "problems": problems,
        "notes": notes,
    }))
}

pub(crate) fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.trim().to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// The files a part names: each name is a pattern, a file, or a folder, which means everything in it.
pub(crate) fn named<'a>(files: &'a [String], name: &str) -> Vec<&'a String> {
    let name = name.trim().trim_matches('`').replace('\\', "/");
    let name = name.trim_end_matches('/');
    let fits = |pattern: &str| files.iter().filter(|f| crate::guard::glob(&pattern.to_lowercase(), &f.to_lowercase())).collect::<Vec<_>>();
    let exact = fits(name);
    if !exact.is_empty() || name.contains('*') {
        return exact;
    }
    fits(&format!("{name}/**"))
}

/// What a proposed map comes to once it is held against the facts: what is wrong with it, or what to write.
pub struct Proposal {
    pub problems: Vec<String>,
    /// Each part: its title, its purpose, why the mapper thinks so, and its files.
    pub parts: Vec<(String, String, String, Vec<String>)>,
    /// Each connection: from, to, and what it carries.
    pub connections: Vec<(String, String, String)>,
    pub loose: Vec<String>,
    /// The parts, by title, that the mapper read as code someone else wrote and the project keeps a copy of.
    pub outside: BTreeSet<String>,
    /// Kinds of the project's own that the mapper proposes: the kind, the pattern that recognises it, and why.
    pub kinds: Vec<(String, String, String)>,
    /// What the project as a whole appears to be, in one line. This is not its purpose, which is the user's.
    pub appears: Option<String>,
}

// carries out: librarian:checks-a-proposed-map-against-the-facts
/// Hold a mapper's report against the files there are. Nothing is taken on the mapper's word that the files can
/// settle: a part's files must be there, and no file may be given to two parts.
pub fn weigh(report: &Value, files: &[String]) -> Proposal {
    let mut p = Proposal { problems: Vec::new(), parts: Vec::new(), connections: Vec::new(), loose: Vec::new(), outside: BTreeSet::new(), kinds: Vec::new(), appears: None };
    let one_line = |v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| s.replace(['\n', '\r'], " ").replace('|', "/"));
    let mut given: BTreeMap<&String, String> = BTreeMap::new();
    let mut titles = BTreeSet::new();
    for part in report["parts"].as_array().cloned().unwrap_or_default() {
        let Some(title) = one_line(&part["title"]) else {
            p.problems.push("A part has no title.".into());
            continue;
        };
        if !titles.insert(title.to_lowercase()) {
            p.problems.push(format!("Two parts are called {title}."));
            continue;
        }
        if slug(&title).is_empty() {
            p.problems.push(format!("The title {title:?} has no letter or digit in it to name a card by."));
        }
        let Some(purpose) = one_line(&part["purpose"]) else {
            p.problems.push(format!("{title} does not say what it is for."));
            continue;
        };
        let mut mine: Vec<String> = Vec::new();
        for name in strings(&part["files"]) {
            let found = named(files, &name);
            if found.is_empty() {
                p.problems.push(format!("{title} names {name}, and the project holds no such file or folder."));
            }
            for f in found {
                match given.get(f) {
                    Some(other) if other != &title => p.problems.push(format!("{f} is given to both {other} and {title}. A file is tied to one part of a proposed map.")),
                    Some(_) => {}
                    None => {
                        given.insert(f, title.clone());
                        mine.push(f.clone());
                    }
                }
            }
        }
        if mine.is_empty() {
            p.problems.push(format!("{title} has no files. A part of a map made from code is what some of the code is."));
        }
        mine.sort();
        // Whose the code is: the project's own unless the mapper says someone else wrote it.
        if one_line(&part["whose"]).is_some_and(|w| { let w = w.to_lowercase(); ["else", "other", "outside", "vendor", "third"].iter().any(|k| w.contains(k)) }) {
            p.outside.insert(title.clone());
        }
        p.parts.push((title, purpose, one_line(&part["because"]).unwrap_or_default(), mine));
    }
    for k in report["kinds"].as_array().cloned().unwrap_or_default() {
        let (Some(kind), Some(path)) = (one_line(&k["kind"]), one_line(&k["path"])) else {
            p.problems.push(format!("A kind does not say its name and the path that recognises it: {k}"));
            continue;
        };
        let path = path.trim_matches('`').to_string();
        if !files.iter().any(|f| crate::guard::glob(&path.to_lowercase(), &f.to_lowercase())) {
            p.problems.push(format!("The kind {kind} is recognised by {path}, and no file of the project fits that."));
            continue;
        }
        p.kinds.push((kind, path, one_line(&k["because"]).unwrap_or_default()));
    }
    p.appears = one_line(&report["project"]);
    if p.parts.len() < 2 && p.problems.is_empty() {
        p.problems.push("A map needs at least two parts. One part is the whole project, which already has its card.".into());
    }
    let is_part = |name: &str| p.parts.iter().any(|(t, ..)| t.to_lowercase() == name.trim().to_lowercase());
    let mut conns = Vec::new();
    for c in report["connections"].as_array().cloned().unwrap_or_default() {
        let (Some(from), Some(to), Some(carries)) = (one_line(&c["from"]), one_line(&c["to"]), one_line(&c["carries"])) else {
            p.problems.push(format!("A connection does not say its two ends and what it carries: {c}"));
            continue;
        };
        if from.to_lowercase() == to.to_lowercase() {
            p.problems.push(format!("A connection joins {from} to itself."));
        } else if !is_part(&from) && !is_part(&to) {
            p.problems.push(format!("A connection joins {from} and {to}, and neither is one of the parts proposed."));
        } else {
            conns.push((from, to, carries));
        }
    }
    p.connections = conns;
    p.loose = files.iter().filter(|f| !given.contains_key(f)).cloned().collect();
    // Too many problems of one kind are said once, with a count, so that the mapper can read what it is told.
    if p.problems.len() > 25 {
        let more = p.problems.len() - 25;
        p.problems.truncate(25);
        p.problems.push(format!("And {more} more."));
    }
    p
}

fn part_card(title: &str, purpose: &str, because: &str, root: &str, session: &str, by: &str, outside: bool) -> String {
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    let short: String = purpose.chars().take(160).collect();
    format!(
        "---\ntype: Node\ntitle: {}\ndescription: {}\nstate: sketched\npart_of: {root}\nfound: extracted\nwhose: {}\nstatus: draft\ngenerated: {{ by: {by}, at: {} }}\n---\n\n# Purpose\n\n{purpose}\n\n# Standing\n\nExtracted from the code by {session}, and not yet reviewed by anyone. What it says of its purpose is that Runner's reading of the files, and no decision of the user's.{}{}\n",
        quoted(title), quoted(&short), if outside { "outside" } else { "project" }, crate::clock::iso_now(),
        if because.is_empty() { String::new() } else { format!(" Its reason for drawing the part here: {because}") },
        if outside { " The Runner read it as code someone else wrote, which the project keeps a copy of." } else { "" }
    )
}

/// Write a mapper's proposed map of the whole project, once it holds against the facts and the map's own checks.
/// `words` is what the user said that agrees to having the code mapped.
pub fn propose(shared: &Shared, session: &str, words: &str) -> Result<Value, String> {
    propose_under(shared, session, words, None)
}

// carries out: librarian:maps-a-level-down
/// Write a mapper's proposed map: of the whole project, or, with `under`, of one part of it, a level down. A
/// level down is held against the files tied to that part and to no others, and its parts are kept under it.
pub fn propose_under(shared: &Shared, session: &str, words: &str, under: Option<&str>) -> Result<Value, String> {
    if words.trim().is_empty() {
        return Err("a map is made from the code once the user has agreed to have it mapped, and none of their words was given".into());
    }
    let mut gate = crate::gate::lock(shared);
    let report = crate::plan::report(&gate, session, "parts")?;
    let (project, settings) = (gate.project.clone(), gate.settings.clone());
    let exact = cards::bundle(&gate)?;
    let bundle = crate::paths::plain(&exact);
    let there = crate::ontology::read(&bundle);
    let nodes: Vec<&crate::ontology::Card> = there.iter().filter(|c| c.kind == "Node").collect();
    let root = match (under, nodes.as_slice()) {
        (Some(card), _) => {
            let card = cards::name(card);
            if !nodes.iter().any(|c| c.path == card) {
                return Err(format!("{card} is not a part of the map"));
            }
            if nodes.iter().any(|c| c.part_of.as_deref() == Some(card.as_str())) {
                return Err(format!("{card} already has parts. A proposed map is written onto a part that has none. Change what is there with change_card and create_card, and tie files with tie_files"));
            }
            card
        }
        (None, [one]) => one.path.clone(),
        (None, []) => return Err("the map has no card for the project".into()),
        (None, _) => return Err("the map already has parts. A proposed map is written onto a project that has only its own card. Change what is there with change_card and create_card, and tie files with tie_files".into()),
    };
    let files = match under {
        None => crate::taxonomy::files(&project, &settings),
        Some(_) => crate::bindings::read(&bundle).get(&root).cloned().unwrap_or_default(),
    };
    if files.is_empty() {
        return Err(format!("no files are tied to {root}, so there is nothing to draw its parts from"));
    }
    let mut p = weigh(&report, &files);
    if under.is_some() {
        // Kinds, and what the whole project appears to be, are said once, at the top.
        p.kinds.clear();
        p.appears = None;
    }
    let within = if under.is_some() { root.trim_end_matches(".md").to_string() } else { String::new() };
    let n = gate.ledger.add(senders::LIBRARY, kinds::MAP_PROPOSED, json!({ "session": session, "parts": p.parts.iter().map(|(t, ..)| t.clone()).collect::<Vec<_>>(), "connections": p.connections.len(), "problems": p.problems, "users_words": words })).map_err(|e| e.to_string())?;
    if !p.problems.is_empty() {
        return Ok(json!({ "written": false, "why": "The proposed map does not hold against the files there are. Nothing was written.", "problems": p.problems }));
    }
    // Everything is written to a copy first, and the map's own checks are run on the copy.
    let by = format!("cope-gate/{}", env!("CARGO_PKG_VERSION"));
    let mut write: Vec<(String, String)> = Vec::new();
    for (title, purpose, because, mine) in &p.parts {
        let card = format!("{within}/{}.md", slug(title));
        if there.iter().any(|c| c.path == card) || write.iter().any(|(w, _)| w == card.trim_start_matches('/')) {
            return Ok(json!({ "written": false, "why": "Nothing was written.", "problems": [format!("{title} would be kept at {card}, where there is a card already.")] }));
        }
        write.push((card.trim_start_matches('/').to_string(), part_card(title, purpose, because, &root, session, &by, p.outside.contains(title))));
        write.push((crate::bindings::card_of(&card), crate::bindings::text_of(&card, title, mine, &by)));
    }
    let root_rel = root.trim_start_matches('/').to_string();
    let mut root_text = fs::read_to_string(bundle.join(&root_rel)).map_err(|e| e.to_string())?;
    for (from, to, carries) in &p.connections {
        root_text = crate::mapchange::apply(&root_text, &json!({ "op": "add_connection", "from": from, "to": to, "carries": carries }))?;
    }
    if let Some(appears) = &p.appears {
        if !root_text.contains("\n# What it appears to be\n") {
            root_text = format!("{}\n\n# What it appears to be\n\n{appears}\n\nThis is the reading of {session}, from the code and its documents. It is not the project's purpose, which is the user's to say.\n", root_text.trim_end());
        }
    }
    write.push((root_rel, root_text));
    if !p.kinds.is_empty() {
        write.push((crate::taxonomy::CARD.to_string(), crate::taxonomy::card_text(&project, &settings, Some(&p.kinds))?));
    }
    let scratch = gate.ledger.dir.join("scratch").join(n.to_string());
    let trial = scratch.join("cards");
    crate::mapchange::copy(&bundle, &trial).map_err(|e| format!("the cards could not be copied: {e}"))?;
    let put = |into: &Path| -> Result<(), String> {
        for (rel, text) in &write {
            let at = into.join(rel);
            at.parent().map(fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
            fs::write(&at, text).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    put(&trial)?;
    let mut not_met: Vec<Value> = crate::mapchange::tools(&mut gate, "map_checks", &trial, &scratch)?.into_iter().filter(|r| r["exit_code"] != 0).collect();
    let found = crate::ontology::check(&trial);
    if !found.problems.is_empty() {
        not_met.push(json!({ "tool": "the map holds together", "said": found.problems }));
    }
    let _ = fs::remove_dir_all(&scratch);
    if !not_met.is_empty() {
        let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_REFUSED, json!({ "change": n }));
        return Ok(json!({ "written": false, "why": "The map's checks were not met with the proposed map written. Nothing was changed.", "checks_not_met": not_met }));
    }
    put(&bundle)?;
    let spare = gate.ledger.dir.join("scratch");
    let _ = crate::mapchange::tools(&mut gate, "after_map_change", &bundle, &spare);
    let _ = gate.ledger.add(senders::LIBRARY, kinds::MAP_CHANGE_APPLIED, json!({ "change": n, "cards": write.iter().map(|(rel, _)| format!("/{rel}")).collect::<Vec<_>>() }));
    drop(gate);
    Ok(json!({
        "written": true,
        "parts": p.parts.iter().map(|(t, _, _, mine)| json!({ "title": t, "card": format!("{within}/{}.md", slug(t)), "files": mine.len() })).collect::<Vec<_>>(),
        "under": root,
        "kinds_of_its_own": p.kinds.iter().map(|(k, path, _)| json!({ "kind": k, "path": path })).collect::<Vec<_>>(),
        "connections": p.connections.len(),
        "files_tied_to_no_part": p.loose.iter().take(40).collect::<Vec<_>>(),
        "files_tied_to_no_part_in_all": p.loose.len(),
        "not_understood": report["not_understood"],
        "still_open": found.open.iter().take(40).collect::<Vec<_>>(),
        "against_the_code": crate::conformance::of(&project, &settings)?,
        "note": "Every part is marked as extracted from the code and not reviewed. Its purpose is the mapper's reading, and no decision of the user's. Take the user through the parts, what the comparison with the code found, and what the mapper did not understand. They correct it, and a part is marked as reviewed only on their word.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Ledger;
    use std::sync::{Arc, Condvar, Mutex};

    fn files() -> Vec<String> {
        ["include/box2d/b2_body.h", "include/box2d/b2_math.h", "src/dynamics/b2_body.cpp", "src/dynamics/b2_island.h", "src/common/b2_math.cpp", "unit-test/math_test.cpp", "README.md"].iter().map(|s| s.to_string()).collect()
    }

    // shows: librarian:checks-a-proposed-map-against-the-facts
    #[test]
    fn a_proposed_map_is_held_against_the_files_there_are() {
        let good = json!({
            "parts": [
                { "title": "Dynamics", "purpose": "Moves bodies.", "files": ["src/dynamics", "include/box2d/b2_body.h"], "because": "It is one folder." },
                { "title": "Common", "purpose": "Maths the rest uses.", "files": ["src/common/**", "include/box2d/b2_math.h"] },
                { "title": "Unit tests", "purpose": "Tests of the library.", "files": ["unit-test/"] },
            ],
            "connections": [{ "from": "Dynamics", "to": "Common", "carries": "vectors and transforms" }, { "from": "Unit tests", "to": "Dynamics", "carries": "calls that step a world" }, { "from": "A game", "to": "Dynamics", "carries": "bodies to move" }],
        });
        let p = weigh(&good, &files());
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        assert_eq!(p.parts[0].3, ["include/box2d/b2_body.h", "src/dynamics/b2_body.cpp", "src/dynamics/b2_island.h"], "a folder means everything in it");
        assert_eq!(p.connections.len(), 3, "an end that is no part is something outside");
        assert_eq!(p.loose, ["README.md"], "what no part was given is said, and is no problem");

        let bad = json!({
            "parts": [
                { "title": "Dynamics", "purpose": "Moves bodies.", "files": ["src/dynamics", "src/physics"] },
                { "title": "Common", "purpose": "Maths.", "files": ["src/common", "src/dynamics/b2_island.h"] },
                { "title": "common", "purpose": "Again.", "files": ["README.md"] },
                { "title": "Rope", "files": ["README.md"] },
                { "title": "Ghost", "purpose": "Nothing.", "files": [] },
            ],
            "connections": [{ "from": "Shop", "to": "Bank", "carries": "coins" }, { "from": "Common", "to": "common", "carries": "itself" }, { "from": "Dynamics", "to": "Common" }],
        });
        let problems = weigh(&bad, &files()).problems;
        for want in [
            "Dynamics names src/physics, and the project holds no such file or folder",
            "src/dynamics/b2_island.h is given to both Dynamics and Common",
            "Two parts are called common",
            "Rope does not say what it is for",
            "Ghost has no files",
            "A connection joins Shop and Bank, and neither is one of the parts proposed",
            "A connection joins Common to itself",
            "A connection does not say its two ends and what it carries",
        ] {
            assert!(problems.iter().any(|p| p.contains(want)), "wanted {want:?} in {problems:?}");
        }
    }

    // shows: librarian:writes-the-facts-as-a-card, librarian:checks-a-proposed-map-against-the-facts
    #[test]
    fn the_facts_are_written_as_a_card_and_a_proposed_map_is_written_as_extracted_and_compared_with_the_code() {
        let project = std::env::temp_dir().join(format!("cope-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&project);
        for (path, text) in [
            ("books/cpp/WORKBOOK.md", "---\nname: cpp\nkind: workbook\nsubject: \"C++\"\napplies_to_files: [**/*.cpp, **/*.h]\nkinds: [**/*.h=Header, **/*.cpp=Source file]\nfinds_uses: c-include\nversion: 1.0.0\n---\n\n"),
            ("map/project.md", "---\ntype: Node\ntitle: \"Engine\"\ndescription: \"An engine.\"\nkind: project\nstate: sketched\nstatus: draft\n---\n\n# Purpose\n\nNot yet said.\n"),
            ("include/body.h", "#include \"math.h\"\n"),
            ("include/math.h", "\n"),
            ("src/dynamics/body.cpp", "#include \"body.h\"\n#include \"math.h\"\n#include <new>\n"),
            ("src/common/math.cpp", "#include \"math.h\"\n"),
            ("test/world_test.cpp", "#include \"body.h\"\n"),
            ("notes.txt", "x\n"),
        ] {
            let at = project.join(path);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        }
        let ledger = Ledger::open(&project.join(".cope").join("gate")).unwrap();
        let mut gate = Gate::new(ledger, project.clone(), json!({ "cards": "map", "ontology_check": true, "guidance": ["books"], "map_checks": [], "after_map_change": [], "command_environment": [] }));
        // The facts, read by the Gate and written as a card.
        let said = facts(&mut gate).unwrap();
        assert_eq!((said["files"].clone(), said["files_read_for_what_they_use"].clone(), said["uses"].clone(), said["files_of_no_kind"].clone()), (json!(6), json!(5), json!(5), json!(1)), "{said}");
        let card = fs::read_to_string(project.join("map").join("facts").join("files-and-uses.md")).unwrap();
        assert!(card.contains("| src/dynamics | 1 | Source file 1 | 3 |"), "{card}");
        assert!(card.contains("| src/dynamics | include | 2 | src/dynamics/body.cpp uses include/body.h |"), "{card}");
        assert!(card.contains("- new (1)") && card.contains("- notes.txt"), "{card}");

        // A mapper's report, as a session of this Gate handed it in.
        let report = json!({
            "outcome": "mapped",
            "parts": [
                { "title": "Dynamics", "purpose": "Moves bodies.", "files": ["src/dynamics", "include/body.h"], "because": "One folder and its header." },
                { "title": "Common", "purpose": "Maths the rest uses.", "files": ["src/common", "include/math.h"] },
                { "title": "Tests", "purpose": "Tests of the engine.", "files": ["test"] },
            ],
            "connections": [{ "from": "Dynamics", "to": "Common", "carries": "vectors" }, { "from": "Common", "to": "Tests", "carries": "nothing the code shows" }],
            "not_understood": ["notes.txt"],
        });
        let mut s = crate::gate::Session::new("mapper-7", "mapper", crate::guard::Limits { root: project.clone(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] });
        s.report = Some(report);
        s.closed = true;
        gate.sessions.insert("key".into(), s);
        let shared: Shared = Arc::new((Mutex::new(gate), Condvar::new()));
        assert!(propose(&shared, "mapper-7", "").is_err(), "the user's word is needed to have the code mapped");
        let made = propose(&shared, "mapper-7", "yes, map it").unwrap();
        assert_eq!(made["written"], true, "{made}");
        // Each part is a card marked as extracted, with its files tied to it, and the connections are on the project.
        let part = fs::read_to_string(project.join("map").join("dynamics.md")).unwrap();
        assert!(part.contains("found: extracted\n") && part.contains("part_of: /project.md\n") && part.contains("Extracted from the code by mapper-7, and not yet reviewed by anyone."), "{part}");
        assert_eq!(crate::bindings::read(&project.join("map"))["/dynamics.md"], ["include/body.h", "src/dynamics/body.cpp"]);
        assert!(fs::read_to_string(project.join("map").join("project.md")).unwrap().contains("| C1 | Dynamics | Common | vectors |"));
        assert_eq!(made["files_tied_to_no_part"], json!(["notes.txt"]));
        assert!(strings(&made["still_open"]).contains(&"Dynamics was extracted from the code, and nobody has reviewed it yet.".to_string()), "{made}");
        assert!(strings(&made["still_open"]).contains(&"No journey is written yet.".to_string()), "{made}");
        // And it is held against the code at once: one connection the code confirms, one it does not show, and one
        // thing the code does that the mapper drew no connection for.
        let against = &made["against_the_code"];
        assert_eq!((against["confirmed"].clone(), against["on_the_map_and_not_in_the_code"].clone(), against["in_the_code_and_not_on_the_map"].clone()), (json!(1), json!(1), json!(1)), "{against}");
        assert_eq!(against["levels"][0]["in_the_code_and_not_on_the_map"][0]["parts"], json!(["Dynamics", "Tests"]), "{against}");
        // A second proposal is not written over the first.
        assert!(propose(&shared, "mapper-7", "yes").unwrap_err().contains("the map already has parts"));
        let _ = fs::remove_dir_all(&project);
    }
}
