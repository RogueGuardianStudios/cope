//! Guidance units a Runner is given, or asks for: the WorkBooks kept in the folders the settings name.
//!
//! A WorkBook is a folder with a `WORKBOOK.md`, which is its index, and its entries under `entries/<kind>/`. The
//! kind of an entry is the folder it is in: a standard, a skill, a gotcha. A WorkBook knows nothing of roles, and
//! a role knows nothing of any WorkBook. They meet on the kinds: a role says which kinds it is given in full,
//! which as rules it must follow, and which as a list.
//!
//! An index says what the WorkBook applies to as patterns for the paths of files:
//! `applies_to_files: [**/*.cpp, **/*.hpp]`. Some files do not say on their own what they are: a `.h` file is C or
//! C++. Those go in `applies_to_files_where_the_project_has_those`, and count only in a project that holds a file
//! the first list fits.
//!
//! An index may also say when an entry is to be handed over by the Gate itself, because the moment is one the Gate
//! can see: `when_writing: [**/*.hpp=g-public-header]` and `when_a_command_fails: [g-first-error]`.
//!
//! Guidance is kept as folders. A unit lives in a repository of its own and is brought in as a git submodule, so
//! git holds its pin: the repository and the commit. A plain folder is a unit made here. The Gate fetches nothing.
//!
//! What a Runner is told is put together here into its memory file, made fresh for its task just before it starts.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Entry {
    pub id: String,
    /// The folder it is kept in: standards, skills, gotchas, mapping.
    pub kind: String,
    pub title: String,
    /// When it is for use, where the index says.
    pub use_when: Option<String>,
    pub file: PathBuf,
}

pub struct Unit {
    pub name: String,
    pub kind: String,
    pub version: String,
    pub subject: String,
    /// Patterns for the paths of the files it is about.
    pub applies_to: Vec<String>,
    /// Patterns that count only where the project holds a file `applies_to` fits: files that do not say on their
    /// own what they are.
    pub applies_to_too: Vec<String>,
    /// The kinds of thing it knows, each as a pattern for a path and the kind a file fitting it is of. A file is
    /// of the first kind whose pattern it fits. These are what a project's taxonomy is made of.
    pub kinds: Vec<(String, String)>,
    /// How a file of its kind of work says what it uses: `c-include`, `python-import`, `es-import`, or nothing
    /// where no way is built for it. The Gate reads what uses what by this, as a fact about the code.
    pub finds_uses: String,
    /// How a file of its kind of work declares a type: `cpp-types`, `python-classes`, or nothing where no way is
    /// built for it. The Gate reads what the code declares by this, as a fact about the code.
    pub finds_things: String,
    pub dir: PathBuf,
    /// The index: what is in it, and when each entry is for use.
    pub index: String,
    pub entries: Vec<Entry>,
    /// A pattern for a path, and the entry the Gate hands over at the first write to such a path.
    pub when_writing: Vec<(String, String)>,
    /// The entries the Gate hands over the first time a command of the Runner's does not end clean.
    pub when_a_command_fails: Vec<String>,
    /// Entries of a more general layer's unit that this one sets aside, each as `unit/entry`.
    pub sets_aside: Vec<String>,
    /// The layer it is in: shipped, studio or project.
    pub layer: String,
    /// Where it came from, as the settings name it: a folder, or a repository at a commit.
    pub source: String,
    /// What pins it: git, where its folder is a submodule or a checkout, with the repository, the commit and
    /// whether it has been changed since; a note in the folder of where it was taken from; or nothing, where it was
    /// made here.
    pub taken_from: Value,
    /// The hash of everything in it: its index and every entry. A unit is known by this and not by its version,
    /// which changes only when someone remembers to change it.
    pub unit_hash: String,
}

/// Which kinds of entry a role is given, and how.
pub struct Takes {
    pub in_full: Vec<String>,
    pub as_rules: Vec<String>,
    pub listed: Vec<String>,
}

/// An entry the Gate is to hand over when it sees the moment for it.
#[derive(Clone)]
pub struct OnCall {
    /// A pattern for the path written to. None is for a command that did not end clean.
    pub writing: Option<String>,
    pub unit: String,
    pub entry: String,
    pub title: String,
    pub file: PathBuf,
}

/// The front matter of an index, one key to a line, and the text after it.
fn front(text: &str) -> (HashMap<String, String>, String) {
    let text = text.replace("\r\n", "\n");
    let mut map = HashMap::new();
    let Some(rest) = text.strip_prefix("---\n") else { return (map, text) };
    let Some(end) = rest.find("\n---\n") else { return (map, text) };
    for line in rest[..end].lines() {
        if let Some((k, v)) = line.split_once(':') {
            map.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
        }
    }
    (map, rest[end + 5..].trim().to_string())
}

/// A name that can be nothing but a name: no folder, no way up, no drive.
fn plain_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn hash(words: &str) -> String {
    crate::secret::hex(&Sha256::digest(words.as_bytes()))
}

/// The entries an index names, each with the kind of the folder its file is in. An entry the index names and no
/// folder holds is left out, since there would be nothing to hand over.
fn entries(dir: &Path, index: &str) -> Vec<Entry> {
    let mut kinds: Vec<PathBuf> = fs::read_dir(dir.join("entries")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    kinds.sort();
    index
        .lines()
        .filter_map(|line| {
            let (id, rest) = line.strip_prefix("- ")?.split_once(": ")?;
            if !plain_name(id) {
                return None;
            }
            let (title, use_when) = match rest.split_once(" — Use when: ") {
                Some((t, u)) => (t, Some(u.trim().trim_end_matches('.').to_string())),
                None => (rest, None),
            };
            let folder = kinds.iter().find(|k| k.join(format!("{id}.md")).is_file())?;
            Some(Entry { id: id.to_string(), kind: folder.file_name()?.to_string_lossy().to_string(), title: title.trim().to_string(), use_when, file: folder.join(format!("{id}.md")) })
        })
        .collect()
}

/// The layers guidance comes in, from the most general to the most particular. Where two speak to one thing, the
/// more particular wins: the project's over the studio's, and the studio's over what COPE ships.
pub const LAYERS: [&str; 3] = ["shipped", "studio", "project"];

fn rank(layer: &str) -> usize {
    LAYERS.iter().position(|l| *l == layer).unwrap_or(0)
}

/// One place guidance is kept: its layer, the folder it is in now, and how the settings name it.
struct Source {
    layer: String,
    folder: PathBuf,
    said: String,
}

/// The places the setting `guidance` names. Each is a folder, as a plain string or `{ "folder": ..., "layer": ... }`.
/// One that is named and is not there is an error: a Runner is not started without guidance it was meant to have.
fn sources(project: &Path, settings: &Value) -> Result<Vec<Source>, String> {
    let mut out = Vec::new();
    for s in settings["guidance"].as_array().into_iter().flatten() {
        let layer = s["layer"].as_str().unwrap_or("shipped").to_string();
        if !LAYERS.contains(&layer.as_str()) {
            return Err(format!("the settings give guidance a layer called {layer:?}. The layers are {}", LAYERS.join(", ")));
        }
        let Some(said) = s.as_str().or(s["folder"].as_str()) else {
            return Err(format!("the settings name guidance as {s}, which names no folder"));
        };
        let folder = if Path::new(said).is_absolute() { PathBuf::from(said) } else { project.join(said) };
        if !folder.is_dir() {
            return Err(format!("the settings name guidance at {said}, and it is not there. A Runner is not started without guidance it was meant to have"));
        }
        out.push(Source { layer, folder, said: said.to_string() });
    }
    // What COPE ships needs no naming: the Gate finds it, so that every project has it, a new one and one set up
    // long ago alike. A project that names the same folder itself is not given it twice.
    if settings["shipped_guidance"] != false {
        if let Some(folder) = shipped(project, settings) {
            let same = |a: &Path, b: &Path| fs::canonicalize(a).ok().zip(fs::canonicalize(b).ok()).is_some_and(|(x, y)| x == y);
            if !out.iter().any(|s| same(&s.folder, &folder)) {
                out.insert(0, Source { layer: "shipped".into(), said: format!("what COPE ships, at {}", folder.to_string_lossy().replace('\\', "/")), folder });
            }
        }
    }
    Ok(out)
}

// carries out: guidance:shipped-is-found
/// Where the WorkBooks COPE ships are kept: the `workbooks` folder beside the `playbooks` folder that holds the
/// PlayBook in use. COPE's PlayBooks and WorkBooks ship together, so whoever has the one has the other. Nothing
/// where there is no such folder, or where it holds no WorkBook.
pub fn shipped(project: &Path, settings: &Value) -> Option<PathBuf> {
    let book = settings["playbook"].as_str().filter(|s| !s.is_empty())?;
    let book = if Path::new(book).is_absolute() { PathBuf::from(book) } else { project.join(book) };
    let folder = book.parent()?.parent()?.join("workbooks");
    let holds_one = fs::read_dir(&folder).ok()?.flatten().any(|e| e.path().join("WORKBOOK.md").is_file());
    holds_one.then_some(folder)
}

// carries out: guidance:pinned-sources
/// Where a unit's words came from, and what holds them still. A folder that is a git submodule, or any checkout of
/// its own, is pinned by git: the repository, the commit git holds for it, and whether the folder has been changed
/// since that commit. A folder that carries a note of where it was taken from says so by that note. A folder with
/// neither was made here, and is known by its hash alone.
pub(crate) fn pinned(dir: &Path) -> Value {
    let same = |a: &str| fs::canonicalize(a.trim()).ok().zip(fs::canonicalize(dir).ok()).is_some_and(|(x, y)| x == y);
    if crate::git::output(dir, &[], &["rev-parse", "--show-toplevel"]).is_ok_and(|top| same(&top)) {
        let git = |args: &[&str]| crate::git::output(dir, &[], args).map(|s| s.trim().to_string()).unwrap_or_default();
        return json!({ "by": "git", "repo": git(&["config", "--get", "remote.origin.url"]), "commit": git(&["rev-parse", "HEAD"]), "changed_since": !git(&["status", "--porcelain"]).is_empty() });
    }
    match fs::read_to_string(dir.join(".cope-source.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        Some(note) => json!({ "by": "its own note", "repo": note["repo"], "commit": note["commit"] }),
        None => json!({ "by": "nothing: it was made here" }),
    }
}

/// One WorkBook, read from its folder.
fn read_unit(dir: PathBuf, source: &Source) -> Option<Unit> {
    let text = fs::read_to_string(dir.join("WORKBOOK.md")).ok()?;
    let (f, index) = front(&text);
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    // A unit whose name is not a plain name could not be asked for safely, so it is not one.
    if !plain_name(&get("name")) {
        return None;
    }
    let list = |k: &str| -> Vec<String> { get(k).trim_matches(|c| c == '[' || c == ']').split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect() };
    let entries = entries(&dir, &index);
    // Every word a Runner could be given from it, in a fixed order.
    let mut all = text.replace("\r\n", "\n");
    for e in &entries {
        all.push_str(&format!("\n\u{0}{}\n{}", e.id, fs::read_to_string(&e.file).unwrap_or_default().replace("\r\n", "\n")));
    }
    // A unit that is a checkout of its own says so. Else the folder it is kept in may be one, holding several.
    let mut taken_from = pinned(&dir);
    if taken_from["by"] != "git" && pinned(&source.folder)["by"] == "git" {
        taken_from = pinned(&source.folder);
    }
    Some(Unit {
        name: get("name"), kind: get("kind"), version: get("version"), subject: get("subject"),
        applies_to: list("applies_to_files"), applies_to_too: list("applies_to_files_where_the_project_has_those"),
        when_writing: list("when_writing").iter().filter_map(|p| p.split_once('=').map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))).collect(),
        when_a_command_fails: list("when_a_command_fails"),
        kinds: list("kinds").iter().filter_map(|p| p.split_once('=').map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))).filter(|(a, b)| !a.is_empty() && !b.is_empty()).collect(),
        finds_uses: get("finds_uses").trim().to_string(),
        finds_things: get("finds_things").trim().to_string(),
        sets_aside: list("sets_aside"), layer: source.layer.clone(), source: source.said.clone(), taken_from, unit_hash: hash(&all),
        dir, index, entries,
    })
}

// carries out: guidance:layers
/// Put the layers together. A unit in a more particular layer stands in place of one of the same name in a more
/// general layer, whole. A unit may also set aside single entries of a more general layer's unit, naming each as
/// `unit/entry`. Nothing is set aside quietly: each thing that was, and each thing a unit asked to set aside and
/// could not, is given back to be recorded.
pub fn layered(all: Vec<Unit>) -> (Vec<Unit>, Vec<Value>) {
    let mut said = Vec::new();
    let mut kept: Vec<Unit> = Vec::new();
    for u in all {
        match kept.iter().position(|k| k.name == u.name) {
            None => kept.push(u),
            Some(i) => {
                let (stays, goes) = if rank(&u.layer) > rank(&kept[i].layer) { (u, std::mem::replace(&mut kept[i], unit_placeholder())) } else { (std::mem::replace(&mut kept[i], unit_placeholder()), u) };
                said.push(json!({ "set_aside": goes.name, "of": goes.layer, "from": goes.source, "by": format!("the {} layer's {}", stays.layer, stays.name), "whole": true }));
                kept[i] = stays;
            }
        }
    }
    let asks: Vec<(String, String, String)> = kept.iter().flat_map(|u| u.sets_aside.iter().map(|w| (u.name.clone(), u.layer.clone(), w.clone())).collect::<Vec<_>>()).collect();
    for (by, by_layer, what) in asks {
        let Some((unit, entry)) = what.split_once('/') else {
            said.push(json!({ "not_set_aside": what, "by": by, "why": "it does not name a unit and an entry, as unit/entry" }));
            continue;
        };
        match kept.iter_mut().find(|u| u.name == unit) {
            None => said.push(json!({ "not_set_aside": what, "by": by, "why": "there is no such unit" })),
            Some(target) if rank(&target.layer) >= rank(&by_layer) => said.push(json!({ "not_set_aside": what, "by": by, "why": format!("the {} layer does not set aside what the {} layer says", by_layer, target.layer) })),
            Some(target) => {
                let before = target.entries.len();
                target.entries.retain(|e| e.id != entry);
                if target.entries.len() == before {
                    said.push(json!({ "not_set_aside": what, "by": by, "why": "that unit has no such entry" }));
                } else {
                    said.push(json!({ "set_aside": what, "of": target.layer, "by": format!("the {by_layer} layer's {by}") }));
                }
            }
        }
    }
    kept.sort_by(|a, b| a.name.cmp(&b.name));
    (kept, said)
}

fn unit_placeholder() -> Unit {
    Unit {
        name: String::new(), kind: String::new(), version: String::new(), subject: String::new(), applies_to: Vec::new(), applies_to_too: Vec::new(), kinds: Vec::new(), finds_uses: String::new(), finds_things: String::new(), dir: PathBuf::new(), index: String::new(),
        entries: Vec::new(), when_writing: Vec::new(), when_a_command_fails: Vec::new(), sets_aside: Vec::new(), layer: String::new(), source: String::new(), taken_from: Value::Null, unit_hash: String::new(),
    }
}

/// Every guidance unit the settings name, with the layers put together, and what was set aside in doing so. A
/// source is a folder of WorkBooks, or is itself one WorkBook. A source that holds none is an error: it is most
/// often a submodule that was never fetched, and guidance must not go missing without a word.
pub fn units(project: &Path, settings: &Value) -> Result<(Vec<Unit>, Vec<Value>), String> {
    let mut found = Vec::new();
    for source in sources(project, settings)? {
        if source.folder.join("WORKBOOK.md").is_file() {
            found.extend(read_unit(source.folder.clone(), &source));
            continue;
        }
        let mut dirs: Vec<PathBuf> = fs::read_dir(&source.folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("WORKBOOK.md").is_file()).collect();
        dirs.sort();
        if dirs.is_empty() {
            return Err(format!("the settings name guidance at {}, and it holds no WorkBook. If it is a submodule, it has not been fetched: run `git submodule update --init`", source.said));
        }
        found.extend(dirs.into_iter().filter_map(|dir| read_unit(dir, &source)));
    }
    Ok(layered(found))
}

/// Every file under a root, each as a path from the root. Folders that hold no work of the project's own are not
/// looked into.
pub fn files_under(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        let Ok(read) = fs::read_dir(dir) else { return };
        for p in read.flatten().map(|e| e.path()) {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if p.is_dir() {
                if ![".git", ".cope", "target", "node_modules"].contains(&name.as_str()) {
                    walk(&p, root, out);
                }
            } else if let Ok(rel) = p.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut all = Vec::new();
    walk(root, root, &mut all);
    all.sort();
    all
}

fn any(list: &[String], path: &str) -> bool {
    list.iter().any(|p| crate::guard::glob(&p.to_lowercase(), &path.to_lowercase()))
}

// carries out: guidance:fits-the-tasks-facts, guidance:tells-kinds-apart, librarian:selects-guidance-by-facts
/// The units that fit a task, each with what made it fit. `project` is every file of the project, and `patterns`
/// are the task's paths. A unit fits when one of the files the task's paths cover is one it applies to, or when
/// one of the task's paths, read as a path, is: that is for a file the task is to make, which is not there yet.
/// A file that does not say on its own what it is fits only where the project holds one that does.
pub fn fitting<'a>(units: &'a [Unit], patterns: &[String], project: &[String]) -> Vec<(&'a Unit, String)> {
    let covered: Vec<&String> = project.iter().filter(|f| any(patterns, f)).collect();
    units
        .iter()
        .filter_map(|u| {
            let touched = || covered.iter().copied().chain(patterns.iter());
            if let Some(p) = touched().find(|p| any(&u.applies_to, p)) {
                return Some((u, p.clone()));
            }
            // What says the project is of this kind, wherever in it that is.
            let says = project.iter().find(|f| any(&u.applies_to, f))?;
            touched().find(|p| any(&u.applies_to_too, p)).map(|p| (u, format!("{p}, in a project that holds {says}")))
        })
        .collect()
}

// carries out: guidance:planners-are-told-what-there-is
/// The units that are about a project, for a Runner with no ticket to go by: each one that applies to a file the
/// project holds, with that file.
pub fn about<'a>(units: &'a [Unit], project: &[String]) -> Vec<(&'a Unit, String)> {
    units.iter().filter_map(|u| project.iter().find(|f| any(&u.applies_to, f)).map(|f| (u, f.clone()))).collect()
}

// carries out: guidance:taken-from-what-the-project-stands-on
/// The units a role takes entries from, each with why. With a ticket it is those that fit the ticket's paths.
/// With none there is no path to fit, and it is those the project stands on, which the taxonomy works out. So
/// what a kind of work says of itself reaches a Runner that has the whole project before it, such as a mapper,
/// through a WorkBook, and no role has to hold a rule for one language.
pub fn taken_from<'a>(units: &'a [Unit], paths: Option<&[String]>, project: &[String], stands_on: Vec<(&'a Unit, String)>) -> Vec<(&'a Unit, String)> {
    match paths {
        Some(paths) => fitting(units, paths, project),
        None => stands_on,
    }
}

/// What the task records of a unit a Runner was given: which, at what version, where from, the hash of everything
/// in it, the path that made it fit, and which of its entries went into the Runner's memory, and how.
pub fn named(unit: &Unit, because: &str, takes: &Takes) -> Value {
    let of = |kinds: &[String]| unit.entries.iter().filter(|e| kinds.contains(&e.kind)).map(|e| e.id.clone()).collect::<Vec<_>>();
    json!({ "name": unit.name, "kind": unit.kind, "version": unit.version, "layer": unit.layer, "source": unit.source, "pinned": unit.taken_from, "hash": unit.unit_hash, "because": because, "in_full": of(&takes.in_full), "as_rules": of(&takes.as_rules), "listed": of(&takes.listed) })
}

// carries out: guidance:rules-not-offers
/// The part of a Runner's memory that comes from one unit that fits its task. An entry of a kind the role takes
/// in full is given whole. One it takes as a rule is a rule: when you do this, you must first read that. One it
/// takes as a list is named, to be read if the Runner wants it. Nothing here asks the Runner to judge whether
/// guidance might be worth having.
pub fn memory_of(unit: &Unit, takes: &Takes, can_ask: bool, has_ticket: bool) -> String {
    let of = |kinds: &[String]| unit.entries.iter().filter(|e| kinds.contains(&e.kind)).collect::<Vec<_>>();
    let (full, rules, listed) = (of(&takes.in_full), of(&takes.as_rules), of(&takes.listed));
    if full.is_empty() && rules.is_empty() && listed.is_empty() {
        return String::new();
    }
    // Nothing of this one task is said here, such as the file that made the WorkBook fit. That is in the record.
    // So two tasks that come to the same guidance are given the same words, to the letter.
    let why = if has_ticket { "because of the files your task covers" } else { "because the project stands on this WorkBook" };
    let mut out = format!("\n\n# From the {} WorkBook, version {}\n\nThis is in your memory {why}. {}", unit.name, unit.version, unit.subject);
    if !full.is_empty() {
        out.push_str("\n\n## What you hold to\n\nThese are rules for this task, the same as your role's own.");
        for e in &full {
            let text = fs::read_to_string(&e.file).unwrap_or_default();
            out.push_str(&format!("\n\n### {}\n\n{}", e.id, text.trim()));
        }
    }
    let read = |e: &Entry| format!("the `guidance` tool, unit `{}`, entry `{}`", unit.name, e.id);
    if !rules.is_empty() && can_ask {
        out.push_str("\n\n## What you must read first\n\nEach of these is a rule. When the moment it names comes, read the entry before you act, and not after.\n");
        for e in &rules {
            match &e.use_when {
                Some(when) => out.push_str(&format!("\n- When {when}, you must first read {}: {}.", read(e), e.title)),
                None => out.push_str(&format!("\n- Before you act on this, you must first read {}: {}.", read(e), e.title)),
            }
        }
    }
    if !listed.is_empty() && can_ask {
        out.push_str("\n\n## What else is there\n\nRead any of these with the `guidance` tool when the question is yours.\n");
        for e in &listed {
            out.push_str(&format!("\n- `{}`: {}", e.id, e.title));
        }
    }
    out
}

/// The part of a memory, for a Runner with no ticket, that says what guidance there is for the project it is to
/// plan or write about, as a rule.
pub fn memory_about(found: &[(&Unit, String)]) -> String {
    if found.is_empty() {
        return String::new();
    }
    let mut out = "\n\n# Guidance there is for this project\n\nYou have no ticket, so none of it was chosen for you. Each of these is a rule: before you settle anything it is about, you must read its index with the `guidance` tool, giving its name as the unit, and then the entries the index points you to.\n".to_string();
    for (u, _) in found {
        out.push_str(&format!("\n- `{}`, version {}: {}.", u.name, u.version, u.subject));
    }
    out
}

/// What the Gate is to hand over itself, of the units that fit, when it sees the moment.
pub fn on_call(unit: &Unit) -> Vec<OnCall> {
    let entry = |id: &String| unit.entries.iter().find(|e| &e.id == id);
    let mut out: Vec<OnCall> = unit.when_writing.iter().filter_map(|(pattern, id)| entry(id).map(|e| OnCall { writing: Some(pattern.clone()), unit: unit.name.clone(), entry: e.id.clone(), title: e.title.clone(), file: e.file.clone() })).collect();
    out.extend(unit.when_a_command_fails.iter().filter_map(|id| entry(id).map(|e| OnCall { writing: None, unit: unit.name.clone(), entry: e.id.clone(), title: e.title.clone(), file: e.file.clone() })));
    out
}

// carries out: guidance:handed-over-at-the-moment
/// The entries to hand over now, each once in a session: those for a write to this path, or, with no path, those
/// for a command that did not end clean. `handed` is what the session was already handed, and is added to.
pub fn due(waiting: &[OnCall], handed: &mut Vec<String>, written: Option<&str>) -> Vec<Value> {
    let mut out = Vec::new();
    for w in waiting {
        let now = match (&w.writing, written) {
            (Some(pattern), Some(path)) => crate::guard::glob(&pattern.to_lowercase(), &path.to_lowercase()),
            (None, None) => true,
            _ => false,
        };
        let key = format!("{}/{}", w.unit, w.entry);
        if now && !handed.contains(&key) {
            handed.push(key);
            let why = match written {
                Some(path) => format!("you wrote to {path}"),
                None => "a command of yours did not end clean".to_string(),
            };
            out.push(json!({ "unit": w.unit, "entry": w.entry, "title": w.title, "handed_to_you_because": why, "text": fs::read_to_string(&w.file).unwrap_or_default() }));
        }
    }
    out
}

// carries out: guidance:can-be-asked-for
/// What a Runner that asks is told. With nothing: the units there are and what each is about. With a unit: its
/// index. With a unit and an entry: that entry in full.
pub fn asked(project: &Path, settings: &Value, a: &Value) -> Result<Value, String> {
    let (all, _) = units(project, settings)?;
    let unit = a["unit"].as_str().unwrap_or("");
    if unit.is_empty() {
        return Ok(json!({ "units": all.iter().map(|u| json!({ "name": u.name, "kind": u.kind, "version": u.version, "layer": u.layer, "subject": u.subject, "applies_to_files": u.applies_to, "and_where_the_project_has_those": u.applies_to_too })).collect::<Vec<_>>() }));
    }
    let u = all.iter().find(|u| u.name == unit).ok_or_else(|| format!("there is no guidance unit called {unit:?}. Call guidance with nothing to see those there are"))?;
    let Some(entry) = a["entry"].as_str().filter(|e| !e.is_empty()) else {
        return Ok(json!({ "unit": u.name, "version": u.version, "index": u.index }));
    };
    if !plain_name(entry) {
        return Err(format!("{entry:?} is not the name of an entry"));
    }
    let e = u.entries.iter().find(|e| e.id == entry).ok_or_else(|| format!("the {} WorkBook has no entry called {entry}. Its index names them", u.name))?;
    let text = fs::read_to_string(&e.file).map_err(|e| e.to_string())?;
    Ok(json!({ "unit": u.name, "version": u.version, "entry": entry, "kind": e.kind, "text": text }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(name: &str, applies_to: &[&str]) -> Unit {
        Unit {
            name: name.into(), kind: "workbook".into(), version: "1".into(), subject: "About it".into(), applies_to: applies_to.iter().map(|s| s.to_string()).collect(), applies_to_too: Vec::new(),
            kinds: Vec::new(), finds_uses: String::new(), finds_things: String::new(), dir: PathBuf::new(), index: String::new(), entries: Vec::new(), when_writing: Vec::new(), when_a_command_fails: Vec::new(),
            sets_aside: Vec::new(), layer: "shipped".into(), source: "a test".into(), taken_from: Value::Null, unit_hash: String::new(),
        }
    }
    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    // shows: guidance:shipped-is-found
    #[test]
    fn what_cope_ships_is_found_beside_its_playbooks_with_no_setting_naming_it() {
        let cope = std::env::temp_dir().join(format!("cope-shipped-{}", std::process::id()));
        let _ = fs::remove_dir_all(&cope);
        fs::create_dir_all(cope.join("playbooks").join("runner")).unwrap();
        fs::create_dir_all(cope.join("workbooks").join("py")).unwrap();
        fs::create_dir_all(cope.join("project")).unwrap();
        fs::write(cope.join("workbooks").join("py").join("WORKBOOK.md"), "---\nname: py\nkind: workbook\nsubject: \"Python\"\napplies_to_files: [**/*.py]\nversion: 1.0.0\n---\n\n").unwrap();
        let project = cope.join("project");
        let book = cope.join("playbooks").join("runner").to_string_lossy().to_string();
        // A project whose settings name no guidance at all still has what COPE ships.
        let (found, set_aside) = units(&project, &json!({ "playbook": book })).unwrap();
        assert_eq!(found.iter().map(|u| (u.name.as_str(), u.layer.as_str())).collect::<Vec<_>>(), [("py", "shipped")]);
        assert!(found[0].source.starts_with("what COPE ships, at "), "{}", found[0].source);
        assert!(set_aside.is_empty());
        // One that names the same folder itself is not given it twice.
        let named = cope.join("workbooks").to_string_lossy().to_string();
        let (found, set_aside) = units(&project, &json!({ "playbook": book, "guidance": [named] })).unwrap();
        assert_eq!(found.len(), 1);
        assert!(set_aside.is_empty(), "{set_aside:?}");
        // It can be left out, and a PlayBook with no WorkBooks beside it brings none.
        assert!(units(&project, &json!({ "playbook": book, "shipped_guidance": false })).unwrap().0.is_empty());
        fs::remove_dir_all(cope.join("workbooks")).unwrap();
        assert!(units(&project, &json!({ "playbook": book })).unwrap().0.is_empty());
        let _ = fs::remove_dir_all(&cope);
    }
    fn entry(id: &str, kind: &str, use_when: Option<&str>) -> Entry {
        Entry { id: id.into(), kind: kind.into(), title: format!("The title of {id}"), use_when: use_when.map(String::from), file: PathBuf::from("no such file") }
    }

    // shows: guidance:fits-the-tasks-facts
    #[test]
    fn a_unit_fits_by_a_file_the_task_covers_or_by_a_path_the_task_names_and_by_nothing_else() {
        let all = [unit("cpp", &["**/*.cpp", "**/*.hpp"]), unit("unity", &["**/*.unity", "**/*.prefab"])];
        let names = |patterns: &[&str], files: &[&str]| fitting(&all, &s(patterns), &s(files)).iter().map(|(u, why)| format!("{} by {why}", u.name)).collect::<Vec<_>>();
        // By a file that is there, whatever its case, at the root or deep.
        assert_eq!(names(&["src/**"], &["src/engine/Loop.CPP"]), ["cpp by src/engine/Loop.CPP"]);
        assert_eq!(names(&["**"], &["main.cpp"]), ["cpp by main.cpp"]);
        // By a file the task is to make, named in its paths.
        assert_eq!(names(&["src/new_thing.hpp"], &[]), ["cpp by src/new_thing.hpp"]);
        // Both, where the task covers both kinds.
        assert_eq!(names(&["**"], &["a.cpp", "Level.unity"]), ["cpp by a.cpp", "unity by Level.unity"]);
        // Not by a name that only looks alike, and not by a folder the paths cover that holds no such file.
        assert!(names(&["src/**"], &["src/notes.cpp.txt", "src/cpp/readme.md"]).is_empty());
        assert!(names(&["src/**"], &[]).is_empty());
        // A file of that kind elsewhere in the project, which the task does not cover, does not bring it.
        assert!(names(&["docs/**"], &["src/a.cpp", "docs/readme.md"]).is_empty());
    }

    // shows: guidance:tells-kinds-apart
    #[test]
    fn a_header_brings_the_cpp_workbook_in_a_project_with_cpp_in_it_and_not_in_one_that_is_all_c() {
        let mut cpp = unit("cpp", &["**/*.cpp", "**/*.hpp"]);
        cpp.applies_to_too = vec!["**/*.h".to_string()];
        let all = [cpp];
        let why = |patterns: &[&str], files: &[&str]| fitting(&all, &s(patterns), &s(files)).iter().map(|(_, why)| why.clone()).collect::<Vec<_>>();
        // All C: headers and .c files, and nothing that says C++.
        assert!(why(&["src/**"], &["src/list.h", "src/list.c"]).is_empty());
        assert!(why(&["src/new.h"], &["src/list.c"]).is_empty());
        // The same header, in a project that holds C++ somewhere, though the task covers only the header.
        assert_eq!(why(&["include/**"], &["include/list.h", "src/main.cpp"]), ["include/list.h, in a project that holds src/main.cpp"]);
        // A header the task is to make, in such a project.
        assert_eq!(why(&["include/new.h"], &["src/main.cpp"]), ["include/new.h, in a project that holds src/main.cpp"]);
        // Where the task covers a file that says so itself, that is the reason given.
        assert_eq!(why(&["**"], &["include/list.h", "src/main.cpp"]), ["src/main.cpp"]);
    }

    // shows: guidance:rules-not-offers
    #[test]
    fn a_role_is_given_each_kind_of_entry_the_way_it_takes_it_and_no_kind_it_does_not_take() {
        let mut u = unit("cpp", &["**/*.cpp"]);
        u.entries = vec![entry("std-raii", "standards", Some("you allocate, own or release a resource")), entry("sk-build", "skills", Some("you need to build one target")), entry("g-first-error", "gotchas", None)];
        let takes = |a: &[&str], b: &[&str], c: &[&str]| Takes { in_full: s(a), as_rules: s(b), listed: s(c) };
        // A builder: standards whole, skills as rules, gotchas named.
        let m = memory_of(&u, &takes(&["standards"], &["skills"], &["gotchas"]), true, true);
        assert!(m.contains("### std-raii"), "{m}");
        assert!(m.contains("- When you need to build one target, you must first read the `guidance` tool, unit `cpp`, entry `sk-build`"), "{m}");
        assert!(m.contains("- `g-first-error`: The title of g-first-error"), "{m}");
        assert!(!m.contains("src/a.cpp"), "nothing of the one task is in it");
        // A rule names its moment and what to read. It does not ask the Runner whether guidance would help.
        assert!(!m.contains("when what it is for fits") && !m.to_lowercase().contains("if you think"));
        // A reviewer: standards as rules, and nothing of the rest.
        let r = memory_of(&u, &takes(&[], &["standards"], &[]), true, true);
        assert!(r.contains("When you allocate, own or release a resource, you must first read") && !r.contains("sk-build") && !r.contains("g-first-error"), "{r}");
        // A role that takes nothing is told nothing, and not that there was something.
        assert_eq!(memory_of(&u, &takes(&[], &[], &[]), true, true), "");
        // A Runner with no tool to read with is not given a rule it could not follow.
        let blind = memory_of(&u, &takes(&["standards"], &["skills"], &["gotchas"]), false, true);
        assert!(blind.contains("### std-raii") && !blind.contains("must first read") && !blind.contains("g-first-error"), "{blind}");
    }

    // shows: guidance:handed-over-at-the-moment
    #[test]
    fn an_entry_is_handed_over_at_the_first_write_that_calls_for_it_and_once() {
        let mut u = unit("cpp", &["**/*.cpp"]);
        u.entries = vec![entry("g-public-header", "gotchas", None), entry("g-first-error", "gotchas", None)];
        u.when_writing = vec![("**/*.hpp".to_string(), "g-public-header".to_string()), ("**/*.hpp".to_string(), "no-such-entry".to_string())];
        u.when_a_command_fails = vec!["g-first-error".to_string()];
        let waiting = on_call(&u);
        assert_eq!(waiting.len(), 2, "an entry the WorkBook does not hold is not waited for");
        let mut handed = Vec::new();
        let ids = |v: Vec<Value>| v.iter().map(|x| x["entry"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert!(due(&waiting, &mut handed, Some("src/text.cpp")).is_empty(), "not for a file it is not about");
        let first = due(&waiting, &mut handed, Some("src/Text.HPP"));
        assert_eq!(first[0]["handed_to_you_because"], "you wrote to src/Text.HPP");
        assert_eq!(ids(first), ["g-public-header"]);
        assert!(due(&waiting, &mut handed, Some("src/other.hpp")).is_empty(), "once in a session");
        assert_eq!(ids(due(&waiting, &mut handed, None)), ["g-first-error"], "a command that did not end clean");
        assert!(due(&waiting, &mut handed, None).is_empty());
    }

    // shows: guidance:planners-are-told-what-there-is
    #[test]
    fn a_runner_with_no_ticket_is_told_which_units_are_about_the_project_as_a_rule() {
        let all = [unit("cpp", &["**/*.cpp"]), unit("unity", &["**/*.unity"])];
        let found = about(&all, &s(&["README.md", "src/a.cpp"]));
        assert_eq!(found.iter().map(|(u, f)| format!("{} {f}", u.name)).collect::<Vec<_>>(), ["cpp src/a.cpp"]);
        let m = memory_about(&found);
        assert!(m.contains("- `cpp`, version 1: About it.") && m.contains("you must read its index") && !m.contains("src/a.cpp"), "{m}");
        assert_eq!(memory_about(&about(&all, &s(&["README.md"]))), "");
    }

    // shows: guidance:taken-from-what-the-project-stands-on
    #[test]
    fn a_runner_with_no_ticket_takes_what_its_role_takes_from_the_workbooks_the_project_stands_on() {
        let mut cpp = unit("cpp", &["**/*.cpp"]);
        cpp.entries = vec![entry("map-headers-with-their-source", "mapping", None), entry("std-raii", "standards", None)];
        let all = [cpp, unit("unity", &["**/*.unity"])];
        let project = s(&["README.md", "src/a.cpp"]);
        let names = |v: &[(&Unit, String)]| v.iter().map(|(u, why)| format!("{}: {why}", u.name)).collect::<Vec<_>>();
        // With a ticket: what fits its paths. What the project stands on is not asked.
        assert_eq!(names(&taken_from(&all, Some(&s(&["src/**"])), &project, Vec::new())), ["cpp: src/a.cpp"]);
        assert!(taken_from(&all, Some(&s(&["docs/**"])), &project, vec![(&all[0], "the user named it".to_string())]).is_empty());
        // With none: what the project stands on, with the reason the taxonomy gave.
        let on = taken_from(&all, None, &project, vec![(&all[0], "the project holds src/a.cpp".to_string())]);
        assert_eq!(names(&on), ["cpp: the project holds src/a.cpp"]);
        // A mapper takes the kind `mapping` whole and no other kind, and is told why it is there.
        let m = memory_of(on[0].0, &Takes { in_full: s(&["mapping"]), as_rules: Vec::new(), listed: Vec::new() }, true, false);
        assert!(m.contains("### map-headers-with-their-source") && !m.contains("std-raii"), "{m}");
        assert!(m.contains("because the project stands on this WorkBook") && !m.contains("the files your task covers"), "{m}");
        // A role that takes nothing is given nothing, standing or not.
        assert_eq!(memory_of(on[0].0, &Takes { in_full: Vec::new(), as_rules: Vec::new(), listed: Vec::new() }, true, false), "");
    }

    // shows: guidance:layers
    #[test]
    fn the_more_particular_layer_wins_and_what_it_set_aside_is_said() {
        let in_layer = |name: &str, layer: &str, ids: &[&str], sets_aside: &[&str]| {
            let mut u = unit(name, &["**/*.cpp"]);
            u.layer = layer.into();
            u.entries = ids.iter().map(|i| entry(i, "standards", None)).collect();
            u.sets_aside = s(sets_aside);
            u
        };
        let ids = |u: &Unit| u.entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>();
        // A studio's unit sets aside one entry of the shipped one, and adds its own. The rest of the shipped one stands.
        let (got, said) = layered(vec![in_layer("cpp", "shipped", &["std-warnings", "std-raii"], &[]), in_layer("studio-cpp", "studio", &["st-warnings"], &["cpp/std-warnings"])]);
        assert_eq!(got.iter().map(|u| (u.name.clone(), ids(u))).collect::<Vec<_>>(), [("cpp".to_string(), s(&["std-raii"])), ("studio-cpp".to_string(), s(&["st-warnings"]))]);
        assert_eq!(said, [json!({ "set_aside": "cpp/std-warnings", "of": "shipped", "by": "the studio layer's studio-cpp" })]);

        // A project's unit of the same name stands in place of the shipped one, whole, whichever is read first.
        for order in [["shipped", "project"], ["project", "shipped"]] {
            let (got, said) = layered(order.iter().map(|l| in_layer("cpp", l, &[if *l == "project" { "ours" } else { "theirs" }], &[])).collect());
            assert_eq!((got.len(), got[0].layer.as_str(), ids(&got[0])), (1, "project", s(&["ours"])));
            assert_eq!((&said[0]["set_aside"], &said[0]["of"], &said[0]["whole"]), (&json!("cpp"), &json!("shipped"), &json!(true)));
        }

        // The general does not set aside the particular, and a thing that is not there is not set aside. Each is said.
        let (got, said) = layered(vec![in_layer("cpp", "shipped", &["std-raii"], &["ours/rule", "cpp-extra/none", "nothing", "ours/no-such"]), in_layer("ours", "project", &["rule"], &[])]);
        assert_eq!(ids(got.iter().find(|u| u.name == "ours").unwrap()), s(&["rule"]), "the project's rule stands");
        let why = |what: &str| said.iter().find(|x| x["not_set_aside"] == what).map(|x| x["why"].as_str().unwrap().to_string()).unwrap_or_default();
        assert!(why("ours/rule").contains("does not set aside what the project layer says"), "{said:?}");
        assert!(why("cpp-extra/none").contains("no such unit") && why("nothing").contains("unit/entry") && why("ours/no-such").contains("does not set aside"), "{said:?}");
    }

    // shows: guidance:pinned-sources
    #[test]
    fn a_unit_is_known_by_every_word_in_it_so_an_entry_changed_in_place_is_a_changed_unit() {
        let dir = std::env::temp_dir().join(format!("cope-unit-hash-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("u").join("entries").join("standards")).unwrap();
        fs::write(dir.join("u").join("WORKBOOK.md"), "---\nname: u\nversion: 1.0.0\n---\n\n- s-one: One \u{2014} Use when: you do one.\n").unwrap();
        let entry = dir.join("u").join("entries").join("standards").join("s-one.md");
        fs::write(&entry, "# One\n\nAs it was.\n").unwrap();
        let read = || units(&dir, &json!({ "guidance": ["."] })).unwrap().0.remove(0);
        let before = read();
        assert_eq!((before.unit_hash.len(), before.entries.len()), (64, 1));
        assert_eq!(read().unit_hash, before.unit_hash, "read again, it is the same unit");
        // The index and the version are untouched. Only an entry's words change.
        fs::write(&entry, "# One\n\nAs it is now.\n").unwrap();
        let after = read();
        assert_eq!((after.version.as_str(), &after.index), ("1.0.0", &before.index));
        assert_ne!(after.unit_hash, before.unit_hash);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_entry_is_asked_for_by_a_plain_name_and_by_nothing_that_could_lead_elsewhere() {
        assert!(plain_name("g-first-error"));
        for odd in ["", "../x", "a/b", "a\\b", "C:", "a.md", "A"] {
            assert!(!plain_name(odd), "{odd}");
        }
    }
}
