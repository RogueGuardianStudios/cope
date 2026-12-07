//! A project's taxonomy: the kinds of thing there are in its workspace, and which kind each file is of.
//!
//! The kinds are not made up for each project. A WorkBook brings the kinds it knows, each with how to recognise
//! it, and a project's taxonomy is the kinds brought by the WorkBooks it stands on, with any kinds of its own in
//! front of them. Which WorkBooks a project stands on is settled first, and not by its kinds: the user names them,
//! or a WorkBook applies to a file the project already holds. So a WorkBook is never chosen by a kind it defines.
//!
//! A project's own kinds are a table under "Kinds" on a card called taxonomy.md at the root of its cards, with
//! the columns Kind and Path.

use crate::gate::strings;
use crate::guidance::{self, Unit};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// One way of recognising a kind: a file whose path fits the pattern is of that kind.
pub struct Kind {
    pub kind: String,
    pub pattern: String,
    /// Who brought it: the project, or a WorkBook by name.
    pub from: String,
}

/// Where a project's work is read from: what has landed, once anything has, and the project's own folder before.
pub fn work_root(project: &Path) -> PathBuf {
    let landed = project.join(".cope").join("worktrees").join("integration");
    if landed.is_dir() { landed } else { project.to_path_buf() }
}

/// The files of a project's work: what git keeps for it where its work is kept, but for its cards, for any
/// guidance it keeps in a folder of its own, and for the tracker's own folder. Those are about the work, and are
/// not the work. What git does not keep, such as what running the tests left behind, is not the project's work
/// either. A folder git knows nothing of is read as it is.
pub fn files(project: &Path, settings: &Value) -> Vec<String> {
    let folder = |s: &str| format!("{}/", s.replace('\\', "/").trim_matches('/'));
    let mut apart = vec![folder(settings["cards"].as_str().unwrap_or("map")), ".beads/".to_string()];
    for g in settings["guidance"].as_array().into_iter().flatten() {
        if let Some(said) = g.as_str().or(g["folder"].as_str()).filter(|s| !Path::new(s).is_absolute()) {
            apart.push(folder(said));
        }
    }
    let root = work_root(project);
    let kept = crate::git::run(&root, &["ls-files"]).ok().map(|out| out.lines().map(|l| l.trim().replace('\\', "/")).filter(|l| !l.is_empty()).collect::<Vec<_>>()).filter(|l| !l.is_empty());
    let mut all = kept.unwrap_or_else(|| guidance::files_under(&root));
    all.sort();
    all.into_iter().filter(|f| !apart.iter().any(|a| f.starts_with(a))).collect()
}

// carries out: librarian:workbooks-settled-first
/// The WorkBooks a project stands on, each with why: the user named it, or it applies to a file the project holds.
pub fn stands_on<'a>(units: &'a [Unit], settings: &Value, files: &[String]) -> Vec<(&'a Unit, String)> {
    let named = strings(&settings["workbooks"]);
    units
        .iter()
        .filter_map(|u| {
            if named.iter().any(|n| n == &u.name) {
                return Some((u, "the user named it".to_string()));
            }
            guidance::about(std::slice::from_ref(u), files).into_iter().next().map(|(_, f)| (u, format!("the project holds {f}")))
        })
        .collect()
}

/// Where a project's taxonomy is kept, among its cards.
pub const CARD: &str = "taxonomy.md";

/// The project's own kinds, as its taxonomy card holds them: each kind, the pattern that recognises it, and why
/// it is one, where the card says.
pub fn own(project: &Path, settings: &Value) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let cards = settings["cards"].as_str().unwrap_or("map");
    if let Ok(text) = fs::read_to_string(project.join(cards).join(CARD)) {
        let (_, body) = crate::cards::front(&text);
        let rows = crate::ontology::table(&body, "Kinds");
        if let Some(head) = rows.first() {
            let at = |name: &str| head.iter().position(|c| c.eq_ignore_ascii_case(name));
            if let (Some(k), Some(p)) = (at("kind"), at("path")) {
                let why = at("why");
                for r in &rows[1..] {
                    let (kind, pattern) = (r.get(k).cloned().unwrap_or_default(), r.get(p).cloned().unwrap_or_default().trim_matches('`').to_string());
                    if !kind.is_empty() && !pattern.is_empty() {
                        out.push((kind, pattern, why.and_then(|w| r.get(w)).cloned().unwrap_or_default()));
                    }
                }
            }
        }
    }
    out
}

/// A project's kinds put together: its own first, since the more particular wins, then those its WorkBooks bring.
fn together(own: &[(String, String, String)], on: &[(&Unit, String)]) -> Vec<Kind> {
    let mut out: Vec<Kind> = own.iter().map(|(kind, pattern, _)| Kind { kind: kind.clone(), pattern: pattern.clone(), from: "the project".into() }).collect();
    for (u, _) in on {
        out.extend(u.kinds.iter().map(|(pattern, kind)| Kind { kind: kind.clone(), pattern: pattern.clone(), from: format!("the {} WorkBook", u.name) }));
    }
    out
}

/// The kinds a project has: its own first, since the more particular wins, then those its WorkBooks bring.
pub fn kinds(project: &Path, settings: &Value, on: &[(&Unit, String)]) -> Vec<Kind> {
    together(&own(project, settings), on)
}

// carries out: librarian:keeps-the-taxonomy-as-a-card
/// A project's taxonomy written out as a card: its own kinds, the kinds its WorkBooks bring, how many files are
/// of each, the families among the types its code declares, and the files of no kind. `proposed` is the
/// project's own kinds where they are being set now; with none, the ones the card already holds are kept.
/// Everything else on the card is worked out again from the files each time, so it is never a second account.
pub fn card_text(project: &Path, settings: &Value, proposed: Option<&[(String, String, String)]>) -> Result<String, String> {
    let (units, _) = guidance::units(project, settings)?;
    let files = files(project, settings);
    let on = stands_on(&units, settings, &files);
    let own: Vec<(String, String, String)> = match proposed {
        Some(p) => p.to_vec(),
        None => own(project, settings),
    };
    let all = together(&own, &on);
    // Which way of recognising a kind each file fell to: the first whose pattern it fits.
    let mut by_way: Vec<usize> = vec![0; all.len()];
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut none = Vec::new();
    for f in &files {
        match all.iter().position(|k| crate::guard::glob(&k.pattern.to_lowercase(), &f.to_lowercase())) {
            Some(i) => {
                by_way[i] += 1;
                *by_kind.entry(all[i].kind.clone()).or_default() += 1;
            }
            None => none.push(f.clone()),
        }
    }
    let things = crate::things::of(&work_root(project), &files, &on);
    let declared: std::collections::BTreeSet<&str> = things.iter().map(|t| t.name.as_str()).collect();
    let mut families = crate::things::families(&things);
    families.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    let cell = |s: &str| s.replace('|', "/").replace(['\n', '\r'], " ");
    let quoted = |s: &str| Value::String(s.to_string()).to_string();
    let mut text = format!(
        "---\ntype: Taxonomy\ntitle: {}\ndescription: {}\nstate: sketched\nfound: extracted\nstatus: draft\ngenerated: {{ by: cope-gate/{}, at: {} }}\n---\n\n# Purpose\n\nThe kinds of thing there are in this project. A file is of the first kind whose pattern its path fits: the project's own kinds first, then the kinds its WorkBooks bring. The families further down are the kinds of thing its code declares, read from the declarations.\n\nThe counts on this card are worked out by the Gate from the files. The project's own kinds were proposed from the code, and nobody has reviewed them.\n",
        quoted("Taxonomy of the code"), quoted("The kinds of thing this project is made of: the kinds of file, and the families among the types its code declares."), env!("CARGO_PKG_VERSION"), crate::clock::iso_now()
    );
    text.push_str("\n# Kinds\n\nThe project's own kinds.\n\n");
    if own.is_empty() {
        text.push_str("None of its own yet. Every kind it has is one a WorkBook brings.\n");
    } else {
        text.push_str("| Kind | Path | Files | Why |\n|---|---|---|---|\n");
        for (i, (kind, pattern, why)) in own.iter().enumerate() {
            text.push_str(&format!("| {} | `{}` | {} | {} |\n", cell(kind), cell(pattern), by_way[i], cell(why)));
        }
    }
    text.push_str("\n# Kinds its WorkBooks bring\n\n");
    if on.is_empty() {
        text.push_str("None. The project stands on no WorkBook, so nothing says what kind its files are of.\n");
    } else {
        text.push_str("| Kind | Path | From | Files |\n|---|---|---|---|\n");
        for (i, k) in all.iter().enumerate().skip(own.len()) {
            if by_way[i] > 0 {
                text.push_str(&format!("| {} | `{}` | {} | {} |\n", cell(&k.kind), cell(&k.pattern), cell(&k.from), by_way[i]));
            }
        }
        text.push_str("\nA way of recognising a kind that no file here fits is left out.\n");
    }
    text.push_str(&format!("\n# Of each kind\n\n{} files in all.\n\n| Kind | Files |\n|---|---|\n", files.len()));
    for (kind, n) in &by_kind {
        text.push_str(&format!("| {} | {n} |\n", cell(kind)));
    }
    text.push_str(&format!("| of no kind | {} |\n", none.len()));
    text.push_str("\n# Families of thing in the code\n\n");
    if families.is_empty() {
        text.push_str("None was read. Either no type here says it is a kind of another, or no WorkBook the project stands on says how a type is declared.\n");
    } else {
        text.push_str(&format!("{} types are declared in all, and {} of them are a kind of another. Each row is one type with the types that say they are a kind of it. This is read from the text of the declarations and not by a compiler.\n\n| A kind of | Are | How many |\n|---|---|---|\n", things.len(), things.iter().filter(|t| !t.is_a.is_empty()).count()));
        for (base, of) in families.iter().take(80) {
            let shown: Vec<&str> = of.iter().take(30).map(String::as_str).collect();
            text.push_str(&format!("| {}{} | {}{} | {} |\n", cell(base), if declared.contains(base.as_str()) { "" } else { " (not declared in the project)" }, cell(&shown.join(", ")), if of.len() > 30 { ", and more" } else { "" }, of.len()));
        }
        if families.len() > 80 {
            text.push_str(&format!("\nAnd {} more families.\n", families.len() - 80));
        }
    }
    text.push_str("\n# Files of no kind\n\n");
    if none.is_empty() {
        text.push_str("None.\n");
    } else {
        text.push_str(&format!("{}\n", none.iter().take(80).map(|f| format!("- {}", cell(f))).collect::<Vec<_>>().join("\n")));
        if none.len() > 80 {
            text.push_str(&format!("- and {} more\n", none.len() - 80));
        }
    }
    Ok(text)
}

// carries out: librarian:says-what-kind-each-file-is
/// The kind a file is of: the first whose pattern its path fits.
pub fn kind_of<'a>(kinds: &'a [Kind], path: &str) -> Option<&'a Kind> {
    kinds.iter().find(|k| crate::guard::glob(&k.pattern.to_lowercase(), &path.to_lowercase()))
}

/// A project's taxonomy as it stands: the WorkBooks there are, the ones it stands on, its kinds, and the files
/// that are of no kind. This is what the Orc is told.
pub fn standing(project: &Path, settings: &Value) -> Result<Value, String> {
    let (units, _) = guidance::units(project, settings)?;
    let files = files(project, settings);
    let on = stands_on(&units, settings, &files);
    let kinds = kinds(project, settings, &on);
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut none = Vec::new();
    for f in &files {
        match kind_of(&kinds, f) {
            Some(k) => *by_kind.entry(k.kind.clone()).or_default() += 1,
            None => none.push(f.clone()),
        }
    }
    let mut open = Vec::new();
    if units.is_empty() {
        open.push("The settings name no WorkBooks, so no kinds are brought to this project.".to_string());
    } else if on.is_empty() {
        open.push("This project stands on no WorkBook yet: none is named, and it holds no file one applies to. Ask the user what it is to be written in.".to_string());
    }
    if !none.is_empty() {
        open.push(format!("{} of its files are of no kind: {}{}. Either a WorkBook is missing for them, or the project has a kind of its own.", none.len(), none.iter().take(8).cloned().collect::<Vec<_>>().join(", "), if none.len() > 8 { ", and more" } else { "" }));
    }
    // Which of its files are tied to no part of its map. Before anything has landed there is nothing to tie.
    let loose = crate::bindings::tied_to_none(&project.join(settings["cards"].as_str().unwrap_or("map")), &files);
    if !loose.is_empty() && loose.len() < files.len() {
        open.push(format!("{} of its files are tied to no part of the map: {}{}.", loose.len(), loose.iter().take(8).cloned().collect::<Vec<_>>().join(", "), if loose.len() > 8 { ", and more" } else { "" }));
    } else if !loose.is_empty() {
        open.push("None of its files is tied to a part of the map yet. Files are tied as tickets land.".to_string());
    }
    let names = |u: &Unit| {
        let mut k: Vec<String> = Vec::new();
        for (_, kind) in &u.kinds {
            if !k.contains(kind) {
                k.push(kind.clone());
            }
        }
        k
    };
    Ok(json!({
        "workbooks_there_are": units.iter().map(|u| json!({ "name": u.name, "about": u.subject, "brings_the_kinds": names(u) })).collect::<Vec<_>>(),
        "this_project_stands_on": on.iter().map(|(u, why)| json!({ "name": u.name, "because": why })).collect::<Vec<_>>(),
        "kinds": kinds.iter().map(|k| json!({ "kind": k.kind, "path": k.pattern, "from": k.from })).collect::<Vec<_>>(),
        "files": files.len(),
        "files_of_each_kind": by_kind,
        "files_of_no_kind": none.iter().take(40).collect::<Vec<_>>(),
        "files_of_no_kind_in_all": none.len(),
        "files_tied_to_no_part": loose.iter().take(40).collect::<Vec<_>>(),
        "still_open": open,
        "note": "A WorkBook brings the kinds it knows. Which WorkBooks a project stands on is the user's to say, with stand_on. A kind of the project's own goes on its taxonomy card.",
    }))
}

/// Name the WorkBooks a project stands on, on the user's word. Returns the names as they now stand.
pub fn stand_on(project: &Path, settings: &mut Value, names: &[String]) -> Result<Vec<String>, String> {
    let (units, _) = guidance::units(project, settings)?;
    for n in names {
        if !units.iter().any(|u| &u.name == n) {
            return Err(format!("there is no WorkBook called {n}. There are: {}", units.iter().map(|u| u.name.clone()).collect::<Vec<_>>().join(", ")));
        }
    }
    let mut now = strings(&settings["workbooks"]);
    for n in names {
        if !now.contains(n) {
            now.push(n.clone());
        }
    }
    // The settings as they are kept, and as this Gate holds them.
    let at = project.join(".cope").join("settings.json");
    let mut kept: Value = fs::read_to_string(&at).ok().and_then(|t| serde_json::from_str(&t).ok()).ok_or("the project's settings could not be read")?;
    kept["workbooks"] = json!(now);
    fs::write(&at, serde_json::to_string_pretty(&kept).unwrap_or_default()).map_err(|e| format!("the project's settings could not be written: {e}"))?;
    settings["workbooks"] = json!(now);
    Ok(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project with two WorkBooks to hand, kept in a folder of its own.
    fn project(name: &str) -> (PathBuf, Value) {
        let project = std::env::temp_dir().join(format!("cope-taxonomy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&project);
        for (book, front) in [
            ("python", "applies_to_files: [**/*.py]\nkinds: [**/test_*.py=Test, **/tests/**=Test, **/*.py=Module]"),
            ("cpp", "applies_to_files: [**/*.cpp]\nkinds: [**/*.hpp=Header, **/*.cpp=Source file]"),
        ] {
            fs::create_dir_all(project.join("books").join(book)).unwrap();
            fs::write(project.join("books").join(book).join("WORKBOOK.md"), format!("---\nname: {book}\nkind: workbook\nsubject: \"{book} work\"\n{front}\nversion: 1.0.0\n---\n\n")).unwrap();
        }
        fs::create_dir_all(project.join(".cope")).unwrap();
        fs::create_dir_all(project.join("map")).unwrap();
        let settings = json!({ "cards": "map", "guidance": ["books"] });
        fs::write(project.join(".cope").join("settings.json"), settings.to_string()).unwrap();
        (project, settings)
    }

    // shows: librarian:workbooks-settled-first, librarian:says-what-kind-each-file-is
    #[test]
    fn a_new_project_stands_on_the_workbooks_the_user_names_and_they_bring_its_kinds() {
        let (project, mut settings) = project("named");
        // Nothing is written yet and nothing is named: it stands on no WorkBook, and that is said.
        let before = standing(&project, &settings).unwrap();
        assert_eq!(before["this_project_stands_on"], json!([]));
        assert!(before["still_open"][0].as_str().unwrap().contains("stands on no WorkBook yet"), "{before}");
        assert_eq!(before["workbooks_there_are"][1]["brings_the_kinds"], json!(["Test", "Module"]));
        // A WorkBook that is not there cannot be named.
        assert!(stand_on(&project, &mut settings, &["rust".to_string()]).unwrap_err().contains("There are: cpp, python"));
        // The user names one. It is kept in the settings, and its kinds are the project's.
        assert_eq!(stand_on(&project, &mut settings, &["python".to_string()]).unwrap(), ["python"]);
        let kept: Value = serde_json::from_str(&fs::read_to_string(project.join(".cope").join("settings.json")).unwrap()).unwrap();
        assert_eq!(kept["workbooks"], json!(["python"]));
        let after = standing(&project, &settings).unwrap();
        assert_eq!(after["this_project_stands_on"], json!([{ "name": "python", "because": "the user named it" }]));
        assert_eq!(after["kinds"].as_array().unwrap().len(), 3);
        assert_eq!(after["still_open"], json!([]));
        let _ = fs::remove_dir_all(&project);
    }

    // shows: librarian:says-what-kind-each-file-is
    #[test]
    fn each_file_is_of_the_first_kind_it_fits_and_a_file_of_no_kind_is_said() {
        let (project, settings) = project("kinds");
        fs::create_dir_all(project.join("tests")).unwrap();
        for f in ["todo.py", "tests/test_todo.py", "tests/helper.py", "notes.txt", "map/project.md"] {
            fs::write(project.join(f), "x").unwrap();
        }
        // A kind of the project's own comes before any a WorkBook brings.
        fs::write(project.join("map").join("taxonomy.md"), "---\ntype: Taxonomy\ntitle: \"Kinds\"\n---\n\n# Kinds\n\n| Kind | Path |\n|---|---|\n| Fixture | `tests/helper.py` |\n").unwrap();
        let s = standing(&project, &settings).unwrap();
        // The project holds Python, so it stands on that WorkBook without being told, and not on the other.
        assert_eq!(s["this_project_stands_on"], json!([{ "name": "python", "because": "the project holds tests/helper.py" }]));
        assert_eq!(s["files"], 4, "its cards are not files of its work: {s}");
        assert_eq!(s["files_of_each_kind"], json!({ "Fixture": 1, "Module": 1, "Test": 1 }));
        assert_eq!(s["files_of_no_kind"], json!(["notes.txt"]));
        assert!(s["still_open"][0].as_str().unwrap().starts_with("1 of its files are of no kind: notes.txt"), "{s}");
        let units = guidance::units(&project, &settings).unwrap().0;
        let on = stands_on(&units, &settings, &files(&project, &settings));
        let all = kinds(&project, &settings, &on);
        assert_eq!(kind_of(&all, "tests/helper.py").map(|k| (k.kind.as_str(), k.from.as_str())), Some(("Fixture", "the project")));
        assert_eq!(kind_of(&all, "src/deep/thing.py").map(|k| (k.kind.as_str(), k.from.as_str())), Some(("Module", "the python WorkBook")));
        assert!(kind_of(&all, "src/thing.cpp").is_none(), "the project does not stand on that WorkBook");
        let _ = fs::remove_dir_all(&project);
    }
}
