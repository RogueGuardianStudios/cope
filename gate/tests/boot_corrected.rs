//! The user can correct which of the three the Gate found: spec 05, "The Orc says which, and the user can correct
//! it", the Gate's half. The built program is started in made-up folders as the agent host starts it, the
//! correction is passed on as the Orc passes it, and the folder and the record are read afterwards.
//!
//! The folders are made in the system's temp folder and removed when the test ends. The stand-in for the user's
//! own folder is beside them and not inside one, so that nothing of the test's is in a folder the Gate reads.

mod common;
use common::{free_port, gate_dir, seat_in};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const EXISTING: &str = "an existing COPE project";
const NEW: &str = "a new project";
const CODE: &str = "code that is not yet a COPE project";

/// What carries a correction: the tool, and the two arguments it takes.
const TOOL: &str = "correct_folder";
const WORDS: &str = "users_words";
const IT_IS: &str = "folder_is";

/// The kind of entry a correction is in the record.
const KIND: &str = "folder corrected";

/// The made-up folders of one test, removed when it ends however it ends.
struct Folders(PathBuf);

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Folders {
    fn new(name: &str) -> Folders {
        let root = std::env::temp_dir().join(format!("cope-test-boot-corrected-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Folders(root)
    }

    /// The stand-in for the user's own folder, with COPE's defaults in it.
    fn home(&self) -> PathBuf {
        let home = self.0.join("home");
        fs::create_dir_all(home.join(".cope")).unwrap();
        fs::write(home.join(".cope").join("defaults.json"), "{}").unwrap();
        home
    }

    /// A folder COPE has set up.
    fn set_up(&self) -> PathBuf {
        let dir = self.0.join("set-up");
        fs::create_dir_all(dir.join(".cope")).unwrap();
        fs::write(dir.join(".cope").join("settings.json"), format!("{{\"port\": {}, \"goal\": \"test\"}}", free_port())).unwrap();
        dir
    }

    /// A folder with nothing in it.
    fn nothing(&self) -> PathBuf {
        let dir = self.0.join("nothing");
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A folder holding one file of code.
    fn code(&self) -> PathBuf {
        let dir = self.0.join("code");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.py"), "print('hello')\n").unwrap();
        dir
    }
}

/// Everything under a folder: each folder by its path, and each file by its path with its bytes.
fn listed(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, Option<Vec<u8>>>) {
        for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
            let path = entry.path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if path.is_dir() {
                out.insert(name, None);
                walk(&path, root, out);
            } else {
                out.insert(name, Some(fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// The record of a folder's Gate, read once that Gate has ended: every entry, in order.
fn record(folder: &Path) -> Vec<Value> {
    let all = cope_gate::ledger::read_all(&gate_dir(folder).join("ledger.jsonl"));
    assert!(!all.is_empty(), "the record of {} was read", folder.display());
    all
}

/// The entries of the correction's kind in a record.
fn corrections(record: &[Value]) -> Vec<&Value> {
    record.iter().filter(|e| e["kind"] == KIND).collect()
}

#[test]
fn a_correction_to_new_project_is_one_entry_in_the_users_words_and_setting_up_then_needs_a_goal() {
    let folders = Folders::new("to-new");
    let home = folders.home();
    let folder = folders.code();
    let before = listed(&folder);
    assert_eq!(before.len(), 1);
    // The user's words, with a spelling slip, two spaces together and a letter that is not plain ASCII in them.
    let words = "No, thats wrong: its a brand new projct.  The file is a leftover, ignore it — I mean it";

    let mut gate = seat_in(&folder, &home);
    let (said, _) = gate.call("where_am_i", json!({}));
    assert_eq!(said["folder_is"], CODE, "{said}");

    // What is not a correction is refused, and changes nothing: one with no words of the user's, one that names
    // neither of the two, and one that would make the folder one that is set up.
    for (args, why) in [
        (json!({ IT_IS: NEW }), "in the user's own words"),
        (json!({ IT_IS: NEW, WORDS: "   " }), "in the user's own words"),
        (json!({ WORDS: words }), "one of two"),
        (json!({ WORDS: words, IT_IS: "new" }), "one of two"),
        (json!({ WORDS: words, IT_IS: EXISTING }), "one of two"),
    ] {
        let (said, refused) = gate.call(TOOL, args.clone());
        assert!(refused, "{args}: {said}");
        assert_eq!(said["refused"], true, "{said}");
        assert!(said["why"].as_str().unwrap().contains(why), "{args}: {said}");
        let (said, _) = gate.call("where_am_i", json!({}));
        assert_eq!(said["folder_is"], CODE, "after {args}: {said}");
    }

    // The correction, as the Orc passes it on.
    let (said, refused) = gate.call(TOOL, json!({ WORDS: words, IT_IS: NEW }));
    assert!(!refused, "{said}");
    assert_eq!(said["set_up"], false, "{said}");
    assert_eq!(said["folder_is"], NEW, "{said}");
    assert_eq!(said["corrected_from"], CODE, "{said}");
    // The Gate tells the Orc how long the correction holds, for the Orc to tell the user.
    let why = said["why"].as_str().unwrap();
    assert!(why.contains("A correction holds for this sitting only until the folder is set up"), "{why}");
    assert!(why.contains("Tell the user so"), "{why}");
    assert_eq!(listed(&folder), before, "the Gate wrote nothing when it was corrected");

    // From then on the first-answer field says the corrected option, and the Gate says what follows for it: the
    // goal is asked, and nothing is said of setting up with no goal.
    let (said, refused) = gate.call("where_am_i", json!({}));
    assert!(!refused, "{said}");
    assert_eq!(said["folder_is"], NEW, "{said}");
    let why = said["why"].as_str().unwrap();
    assert!(why.contains("The user has said it is a new project"), "{why}");
    assert!(why.contains("ask what the project is for and what done looks like"), "{why}");
    assert!(!why.contains("no goal") && !why.contains("it is empty") && !why.contains("it holds files"), "{why}");

    // Setting up with no goal is refused, although the folder holds files, and the files are as they were.
    let (said, refused) = gate.call("set_up", json!({}));
    assert!(refused, "{said}");
    assert_eq!(said["refused"], true, "{said}");
    assert!(said["why"].as_str().unwrap().contains("a new project is set up with its goal"), "{said}");
    assert_eq!(listed(&folder), before);

    // With a goal it is accepted.
    let (said, refused) = gate.call("set_up", json!({ "goal": "A program that says hello. Done when it does." }));
    assert!(!refused, "{said}");
    assert_eq!(said["set_up"], true, "{said}");
    let (said, _) = gate.call("where_am_i", json!({}));
    assert_eq!(said["folder_is"], EXISTING, "{said}");
    gate.end();

    // The record holds exactly one entry of the correction's kind: the user's words character for character, and
    // what it was corrected from and to. It was written before the entry that says the folder was set up.
    let record = record(&folder);
    let found = corrections(&record);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["body"], json!({ "users_words": words, "from": CODE, "to": NEW }));
    let set_up: Vec<&Value> = record.iter().filter(|e| e["kind"] == "project set up").collect();
    assert_eq!(set_up.len(), 1, "{record:?}");
    assert!(found[0]["n"].as_u64().unwrap() < set_up[0]["n"].as_u64().unwrap(), "{record:?}");
    assert!(cope_gate::ledger::verify(&gate_dir(&folder).join("ledger.jsonl")).is_ok());
}

#[test]
fn a_correction_to_code_lets_an_empty_folder_be_set_up_with_no_goal() {
    let folders = Folders::new("to-code");
    let home = folders.home();
    let folder = folders.nothing();
    let words = "its not new, the code is comming in a minute";

    // A sitting that ends before the folder is set up keeps nothing of its correction.
    let mut gate = seat_in(&folder, &home);
    let (said, refused) = gate.call("set_up", json!({}));
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap().contains("a new project is set up with its goal"), "{said}");
    let (said, refused) = gate.call(TOOL, json!({ WORDS: "a correction the sitting ends on", IT_IS: CODE }));
    assert!(!refused, "{said}");
    assert_eq!(said["folder_is"], CODE, "{said}");
    gate.end();
    assert!(listed(&folder).is_empty(), "nothing is kept of a correction when the sitting ends first");

    // At its next start the Gate says again what it found by itself, and goes on as it found.
    let mut gate = seat_in(&folder, &home);
    let (said, _) = gate.call("where_am_i", json!({}));
    assert_eq!(said["folder_is"], NEW, "{said}");
    let (said, refused) = gate.call("set_up", json!({}));
    assert!(refused, "{said}");
    assert!(listed(&folder).is_empty());

    // Saying the folder is what the Gate already takes it as corrects nothing, and is refused.
    let (said, refused) = gate.call(TOOL, json!({ WORDS: words, IT_IS: NEW }));
    assert!(refused, "{said}");
    assert!(said["why"].as_str().unwrap().contains("nothing to correct"), "{said}");

    // After a correction to code, the Gate says what follows for code, and setting up with no goal is accepted
    // although the folder is empty.
    let (said, refused) = gate.call(TOOL, json!({ WORDS: words, IT_IS: CODE }));
    assert!(!refused, "{said}");
    assert_eq!(said["folder_is"], CODE, "{said}");
    assert_eq!(said["corrected_from"], NEW, "{said}");
    assert!(listed(&folder).is_empty());
    let (said, _) = gate.call("where_am_i", json!({}));
    assert_eq!(said["folder_is"], CODE, "{said}");
    let why = said["why"].as_str().unwrap();
    assert!(why.contains("The user has said it is code that is not yet a COPE project"), "{why}");
    assert!(why.contains("ask the user for their yes") && why.contains("set_up with their goal if they gave one, and with none if not"), "{why}");
    assert!(!why.contains("set_up with no goal"), "{why}");
    assert!(!why.contains("ask what the project is for") && !why.contains("it is empty") && !why.contains("it holds files"), "{why}");
    assert!(why.contains("A correction holds for this sitting only until the folder is set up"), "{why}");
    let (said, refused) = gate.call("set_up", json!({}));
    assert!(!refused, "{said}");
    assert_eq!(said["set_up"], true, "{said}");
    assert!(folder.join(".cope").join("settings.json").is_file());
    gate.end();

    // The record holds the one entry: the correction of the sitting that set the folder up, and not the one of the
    // sitting that ended first.
    let record = record(&folder);
    let found = corrections(&record);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["body"], json!({ "users_words": words, "from": NEW, "to": CODE }));
}

#[test]
fn a_folder_that_is_set_up_cannot_be_corrected() {
    let folders = Folders::new("set-up");
    let home = folders.home();
    let folder = folders.set_up();
    let mut gate = seat_in(&folder, &home);
    for to in [NEW, CODE] {
        let (said, refused) = gate.call(TOOL, json!({ WORDS: "this is not a COPE project at all", IT_IS: to }));
        assert!(refused, "{said}");
        assert_eq!(said["refused"], true, "{said}");
        assert!(said["why"].as_str().unwrap().contains("a folder that is set up cannot be corrected into one that is not"), "{said}");
    }
    let (said, _) = gate.call("where_am_i", json!({}));
    assert_eq!(said["folder_is"], EXISTING, "{said}");
    assert_eq!(said["set_up"], true, "{said}");
    gate.end();

    // The record holds the calls that were refused, and no entry of the correction's kind.
    let record = record(&folder);
    assert_eq!(record.iter().filter(|e| e["kind"] == "call" && e["body"]["tool"] == TOOL).count(), 2, "{record:?}");
    assert!(corrections(&record).is_empty(), "{record:?}");
}

#[test]
fn what_carries_a_correction_is_named_in_the_orcs_instructions() {
    let folders = Folders::new("named");
    let home = folders.home();
    // The list is the same in a folder that is not set up and in one that is.
    for folder in [folders.nothing(), folders.set_up()] {
        let mut gate = seat_in(&folder, &home);
        let listing = gate.tools();
        gate.end();
        let carries: Vec<&Value> = listing.iter().filter(|t| t["name"] == TOOL).collect();
        assert_eq!(carries.len(), 1, "the Gate's list of tools holds {TOOL} once: {listing:?}");
        // Every argument it takes is in the list, and both must be given.
        let takes: Vec<&String> = carries[0]["inputSchema"]["properties"].as_object().unwrap().keys().collect();
        assert_eq!(takes, [IT_IS, WORDS], "{}", carries[0]);
        assert_eq!(carries[0]["inputSchema"]["required"], json!([WORDS, IT_IS]), "{}", carries[0]);
        // Its listing gives the two a correction may name, and says how long a correction holds.
        let it_is = carries[0]["inputSchema"]["properties"][IT_IS]["description"].as_str().unwrap();
        assert!(it_is.contains(NEW) && it_is.contains(CODE), "{it_is}");
        assert!(carries[0]["description"].as_str().unwrap().contains("holds for this sitting only until the folder is set up"), "{}", carries[0]);
    }

    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let instructions = fs::read_to_string(repo.join("plugin").join("commands").join("cope.md")).unwrap();
    for name in [TOOL, WORDS, IT_IS] {
        assert!(instructions.contains(&format!("`{name}`")), "the Orc's instructions name {name}");
    }
    // The tool and the argument that says which it is are named where the instructions speak of a correction, and
    // not only somewhere else in them.
    let boot = instructions.lines().find(|line| line.contains("Where the user says it is wrong")).expect("the instructions say what to do where the user says it is wrong");
    for name in [TOOL, WORDS, IT_IS] {
        assert!(boot.contains(&format!("`{name}`")), "{name} is named in: {boot}");
    }
    // The same line, with its markup taken out, tells the Orc to pass the user's words on unchanged, and to tell
    // the user how long a correction holds when it passes one on.
    let plain = boot.replace(['*', '`'], "");
    for words in ["pass their words on unchanged", "Tell the user so when you pass a correction on", "the correction is not kept", "at its next start the Gate says again what it found by itself"] {
        assert!(plain.contains(words), "the Orc's instructions say {words:?} where they speak of a correction: {plain}");
    }

    // This file is on the card that ties the Desk to its files: among the card's `files`, and with a line of its
    // own in the card's body saying what it shows.
    let this = "gate/tests/boot_corrected.rs";
    let card = fs::read_to_string(repo.join("map").join("bindings").join("desk.md")).unwrap();
    let files = card.lines().find_map(|line| line.strip_prefix("files: [")).and_then(|rest| rest.strip_suffix(']')).expect("the card gives its files");
    assert!(files.split(',').any(|file| file.trim() == this), "{this} is among the card's files: {files}");
    let line = card.lines().find_map(|line| line.strip_prefix(&format!("- `{this}`:"))).unwrap_or_else(|| panic!("the body of the card has a line for {this}"));
    assert!(line.trim().split_whitespace().count() >= 5, "the line for {this} says what it shows: {line}");
}
