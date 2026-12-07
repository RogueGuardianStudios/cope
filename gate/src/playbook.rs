//! Reading a role from a PlayBook. The Gate has no list of what a Runner can be for: a role says what it
//! asks, and the Gate caps it and refuses what is barred (spec 01, section 3).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Every tool the Gate could serve a Runner (spec 6.1). A role may ask for any of these and no other.
pub const ALL_TOOLS: [&str; 16] = ["read", "list", "search", "write", "edit", "move", "delete", "run", "card", "guidance", "memory", "record", "history", "past", "ask", "report"];
/// The ones that are built so far. A role is offered the tools it asks for that are in this list.
pub const BUILT: [&str; 15] = ["read", "list", "search", "write", "edit", "move", "delete", "run", "card", "guidance", "memory", "record", "history", "past", "report"];
const WRITING_TOOLS: [&str; 4] = ["write", "edit", "move", "delete"];
/// The Gate's tools that reach a project's files: a file, a folder, the history, the record, a WorkBook, a
/// command's output or a card of it, or a command run there. A role given a tool of the Claude program's own is
/// given none of these (R6): only report, memory and ask may stand beside such a tool.
/// The Claude program's own tools a role may ask for under `program_tools`, by the names the program writes them:
/// its search tool and its page-reading tool (spec 07, B2). Said here and nowhere else. Any other name is refused.
pub const PROGRAM_TOOLS: [&str; 2] = ["WebSearch", "WebFetch"];
/// The shape a role card's `report_shape` gives where it gives none: only the keys a report returns are checked. Said
/// here and nowhere else; any other shape is a research shape (spec 07, B6).
pub const DEFAULT_REPORT_SHAPE: &str = "keys";
const PROJECT_TOOLS: [&str; 13] =["read", "list", "search", "write", "edit", "move", "delete", "run", "card", "history", "past", "guidance", "record"];

#[derive(Debug, Clone)]
pub struct Role {
    pub name: String,
    pub playbook: String,
    pub version: String,
    /// none | ticket
    pub writing: String,
    /// none | own | shared
    pub worktree: String,
    pub tools: Vec<String>,
    pub session: String,
    pub needs: Vec<String>,
    pub tier: String,
    pub returns: Vec<String>,
    /// The kinds of WorkBook entry the role is given whole, as rules it must follow, and as a list. A role and a
    /// WorkBook never name each other: they meet on these kinds.
    pub guidance_in_full: Vec<String>,
    pub guidance_rules: Vec<String>,
    pub guidance_listed: Vec<String>,
    /// `program_tools`: the Claude program's own tools the role wants, by the names the program writes them. None where
    /// the card does not say.
    pub program_tools: Vec<String>,
    /// `reads_machine`: whether it may read on the machine beyond its project. No where the card does not say.
    pub reads_machine: bool,
    /// `reads_source`: whether it may read the source folder the project's settings name. No where not said.
    pub reads_source: bool,
    /// `research_limit`: whether the research time limit holds for it. No where not said.
    pub research_limit: bool,
    /// `report_shape`: the shape its report is checked against as it is handed in. `keys` where not said: only
    /// the keys it returns are checked.
    pub report_shape: String,
    /// What the Runner is told: the rules every role holds to, then the role's own text.
    pub guidance: String,
}

fn front(text: &str) -> (HashMap<String, String>, String) {
    let text = text.replace("\r\n", "\n");
    let mut map = HashMap::new();
    let Some(rest) = text.strip_prefix("---\n") else { return (map, text) };
    let Some(end) = rest.find("\n---\n") else { return (map, text) };
    for line in rest[..end].lines() {
        if let Some((k, v)) = line.split_once(':') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    (map, rest[end + 5..].trim().to_string())
}

fn list(v: Option<&String>) -> Vec<String> {
    v.map(|s| s.trim_matches(|c| c == '[' || c == ']').split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()).unwrap_or_default()
}

/// The text of one section of a document, by its heading.
fn section(text: &str, heading: &str) -> String {
    let mut out = Vec::new();
    let mut on = false;
    for line in text.lines() {
        if line.starts_with("# ") {
            on = line[2..].trim() == heading;
            continue;
        }
        if on {
            out.push(line);
        }
    }
    out.join("\n").trim().to_string()
}

// carries out: guidance:named-by-hash
pub fn load(playbook: &Path, role: &str) -> Result<Role, String> {
    let book = fs::read_to_string(playbook.join("PLAYBOOK.md")).map_err(|e| format!("no PlayBook at {}: {e}", playbook.display()))?;
    let mut found = None;
    for entry in fs::read_dir(playbook).map_err(|e| e.to_string())?.flatten() {
        // Agent patterns are kept beside the roles, and are not roles.
        if entry.file_name() == "patterns" {
            continue;
        }
        let file = entry.path().join(format!("{role}.md"));
        if file.is_file() {
            found = Some(file);
        }
    }
    let file = found.ok_or_else(|| format!("the PlayBook has no role called {role}"))?;
    Ok(role_of_text(&book, role, &fs::read_to_string(&file).map_err(|e| e.to_string())?))
}

/// Every role card of a PlayBook, each read once, and the PlayBook's front card once: the role as `load` gives it, or
/// the reason it cannot be loaded. A card is a role where its front card says `type: Role`; it is named by its file's
/// name, as `load` finds it. Sorted by name.
pub fn roles(playbook: &Path) -> Vec<(String, Result<Role, String>)> {
    let book = match fs::read_to_string(playbook.join("PLAYBOOK.md")) {
        Ok(b) => b,
        Err(_) => return Vec::new(),
    };
    let mut found: std::collections::BTreeMap<String, Result<Role, String>> = std::collections::BTreeMap::new();
    let mut dirs: Vec<std::path::PathBuf> = fs::read_dir(playbook).into_iter().flatten().flatten().filter(|e| e.file_name() != "patterns").map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    for dir in dirs {
        for file in fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file()) {
            let Some(stem) = file.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".md")).map(String::from) else { continue };
            let Ok(bytes) = fs::read(&file) else { continue };
            let text = String::from_utf8(bytes.clone());
            let said = match &text {
                Ok(t) => t.clone(),
                Err(_) => String::from_utf8_lossy(&bytes).to_string(),
            };
            if front(&said).0.get("type").map(String::as_str) != Some("Role") {
                continue;
            }
            found.insert(stem.clone(), match text {
                Ok(t) => Ok(role_of_text(&book, &stem, &t)),
                Err(e) => Err(e.utf8_error().to_string()),
            });
        }
    }
    found.into_iter().collect()
}

fn role_of_text(book: &str, role: &str, card: &str) -> Role {
    let (book_front, book_body) = front(book);
    let (f, body) = front(card);
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    let kinds = |k: &str, usual: &str| if f.contains_key(k) { list(f.get(k)) } else { vec![usual.to_string()] };
    Role {
        name: role.to_string(),
        playbook: book_front.get("name").cloned().unwrap_or_default(),
        version: book_front.get("version").cloned().unwrap_or_default(),
        writing: get("writing"),
        worktree: get("worktree"),
        tools: list(f.get("tools")),
        session: get("session"),
        needs: list(f.get("needs")),
        tier: get("tier"),
        returns: list(f.get("returns")),
        // A role that does not say is given standards whole, skills as rules and gotchas as a list. One that
        // says, with an empty list, is given none of that kind.
        guidance_in_full: kinds("guidance_in_full", "standards"),
        guidance_rules: kinds("guidance_rules", "skills"),
        guidance_listed: kinds("guidance_listed", "gotchas"),
        program_tools: list(f.get("program_tools")),
        reads_machine: f.get("reads_machine").is_some_and(|v| v == "true"),
        reads_source: f.get("reads_source").is_some_and(|v| v == "true"),
        research_limit: f.get("research_limit").is_some_and(|v| v == "true"),
        report_shape: f.get("report_shape").filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| DEFAULT_REPORT_SHAPE.to_string()),
        guidance:format!("# What every role holds to\n\n{}\n\n{}", section(&book_body, "What every role holds to"), body),
    }
}

// carries out: profile:where-it-writes
/// Spec 3.7: the combinations of asks that are refused. Returns the one a role matches, if any.
pub fn refused(r: &Role) -> Option<(&'static str, String)> {
    if r.writing != "none" && r.worktree != "own" {
        return Some(("R1", "it asks to write and for no worktree of its own. Nothing changes the live project folder except by landing".into()));
    }
    if r.writing == "none" {
        if let Some(t) = r.tools.iter().find(|t| WRITING_TOOLS.contains(&t.as_str())) {
            return Some(("R2", format!("it asks for the {t} tool and for no writing. The tools and the limits must agree")));
        }
    }
    if r.returns.is_empty() {
        return Some(("R3", "it gives no shape for its report. A report that cannot be checked cannot be used".into()));
    }
    // Spec 07, B9: a role that may read the user's PC has no tool that writes or runs anything, and no worktree of
    // its own to write in.
    if r.reads_machine {
        if let Some(t) = r.tools.iter().find(|t| WRITING_TOOLS.contains(&t.as_str()) || t.as_str() == "run") {
            return Some(("R7", format!("it asks to read the machine and for the {t} tool. A role that may read the user's PC is given no tool that writes or runs anything")));
        }
        if r.worktree == "own" {
            return Some(("R7", "it asks to read the machine and for a worktree of its own. A role that may read the user's PC has nowhere of its own to write".into()));
        }
    }
    // Spec 07, B10: a role that may read the source folder never reads the rest of the PC, and one that may read the
    // machine reads all of it. A card that asks for both asks for two reaches that cannot both hold.
    if r.reads_machine && r.reads_source {
        return Some(("R8", "it asks to read the machine and to read the source folder. A role that may read the source folder never reads the rest of the user's PC, so a card asks for one of the two and not both".into()));
    }
    // A role that reaches outside the machine through the Claude program's own tools is given no project's files.
    if let Some(host) = r.program_tools.first() {
        if let Some(t) = r.tools.iter().find(|t| PROJECT_TOOLS.contains(&t.as_str())) {
            return Some(("R6", format!("it asks for the Claude program's own tool {host} and for the {t} tool. A role given a tool of the Claude program's is given no tool of the Gate's that reaches a project's files")));
        }
        // Nor is it handed a project's text by its task (the Orc's decision 50): not a ticket's words, not the
        // output of a check a fix round gives a Runner that writes, and not what was written in another's worktree.
        let handed = if r.needs.iter().any(|n| n == "ticket") {
            Some("needs a ticket, whose words are a project's text")
        } else if r.writing != "none" {
            Some("asks to write, and a Runner that writes is given a check's output in a fix round")
        } else if r.worktree == "shared" {
            Some("works in another session's worktree, and is told what was written there")
        } else {
            None
        };
        if let Some(what) = handed {
            return Some(("R6", format!("it asks for the Claude program's own tool {host} and {what}. A role given a tool of the Claude program's is handed no text of a project's files")));
        }
    }
    if let Some(t) = r.program_tools.iter().find(|t| !PROGRAM_TOOLS.contains(&t.as_str())) {
        return Some(("R5", format!("it asks for the Claude program's own tool {t}, and only {} may be asked for", PROGRAM_TOOLS.join(" and "))));
    }
    if let Some(t) = r.tools.iter().find(|t| !ALL_TOOLS.contains(&t.as_str())) {
        return Some(("R5", format!("it asks for a tool called {t}, which the Gate does not serve")));
    }
    if !["none", "ticket"].contains(&r.writing.as_str()) || !["none", "own", "shared"].contains(&r.worktree.as_str()) {
        return Some(("R5", format!("its asks are not ones the Gate knows: writing {:?}, worktree {:?}", r.writing, r.worktree)));
    }
    None
}

/// Where the settings say the PlayBook is kept: its own folder, as its author wrote it.
pub fn own(project: &Path, settings: &serde_json::Value) -> Result<std::path::PathBuf, String> {
    let book = settings["playbook"].as_str().filter(|b| !b.is_empty()).ok_or("the settings name no PlayBook")?;
    Ok(if Path::new(book).is_absolute() { Path::new(book).to_path_buf() } else { project.join(book) })
}

/// The name a PlayBook gives itself.
pub fn name_of(book: &Path) -> String {
    front(&fs::read_to_string(book.join("PLAYBOOK.md")).unwrap_or_default()).0.get("name").cloned().unwrap_or_default()
}

/// What a PlayBook's front card says under one of its keys, such as which of its cards is its method. Nothing
/// where the front card does not say.
pub fn says(book: &Path, key: &str) -> Option<String> {
    front(&fs::read_to_string(book.join("PLAYBOOK.md")).unwrap_or_default()).0.get(key).cloned().filter(|said| !said.is_empty())
}

// carries out: librarian:playbook-cards-are-layered
/// A PlayBook found by the name it gives itself, among those kept beside the one the settings name, with no
/// setting naming it: the folder it is read from and each card that came from a layer, as `in_force` gives them.
/// Only the project's own layer is laid over it. Until more than one PlayBook can be in force in a project, a
/// folder the setting `playbook_layers` names changes nothing for it. The name of the PlayBook the settings name
/// gives that one, as `in_force` reads it, with every layer. A name that no PlayBook kept there gives itself is
/// refused, and so is one that two give.
pub fn named(project: &Path, settings: &serde_json::Value, name: &str) -> Result<(std::path::PathBuf, Vec<(String, String)>), String> {
    if name.trim().is_empty() {
        return Err("no PlayBook is named".into());
    }
    let own = own(project, settings)?;
    if name_of(&own) == name {
        return in_force(project, settings);
    }
    let beside = own.parent().ok_or("the PlayBook the settings name is kept in no folder, so no other is kept beside it")?;
    let mut there: Vec<(String, std::path::PathBuf)> = fs::read_dir(beside).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("PLAYBOOK.md").is_file()).map(|p| (name_of(&p), p)).collect();
    there.sort();
    let found: Vec<&std::path::PathBuf> = there.iter().filter(|(called, _)| called == name).map(|(_, at)| at).collect();
    match found.as_slice() {
        // It is read as a PlayBook is whose settings name it and name no layer, which leaves the project's own.
        [one] => in_force(project, &serde_json::json!({ "playbook": one.to_string_lossy() })),
        [] => Err(format!("there is no PlayBook called {name} beside the PlayBook the settings name, in {}. Those there are: {}", beside.to_string_lossy().replace('\\', "/"), there.iter().map(|(called, _)| called.as_str()).collect::<Vec<_>>().join(", "))),
        many => Err(format!("more than one PlayBook beside the one the settings name is called {name}: {}", many.iter().map(|at| at.to_string_lossy().replace('\\', "/")).collect::<Vec<_>>().join(", "))),
    }
}

/// A PlayBook kept beside the one the settings name, as the page lists it.
pub struct Kept {
    /// The name it gives itself on its front card.
    pub name: String,
    /// Its folder, as its author keeps it (the layers are not laid in it).
    pub dir: std::path::PathBuf,
    /// Whether it is the one the settings name.
    pub named_by_settings: bool,
    /// The place of each of its cards, with forward slashes: those in its folder and those a layer adds.
    pub places: Vec<String>,
    /// What its front card says, as the Orc is given it: the front card a layer supplies stands in place of its own.
    pub front: HashMap<String, String>,
    /// The place of its method card, found as `card_of` finds a card, among the places above; none where its front
    /// card names none or names a card that is not there.
    pub method: Option<String>,
}

/// Every PlayBook kept beside the one the settings name, and that one too, by the name each gives itself, in the
/// order of their folders. The folders are listed and each front card is read once, and no other card's text is read:
/// no copy is made, so this is cheap enough to be asked for every few seconds. Each one's places and front card are
/// those of its folder with the layers laid over it as `named` lays them (the settings' own PlayBook has every layer,
/// another the project's own), the more particular layer's card standing in place of the more general's.
pub fn kept(project: &Path, settings: &serde_json::Value) -> Result<Vec<Kept>, String> {
    let own = own(project, settings)?;
    let beside = own.parent().ok_or("the PlayBook the settings name is kept in no folder, so no other is kept beside it")?;
    let same = |a: &Path, b: &Path| a == b || fs::canonicalize(a).ok().zip(fs::canonicalize(b).ok()).is_some_and(|(x, y)| x == y);
    let mut dirs: Vec<std::path::PathBuf> = fs::read_dir(beside).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("PLAYBOOK.md").is_file()).collect();
    dirs.sort();
    Ok(dirs
        .into_iter()
        .map(|dir| {
            let own_front = front(&fs::read_to_string(dir.join("PLAYBOOK.md")).unwrap_or_default()).0;
            let name = own_front.get("name").cloned().unwrap_or_default();
            let named_by_settings = same(&dir, &own);
            let laid = if named_by_settings { layers(project, settings, &name) } else { layers(project, &serde_json::json!({}), &name) };
            // Where each card is read from: the PlayBook's own, or the most particular layer's that holds one.
            let mut from: std::collections::BTreeMap<String, std::path::PathBuf> = std::collections::BTreeMap::new();
            for folder in std::iter::once(dir.clone()).chain(laid.into_iter().map(|(_, f)| f)) {
                let mut cards = Vec::new();
                cards_under(&folder, "", &mut cards);
                for rel in cards {
                    from.insert(rel.clone(), folder.join(&rel));
                }
            }
            let front = match from.get("PLAYBOOK.md") {
                Some(file) if *file != dir.join("PLAYBOOK.md") => self::front(&fs::read_to_string(file).unwrap_or_default()).0,
                _ => own_front,
            };
            let places: Vec<String> = from.into_keys().collect();
            let method = front.get("method").filter(|m| !m.is_empty()).and_then(|m| card_among(&places, m).ok());
            Kept { name, dir, named_by_settings, places, front, method }
        })
        .collect())
}

/// The project's own layer of a PlayBook: cards kept in the Gate's folder, each of which stands in place of the
/// PlayBook's card at the same place.
pub fn project_layer(project: &Path, name: &str) -> std::path::PathBuf {
    project.join(".cope").join("gate").join("playbooks").join(name)
}

/// How many folders down a PlayBook's cards are looked for.
const DEEPEST: usize = 8;

/// Every card under a folder, by its place in it. What starts with a dot is not a card, nor a folder of cards. A link
/// (a symbolic link or a junction) is followed nowhere, neither as a folder nor as a card, and no folder is entered
/// more than `DEEPEST` folders down.
fn cards_under(dir: &Path, at: &str, out: &mut Vec<String>) {
    if !at.is_empty() && at.matches('/').count() + 1 > DEEPEST {
        return;
    }
    let mut found: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().collect();
    found.sort_by_key(|e| e.file_name());
    for e in found {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        // The entry's own type: it says what a link is, and does not follow it.
        let Ok(kind) = e.file_type() else { continue };
        if kind.is_symlink() {
            continue;
        }
        let rel = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
        if kind.is_dir() {
            cards_under(&e.path(), &rel, out);
        } else if name.ends_with(".md") {
            out.push(rel);
        }
    }
}

/// The layers laid over a PlayBook, from the more general to the more particular: those the settings name under
/// `playbook_layers`, each as `{ "layer": ..., "folder": ... }`, and then the project's own.
fn layers(project: &Path, settings: &serde_json::Value, name: &str) -> Vec<(String, std::path::PathBuf)> {
    let mut out: Vec<(String, std::path::PathBuf)> = settings["playbook_layers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            let folder = l["folder"].as_str().filter(|f| !f.is_empty())?;
            Some((l["layer"].as_str().unwrap_or("studio").to_string(), if Path::new(folder).is_absolute() { Path::new(folder).to_path_buf() } else { project.join(folder) }))
        })
        .collect();
    out.push(("project".to_string(), project_layer(project, name)));
    out
}

// carries out: librarian:playbook-cards-are-layered
/// The folder the PlayBook is read from, with its layers put together, and each card that did not come from the
/// PlayBook itself, with the layer it came from.
///
/// Where no layer holds a card, that is the PlayBook's own folder. Otherwise it is a copy kept in the Gate's
/// folder under the hash of everything in it. So the same words are always read from the same place, a change
/// to any layer gives a new place, and a Runner that is at work goes on reading what it was started with.
pub fn in_force(project: &Path, settings: &serde_json::Value) -> Result<(std::path::PathBuf, Vec<(String, String)>), String> {
    use sha2::{Digest, Sha256};
    let own = own(project, settings)?;
    let name = name_of(&own);
    let mut over: Vec<(String, String, std::path::PathBuf)> = Vec::new();
    for (layer, folder) in layers(project, settings, &name) {
        let mut cards = Vec::new();
        cards_under(&folder, "", &mut cards);
        for rel in cards {
            // The more particular layer's card stands in place of the more general's, whole.
            over.retain(|(r, ..)| r != &rel);
            over.push((rel.clone(), layer.clone(), folder.join(&rel)));
        }
    }
    if over.is_empty() {
        return Ok((own, Vec::new()));
    }
    over.sort();
    let mut all = Vec::new();
    cards_under(&own, "", &mut all);
    let mut h = Sha256::new();
    for rel in all.iter().filter(|rel| !over.iter().any(|(r, ..)| &r == rel)) {
        h.update(rel.as_bytes());
        h.update(fs::read(own.join(rel)).unwrap_or_default());
    }
    for (rel, layer, file) in &over {
        h.update(rel.as_bytes());
        h.update(layer.as_bytes());
        h.update(fs::read(file).unwrap_or_default());
    }
    let hash: String = h.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect();
    let home = project.join(".cope").join("gate").join("playbooks-in-force");
    let at = home.join(&hash);
    if !at.join("PLAYBOOK.md").is_file() {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let making = home.join(format!("{hash}-being-made-{}-{stamp}", std::process::id()));
        let put = || -> std::io::Result<()> {
            for rel in &all {
                let to = making.join(rel);
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(own.join(rel), &to)?;
            }
            for (rel, _, file) in &over {
                let to = making.join(rel);
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(file, &to)?;
            }
            Ok(())
        };
        let made = put();
        // Another may have made it in the meantime. Then that one stands, and this one is thrown away.
        if made.is_err() || fs::rename(&making, &at).is_err() {
            let _ = fs::remove_dir_all(&making);
        }
        if !at.join("PLAYBOOK.md").is_file() {
            return Err(format!("the PlayBook could not be put together with its layers{}", made.err().map(|e| format!(": {e}")).unwrap_or_default()));
        }
    }
    Ok((at, over.into_iter().map(|(rel, layer, _)| (rel, layer)).collect()))
}

/// The card of a PlayBook that a name means: its place in the PlayBook, such as `build/builder.md`, or the name
/// of a role, a pattern or a procedure, which must be the name of one card and no more. Returns its place.
pub fn card_of(book: &Path, card: &str) -> Result<String, String> {
    let mut all = Vec::new();
    cards_under(book, "", &mut all);
    card_among(&all, card)
}

/// The same, among the places of cards already listed.
pub fn card_among(places: &[String], card: &str) -> Result<String, String> {
    let card = card.trim().trim_matches('`').replace('\\', "/");
    let card = card.trim_start_matches('/');
    if card.is_empty() || card.contains("..") {
        return Err("no card of the PlayBook is named".into());
    }
    // An index is written by a tool from the cards, and is not a card to change.
    let all: Vec<&String> = places.iter().filter(|rel| *rel != "index.md" && !rel.ends_with("/index.md")).collect();
    if all.iter().any(|rel| *rel == card) {
        return Ok(card.to_string());
    }
    let stem = card.trim_end_matches(".md");
    let found: Vec<&&String> = all.iter().filter(|rel| rel.rsplit('/').next().map(|f| f.trim_end_matches(".md")) == Some(stem)).collect();
    match found.as_slice() {
        [one] => Ok((***one).clone()),
        [] => Err(format!("the PlayBook has no card called {card}. Its cards are: {}", all.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))),
        many => Err(format!("the PlayBook has more than one card called {card}: {}. Name it by its place", many.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))),
    }
}

#[cfg(test)]
mod layer_tests {
    use super::*;
    use serde_json::json;

    // shows: librarian:playbook-cards-are-layered
    #[test]
    fn a_card_in_a_more_particular_layer_stands_in_place_of_the_playbooks_own() {
        let home = std::env::temp_dir().join(format!("cope-playbook-layers-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let (project, book, studio) = (home.join("project"), home.join("book"), home.join("studio"));
        let put = |at: std::path::PathBuf, text: &str| {
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        };
        let role = |says: &str| format!("---\ntype: Role\nrole: reader\nwriting: none\nworktree: none\ntools: [report]\nsession: fresh\nneeds: [question]\ntier: low\nreturns: [outcome]\n---\n\n# Reader\n\n{says}\n");
        put(book.join("PLAYBOOK.md"), "---\ntype: PlayBook\nname: ours\nversion: 1.0.0\n---\n\n# What every role holds to\n\nBe plain.\n");
        put(book.join("work").join("reader.md"), &role("As the author wrote it."));
        put(book.join("work").join("writer.md"), &role("A second role."));
        put(book.join(".git").join("config.md"), "not a card");
        fs::create_dir_all(&project).unwrap();
        let settings = json!({ "playbook": book, "playbook_layers": [{ "layer": "studio", "folder": studio }] });

        // With no layer holding a card, the PlayBook is read from where its author keeps it.
        assert_eq!(in_force(&project, &settings).unwrap(), (book.clone(), Vec::new()));
        // A studio's card stands in place of the PlayBook's. The rest is the PlayBook's own.
        put(studio.join("work").join("reader.md"), &role("As the studio has it."));
        let (first, from) = in_force(&project, &settings).unwrap();
        assert_eq!(from, [("work/reader.md".to_string(), "studio".to_string())]);
        assert!(load(&first, "reader").unwrap().guidance.contains("As the studio has it."));
        assert!(load(&first, "writer").unwrap().guidance.contains("A second role."));
        assert!(!first.join(".git").exists(), "what starts with a dot is no part of a PlayBook");
        // The project's own stands in place of the studio's. What was put together before is still there to read.
        put(project_layer(&project, "ours").join("work").join("reader.md"), &role("As this project has it."));
        let (second, from) = in_force(&project, &settings).unwrap();
        assert_eq!(from, [("work/reader.md".to_string(), "project".to_string())]);
        assert!(load(&second, "reader").unwrap().guidance.contains("As this project has it."));
        assert_ne!(first, second);
        assert!(load(&first, "reader").unwrap().guidance.contains("As the studio has it."));
        // The same layers give the same place again.
        assert_eq!(in_force(&project, &settings).unwrap().0, second);
        // A card is meant by its place or by its name, where one card has that name.
        assert_eq!(card_of(&book, "reader").unwrap(), "work/reader.md");
        assert_eq!(card_of(&book, "work/writer.md").unwrap(), "work/writer.md");
        assert!(card_of(&book, "nobody").unwrap_err().contains("has no card called nobody"));
        let _ = fs::remove_dir_all(&home);
    }
}
