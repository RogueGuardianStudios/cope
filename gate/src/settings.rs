//! An act of the Orc's: one named setting of the project written on the user's words (spec 07, Seams). It is
//! written to the project's settings file and to the settings the running Gate holds, so that it takes hold with no
//! restart, and the record keeps the setting, its old value, its new one and the user's words.

use crate::gate::Shared;
use crate::names::{self, kinds, senders};
use serde_json::{json, Value};

/// What each setting the Orc may write is, in words, as its tool says it. Known by the constants of `names`.
fn said(setting: &str) -> &'static str {
    match setting {
        names::INTERNET => "whether a Runner may reach the Internet: true or false",
        names::SOURCE_FOLDER => "the one source folder of a port, as a whole path on this machine and not on the network",
        names::COMMAND_LIMIT => "the time limit of every command a Runner runs, in whole seconds above nought and no more than one day (86400)",
        names::RESEARCH_LIMIT => "the research limit, in whole seconds above nought and no more than one day (86400)",
        names::WHILE_THE_ANSWER_IS_AWAITED => "what a research Runner does while the user's answer is awaited, in words",
        names::NEVER_READ => "the never-read list, a list of places, each in words",
        _ => "",
    }
}

/// The longest limit the Orc may write, in seconds: one day, the ceiling of every command's limit.
const ONE_DAY_SECS: u64 = crate::command::LIMIT_CEILING.as_secs();

/// Whether a value is in the shape its setting takes.
fn takes(setting: &str, value: &Value) -> bool {
    match setting {
        names::INTERNET => value.is_boolean(),
        // A whole path on this machine: a network path, beginning with two backslashes or two slashes, is refused.
        names::SOURCE_FOLDER => value.as_str().is_some_and(|p| std::path::Path::new(p).is_absolute() && !["\\\\", "//", "\\/", "/\\"].iter().any(|two| p.starts_with(two))),
        // No more than one day, so that no value can make the wait for a command overflow or remove the limit in practice.
        names::COMMAND_LIMIT | names::RESEARCH_LIMIT => value.as_u64().is_some_and(|n| n > 0 && n <= ONE_DAY_SECS),
        names::WHILE_THE_ANSWER_IS_AWAITED => value.as_str().is_some_and(|w| !w.trim().is_empty()),
        names::NEVER_READ => value.as_array().is_some_and(|a| a.iter().all(|e| e.as_str().is_some_and(|e| !e.trim().is_empty()))),
        _ => false,
    }
}

/// Whether a never-read entry can match anything: it begins with `**/`, or is a whole path, one that begins with a drive.
fn never_read_entry_matches(entry: &str) -> bool {
    let b = entry.as_bytes();
    entry.starts_with("**/") || (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'/' || b[2] == b'\\'))
}

/// A place as two places are compared: made exact as far as it is there, lower-cased, with forward slashes, no
/// long-path prefix and no slash at the end.
fn place_key(p: &std::path::Path) -> String {
    let (mut at, mut rest) = (p.to_path_buf(), Vec::new());
    let made = loop {
        if let Ok(mut made) = std::fs::canonicalize(&at) {
            for name in rest.iter().rev() {
                made.push(name);
            }
            break made;
        }
        match (at.file_name().map(|n| n.to_os_string()), at.parent().map(std::path::Path::to_path_buf)) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                at = parent;
            }
            _ => break p.to_path_buf(),
        }
    };
    let k = made.to_string_lossy().replace('\\', "/").to_lowercase();
    k.strip_prefix("//?/").unwrap_or(&k).trim_end_matches('/').to_string()
}

/// Why a source folder cannot be the one of the project at `project` (spec 07, B10), if it cannot: a role that may
/// read it writes only in its own project and never in the source folder, so the two must not hold one another; and
/// the top of a drive would give the whole drive to read. Judged on where the value leads, made exact ('..', short
/// names and links resolved), and not on its words.
fn source_folder_wrong(project: &std::path::Path, value: &str) -> Option<&'static str> {
    let (source, project) = (place_key(std::path::Path::new(value)), place_key(project));
    if crate::guard::leads_to_a_drive_top(&source) {
        return Some("leads to the top of a drive, which would give the whole drive to read");
    }
    let inside = |k: &str, place: &str| k == place || k.starts_with(&format!("{place}/"));
    if source == project {
        Some("is the project, where a role that may read it writes")
    } else if inside(&project, &source) {
        Some("holds the project, where a role that may read it writes")
    } else if inside(&source, &project) {
        Some("lies inside the project, where a role that may read it writes")
    } else {
        None
    }
}

/// Judge, and write nothing: why `value` cannot be the source folder of the project at `project`, in the words the
/// act that writes the setting refuses it with, or None where it can be. It is the judgement that act makes, so that
/// bringing in a map can refuse a folder before anything is written and write the setting only afterwards.
pub fn source_folder_refused(project: &std::path::Path, value: &str) -> Option<String> {
    let (setting, given) = (names::SOURCE_FOLDER, json!(value));
    if !takes(setting, &given) {
        return Some(format!("{setting} is {}, and was given {given}. Nothing was written", said(setting)));
    }
    source_folder_wrong(project, value).map(|why| format!("{setting} is {}, and {given} {why}. Nothing was written", said(setting)))
}

/// The settings the Orc may write, each with what it is, as its tool lists them.
pub fn listed() -> String {
    names::SETTINGS_THE_ORC_MAY_WRITE.iter().map(|s| format!("{s} ({})", said(s))).collect::<Vec<_>>().join(", ")
}

/// Write one named setting of the project, on the user's words.
pub fn write(shared: &Shared, setting: &str, value: &Value, users_words: Option<&str>) -> Result<Value, String> {
    if !names::SETTINGS_THE_ORC_MAY_WRITE.contains(&setting) {
        return Err(format!("{setting:?} is not a setting the Orc may write, and nothing was written. Only these may be: {}", listed()));
    }
    if !takes(setting, value) {
        return Err(format!("{setting} is {}, and was given {value}. Nothing was written", said(setting)));
    }
    // An entry that is neither a whole path from a drive nor begins with `**/` would match nothing (F5).
    if setting == names::NEVER_READ {
        let wrong = value.as_array().into_iter().flatten().filter_map(Value::as_str).find(|e| !never_read_entry_matches(e));
        if let Some(entry) = wrong {
            return Err(format!("{setting} holds {entry:?}, which would match nothing: an entry must begin with `**/` or be a whole path from a drive. Write `**/{entry}` or a whole path. Nothing was written"));
        }
    }
    let words = users_words.filter(|w| !w.trim().is_empty()).ok_or("a setting is written only on the user's own words, and none were given. Nothing was written")?;
    let mut g = crate::gate::lock(shared);
    if setting == names::SOURCE_FOLDER {
        if let Some(why) = value.as_str().and_then(|v| source_folder_refused(&g.project, v)) {
            return Err(why);
        }
    }
    let at = g.project.join(".cope").join("settings.json");
    let mut kept: Value = std::fs::read_to_string(&at).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(Value::is_object).ok_or("the project's settings could not be read, so nothing was written")?;
    let old = kept[setting].clone();
    kept[setting] = value.clone();
    let text = serde_json::to_string_pretty(&kept).map_err(|e| e.to_string())? + "\n";
    std::fs::write(&at, text).map_err(|e| format!("the project's settings could not be written, so nothing was changed: {e}"))?;
    g.settings[setting] = value.clone();
    let body = json!({ "setting": setting, "old": old, "new": value, "users_words": words });
    g.ledger.add(senders::ORC, kinds::SETTING_WRITTEN, body.clone()).map_err(|e| e.to_string())?;
    if setting != names::INTERNET {
        return Ok(json!({ "written": body }));
    }
    // The Internet turned off: every session still at work that was given a tool of the Claude program's own is
    // stopped at once, under this same holding of the Gate, so none goes on reaching the Internet (spec 07, B2).
    let mut stopped = Vec::new();
    if *value != true {
        let entries = g.ledger.select_views(&crate::ledger::Query::all().kind(kinds::TASK));
        let open: Vec<String> = g.sessions.values().filter(|s| !s.ended && !s.closed).map(|s| s.id.clone()).collect();
        for id in open.into_iter().filter(|id| !crate::dispatch::program_tools_of(&entries, id).is_empty()) {
            let cause = format!("it was stopped because the Internet was turned off: the project's setting `{}` was written {value} on the user's words, and this session was given the Claude program's own tools for reaching it", names::INTERNET);
            if crate::dispatch::stop(&mut g, &id, &cause)["stopped"] == true {
                stopped.push(id);
            }
        }
    }
    Ok(json!({ "written": body, "stopped": stopped }))
}
