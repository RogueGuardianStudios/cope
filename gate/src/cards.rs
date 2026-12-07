//! The Librarian's reading side: a project's cards are one OKF bundle, and this reads a card out of it.

use crate::gate::Gate;
use crate::guard;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// A card's front matter and its body. The reader takes the part of YAML the cards are kept to: one key to a
/// line, with a value that is quoted, bracketed, or plain.
pub(crate) fn front(text: &str) -> (Map<String, Value>, String) {
    let text = text.replace("\r\n", "\n");
    let mut map = Map::new();
    let Some(rest) = text.strip_prefix("---\n") else { return (map, text) };
    let Some(end) = rest.find("\n---\n") else { return (map, text) };
    for line in rest[..end].lines() {
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim();
            let value = if v.starts_with('"') { serde_json::from_str(v).unwrap_or_else(|_| json!(v)) } else { json!(v) };
            map.insert(k.trim().to_string(), value);
        }
    }
    (map, rest[end + 5..].to_string())
}

/// Every card under a folder of cards, as its path from the root and its text. An index is not a card.
pub(crate) fn walk(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    let mut items: Vec<_> = read.flatten().map(|e| e.path()).collect();
    items.sort();
    for p in items {
        if p.is_dir() {
            walk(&p, root, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if name == "index.md" || name == "log.md" {
                continue;
            }
            let rel = format!("/{}", p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/"));
            if let Ok(text) = fs::read_to_string(&p) {
                out.push((rel, text));
            }
        }
    }
}

/// The bundle's folder: the one the settings name, inside the project.
pub fn bundle(gate: &Gate) -> Result<PathBuf, String> {
    let name = gate.settings["cards"].as_str().ok_or("the settings do not say where the project's cards are")?;
    fs::canonicalize(gate.project.join(name)).map_err(|_| format!("the project has no cards folder at {name}"))
}

/// A card's path as the bundle writes it: from its root, with a leading slash.
pub fn name(path: &str) -> String {
    format!("/{}", path.trim().trim_start_matches('/').replace('\\', "/"))
}

/// Read one card. The path is made exact the way a Runner's file path is, so it cannot leave the bundle.
pub fn read(bundle: &PathBuf, path: &str) -> Result<String, String> {
    let rel = name(path);
    if !rel.ends_with(".md") {
        return Err(format!("{rel} is not a card"));
    }
    let (real, _) = guard::exact(bundle, rel.trim_start_matches('/')).map_err(|r| format!("{rel} is not in the project's cards: {}", r.why))?;
    fs::read_to_string(real).map_err(|_| format!("there is no card at {rel}"))
}

/// The cards a card links to, as the bundle writes them.
pub fn links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("](/") {
        rest = &rest[at + 2..];
        let end = rest.find(')').unwrap_or(rest.len());
        let target = rest[..end].split('#').next().unwrap_or("").to_string();
        if target.ends_with(".md") && !out.contains(&target) {
            out.push(target);
        }
    }
    // Paths in front matter count too: a card's part_of and sources are links.
    for word in text.split(|c: char| c.is_whitespace() || c == ',' || c == '[' || c == ']' || c == '{' || c == '}') {
        if word.starts_with('/') && word.ends_with(".md") && !out.contains(&word.to_string()) {
            out.push(word.to_string());
        }
    }
    out
}
