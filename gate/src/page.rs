//! The frontend. It is a page the Gate serves on its own listener, on the local machine only. What it shows is
//! made each time it is asked for, by the tools the settings name, so it holds nothing itself and can never show
//! something the cards and the code do not say. Looking at it involves no agent and is not recorded.

use crate::cards;
use crate::gate::{strings, Shared};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::Command;

fn plain(message: &str) -> String {
    let safe = message.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!("<!doctype html><meta charset=\"utf-8\"><title>COPE</title><body style=\"font-family:system-ui;max-width:60ch;margin:3rem auto;padding:0 1rem\"><h1>COPE</h1><p>{safe}</p></body>")
}

/// Run the tool the settings name under `key`, which writes one file, and give back what it wrote. In the tool's
/// arguments `{bundle}` is the map's folder and `{out}` is the file to write.
fn made(shared: &Shared, key: &str, file: &str) -> Result<String, String> {
    // What is needed is copied out, so that the Gate is not held while the tool runs.
    let (project, settings, dir, bundle) = {
        let g = crate::gate::lock(shared);
        (g.project.clone(), g.settings.clone(), g.ledger.dir.clone(), cards::bundle(&g))
    };
    let bundle = bundle.map(|b| crate::paths::plain(&b)).map_err(|e| format!("There is no map to show: {e}."))?;
    let tool = &settings[key];
    let program = tool["program"].as_str().filter(|p| Path::new(p).is_absolute()).ok_or_else(|| format!("The settings name no tool, by its full path, under `{key}`."))?;
    let out = dir.join(file);
    // What an earlier run wrote is never taken for what this one found.
    let _ = fs::remove_file(&out);
    let args: Vec<String> = strings(&tool["args"]).iter().map(|a| a.replace("{bundle}", &bundle.to_string_lossy()).replace("{out}", &out.to_string_lossy())).collect();
    let keep = strings(&settings["command_environment"]);
    let ran = Command::new(program).args(&args).current_dir(&project).env_clear().envs(crate::command::environment(&keep)).output();
    match (ran, fs::read_to_string(&out)) {
        // A tool writes its file even when its checks find a problem, and the file then says so.
        (Ok(_), Ok(text)) => Ok(text),
        (Ok(o), Err(_)) => Err(format!("The tool wrote nothing. It said: {}", String::from_utf8_lossy(&o.stderr))),
        (Err(e), _) => Err(format!("The tool could not be run: {e}")),
    }
}

/// The map as one page, made from the cards.
pub fn build(shared: &Shared) -> String {
    made(shared, "page", "page.html").unwrap_or_else(|why| plain(&why))
}

/// The code graph: the code as it is, read now by the tool the settings name, with the kind each thing is of and
/// the node of the map each is bound to. Where it cannot be read, why.
pub fn code_graph(shared: &Shared) -> Value {
    // Where the project names no tool of its own for this, the Gate reads the code itself, by the way each
    // WorkBook the project stands on names. So any project has a code graph, and not only one that brought a tool.
    let (project, settings) = {
        let g = crate::gate::lock(shared);
        (g.project.clone(), g.settings.clone())
    };
    if settings["code_graph"]["program"].as_str().is_none() {
        return crate::scan::code_graph(&project, &settings).unwrap_or_else(|why| json!({ "why": why }));
    }
    match made(shared, "code_graph", "code-graph.json") {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| json!({ "why": format!("What the tool wrote could not be read: {e}") })),
        Err(why) => json!({ "why": why }),
    }
}

/// What is said of a kind of guidance of which there is none. COPE's own words for its kinds of guidance, written
/// once, here. PlayBooks have no line: they are there, or the Gate does not run.
pub const DOMAIN_ONTOLOGY_LINE: &str = "the portable part of a map: a section several levels deep, with its nodes, its connections and the stories that test its logic. It says how something should work, and nothing about the code.";
pub const LAWBOOK_LINE: &str = "guidance matched by code, on a condition, with no agent deciding; not built yet.";
pub const WORKBOOK_LINE: &str = "guidance for a kind of work: what goes wrong in it, how its tools are used, and the standards its work is held to.";

/// What the Gate was told, copied out so that it can be let go of: the project and the settings.
fn taken(shared: &Shared) -> (std::path::PathBuf, Value) {
    let g = crate::gate::lock(shared);
    (g.project.clone(), g.settings.clone())
}

/// The guidance there is: every unit the settings name with the layers put together, each as the Orc's taxonomy
/// tool tells of it and whether the project stands on it and why, and how many there are of each kind of guidance.
/// Made with the Gate let go, as the code graph is, since it reads the project's list of files.
pub fn guidance(shared: &Shared) -> Value {
    let (project, settings) = taken(shared);
    // The Gate is let go of here. A test may hold the answer at this point, and only a test sets one.
    held_here(&project);
    let (units, set_aside) = match crate::guidance::units(&project, &settings) {
        Ok(found) => found,
        Err(why) => return json!({ "why": why }),
    };
    let files = crate::taxonomy::files(&project, &settings);
    let on = crate::taxonomy::stands_on(&units, &settings, &files);
    let listed: Vec<Value> = units
        .iter()
        .map(|u| {
            let mut brings: Vec<&str> = Vec::new();
            for (_, k) in &u.kinds {
                if !brings.contains(&k.as_str()) {
                    brings.push(k);
                }
            }
            let mut entries = serde_json::Map::new();
            for e in &u.entries {
                entries.entry(e.kind.clone()).or_insert_with(|| json!([])).as_array_mut().map(|l| l.push(json!({ "id": e.id, "title": e.title })));
            }
            let why = on.iter().find(|(s, _)| s.name == u.name).map(|(_, why)| why.clone());
            json!({
                "name": u.name, "kind": u.kind, "version": u.version, "subject": u.subject, "layer": u.layer, "source": u.source,
                "pinned": u.taken_from, "brings_the_kinds": brings, "applies_to_files": u.applies_to, "entries": entries,
                "stands_on": why.is_some(), "because": why,
            })
        })
        .collect();
    // The PlayBooks there are: those kept beside the one the settings name, and that one. None where the settings name none.
    let playbooks = crate::playbook::kept(&project, &settings).map(|k| k.len()).unwrap_or(0);
    let kind = |name: &str, count: usize, line: &str| if count == 0 && !line.is_empty() { json!({ "kind": name, "count": count, "line": line }) } else { json!({ "kind": name, "count": count }) };
    json!({
        "units": listed,
        "set_aside": set_aside,
        "kinds": [kind("PlayBook", playbooks, ""), kind("LawBook", 0, LAWBOOK_LINE), kind("WorkBook", units.len(), WORKBOOK_LINE), kind("Domain ontology", 0, DOMAIN_ONTOLOGY_LINE)],
    })
}

/// The PlayBook answer as the page reads it: what the PlayBooks there are (listed with the Gate let go of, since
/// it walks folders and reads front cards) and, as before, the patterns of the one the settings name, made with the
/// Gate held. `kept_note` is in words where two folders give one PlayBook name, else null.
pub fn playbooks(shared: &Shared) -> Value {
    let (project, settings) = taken(shared);
    held_here(&project);
    let (kept, note) = crate::api::kept_playbooks(&project, &settings);
    // The roles, each with the hash of its words and no words: each role card is read here, with the Gate let go.
    let roles = crate::api::role_list(&project, &settings);
    // First Contact's stages, read by the function that runs First Contact, with the Gate let go of.
    let first_contact = crate::api::first_contact_stages(&project, &settings);
    let mut answer = crate::api::playbooks(&crate::gate::lock(shared));
    answer["roles"] = roles;
    answer["first_contact"] = first_contact;
    answer["kept"] = json!(kept);
    answer["kept_note"] = note;
    answer
}

/// One card of one PlayBook by its place (see `api::playbook_card`), made with the Gate let go of.
pub fn playbook_card(shared: &Shared, playbook: &str, place: &str) -> Result<Value, String> {
    let (project, settings) = taken(shared);
    held_here(&project);
    crate::api::playbook_card(&project, &settings, playbook, place)
}

/// One role's words (see `api::role_words`), made with the Gate let go of.
pub fn role_words(shared: &Shared, role: &str) -> Result<Value, String> {
    let (project, settings) = taken(shared);
    held_here(&project);
    crate::api::role_words(&project, &settings, role)
}

/// One entry of one unit, in its own words. The unit and the entry are found among those the settings name, and the
/// file read is the one found: no path is made from what was asked for.
pub fn guidance_entry(shared: &Shared, unit: &str, entry: &str) -> Result<Value, String> {
    let name = |s: &str| !s.is_empty() && !s.contains("..") && !s.contains(['/', '\\', ':']);
    if !name(unit) || !name(entry) {
        return Err("a unit and an entry are asked for by their names, and a name is not a path".to_string());
    }
    let (project, settings) = taken(shared);
    let (units, _) = crate::guidance::units(&project, &settings)?;
    let u = units.iter().find(|u| u.name == unit).ok_or_else(|| format!("there is no guidance unit called {:?}", shown(unit)))?;
    let e = u.entries.iter().find(|e| e.id == entry).ok_or_else(|| format!("the {} unit has no entry called {:?}", u.name, shown(entry)))?;
    let text = std::fs::read_to_string(&e.file).map_err(|e| format!("the entry could not be read: {e}"))?;
    Ok(json!({ "unit": u.name, "version": u.version, "entry": e.id, "kind": e.kind, "title": e.title, "text": text }))
}

/// A value from an address, cut to its first 60 characters (and said to be cut) where it is put in words.
pub(crate) fn shown(value: &str) -> String {
    match value.char_indices().nth(60) {
        Some((at, _)) => format!("{} (cut)", &value[..at]),
        None => value.to_string(),
    }
}

/// For tests: a hold on the making of the guidance answer and of the PlayBook listing and card, at the point after the Gate has been let go of. The test
/// sets it for a project with `hold_guidance_for`, waits for `reached`, does what it must while the answer is held,
/// and then `release`s it. No address reaches it, and where none is set the answer is made without a pause.
#[derive(Default)]
pub struct GuidanceHold {
    state: std::sync::Mutex<(bool, bool)>,
    changed: std::sync::Condvar,
}

impl GuidanceHold {
    pub fn new() -> std::sync::Arc<GuidanceHold> {
        std::sync::Arc::new(GuidanceHold::default())
    }
    /// Wait until the answer being made has reached the hold. False if it has not within `secs` seconds.
    pub fn reached(&self, secs: u64) -> bool {
        let g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let (g, _) = self.changed.wait_timeout_while(g, std::time::Duration::from_secs(secs), |s| !s.0).unwrap_or_else(|e| e.into_inner());
        g.0
    }
    /// Let the answer go on.
    pub fn release(&self) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).1 = true;
        self.changed.notify_all();
    }
}

static HOLDS: std::sync::Mutex<Vec<(std::path::PathBuf, std::sync::Arc<GuidanceHold>)>> = std::sync::Mutex::new(Vec::new());

/// For tests: hold the guidance answer made for this project (None takes the hold away).
pub fn hold_guidance_for(project: &Path, hold: Option<std::sync::Arc<GuidanceHold>>) {
    let mut all = HOLDS.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|(p, _)| p != project);
    if let Some(h) = hold {
        all.push((project.to_path_buf(), h));
    }
}

fn held_here(project: &Path) {
    let hold = HOLDS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(p, _)| p == project).map(|(_, h)| h.clone());
    let Some(h) = hold else { return };
    let mut g = h.state.lock().unwrap_or_else(|e| e.into_inner());
    g.0 = true;
    h.changed.notify_all();
    // A hold that is never released does not hold a Gate for ever.
    let _ = h.changed.wait_timeout_while(g, std::time::Duration::from_secs(60), |s| !s.1);
}
