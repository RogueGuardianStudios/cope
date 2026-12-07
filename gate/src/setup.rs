//! Setting a folder up as a COPE project. The user runs /cope in a folder that is not one yet, says what the
//! project is for, and the Gate writes the project's settings from COPE's own defaults and gives it an empty map.
//!
//! COPE's defaults are a file at the user's COPE base, `.cope/defaults.json` in their home folder: where the
//! PlayBooks are, which program is the agent host, which model each tier means, and the map's checks. A
//! project's settings start as a copy of them. Presets are not built yet.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The user's home folder. This is the one place the Gate reads it: from USERPROFILE, and then from HOME.
pub fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

pub fn base() -> Option<PathBuf> {
    home().map(|h| h.join(".cope"))
}

/// A place inside a folder, given with forward slashes.
fn place_in(folder: &Path, place: &str) -> PathBuf {
    place.split('/').fold(folder.to_path_buf(), |at, part| at.join(part))
}

/// The place of COPE's defaults under the user's home folder. This is the one name the Gate's code has for it: a
/// folder is set up from the file at this place, and the list of what an install writes is held to it by a test.
pub const DEFAULTS_PLACE: &str = ".cope/defaults.json";

/// Where COPE's defaults are: at `DEFAULTS_PLACE` under the user's home folder.
pub fn defaults_at() -> Option<PathBuf> {
    home().map(|home| place_in(&home, DEFAULTS_PLACE))
}

/// The place of a project's settings inside the project's folder.
pub const PROJECT_SETTINGS: &str = ".cope/settings.json";

fn folder_name(project: &Path) -> String {
    project.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "project".into())
}

/// What a project's card says it is for, where it was set up to be mapped and nobody has said yet.
pub const NOT_YET_SAID: &str = "Not yet said. This project was set up to map the work that is already here.";

/// The three things a folder can be when the Gate is started in it, in words the Orc can pass on to the user.
pub const EXISTING_PROJECT: &str = "an existing COPE project";
pub const NEW_PROJECT: &str = "a new project";
pub const CODE_NOT_YET_A_PROJECT: &str = "code that is not yet a COPE project";

/// Whether COPE has set the folder up.
pub fn is_set_up(project: &Path) -> bool {
    place_in(project, PROJECT_SETTINGS).is_file()
}

/// Whether a folder holds anything of the user's work. It is empty when it holds nothing but git's own folder, a
/// readme, a licence and a git ignore file: those are what a repository is made with, before anything is in it.
/// A readme or a licence is a file at the top of the folder called README, LICENSE or LICENCE, in any letter
/// case, with any ending or none. A folder with no file anywhere under it holds nothing. COPE's own folder is not
/// the user's work.
pub fn holds_work(project: &Path) -> bool {
    fn any_file(dir: &Path) -> bool {
        let Ok(read) = fs::read_dir(dir) else { return false };
        read.flatten().map(|e| e.path()).any(|p| if p.is_dir() { any_file(&p) } else { true })
    }
    let Ok(read) = fs::read_dir(project) else { return false };
    read.flatten().map(|e| e.path()).any(|p| {
        let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        if name == ".git" || name == ".cope" {
            return false;
        }
        if p.is_dir() {
            return any_file(&p);
        }
        let stem = name.split('.').next().unwrap_or("");
        !(name == ".gitignore" || ["readme", "license", "licence"].contains(&stem))
    })
}

/// Which of the three the folder is.
pub fn which(project: &Path) -> &'static str {
    if is_set_up(project) {
        EXISTING_PROJECT
    } else if holds_work(project) {
        CODE_NOT_YET_A_PROJECT
    } else {
        NEW_PROJECT
    }
}

/// Set the folder up, as what the Gate finds it to be. `goal` is what the user said the project is for, unchanged.
pub fn set_up(project: &Path, goal: &str) -> Result<Value, String> {
    set_up_as(project, goal, which(project))
}

/// Set the folder up as the one of the three it is taken as: what the Gate found, or what the user said it is
/// instead. `goal` is what the user said the project is for, unchanged.
pub fn set_up_as(project: &Path, goal: &str, folder_is: &str) -> Result<Value, String> {
    let goal = goal.trim();
    // What is in a folder does not depend on what anyone means to do with it. So code that is not yet a COPE
    // project may be set up to be mapped before anyone says what it is for; a new project is set up with its goal.
    if goal.is_empty() && folder_is == NEW_PROJECT {
        return Err("a new project is set up with its goal, in the user's own words. Ask them what it is for and what done looks like".into());
    }
    let purpose = if goal.is_empty() { NOT_YET_SAID } else { goal };
    let cope = project.join(".cope");
    if cope.join("settings.json").is_file() {
        return Err("this folder is already set up for COPE".into());
    }
    let defaults_at = defaults_at().ok_or("the user's home folder could not be found")?;
    let mut settings: Value = fs::read_to_string(&defaults_at).ok().and_then(|t| serde_json::from_str(&t).ok()).ok_or_else(|| format!("COPE's defaults are not at {}, so a project's settings cannot be made", defaults_at.display()))?;
    settings["goal"] = json!(goal);
    let cards = settings["cards"].as_str().unwrap_or("map").to_string();
    settings["cards"] = json!(cards);
    // A new project's map is checked as an ontology by the Gate itself: its parts, their connections and the
    // stories that walk them. A project whose map has checks of its own, as COPE's has, leaves this out.
    settings["ontology_check"] = json!(true);
    let mut made = Vec::new();
    let mut notes = Vec::new();

    fs::create_dir_all(cope.join("tickets")).map_err(|e| e.to_string())?;
    // An empty map: one card for the whole project, whose purpose is the goal as the user gave it.
    let map = project.join(&cards);
    if map.exists() {
        notes.push(format!("The folder already has {cards}, which was left as it is."));
    } else {
        fs::create_dir_all(&map).map_err(|e| e.to_string())?;
        let name = folder_name(project);
        let quoted = |s: &str| Value::String(s.to_string()).to_string();
        let card = format!(
            "---\ntype: Node\ntitle: {}\ndescription: {}\nkind: project\nstate: sketched\nlevel: macro\nstatus: draft\ngenerated: {{ by: cope-gate/{}, at: {} }}\n---\n\n# Purpose\n\n{}\n\n# Behaviours\n\nNone decided yet.\n",
            quoted(&name), quoted(&purpose.lines().next().unwrap_or("").chars().take(160).collect::<String>()), env!("CARGO_PKG_VERSION"), crate::clock::iso_now(), purpose
        );
        fs::write(map.join("project.md"), card).map_err(|e| e.to_string())?;
        fs::write(map.join("index.md"), format!("---\nokf_version: \"0.2\"\n---\n\n# Node\n\n* [{name}](project.md) - The whole project.\n")).map_err(|e| e.to_string())?;
        made.push(format!("{cards}/project.md, the one card of an empty map"));
    }
    fs::write(cope.join("settings.json"), serde_json::to_string_pretty(&settings).unwrap_or_default()).map_err(|e| e.to_string())?;
    made.push(".cope/settings.json, from COPE's defaults".to_string());

    // The Gate's own folder is not the project's to keep in git.
    let git = project.join(".git");
    if git.is_dir() {
        let exclude = git.join("info").join("exclude");
        let now = fs::read_to_string(&exclude).unwrap_or_default();
        if !now.lines().any(|l| l.trim() == ".cope/") {
            let _ = fs::create_dir_all(git.join("info"));
            let _ = fs::write(&exclude, format!("{now}{}.cope/\n", if now.is_empty() || now.ends_with('\n') { "" } else { "\n" }));
        }
    } else {
        notes.push("This folder is not a git repository. A builder works in a git worktree, so nothing can be built here until it is one. Making it one is the user's to decide.".to_string());
    }
    if Command::new("git").arg("--version").output().is_err() {
        notes.push("git could not be run on this machine.".to_string());
    }
    Ok(json!({ "set_up": true, "project": project.to_string_lossy(), "goal": goal, "made": made, "notes": notes }))
}
