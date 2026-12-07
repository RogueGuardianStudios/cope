//! At its start the Gate says which of the three a folder is: spec 05, "Which of the three boot options a folder
//! is". The built program is started in made-up folders as the agent host starts it, and its first answer is read.
//!
//! The folders are made in the system's temp folder and removed when the test ends. The stand-in for the user's
//! own folder is beside them and not inside one, so that nothing of the test's is in a folder the Gate reads.

mod common;
use common::{free_port, seat_in};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const EXISTING: &str = "an existing COPE project";
const NEW: &str = "a new project";
const CODE: &str = "code that is not yet a COPE project";

/// The made-up folders of one test, removed when it ends however it ends.
struct Folders(PathBuf);

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Folders {
    fn new(name: &str) -> Folders {
        let root = std::env::temp_dir().join(format!("cope-test-boot-{name}-{}", std::process::id()));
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

    /// A folder holding only git's own folder, a git ignore file, and a readme and a licence each in two spellings.
    fn only_what_git_brings(&self) -> PathBuf {
        let dir = self.0.join("only-what-git-brings");
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(dir.join("README.md"), "# A project\n").unwrap();
        fs::write(dir.join("LICENSE"), "All rights reserved.\n").unwrap();
        fs::write(dir.join(".gitignore"), "target/\n").unwrap();
        // The other spelling of a licence, and a readme in lower case with another ending.
        fs::write(dir.join("LICENCE"), "All rights reserved.\n").unwrap();
        fs::write(dir.join("readme.txt"), "A project.\n").unwrap();
        dir
    }

    /// A folder holding a readme and one file of code.
    fn code(&self) -> PathBuf {
        let dir = self.0.join("code");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("README.md"), "# Some code\n").unwrap();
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

#[test]
fn the_first_answer_says_which_of_the_three_a_folder_is() {
    let folders = Folders::new("which");
    let home = folders.home();
    // The first answer is the reply to the first call, whichever tool it is.
    for (folder, first_call, is) in [(folders.set_up(), "where_am_i", EXISTING), (folders.nothing(), "where_am_i", NEW), (folders.only_what_git_brings(), "card", NEW), (folders.code(), "map_standing", CODE)] {
        let mut gate = seat_in(&folder, &home);
        let (said, refused) = gate.call(first_call, json!({}));
        assert!(!refused, "{said}");
        assert_eq!(said["folder_is"], is, "{}: {said}", folder.display());
        // In a folder that is not set up the Gate tells the Orc one thing and not both: for a new project to ask
        // for the goal, and for code to ask for the user's yes and set it up with their goal if they
        // gave one, and with none if not.
        let why = said["why"].as_str().unwrap_or("");
        if is == NEW {
            assert!(why.contains("ask what the project is for and what done looks like"), "{why}");
            assert!(!why.contains("no goal") && !why.contains("yes"), "{why}");
        } else if is == CODE {
            assert!(why.contains("ask the user for their yes") && why.contains("set_up with their goal if they gave one, and with none if not"), "{why}");
            assert!(!why.contains("set_up with no goal"), "{why}");
            assert!(!why.contains("ask what the project is for") && !why.contains("what done looks like"), "{why}");
        }
        gate.end();
    }
}

#[test]
fn nothing_is_written_in_a_folder_that_is_not_set_up() {
    let folders = Folders::new("nothing-written");
    let home = folders.home();
    for folder in [folders.nothing(), folders.only_what_git_brings(), folders.code()] {
        let before = listed(&folder);
        let mut gate = seat_in(&folder, &home);
        let (said, _) = gate.call("where_am_i", json!({}));
        assert_eq!(said["set_up"], false, "{said}");
        assert_eq!(listed(&folder), before, "after the first answer in {}", folder.display());
        gate.end();
        assert_eq!(listed(&folder), before, "after the Gate ended in {}", folder.display());
    }
    // The lists are not empty by mistake: the two folders that hold files were read.
    assert_eq!(listed(&folders.only_what_git_brings()).len(), 7);
    assert_eq!(listed(&folders.code()).len(), 2);
}

#[test]
fn a_folder_holding_only_a_readme_a_licence_and_a_git_ignore_file_is_not_set_up_without_a_goal() {
    let folders = Folders::new("no-goal");
    let home = folders.home();

    let only = folders.only_what_git_brings();
    let before = listed(&only);
    let mut gate = seat_in(&only, &home);
    let (said, refused) = gate.call("set_up", json!({}));
    assert!(refused, "{said}");
    assert_eq!(said["refused"], true, "{said}");
    assert!(said["why"].as_str().unwrap().contains("a new project is set up with its goal"), "{said}");
    assert_eq!(listed(&only), before);
    gate.end();
    assert_eq!(listed(&only), before);

    let code = folders.code();
    let mut gate = seat_in(&code, &home);
    let (said, refused) = gate.call("set_up", json!({}));
    assert!(!refused, "{said}");
    assert_eq!(said["set_up"], true, "{said}");
    assert!(code.join(".cope").join("settings.json").is_file());
    gate.end();
}
