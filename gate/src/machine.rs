//! The machine's own stored settings, read afresh each time they are asked for (A6 of the spec 'The first pass of
//! fixes from the walk').
//!
//! A running program's own copy of its settings does not change: what the machine holds is read from Windows'
//! stored values, those for the whole machine and those for the person, by running Windows' own reg.exe by its
//! full path and reading what it prints. Where the project's setting `machine_settings` names a folder, the two
//! lists are read from files in that folder instead, written in the form reg.exe prints them: so a test makes up a
//! machine, and reg.exe is never asked for the person's own settings by a test.
//!
//! At each start of a command and of a Runner the Gate passes on its own settings, except that one changed on the
//! machine since the Gate started takes its new value (or is gone, where it was taken off the machine). Only the
//! names on the allow list it is handed are passed on.

use serde_json::Value;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;

/// The project's setting that names a folder to read the machine's stored settings from, in place of Windows'.
pub const SETTING: &str = "machine_settings";
/// In that folder: the list for the whole machine, and the list for the person, each as reg.exe prints it.
pub const MACHINE_FILE: &str = "machine.txt";
pub const USER_FILE: &str = "user.txt";

/// Windows' own program for reading its stored values, by its full path.
const REG: &str = "C:\\Windows\\System32\\reg.exe";
const MACHINE_KEY: &str = "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment";
const USER_KEY: &str = "HKCU\\Environment";

/// The machine's stored settings: by each name written large, the name as it is written and its value.
pub type Stored = BTreeMap<String, (String, String)>;

/// The Gate's own variable that names such a folder where the settings name none: how a test that starts the
/// Gate as a program, on a project whose settings it does not write, points it at a made-up machine.
pub const VARIABLE: &str = "COPE_MACHINE_SETTINGS";

/// Where the stored settings are read from: a made-up folder, or Windows' own (None).
fn place(settings: &Value) -> Option<PathBuf> {
    place_from(settings, std::env::var_os(VARIABLE))
}

/// The folder the settings name; else the one the Gate's own variable names; else none, and Windows' own.
fn place_from(settings: &Value, variable: Option<OsString>) -> Option<PathBuf> {
    settings[SETTING].as_str().filter(|p| !p.is_empty()).map(PathBuf::from).or_else(|| variable.filter(|v| !v.is_empty()).map(PathBuf::from))
}

/// One list as reg.exe prints it: the key's line, then a line for each value, indented, with its name, its kind
/// and the value, four spaces apart. Only text values are taken. Gives each as (name, whether it is to be expanded,
/// value).
pub fn parse(printed: &str) -> Vec<(String, bool, String)> {
    printed
        .lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter_map(|line| {
            let mut parts = line.splitn(3, "    ");
            let (name, kind, value) = (parts.next()?, parts.next()?, parts.next().unwrap_or(""));
            match kind {
                "REG_SZ" => Some((name.to_string(), false, value.to_string())),
                "REG_EXPAND_SZ" => Some((name.to_string(), true, value.to_string())),
                _ => None,
            }
        })
        .collect()
}

/// Every %NAME% in a value given what `lookup` finds for it; a name it finds nothing for is left as it is.
fn expand(value: &str, lookup: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => match lookup(&after[..end]) {
                Some(found) => {
                    out.push_str(&found);
                    rest = &after[end + 1..];
                }
                None => {
                    out.push('%');
                    rest = after;
                }
            },
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The two lists put together as Windows puts them: the person's value of a name stands in for the machine's,
/// except the list of folders programs are looked for in (Path), which is the machine's followed by the person's.
/// A value to be expanded is expanded with the two lists, and then with the Gate's own settings.
pub fn combine(machine: &[(String, bool, String)], user: &[(String, bool, String)]) -> Stored {
    let raw = |name: &str| -> Option<String> {
        user.iter().chain(machine.iter()).find(|(n, _, _)| n.eq_ignore_ascii_case(name)).map(|(_, _, v)| v.clone()).or_else(|| std::env::var(name).ok())
    };
    let value = |(_, to_expand, v): &(String, bool, String)| if *to_expand { expand(v, &raw) } else { v.clone() };
    let mut all = Stored::new();
    for entry in machine {
        all.insert(entry.0.to_uppercase(), (entry.0.clone(), value(entry)));
    }
    for entry in user {
        let key = entry.0.to_uppercase();
        let mine = value(entry);
        let joined = match (key.as_str(), all.get(&key)) {
            ("PATH", Some((name, theirs))) if !theirs.is_empty() => (name.clone(), format!("{};{mine}", theirs.trim_end_matches(';'))),
            _ => (entry.0.clone(), mine),
        };
        all.insert(key, joined);
    }
    all
}

/// The command that asks reg.exe, by its full path, for one key's list; it is not started here.
fn query(key: &str) -> Command {
    let mut command = Command::new(REG);
    command.args(["query", key]);
    command
}

/// One list as it is printed now, or None where it cannot be read.
fn printed(place: &Option<PathBuf>, file: &str, key: &str) -> Option<String> {
    match place {
        Some(folder) => std::fs::read_to_string(folder.join(file)).ok(),
        None => {
            let out = query(key).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
            out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
        }
    }
}

/// The machine's stored settings as they are now, read afresh; None where neither list can be read.
fn read_at(place: &Option<PathBuf>) -> Option<Stored> {
    let machine = printed(place, MACHINE_FILE, MACHINE_KEY);
    let user = printed(place, USER_FILE, USER_KEY);
    if machine.is_none() && user.is_none() {
        return None;
    }
    Some(combine(&parse(&machine.unwrap_or_default()), &parse(&user.unwrap_or_default())))
}

/// The machine's stored settings as they are now, read afresh from where the settings say.
pub fn read(settings: &Value) -> Option<Stored> {
    read_at(&place(settings))
}

/// What each place held when it was first read in this run of the Gate: when the Gate started.
static AT_START: Mutex<BTreeMap<Option<PathBuf>, Stored>> = Mutex::new(BTreeMap::new());

/// Read the machine's settings as the Gate starts, so that what changes later is known. A place read already is
/// left as it was first read.
pub fn started(settings: &Value) {
    let at = place(settings);
    if AT_START.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&at) {
        return;
    }
    if let Some(now) = read_at(&at) {
        AT_START.lock().unwrap_or_else(|e| e.into_inner()).entry(at).or_insert(now);
    }
}

/// The Gate's own settings with what changed on the machine since the start put in: a name whose stored value
/// changed takes its new value, and one taken off the machine is gone; every other stays as the Gate has it. Only
/// the names on the allow list are kept, compared without regard to case as Windows does.
pub fn merged(own: Vec<(OsString, OsString)>, at_start: &Stored, now: &Stored, allow: &[String]) -> Vec<(OsString, OsString)> {
    let mut changed: Vec<(String, Option<String>)> = Vec::new();
    for (key, (name, value)) in now {
        if at_start.get(key).map(|(_, v)| v) != Some(value) {
            changed.push((name.clone(), Some(value.clone())));
        }
    }
    for (key, (name, _)) in at_start {
        if !now.contains_key(key) {
            changed.push((name.clone(), None));
        }
    }
    let on_list = |name: &str| allow.iter().any(|a| a.eq_ignore_ascii_case(name));
    // Windows does not tell a name apart by its letter case: a name the Gate holds twice, in two cases, is one
    // setting, and the first of them is kept.
    let mut out: Vec<(OsString, OsString)> = Vec::new();
    for (k, v) in own {
        let keep = k.to_str().is_some_and(|k| {
            on_list(k) && !changed.iter().any(|(c, _)| c.eq_ignore_ascii_case(k)) && !out.iter().any(|(o, _)| o.to_str().is_some_and(|o| o.eq_ignore_ascii_case(k)))
        });
        if keep {
            out.push((k, v));
        }
    }
    out.extend(changed.into_iter().filter(|(name, _)| on_list(name)).filter_map(|(name, value)| Some((OsString::from(name), OsString::from(value?)))));
    out
}

/// What a command or a Runner is started with: the Gate's own settings, with the machine's read afresh and what
/// changed there since the Gate started put in, and only the names on the allow list.
pub fn environment(settings: &Value, allow: &[String]) -> Vec<(OsString, OsString)> {
    let own: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let at = place(settings);
    let Some(now) = read_at(&at) else {
        return merged(own, &Stored::new(), &Stored::new(), allow);
    };
    let at_start = AT_START.lock().unwrap_or_else(|e| e.into_inner()).entry(at).or_insert_with(|| now.clone()).clone();
    merged(own, &at_start, &now, allow)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(pairs: &[(&str, &str)]) -> Stored {
        pairs.iter().map(|(n, v)| (n.to_uppercase(), (n.to_string(), v.to_string()))).collect()
    }

    fn os(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
        pairs.iter().map(|(n, v)| (OsString::from(n), OsString::from(v))).collect()
    }

    #[test]
    fn the_place_is_the_settings_then_the_gates_own_variable_and_windows_only_where_neither_names_one() {
        let named = serde_json::json!({ "machine_settings": "C:/a made-up place" });
        assert_eq!(place_from(&named, Some(OsString::from("C:/another"))), Some(PathBuf::from("C:/a made-up place")));
        assert_eq!(place_from(&serde_json::json!({}), Some(OsString::from("C:/another"))), Some(PathBuf::from("C:/another")));
        assert_eq!(place_from(&serde_json::json!({}), Some(OsString::new())), None);
        assert_eq!(place_from(&serde_json::json!({ "machine_settings": "" }), None), None);
        assert_eq!(VARIABLE, "COPE_MACHINE_SETTINGS");
    }

    #[test]
    fn windows_stored_values_are_asked_of_reg_exe_by_its_full_path_for_the_two_keys_and_nothing_is_started() {
        for (key, expected) in [
            (MACHINE_KEY, "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment"),
            (USER_KEY, "HKCU\\Environment"),
        ] {
            let command = query(key);
            assert_eq!(command.get_program(), std::ffi::OsStr::new("C:\\Windows\\System32\\reg.exe"));
            let words: Vec<&std::ffi::OsStr> = command.get_args().collect();
            assert_eq!(words, vec![std::ffi::OsStr::new("query"), std::ffi::OsStr::new(expected)]);
        }
    }

    #[test]
    fn a_list_is_read_as_reg_exe_prints_it() {
        let printed = "\r\nHKEY_CURRENT_USER\\Environment\r\n    Path    REG_EXPAND_SZ    %ZORP_HOME%\\bin;C:\\two  spaces\r\n    ZORP    REG_SZ    a value    with four spaces\r\n    EMPTY    REG_SZ    \r\n    NUMBER    REG_DWORD    0x1\r\n\r\n";
        assert_eq!(
            parse(printed),
            vec![("Path".into(), true, "%ZORP_HOME%\\bin;C:\\two  spaces".into()), ("ZORP".into(), false, "a value    with four spaces".into()), ("EMPTY".into(), false, "".into())]
        );
    }

    #[test]
    fn the_persons_value_stands_in_for_the_machines_and_the_folders_are_joined() {
        let machine = vec![("Path".to_string(), false, "C:\\m1;C:\\m2;".to_string()), ("ZORP".to_string(), false, "machine".to_string()), ("ZORP_HOME".to_string(), false, "C:\\zorp".to_string())];
        let user = vec![("PATH".to_string(), true, "%ZORP_HOME%\\bin".to_string()), ("zorp".to_string(), false, "person".to_string()), ("ODD".to_string(), true, "100% %NOT_SET_ANYWHERE_ZORP%".to_string())];
        let all = combine(&machine, &user);
        assert_eq!(all["PATH"].1, "C:\\m1;C:\\m2;C:\\zorp\\bin");
        assert_eq!(all["ZORP"], ("zorp".to_string(), "person".to_string()));
        assert_eq!(all["ODD"].1, "100% %NOT_SET_ANYWHERE_ZORP%");
    }

    #[test]
    fn only_what_changed_since_the_start_takes_the_machines_value_and_only_the_list_is_passed() {
        let own = os(&[("Path", "the gate's"), ("ZORP_SAME", "the gate's"), ("ZORP_GONE", "the gate's"), ("ZORP_OFF_LIST", "the gate's")]);
        let at_start = stored(&[("PATH", "machine one"), ("ZORP_SAME", "machine"), ("ZORP_GONE", "machine"), ("ZORP_OFF_LIST", "one")]);
        let now = stored(&[("PATH", "machine two"), ("ZORP_SAME", "machine"), ("ZORP_NEW", "new"), ("ZORP_OFF_LIST", "two")]);
        let allow: Vec<String> = ["path", "ZORP_SAME", "ZORP_GONE", "ZORP_NEW"].iter().map(|s| s.to_string()).collect();
        let mut got = merged(own, &at_start, &now, &allow);
        got.sort();
        assert_eq!(got, os(&[("PATH", "machine two"), ("ZORP_NEW", "new"), ("ZORP_SAME", "the gate's")]));
    }

    /// Each name in what is handed on, written large, with how many times it is there and its values.
    fn held(got: &[(OsString, OsString)]) -> BTreeMap<String, Vec<String>> {
        let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (k, v) in got {
            all.entry(k.to_string_lossy().to_uppercase()).or_default().push(v.to_string_lossy().into_owned());
        }
        all
    }

    #[test]
    fn a_setting_is_handed_on_once_whatever_the_letter_case_of_its_name_in_the_gate_and_on_the_machine() {
        let allow: Vec<String> = ["PATH", "ZORP"].iter().map(|s| s.to_string()).collect();
        // The machine stores 'Path' and the Gate holds 'PATH', and the other way about; changed and unchanged.
        for (gates, machines) in [("PATH", "Path"), ("Path", "PATH"), ("path", "pAtH")] {
            let at_start = stored(&[(machines, "machine one"), ("Zorp", "the same")]);
            let changed = stored(&[(machines, "machine two"), ("zORP", "the same")]);
            let got = held(&merged(os(&[(gates, "the gate's"), ("ZORP", "the gate's zorp")]), &at_start, &changed, &allow));
            assert_eq!(got["PATH"], vec!["machine two"], "{gates} / {machines}: a changed value, under one name only");
            assert_eq!(got["ZORP"], vec!["the gate's zorp"], "{gates} / {machines}: unchanged, as the Gate has it");
            let got = held(&merged(os(&[(gates, "the gate's")]), &at_start, &at_start, &allow));
            assert_eq!(got["PATH"], vec!["the gate's"], "{gates} / {machines}: unchanged, as the Gate has it, once");
        }
        // The Gate's own settings holding one name in two letter cases hand it on once, and a changed value once.
        let own = os(&[("Path", "the gate's"), ("PATH", "the gate's too"), ("Zorp", "one"), ("ZORP", "two")]);
        let at_start = stored(&[("Path", "machine one")]);
        let got = held(&merged(own.clone(), &at_start, &stored(&[("PATH", "machine two")]), &allow));
        assert_eq!(got["PATH"], vec!["machine two"]);
        assert_eq!(got["ZORP"].len(), 1, "{got:?}");
        let got = held(&merged(own, &at_start, &at_start, &allow));
        assert_eq!(got["PATH"].len(), 1, "{got:?}");
    }
}
