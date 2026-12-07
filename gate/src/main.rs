//! COPE's Gate.
//!
//!     cope-gate orc [project folder]   be the Orc's tool server for this session, and serve Runners
//!     cope-gate serve <project folder> serve with no session of its own, until it is stopped
//!     cope-gate verify <gate folder>   walk the chain of the log
//!     cope-gate patterns <PlayBook>    read each of a PlayBook's agent patterns as a net, and say if work can get stuck in it
//!     cope-gate install [--look] [--replace] [--folder <COPE folder>]
//!                                      install COPE on this machine from the folder it was unpacked to; with
//!                                      --look, only look at what is here and what is missing, and write nothing
//!                                      and say whether COPE is installed from this folder, from another, or
//!                                      not at all; with --replace, install over a COPE from another folder or a
//!                                      'cope' of the person's own, keeping a copy of each file that is replaced
//!     cope-gate version                the version and the build stamp
//!
//! The agent host starts `cope-gate orc` when the user runs /cope. That Gate lives as long as the session: when
//! its standard input closes, the CLI has closed.

use cope_gate::gate::{lock, Gate, Shared};
use cope_gate::ledger::{self, Ledger};
use cope_gate::names::{kinds, senders};
use cope_gate::{dispatch, http, orc, paths, seat};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

/// Why a Gate did not start: what to say, and the code to end with.
struct Stopped(String, i32);

/// A Gate that is up: locked to its project, its log open, listening.
struct Up {
    shared: Shared,
    port: u16,
    /// The project's lock, held for as long as this value lives.
    _held: cope_gate::lock::Lock,
}

/// Start a Gate for a project that is set up. This is the one way a Gate comes up, whichever command asked.
///
/// `strict` is for a Gate that others must find at the port the settings name: it will not take another.
/// `secret` is for a Gate whose Orc reaches it over the listener, and so needs the Orc's secret made first.
fn start(project: &Path, strict: bool, secret: bool, set_up_now: Option<Value>, corrected: Vec<Value>) -> Result<Up, Stopped> {
    let dir = project.join(".cope").join("gate");
    // One Gate for a project, whichever way it is started. Two would each add to the one log, and break its chain
    // for good.
    let held = match cope_gate::lock::acquire(&dir) {
        Ok(l) => l,
        Err(cope_gate::lock::Refused::Held(Some(a))) => return Err(Stopped(format!("a Gate already runs for this project, at 127.0.0.1:{} (pid {}, version {}, stamp {}). Close the other session, or stop that Gate, and start again", a["port"], a["pid"], a["version"], a["stamp"]), 3)),
        Err(cope_gate::lock::Refused::Held(None)) => return Err(Stopped("a Gate already runs for this project, and its address is not recorded yet".into(), 3)),
        Err(cope_gate::lock::Refused::Io(e)) => return Err(Stopped(format!("the lock could not be taken: {e}"), 2)),
    };
    let ledger = Ledger::open(&dir).map_err(|e| Stopped(format!("the log could not be opened: {e}"), 2))?;
    let dropped = ledger.dropped;
    if secret {
        // The Orc's secret is in the Gate's folder before anything is served.
        seat::orc_secret(&dir).map_err(|e| Stopped(format!("the Orc's secret could not be made: {e}"), 2))?;
    }
    // The Rules are a stand-in for now: one file of settings.
    let settings: Value = fs::read_to_string(project.join(".cope").join("settings.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let wanted = settings["port"].as_u64().unwrap_or(0) as u16;
    let mut gate = Gate::new(ledger, project.to_path_buf(), settings);
    cope_gate::wire(&mut gate);
    let shared: Shared = Arc::new((Mutex::new(gate), Condvar::new()));
    // Returning with an error drops the lock: nothing is left held.
    let port = http::listen_with(&shared, wanted, strict).map_err(|e| Stopped(if strict { format!("port {wanted} could not be listened on, and the Gate will not use another: {e}") } else { format!("could not listen: {e}") }, 2))?;
    cope_gate::overrun::watch(&shared);
    // Where this Gate is, for whatever is refused the lock while it runs.
    held.record(port).map_err(|e| Stopped(format!("the record of the address could not be written: {e}"), 2))?;
    {
        let mut g = lock(&shared);
        g.port = port;
        cope_gate::api::remember(project, &g.settings["goal"]);
        let (version, _) = cope_gate::identity();
        let _ = g.ledger.add(senders::GATE, kinds::START, json!({ "project": project.to_string_lossy(), "port": port, "version": version }));
        // What earlier sittings did is read back from the log, so it can still be landed and looked at.
        dispatch::restore(&mut g);
        // Patterns this build already found sound are not read again.
        cope_gate::engine::recall(&mut g, &version, &cope_gate::identity().1);
        // What the user corrected before the folder was set up, each as one entry in their words. The Gate held them
        // until now, since it writes nothing in a folder that is not set up.
        for correction in corrected {
            let _ = g.ledger.add(senders::GATE, kinds::FOLDER_CORRECTED, correction);
        }
        if let Some(made) = set_up_now {
            let _ = g.ledger.add(senders::GATE, kinds::PROJECT_SET_UP, made);
        }
        if dropped {
            g.event(senders::GATE, "a broken last entry was dropped from the log at this start", json!({}));
        }
    }
    Ok(Up { shared, port, _held: held })
}

/// The project's folder in its plain form, which git and other programs take.
fn folder(given: PathBuf) -> PathBuf {
    paths::plain(&fs::canonicalize(&given).unwrap_or(given))
}

fn is_set_up(project: &Path) -> bool {
    project.join(".cope").join("settings.json").is_file()
}

fn orc_seat(project: PathBuf) -> i32 {
    let project = folder(project);
    // In a folder that is not set up for COPE the Gate does nothing and writes nothing. The agent host starts it
    // in every session the plugin is on in, and most of those are not COPE projects.
    let (mut set_up_now, mut corrected) = (None, Vec::new());
    if !is_set_up(&project) {
        // It stays so until the user has it set up, and then carries straight on as that project's Gate.
        match orc::serve_unset(&project) {
            Some((made, corrections)) => (set_up_now, corrected) = (Some(made), corrections),
            None => return 0,
        }
    }
    let up = match start(&project, false, false, set_up_now, corrected) {
        Ok(up) => up,
        Err(Stopped(why, code)) => {
            eprintln!("cope-gate: {why}");
            return code;
        }
    };
    eprintln!("cope-gate: seated for {} and serving Runners on 127.0.0.1:{}", project.display(), up.port);
    orc::serve(&up.shared);
    // The CLI has closed. Runners still working are ended, and their work is kept where it is.
    let mut g = lock(&up.shared);
    let open: Vec<String> = g.sessions.values().filter(|s| !s.closed).map(|s| s.id.clone()).collect();
    for id in &open {
        dispatch::stop(&mut g, id, "the CLI closed");
    }
    let _ = g.ledger.add(senders::GATE, kinds::CLOSE, json!({ "runners_ended": open }));
    0
}

/// `cope-gate serve <project>`: the Gate with no standard-input loop. It stays up until it is killed or stopped.
fn serve(project: PathBuf) -> i32 {
    let project = folder(project);
    if !is_set_up(&project) {
        eprintln!("cope-gate: {} is not set up for COPE", project.display());
        return 2;
    }
    let up = match start(&project, true, true, None, Vec::new()) {
        Ok(up) => up,
        Err(Stopped(why, code)) => {
            eprintln!("cope-gate: {why}");
            return code;
        }
    };
    // Said without a panic if nothing is listening: a Gate started with no one to read it still serves.
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "cope-gate: serving {} on 127.0.0.1:{}", project.display(), up.port);
    loop {
        std::thread::park();
    }
}

/// `cope-gate first-contact <project>`: run First Contact on a folder that already holds code, with nobody asked
/// and no Orc seated, and print what it came to. A folder that is not set up is set up first, with no goal.
fn first_contact(project: PathBuf) -> i32 {
    let project = folder(project);
    let mut set_up_now = None;
    if !is_set_up(&project) {
        match cope_gate::setup::set_up(&project, "") {
            Ok(made) => set_up_now = Some(made),
            Err(why) => {
                eprintln!("cope-gate: {why}");
                return 2;
            }
        }
    }
    let up = match start(&project, false, false, set_up_now, Vec::new()) {
        Ok(up) => up,
        Err(Stopped(why, code)) => {
            eprintln!("cope-gate: {why}");
            return code;
        }
    };
    eprintln!("cope-gate: First Contact on {}, serving Runners on 127.0.0.1:{}", project.display(), up.port);
    let came_to = cope_gate::firstcontact::run(&up.shared, "First Contact was started from the command line, with nobody asked.");
    println!("{}", serde_json::to_string_pretty(&came_to).unwrap_or_default());
    let mut g = lock(&up.shared);
    let open: Vec<String> = g.sessions.values().filter(|s| !s.closed).map(|s| s.id.clone()).collect();
    for id in &open {
        dispatch::stop(&mut g, id, "First Contact ended");
    }
    let _ = g.ledger.add(senders::GATE, kinds::CLOSE, json!({ "runners_ended": open }));
    i32::from(came_to["ended"] != "done")
}

/// `cope-gate retro <project> [what to look over]`: put the project's record through the Retro pattern with no Orc
/// seated, and print how the step ended and the proposals there now are.
fn retro(project: PathBuf, over: Option<&str>) -> i32 {
    let project = folder(project);
    if !is_set_up(&project) {
        eprintln!("cope-gate: {} is not set up for COPE", project.display());
        return 2;
    }
    let up = match start(&project, false, false, None, Vec::new()) {
        Ok(up) => up,
        Err(Stopped(why, code)) => {
            eprintln!("cope-gate: {why}");
            return code;
        }
    };
    let question = over.unwrap_or("Look over the whole of this project's record.");
    let ended = cope_gate::engine::start(&up.shared, "retro", None, Some(question), &json!({}), &[]).and_then(|v| cope_gate::engine::wait(&up.shared, v["step"].as_str().unwrap_or("")));
    let code = match &ended {
        Ok(v) => {
            println!("{}", serde_json::to_string_pretty(&json!({ "step": v, "proposals": cope_gate::retro::list(&up.shared) })).unwrap_or_default());
            0
        }
        Err(why) => {
            eprintln!("cope-gate: {why}");
            1
        }
    };
    let mut g = lock(&up.shared);
    let _ = g.ledger.add(senders::GATE, kinds::CLOSE, json!({ "runners_ended": [] }));
    code
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = match args.get(1).map(String::as_str) {
        Some("orc") => orc_seat(args.get(2).map(PathBuf::from).unwrap_or_else(|| std::env::current_dir().unwrap_or_default())),
        Some("serve") if args.len() == 3 => serve(PathBuf::from(&args[2])),
        Some("first-contact") if args.len() == 3 => first_contact(PathBuf::from(&args[2])),
        Some("retro") if args.len() == 3 || args.len() == 4 => retro(PathBuf::from(&args[2]), args.get(3).map(String::as_str)),
        Some("install") => match cope_gate::install::asked(&args[2..]) {
            Ok(asked) => cope_gate::install::run(&asked),
            Err(why) => {
                eprintln!("cope-gate: {why}");
                eprintln!("usage: {}", cope_gate::install::USAGE);
                cope_gate::install::WRONG_USAGE
            }
        },
        Some("version") => {
            println!("{}", cope_gate::version_line());
            0
        }
        // Whether a folder of cards holds together as a map: its parts, their connections and the stories that walk them.
        Some("ontology") if args.len() == 3 => {
            let found = cope_gate::ontology::check(Path::new(&args[2]));
            println!("{}", cope_gate::ontology::said(&found));
            i32::from(!found.problems.is_empty())
        }
        // The facts tools can read from a folder of work, given the folder of WorkBooks to read it by: the kinds its
        // files are of, and what uses what. It reads and writes nothing, so it can be run on any repository.
        Some("facts") if args.len() == 4 => {
            let (root, settings) = (PathBuf::from(&args[2]), serde_json::json!({ "cards": "map", "guidance": [args[3]], "shipped_guidance": false }));
            match cope_gate::guidance::units(&root, &settings) {
                Err(why) => {
                    println!("{why}");
                    1
                }
                Ok((units, _)) => {
                    let files = cope_gate::taxonomy::files(&root, &settings);
                    let on = cope_gate::taxonomy::stands_on(&units, &settings, &files);
                    let kinds = cope_gate::taxonomy::kinds(&root, &settings, &on);
                    let mut by_kind = std::collections::BTreeMap::new();
                    for f in &files {
                        *by_kind.entry(cope_gate::taxonomy::kind_of(&kinds, f).map(|k| k.kind.clone()).unwrap_or_else(|| "of no kind".into())).or_insert(0usize) += 1;
                    }
                    let uses = cope_gate::uses::of(&cope_gate::taxonomy::work_root(&root), &files, &on);
                    let mut outside: Vec<(&String, &usize)> = uses.outside.iter().collect();
                    outside.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                    println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                        "files": files.len(),
                        "stands_on": on.iter().map(|(u, why)| format!("{}: {why}", u.name)).collect::<Vec<_>>(),
                        "files_of_each_kind": by_kind,
                        "files_read_for_what_they_use": uses.read,
                        "files_not_read": uses.not_read.len(),
                        "uses": uses.edges.len(),
                        "named_and_not_in_the_project": outside.iter().take(15).map(|(n, c)| format!("{n} ({c})")).collect::<Vec<_>>(),
                    })).unwrap_or_default());
                    0
                }
            }
        }
        // A COPE project's map held up against its code: what agrees, and what is on one and not the other.
        Some("compare") if args.len() == 3 => {
            let project = PathBuf::from(&args[2]);
            match fs::read_to_string(project.join(".cope").join("settings.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
                None => {
                    println!("{} is not set up for COPE: it has no .cope/settings.json", project.display());
                    1
                }
                Some(settings) => match cope_gate::conformance::of(&project, &settings) {
                    Ok(found) => {
                        println!("{}", serde_json::to_string_pretty(&found).unwrap_or_default());
                        0
                    }
                    Err(why) => {
                        println!("{why}");
                        1
                    }
                },
            }
        }
        Some("patterns") if args.len() == 3 => {
            let book = Path::new(&args[2]);
            let names = cope_gate::engine::names(book);
            let mut wrong = 0;
            for name in &names {
                match cope_gate::engine::said_of(book, name) {
                    Ok(said) => println!("{name}: {said}"),
                    Err(why) => {
                        wrong += 1;
                        println!("{name}: {why}");
                    }
                }
            }
            if names.is_empty() {
                println!("there are no agent patterns in {}", book.join("patterns").display());
            }
            i32::from(wrong > 0)
        }
        Some("verify") if args.len() == 3 => match ledger::audit(Path::new(&args[2])) {
            Ok((n, parts)) => {
                println!("{n} entries in {parts} part(s), the chain holds and every seal matches its part");
                0
            }
            Err(wrong) => {
                println!("{wrong}");
                1
            }
        },
        _ => {
            eprintln!("usage: cope-gate orc [project folder] | cope-gate serve <project folder> | cope-gate first-contact <project folder> | cope-gate retro <project folder> [what to look over] | cope-gate verify <gate folder> | cope-gate patterns <PlayBook folder> | {} | cope-gate version", cope_gate::install::USAGE);
            2
        }
    };
    std::process::exit(code);
}
