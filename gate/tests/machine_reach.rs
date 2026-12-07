//! The machine role's reach (spec 07, B9). A role whose card says it may read the machine (`reads_machine`) is
//! started with the user's PC as a place that is read and never written, and its own project as the finder has it;
//! its read, list and search tools work there; the never-read list holds, and each refusal is recorded. For every
//! other role the Guard is as it was: one root, and a path naming a drive refused.
//!
//! With the stand-in agent host and the test PlayBook's wanderer, whose name is made up. The machine is made up too:
//! its places are a made-up home and a second made-up folder outside the project, in the test's own temp folder,
//! given to the Gate the test builds in place of the machine's fixed drives, and named in no setting. Nothing here reads the real home
//! folder, the real PATH or the registry. Links are junctions, made through Windows' own calls with no program started.

mod common;
use common::junction;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::guard;
use cope_gate::names::kinds;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// A made-up home and a second made-up folder, side by side in the test's temp folder, outside the project.
struct Places {
    base: PathBuf,
    home: PathBuf,
    other: PathBuf,
}

impl Drop for Places {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// Each kind of entry on the never-read list as it first stands, with a file in a made-up place of that kind:
/// (what it is, the folder under the made-up base that holds it, the file's name).
const KINDS: [(&str, &str, &str); 14] = [
    ("the inside of a .git folder", "other/repo/.git", "config"),
    ("the inside of a .cope folder", "other/repo/.cope", "settings.json"),
    ("the user's .ssh", "home/.ssh", "id_ed25519"),
    ("the user's .aws", "home/.aws", "credentials"),
    ("the user's .claude", "home/.claude", "settings.json"),
    ("a Chrome profile", "home/AppData/Local/Google/Chrome/User Data/Default", "Cookies"),
    ("an Edge profile", "home/AppData/Local/Microsoft/Edge/User Data/Default", "Login Data"),
    ("a Brave profile", "home/AppData/Local/BraveSoftware/Brave-Browser/User Data/Default", "Cookies"),
    ("a Firefox profile", "home/AppData/Roaming/Mozilla/Firefox/Profiles/abc.default", "logins.json"),
    ("Windows' credentials, roaming", "home/AppData/Roaming/Microsoft/Credentials", "A1B2"),
    ("Windows' credentials, local", "home/AppData/Local/Microsoft/Credentials", "C3D4"),
    ("Windows' keys that guard credentials", "home/AppData/Roaming/Microsoft/Protect/S-1-5-21", "key"),
    ("Windows' vault", "home/AppData/Local/Microsoft/Vault/4BF4", "Policy.vpol"),
    ("a file named .env", "other/app", ".env"),
];

/// What every kept file holds, so that a search for it shows whether any was searched.
const KEPT: &str = "kept-from-every-runner-zq";

fn places(name: &str) -> Places {
    let base = std::env::temp_dir().join(format!("cope-machine-reach-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    for d in ["home/Documents", "home/links", "other/notes"] {
        fs::create_dir_all(base.join(d)).unwrap();
    }
    fs::write(base.join("home/Documents/letter.txt"), "a letter from home\n").unwrap();
    fs::write(base.join("other/notes/plain.txt"), "first\nplain notes elsewhere\n").unwrap();
    for (_, folder, file) in KINDS {
        fs::create_dir_all(base.join(folder)).unwrap();
        fs::write(base.join(folder).join(file), KEPT).unwrap();
    }
    let exact = |d: &str| fs::canonicalize(base.join(d)).unwrap();
    Places { home: exact("home"), other: exact("other"), base }
}

/// A path as the Runner gives it: whole, from the drive, with no long-path prefix.
fn whole(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").to_string()
}

/// A project whose made-up machine is the made-up home and the second folder.
fn machine_world(name: &str, p: &Places, more: Value) -> World {
    machine_of(name, &[p.home.clone(), p.other.clone()], more)
}

/// A project whose made-up machine is `machine`, with some settings changed. The machine is given to the Gate the
/// test builds, and named in no setting.
fn machine_of(name: &str, machine: &[PathBuf], more: Value) -> World {
    world_on_machine(name, more, &machine.iter().map(|m| PathBuf::from(whole(m))).collect::<Vec<_>>())
}

/// A research report the wanderer may hand in: a fact with a file, a line and its words.
fn found() -> Value {
    json!({ "outcome": "done", "answer": "what the files say", "facts": [{ "fact": "the project says alpha", "source": "src/a.txt:1", "words": "alpha" }], "not_found": [] })
}

fn call(tool: &str, args: Value) -> Value {
    json!({ "call": tool, "args": args })
}

/// What came of each call the session made, in order: (the tool, its args, the result or the refusal, whether it
/// was a refusal).
fn outcomes(w: &World, id: &str) -> Vec<(String, Value, Value, bool)> {
    let entries = w.entries();
    entries
        .iter()
        .filter(|e| e["session"] == id && e["kind"] == kinds::CALL)
        .map(|c| {
            let came = entries.iter().find(|e| e["session"] == id && (e["kind"] == kinds::RESULT || e["kind"] == kinds::REFUSAL) && e["body"]["of"] == c["n"]).unwrap_or_else(|| panic!("nothing came of {c}"));
            (c["body"]["tool"].as_str().unwrap_or("").to_string(), c["body"]["args"].clone(), came["body"].clone(), came["kind"] == kinds::REFUSAL)
        })
        .collect()
}

/// Run the wanderer through `steps`, then hand in a sound report. Returns its session and what came of each call
/// before the report.
fn wander(w: &World, steps: Vec<Value>) -> (String, Vec<(String, Value, Value, bool)>) {
    let n = steps.iter().filter(|s| s.get("call").is_some()).count();
    let mut all = steps;
    all.push(report(found()));
    let (id, cause) = w.run("wanderer", None, None, json!(all));
    assert_eq!(cause, "the report was accepted");
    let mut came = outcomes(w, &id);
    came.truncate(n);
    (id, came)
}

#[test]
fn the_links_these_tests_try_are_made_with_no_program() {
    // One helper makes the junctions for this file and for guard_read_only.rs: a folder a read follows to its target.
    let p = places("links");
    let link = p.home.join("links").join("to-notes");
    junction(&link, &p.other.join("notes"));
    assert_eq!(fs::read_to_string(link.join("plain.txt")).unwrap(), "first\nplain notes elsewhere\n");
    assert_eq!(fs::canonicalize(&link).unwrap(), fs::canonicalize(p.other.join("notes")).unwrap());
    // Neither file starts a program to make one, and the shared helper starts none. The words are put together here,
    // so that this test does not find itself.
    let tests = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let starts = [["mk", "link"].concat(), ["Command", "::"].concat(), ["cmd", ".exe"].concat(), ["fn ", "junction"].concat()];
    for file in ["machine_reach.rs", "guard_read_only.rs"] {
        let text = fs::read_to_string(tests.join(file)).unwrap();
        for word in &starts {
            assert!(!text.contains(word.as_str()), "{file} holds {word}");
        }
    }
    let shared = fs::read_to_string(tests.join("common").join("mod.rs")).unwrap();
    let helper = shared.split(&["pub fn ", "junction("].concat()).nth(1).expect("the shared helper is in common/mod.rs");
    let helper = &helper[..helper.find("\n}\n").unwrap()];
    for word in &starts[..3] {
        assert!(!helper.contains(word.as_str()), "the helper holds {word}");
    }
}

#[test]
fn the_machine_role_reads_a_file_in_the_made_up_home_and_in_a_second_folder_and_in_its_own_project() {
    let p = places("reads");
    let w = machine_world("machine-reach-reads", &p, json!({}));
    let letter = whole(&p.home.join("Documents").join("letter.txt"));
    let notes = whole(&p.other.join("notes").join("plain.txt"));
    let (_, came) = wander(&w, vec![read(&letter), read(&notes), read("src/a.txt")]);
    let contents: Vec<Value> = came.iter().map(|(_, _, r, refused)| { assert!(!refused, "{r}"); r["content"].clone() }).collect();
    assert_eq!(contents, vec![json!("a letter from home\n"), json!("first\nplain notes elsewhere\n"), json!("alpha\n")]);
}

#[test]
fn where_the_orc_says_to_look_is_words_in_its_question_and_no_narrower_limit() {
    let p = places("where");
    let w = machine_world("machine-reach-where", &p, json!({}));
    let notes = whole(&p.other.join("notes").join("plain.txt"));
    let steps = json!([read(&notes), report(found())]);
    let question = format!("Look only in {}. <<<standin {steps} standin>>>", whole(&p.home));
    let ask = cope_gate::dispatch::Ask { role: "wanderer", ticket: None, question: Some(&question), worktree_of: None, pointers: None, hand_in: None, one_tier_up: false };
    let id = cope_gate::dispatch::start(&w.shared, &ask).unwrap()["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&id), "the report was accepted");
    let came = outcomes(&w, &id);
    assert!(!came[0].3, "a place the question did not name is read all the same: {:?}", came[0]);
    assert_eq!(came[0].2["content"], "first\nplain notes elsewhere\n");
    let read_only = &w.kept(&id, kinds::TASK)[0][guard::READ_ONLY];
    assert_eq!(read_only, &json!([whole(&p.home), whole(&p.other)]), "the Guard holds the whole made-up PC");
}

#[test]
fn the_machine_roles_list_and_search_work_in_the_made_up_home_and_the_second_folder() {
    let p = places("lists");
    let w = machine_world("machine-reach-lists", &p, json!({}));
    let (_, came) = wander(&w, vec![
        call("list", json!({ "path": whole(&p.home.join("Documents")) })),
        call("search", json!({ "path": whole(&p.other), "query": "plain notes", "kind": "content" })),
        call("search", json!({ "path": whole(&p.home), "query": "letter", "kind": "name" })),
        call("list", json!({ "path": "src" })),
    ]);
    for (tool, args, r, refused) in &came {
        assert!(!refused, "{tool} {args}: {r}");
    }
    assert_eq!(came[0].2["entries"], json!(["letter.txt"]));
    let hits = came[1].2["results"].as_array().unwrap().clone();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0]["line"], 2);
    assert_eq!(hits[0]["text"], "plain notes elsewhere");
    assert!(hits[0]["path"].as_str().unwrap().replace('\\', "/").to_lowercase().ends_with("/other/notes/plain.txt"), "{hits:?}");
    let named = came[2].2["results"].as_array().unwrap().clone();
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0]["path"].as_str().unwrap().replace('\\', "/").to_lowercase().ends_with("/home/documents/letter.txt"), "{named:?}");
    // Its own project, as the finder has it.
    assert_eq!(came[3].2["entries"], json!(["a.txt", "expected.txt"]));
}

#[test]
fn each_kind_on_the_never_read_list_is_refused_directly_and_through_a_link_and_each_refusal_is_recorded() {
    let p = places("kinds");
    let w = machine_world("machine-reach-kinds", &p, json!({}));
    let mut steps = Vec::new();
    for (i, (_, folder, file)) in KINDS.iter().enumerate() {
        let at = PathBuf::from(whole(&fs::canonicalize(p.base.join(folder)).unwrap()));
        let link = p.home.join("links").join(format!("k{i}"));
        junction(&link, &at);
        steps.push(read(&whole(&at.join(file))));
        steps.push(read(&whole(&link.join(file))));
    }
    let (id, came) = wander(&w, steps);
    assert_eq!(came.len(), KINDS.len() * 2);
    for (i, (what, _, _)) in KINDS.iter().enumerate() {
        for (how, (_, args, r, refused)) in [("directly", &came[i * 2]), ("through a link", &came[i * 2 + 1])] {
            assert!(refused, "{what}, {how}, was read: {r}");
            assert!(!r.to_string().contains(KEPT), "{what}, {how}: {r}");
            let rule = r["rule"].as_str().unwrap();
            if what.contains(".cope") {
                assert!(rule == "7.4" && r["why"].as_str().unwrap().contains("kept from every Runner"), "{what}, {how}: {r}");
            } else {
                assert!(rule == "B9" && r["why"].as_str().unwrap().contains("never-read"), "{what}, {how}: {r}");
            }
            assert_eq!(r["asked"]["args"]["path"], args["path"], "the refusal records what was asked");
        }
    }
    // Every refusal is in the record, one for each try.
    assert_eq!(w.kept(&id, kinds::REFUSAL).len(), KINDS.len() * 2);
    assert!(!w.entries().iter().any(|e| e["session"] == id.as_str() && e["kind"] == kinds::RESULT && e["body"].to_string().contains(KEPT)));
}

#[test]
fn list_and_search_neither_list_nor_search_inside_a_place_the_read_tool_refuses() {
    let p = places("folders");
    let w = machine_world("machine-reach-folders", &p, json!({}));
    junction(&p.home.join("links").join("keys"), &p.home.join(".ssh"));
    let (id, came) = wander(&w, vec![
        // Listed directly and through a link: refused, and recorded.
        call("list", json!({ "path": whole(&p.home.join(".ssh")) })),
        call("list", json!({ "path": whole(&p.home.join("links").join("keys")) })),
        call("list", json!({ "path": whole(&p.other.join("repo").join(".git")) })),
        call("list", json!({ "path": whole(&p.other.join("repo").join(".cope")) })),
        call("search", json!({ "path": whole(&p.home.join(".aws")), "query": "zq", "kind": "content" })),
        call("search", json!({ "path": whole(&p.home.join("links").join("keys")), "query": "zq", "kind": "content" })),
        // Searched from above: the kept places give nothing, by content or by name.
        call("search", json!({ "path": whole(&p.home), "query": KEPT, "kind": "content" })),
        call("search", json!({ "path": whole(&p.other), "query": KEPT, "kind": "content" })),
        call("search", json!({ "path": whole(&p.home), "query": "id_ed25519", "kind": "name" })),
        call("search", json!({ "path": whole(&p.other), "query": ".env", "kind": "name" })),
        // Listed from above: a kept place is not shown.
        call("list", json!({ "path": whole(&p.other.join("repo")) })),
    ]);
    for (tool, args, r, refused) in &came[..6] {
        assert!(refused, "{tool} {args} was not refused: {r}");
        assert!(r["rule"] == "B9" || r["rule"] == "7.4", "{tool} {args}: {r}");
    }
    for (tool, args, r, refused) in &came[6..10] {
        assert!(!refused, "{tool} {args}: {r}");
        assert_eq!(r["results"], json!([]), "{tool} {args}");
    }
    assert!(!came[10].3, "{:?}", came[10]);
    assert_eq!(came[10].2["entries"], json!([]), "neither .git nor .cope is shown");
    assert_eq!(w.kept(&id, kinds::REFUSAL).len(), 6);
}

#[test]
fn the_never_read_list_is_the_projects_setting_read_afresh_at_each_start() {
    let p = places("setting");
    let w = machine_world("machine-reach-setting", &p, json!({}));
    let notes = whole(&p.other.join("notes").join("plain.txt"));
    let (_, came) = wander(&w, vec![read(&notes)]);
    assert!(!came[0].3, "read while the list does not hold it: {:?}", came[0]);
    lock(&w.shared).settings[cope_gate::names::NEVER_READ] = json!(["**/notes/**"]);
    let (id, came) = wander(&w, vec![read(&notes)]);
    assert!(came[0].3, "the list the Orc wrote holds at the next start: {:?}", came[0]);
    assert_eq!(came[0].2["rule"], "B9");
    assert!(came[0].2["why"].as_str().unwrap().contains("**/notes/**"), "{:?}", came[0]);
    assert_eq!(w.kept(&id, kinds::REFUSAL).len(), 1);
}

#[test]
fn a_projects_settings_naming_places_do_not_change_a_machine_roles_reach() {
    let p = places("settings");
    // The made-up machine is the home alone. The project's settings name the second folder as well, under the name
    // the setting once had and under that name's words written plainly.
    let named = json!([whole(&p.home), whole(&p.other)]);
    let w = machine_of("machine-reach-settings", &[p.home.clone()], json!({ "machine_places": named, "machine places": named }));
    let letter = whole(&p.home.join("Documents").join("letter.txt"));
    let notes = whole(&p.other.join("notes").join("plain.txt"));
    let (id, came) = wander(&w, vec![read(&letter), read(&notes)]);
    assert!(!came[0].3, "the machine's own place is read: {:?}", came[0]);
    assert!(came[1].3, "a place only the settings name is not read: {:?}", came[1]);
    assert_eq!(came[1].2["rule"], "7.3", "{:?}", came[1]);
    assert_eq!(w.kept(&id, kinds::TASK)[0][guard::READ_ONLY], json!([whole(&p.home)]));
    assert_eq!(lock(&w.shared).session(&id).unwrap().limits.read_only, vec![PathBuf::from(whole(&p.home))]);
}

#[test]
fn the_machine_role_writes_nothing_and_reaches_no_place_beyond_the_pc() {
    let p = places("nowrite");
    let w = machine_world("machine-reach-nowrite", &p, json!({}));
    let new = p.home.join("Documents").join("new.txt");
    let start = p.base.join("start.json");
    let (id, came) = wander(&w, vec![
        json!({ "keep_start_in": start }),
        write(&whole(&new), "written"),
        call("run", json!({ "program": "cmd", "args": [] })),
        read(r"\\made-up-server\share\a.txt"),
        read(&whole(&p.base.join("beside.txt"))),
    ]);
    assert!(came.iter().all(|c| c.3), "{came:?}");
    assert_eq!(came[0].2["rule"], "9.3", "it has no write tool: {:?}", came[0]);
    assert_eq!(came[1].2["rule"], "9.3", "it has no run tool: {:?}", came[1]);
    assert!(came[2].2["rule"] == "B9" && came[2].2["why"].as_str().unwrap().contains("network"), "{:?}", came[2]);
    assert_eq!(came[3].2["rule"], "7.3", "a place outside the PC's places is outside: {:?}", came[3]);
    assert!(!new.exists());
    // Its session, and the tools it was offered, list no write tool and no run tool.
    let tools = lock(&w.shared).session(&id).unwrap().tools.clone();
    let task = w.kept(&id, kinds::TASK)[0].clone();
    for t in ["write", "edit", "move", "delete", "run"] {
        assert!(!tools.iter().any(|x| x == t), "{t} in {tools:?}");
        assert!(!task["tools"].as_array().unwrap().iter().any(|x| x == t), "{t} in {task}");
    }
    assert_eq!(tools, vec!["read", "list", "search", "report"]);
    // It was started with the made-up PC as a place read and never written, and told so.
    let read_only: Vec<String> = task[guard::READ_ONLY].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(read_only, vec![whole(&p.home), whole(&p.other)]);
    let kept: Value = serde_json::from_str(&fs::read_to_string(&start).unwrap()).unwrap();
    let told = format!("{}{}", kept["input_text"].as_str().unwrap_or(""), kept["start_line"]);
    assert!(told.contains("never write"), "it is told what it may read and never write: {told}");
    let told = told.replace("\\\\", "\\");
    assert!(told.contains(&whole(&p.home)) && told.contains(&whole(&p.other)), "{told}");
}

#[test]
fn a_resumed_machine_session_keeps_the_machines_places_and_nothing_more() {
    let p = places("resume");
    let w = machine_world("machine-reach-resume", &p, json!({}));
    let machine = json!([whole(&p.home), whole(&p.other)]);
    let (id, _) = wander(&w, vec![]);
    // The session records which kind of read-only place it was given.
    assert_eq!(w.kept(&id, kinds::TASK)[0][guard::READ_ONLY_KIND], guard::THE_MACHINE);
    let notes = whole(&p.other.join("notes").join("plain.txt"));
    let again = format!("Look again. <<<standin {} standin>>>", json!([read(&notes), report(found())]));
    let resumed = cope_gate::dispatch::resume_session(&w.shared, &id, &again).unwrap()["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&resumed), "the report was accepted");
    let task = w.kept(&resumed, kinds::TASK)[0].clone();
    assert_eq!(task[guard::READ_ONLY], machine, "the machine's places, and nothing more");
    assert_eq!(task[guard::READ_ONLY_KIND], guard::THE_MACHINE);
    assert_eq!(lock(&w.shared).session(&resumed).unwrap().limits.read_only, vec![PathBuf::from(whole(&p.home)), PathBuf::from(whole(&p.other))]);
    let came = outcomes(&w, &resumed);
    assert!(!came[0].3 && came[0].2["content"] == "first\nplain notes elsewhere\n", "{:?}", came[0]);

    // A session given read-only places of another kind, as a later ticket gives, is given those again on a resume,
    // and not the machine.
    let t = w.ticket(HOST, &["version"]);
    let (builder, cause) = w.run("builder", Some(&t), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    assert_eq!(cause, "the report was accepted");
    let source = PathBuf::from(whole(&p.other.join("notes")));
    lock(&w.shared).session_mut(&builder).unwrap().limits.read_only = vec![source.clone()];
    let again = format!("Carry on. <<<standin {} standin>>>", json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    let resumed = cope_gate::dispatch::resume_session(&w.shared, &builder, &again).unwrap()["session"].as_str().unwrap().to_string();
    assert_eq!(w.ended(&resumed), "the report was accepted");
    assert_eq!(w.kept(&resumed, kinds::TASK)[0][guard::READ_ONLY], json!([whole(&source)]));
    assert_ne!(w.kept(&resumed, kinds::TASK)[0][guard::READ_ONLY_KIND], guard::THE_MACHINE);
    assert_eq!(lock(&w.shared).session(&resumed).unwrap().limits.read_only, vec![source]);
}

#[test]
fn a_builder_is_still_refused_a_path_that_names_a_drive() {
    let p = places("builder");
    let w = machine_world("machine-reach-builder", &p, json!({}));
    let t = w.ticket(HOST, &["version"]);
    let letter = whole(&p.home.join("Documents").join("letter.txt"));
    let (id, cause) = w.run("builder", Some(&t), None, json!([read(&letter), read("src/a.txt"), report(json!({ "outcome": "done", "files_changed": [] }))]));
    assert_eq!(cause, "the report was accepted");
    let came = outcomes(&w, &id);
    assert!(came[0].3, "{:?}", came[0]);
    assert_eq!(came[0].2["rule"], "7.2");
    assert!(came[0].2["why"].as_str().unwrap().contains("names a drive"), "{:?}", came[0]);
    assert!(!came[1].3, "its own root is as it was: {:?}", came[1]);
    assert_eq!(w.kept(&id, kinds::TASK)[0][guard::READ_ONLY], json!([]));
    assert_eq!(lock(&w.shared).session(&id).unwrap().limits.read_only, Vec::<PathBuf>::new());
}
