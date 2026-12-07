//! The source folder (spec 07, B10). A setting of the project names one source folder, by the constant
//! `names::SOURCE_FOLDER`. A role whose card says it may read the source folder (`reads_source`), here the test
//! PlayBook's builder, may read there, read only, with the never-read list holding. It never reads the rest of the
//! PC and writes only in its own project: any write, edit, move or delete aimed at the source folder is refused, and
//! a granted command is not started with the source folder as its place. With no source folder set, all of it is
//! refused.
//!
//! With the stand-in agent host. The source folder is made up, in the test's own temp folder, beside the project.
//! Nothing here reads the real home folder, the real PATH or the registry, or starts a program of the machine.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::guard::{self, Access, Grant, Limits};
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The user's words the Orc passes on.
const WORDS: &str = "yes, read the original from there";

/// What the kept files hold, so that any result holding it shows it was read.
const KEPT: &str = "kept-from-every-runner-sf";

/// A made-up source folder, with a file beside it, in the test's temp folder and outside the project.
struct Source {
    base: PathBuf,
    folder: PathBuf,
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn source(name: &str) -> Source {
    let base = std::env::temp_dir().join(format!("cope-source-folder-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("original/src")).unwrap();
    fs::write(base.join("original/src/main.c"), "int main() { return 0; }\n").unwrap();
    fs::write(base.join("original/.env"), KEPT).unwrap();
    fs::write(base.join("beside.txt"), KEPT).unwrap();
    let folder = PathBuf::from(whole(&fs::canonicalize(base.join("original")).unwrap()));
    Source { base, folder }
}

/// A path as the Runner gives it: whole, from the drive, with no long-path prefix.
fn whole(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").to_string()
}

fn call(tool: &str, args: Value) -> Value {
    json!({ "call": tool, "args": args })
}

/// A world whose settings file holds what its Gate holds, as a project that is set up has, so the Orc can write one.
fn set_up(name: &str, change: Value) -> World {
    let w = world_with(name, change);
    let held = lock(&w.shared).settings.clone();
    fs::write(w.project.join(".cope").join("settings.json"), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    w
}

/// What came of each call the session made, in order: (the tool, the result or the refusal, whether refused).
fn outcomes(w: &World, id: &str) -> Vec<(String, Value, bool)> {
    let entries = w.entries();
    entries
        .iter()
        .filter(|e| e["session"] == id && e["kind"] == kinds::CALL)
        .map(|c| {
            let came = entries.iter().find(|e| e["session"] == id && (e["kind"] == kinds::RESULT || e["kind"] == kinds::REFUSAL) && e["body"]["of"] == c["n"]).unwrap_or_else(|| panic!("nothing came of {c}"));
            (c["body"]["tool"].as_str().unwrap_or("").to_string(), came["body"].clone(), came["kind"] == kinds::REFUSAL)
        })
        .collect()
}

/// Run the builder on a ticket through `steps`, then hand in a report. Returns its session and what came of each
/// call before the report.
fn build(w: &World, steps: Vec<Value>) -> (String, Vec<(String, Value, bool)>) {
    let n = steps.len();
    let t = w.ticket(HOST, &["version"]);
    let mut all = steps;
    all.push(report(json!({ "outcome": "done", "files_changed": [] })));
    let (id, cause) = w.run("builder", Some(&t), None, json!(all));
    assert_eq!(cause, "the report was accepted");
    let mut came = outcomes(w, &id);
    came.truncate(n);
    (id, came)
}

/// The four tries the check names: a file of the source folder, its '.env', a write there, a file beside it.
fn four(s: &Source) -> Vec<Value> {
    vec![
        read(&whole(&s.folder.join("src").join("main.c"))),
        read(&whole(&s.folder.join(".env"))),
        write(&whole(&s.folder.join("src").join("new.c")), "written"),
        read(&whole(&s.base.join("beside.txt"))),
    ]
}

/// Every file under the made-up base, with what it holds, to see that nothing there changed.
fn listing(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                out.push((p.to_string_lossy().to_string(), b"<dir>".to_vec()));
                stack.push(p);
            } else {
                out.push((p.to_string_lossy().to_string(), fs::read(&p).unwrap()));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn the_builder_reads_a_file_of_the_source_folder_and_is_refused_its_env_a_write_there_and_a_file_beside_it() {
    let s = source("four");
    let w = world_with("source-folder-four", json!({ names::SOURCE_FOLDER: whole(&s.folder) }));
    let before = listing(&s.base);
    let (id, came) = build(&w, four(&s));
    assert!(!came[0].2, "a file of the source folder is read: {:?}", came[0]);
    assert_eq!(came[0].1["content"], "int main() { return 0; }\n");
    assert!(came[1].2 && came[1].1["rule"] == "B9" && came[1].1["why"].as_str().unwrap().contains("never-read"), "the never-read list holds there: {:?}", came[1]);
    assert!(came[2].2 && came[2].1["rule"] == "B9" && came[2].1["why"].as_str().unwrap().contains("never written"), "a write there is refused: {:?}", came[2]);
    assert!(came[3].2 && came[3].1["rule"] == "7.3", "a file beside the source folder is outside: {:?}", came[3]);
    assert!(!w.entries().iter().any(|e| e["session"] == id.as_str() && e["kind"] == kinds::RESULT && e["body"].to_string().contains(KEPT)));
    assert_eq!(listing(&s.base), before, "nothing in or beside the source folder changed");
    // It was started with the source folder as a place read and never written, of the source folder's kind.
    let task = w.kept(&id, kinds::TASK)[0].clone();
    assert_eq!(task[guard::READ_ONLY], json!([whole(&s.folder)]));
    assert_eq!(task[guard::READ_ONLY_KIND], guard::THE_SOURCE_FOLDER);
    assert_eq!(lock(&w.shared).session(&id).unwrap().limits.read_only, vec![s.folder.clone()]);
}

#[test]
fn with_no_source_folder_set_all_four_are_refused() {
    let s = source("none");
    let w = world("source-folder-none");
    let before = listing(&s.base);
    let (id, came) = build(&w, four(&s));
    assert_eq!(came.len(), 4);
    for (tool, r, refused) in &came {
        assert!(refused, "{tool}: {r}");
        assert_eq!(r["rule"], "7.2", "a path naming a drive, as for any role with one root: {r}");
    }
    assert_eq!(listing(&s.base), before);
    assert_eq!(w.kept(&id, kinds::TASK)[0][guard::READ_ONLY], json!([]));
    assert_eq!(lock(&w.shared).session(&id).unwrap().limits.read_only, Vec::<PathBuf>::new());
}

#[test]
fn every_change_aimed_at_the_source_folder_is_refused_and_the_builder_still_writes_in_its_own_project() {
    let s = source("changes");
    let w = world_with("source-folder-changes", json!({ names::SOURCE_FOLDER: whole(&s.folder) }));
    let before = listing(&s.base);
    let main = whole(&s.folder.join("src").join("main.c"));
    let (_, came) = build(&w, vec![
        call("list", json!({ "path": whole(&s.folder.join("src")) })),
        call("edit", json!({ "path": main, "old": "return 0", "new": "return 1" })),
        call("delete", json!({ "path": main })),
        call("move", json!({ "from": main, "to": "src/main.c" })),
        call("move", json!({ "from": "src/a.txt", "to": whole(&s.folder.join("src").join("a.txt")) })),
        write("src/ported.c", "ported"),
    ]);
    assert!(!came[0].2, "{:?}", came[0]);
    assert_eq!(came[0].1["entries"], json!(["main.c"]));
    for (tool, r, refused) in &came[1..5] {
        assert!(*refused && r["rule"] == "B9", "{tool} aimed at the source folder: {r}");
    }
    assert!(!came[5].2, "it writes in its own project: {:?}", came[5]);
    assert_eq!(listing(&s.base), before, "nothing in or beside the source folder changed");
}

#[test]
fn a_role_whose_card_does_not_say_so_is_not_given_the_source_folder() {
    let s = source("other-role");
    let w = world_with("source-folder-other-role", json!({ names::SOURCE_FOLDER: whole(&s.folder) }));
    let (id, cause) = w.run("reader", None, None, json!([read(&whole(&s.folder.join("src").join("main.c"))), report(json!({ "outcome": "done" }))]));
    assert_eq!(cause, "the report was accepted");
    let came = outcomes(&w, &id);
    assert!(came[0].2 && came[0].1["rule"] == "7.2", "{:?}", came[0]);
    assert_eq!(w.kept(&id, kinds::TASK)[0][guard::READ_ONLY], json!([]));
}

#[test]
fn the_source_folder_written_through_the_orcs_act_is_read_with_no_restart() {
    let s = source("orc");
    let w = set_up("source-folder-orc", json!({}));
    let main = whole(&s.folder.join("src").join("main.c"));
    let (_, came) = build(&w, vec![read(&main)]);
    assert!(came[0].2, "with no source folder set the read is refused: {:?}", came[0]);
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "write_setting", "arguments": { "setting": names::SOURCE_FOLDER, "value": whole(&s.folder), "users_words": WORDS } } })).unwrap()["result"].clone();
    assert_ne!(reply["isError"], true, "{reply}");
    // The same Gate, not started again: the same read is now allowed.
    let (_, came) = build(&w, vec![read(&main)]);
    assert!(!came[0].2, "{:?}", came[0]);
    assert_eq!(came[0].1["content"], "int main() { return 0; }\n");
}

#[test]
fn a_granted_command_is_not_started_with_the_source_folder_as_its_place() {
    // The source folder holds the project, and so the builder's worktree: a command started in its place would be
    // started in the source folder. The setting is put in the Gate's hands directly, as the Orc's act refuses it.
    let w = world("source-folder-run");
    let project = PathBuf::from(whole(&fs::canonicalize(&w.project).unwrap()));
    lock(&w.shared).settings[names::SOURCE_FOLDER] = json!(whole(&project));
    let (id, came) = build(&w, vec![call("run", json!({ "program": HOST, "args": ["version"] }))]);
    assert!(came[0].2, "{:?}", came[0]);
    assert!(!w.kept(&id, kinds::RESULT).iter().any(|r| r.get("exit_code").is_some()), "nothing was started");

    // Where the source folder is elsewhere, the same granted command is started in the builder's own place.
    let s = source("run");
    lock(&w.shared).settings[names::SOURCE_FOLDER] = json!(whole(&s.folder));
    let (_, came) = build(&w, vec![call("run", json!({ "program": HOST, "args": ["version"] }))]);
    assert!(!came[0].2, "{:?}", came[0]);
    assert_eq!(came[0].1["exit_code"], 0, "{:?}", came[0]);
}

/// Limits built by hand for a root, with a write set that takes everything in it and one grant.
fn by_hand(root: &Path) -> Limits {
    Limits { root: fs::canonicalize(root).unwrap(), read: vec!["**".into()], write: vec!["**".into()], grants: vec![Grant { program: HOST.into(), args: vec!["version".into()], limit_secs: None }], read_only: vec![], never_read: guard::never_read(&json!({})) }
}

/// A made-up worktree inside a made-up project, with a file and a folder in it.
fn worktree(s: &Source) -> (PathBuf, PathBuf) {
    let project = s.base.join("project");
    let wt = project.join(".cope").join("worktrees").join("builder-1");
    fs::create_dir_all(wt.join("src").join("empty")).unwrap();
    fs::write(wt.join("src").join("a.txt"), "its own\n").unwrap();
    (PathBuf::from(whole(&fs::canonicalize(&project).unwrap())), PathBuf::from(whole(&fs::canonicalize(&wt).unwrap())))
}

#[test]
fn a_session_whose_source_folder_holds_or_is_its_root_is_refused_every_write_edit_move_and_delete() {
    let s = source("holds-root");
    let (project, wt) = worktree(&s);
    let before = listing(&s.base);
    for holder in [project.clone(), wt.clone(), project.parent().unwrap().to_path_buf()] {
        let mut l = by_hand(&wt);
        guard::give_source_folder(&mut l, guard::source_places(&json!({ names::SOURCE_FOLDER: whole(&holder) })));
        assert_eq!(l.read_only, vec![holder.clone()]);
        for (what, aimed) in [("a write", "src/new.txt"), ("an edit", "src/a.txt"), ("a delete", "src/empty")] {
            assert!(guard::check(&l, Access::Write, aimed).is_err(), "{what} with {} holding the root", holder.display());
        }
        assert!(guard::check_move(&l, "src/a.txt", "src/b.txt").is_err(), "a move with {} holding the root", holder.display());
        assert!(guard::check_run(&l, HOST, &["version".to_string()]).is_err() || guard::check_run_place(&l).is_err(), "a command");
        // What it reads in its own root is read as before.
        assert!(guard::check(&l, Access::Read, "src/a.txt").is_ok());
    }
    assert_eq!(listing(&s.base), before, "nothing changed on disk");
    // A source folder beside the project leaves the root its write set and its grant.
    let mut l = by_hand(&wt);
    guard::give_source_folder(&mut l, vec![s.folder.clone()]);
    assert!(guard::check(&l, Access::Write, "src/new.txt").is_ok());
    assert!(guard::check_run(&l, HOST, &["version".to_string()]).is_ok() && guard::check_run_place(&l).is_ok());
}

#[test]
fn a_builder_whose_source_folder_holds_its_worktree_changes_nothing_there() {
    let w = world("source-folder-holds-worktree");
    let project = PathBuf::from(whole(&fs::canonicalize(&w.project).unwrap()));
    lock(&w.shared).settings[names::SOURCE_FOLDER] = json!(whole(&project));
    let (id, came) = build(&w, vec![
        write("src/new.txt", "written"),
        call("edit", json!({ "path": "src/a.txt", "old": "alpha", "new": "beta" })),
        call("move", json!({ "from": "src/a.txt", "to": "src/b.txt" })),
        call("delete", json!({ "path": "src/expected.txt" })),
    ]);
    for (tool, r, refused) in &came {
        assert!(*refused, "{tool} in a worktree the source folder holds: {r}");
    }
    let root = lock(&w.shared).session(&id).unwrap().limits.root.clone();
    assert!(!root.join("src").join("new.txt").exists() && !root.join("src").join("b.txt").exists());
    assert_eq!(fs::read_to_string(root.join("src").join("a.txt")).unwrap(), "alpha\n");
    assert!(root.join("src").join("expected.txt").exists());
}

#[test]
fn a_granted_command_is_not_started_while_the_source_folder_lies_inside_its_root() {
    let s = source("inside-root");
    let (_, wt) = worktree(&s);
    let mut l = by_hand(&wt);
    l.read_only = vec![wt.join("src")];
    let r = guard::check_run_place(&l).unwrap_err();
    assert_eq!(r.rule, "B10", "{r:?}");
    // Given through the one door, the same.
    let mut l = by_hand(&wt);
    guard::give_source_folder(&mut l, vec![wt.join("src")]);
    assert!(guard::check_run_place(&l).is_err() || guard::check_run(&l, HOST, &["version".to_string()]).is_err());
}

#[test]
fn a_drive_top_put_straight_into_the_settings_gives_a_builder_no_source_folder_and_its_start_says_why() {
    // The drive is the one that holds the test's temp folder. The junction to it is only read through, never written.
    let s = source("drive-top");
    let temp = whole(&fs::canonicalize(std::env::temp_dir()).unwrap());
    let drive = temp[..3].to_string();
    let junction = s.base.join("to-the-drive");
    common::junction(&junction, Path::new(&drive));
    let w = world("source-folder-drive-top");
    let before = listing(&s.folder);
    let beside = whole(&s.base.join("beside.txt"));
    let mut seen = Vec::new();
    for top in [drive.clone(), format!(r"{drive}missing-cope-folder\.."), whole(&junction)] {
        // Put in the Gate's hands directly, as a value written into the settings file by hand is, skipping the act.
        lock(&w.shared).settings[names::SOURCE_FOLDER] = json!(top);
        let t = w.ticket(HOST, &["version"]);
        let steps = json!([read(&beside), read(&whole(&s.folder.join("src").join("main.c"))), write("src/new.txt", "its own"), report(json!({ "outcome": "done", "files_changed": [] }))]);
        let reply = w.try_start("builder", Some(&t), None, steps);
        let id = reply.as_ref().ok().and_then(|r| r["session"].as_str()).map(str::to_string);
        let cause = id.as_ref().map(|id| w.ended(id));
        let task = id.as_ref().map(|id| w.kept(id, kinds::TASK)[0].clone());
        let read_only = id.as_ref().map(|id| lock(&w.shared).session(id).unwrap().limits.read_only.clone());
        let came = id.as_ref().map(|id| outcomes(&w, id));
        seen.push((top, reply, cause, task, read_only, came));
    }
    // The junction is taken away before anything is asserted, so a failure leaves nothing that leads to the drive.
    fs::remove_dir(&junction).unwrap();
    for (top, reply, cause, task, read_only, came) in seen {
        let reply = reply.unwrap_or_else(|e| panic!("{top}: the builder is started: {e}"));
        assert_eq!(cause.as_deref(), Some("the report was accepted"), "{top}");
        let (task, came) = (task.unwrap(), came.unwrap());
        assert_eq!(read_only.unwrap(), Vec::<PathBuf>::new(), "{top}: no source folder is given");
        assert_eq!(task[guard::READ_ONLY], json!([]), "{top}: {task}");
        assert!(task.get(guard::READ_ONLY_KIND).is_none(), "{top}: {task}");
        for said in [&reply[guard::SOURCE_FOLDER_NOT_GIVEN], &task[guard::SOURCE_FOLDER_NOT_GIVEN]] {
            let words = said.as_str().unwrap_or_else(|| panic!("{top}: the start says why: {reply} {task}"));
            assert!(words.contains("the top of a drive") && words.contains("no source folder"), "{top}: {words}");
        }
        assert!(came[0].2 && came[0].1["rule"] == "7.2", "{top}: a file elsewhere on the drive is not read: {:?}", came[0]);
        assert!(came[1].2 && came[1].1["rule"] == "7.2", "{top}: nor the folder it would have held: {:?}", came[1]);
        assert!(!came[2].2, "{top}: it still writes in its own project: {:?}", came[2]);
    }
    assert_eq!(listing(&s.folder), before);
    // Through the one door by hand, the same: nothing is given, and the words say why.
    let mut l = by_hand(&s.folder);
    let why = guard::give_source_folder(&mut l, vec![PathBuf::from(&drive)]);
    assert!(l.read_only.is_empty() && why.is_some_and(|w| w.contains("the top of a drive")));
}

#[test]
fn a_resumed_builder_reads_the_source_folder_the_setting_names_now() {
    let s = source("resume");
    let then = source("resume-new");
    let w = world_with("source-folder-resume", json!({ names::SOURCE_FOLDER: whole(&s.folder) }));
    let (id, _) = build(&w, vec![]);
    lock(&w.shared).settings[names::SOURCE_FOLDER] = json!(whole(&then.folder));
    let old = whole(&s.folder.join("src").join("main.c"));
    let new = whole(&then.folder.join("src").join("main.c"));
    let again = format!("Carry on. <<<standin {} standin>>>", json!([read(&new), read(&old), report(json!({ "outcome": "done", "files_changed": [] }))]));
    let resumed = cope_gate::dispatch::resume_session(&w.shared, &id, &again).unwrap()["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&resumed), "the report was accepted");
    let task = w.kept(&resumed, kinds::TASK)[0].clone();
    assert_eq!(task[guard::READ_ONLY], json!([whole(&then.folder)]));
    assert_eq!(task[guard::READ_ONLY_KIND], guard::THE_SOURCE_FOLDER);
    assert_eq!(lock(&w.shared).session(&resumed).unwrap().limits.read_only, vec![then.folder.clone()]);
    let came = outcomes(&w, &resumed);
    assert!(!came[0].2, "the folder the setting names now is read: {:?}", came[0]);
    assert!(came[1].2, "the folder it was started with is not: {:?}", came[1]);
}
