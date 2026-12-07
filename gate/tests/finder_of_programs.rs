//! The one finder of programs (spec 07, A3), called as code outside its module calls it: a program's name, a list of
//! folders and a list of endings Windows can run go in, and the file to run comes out, or 'not found'.
//!
//! The folders are made up, under the system's temp folder, and the files in them are not programs: the finder only
//! looks. The real PATH and the machine's own list of endings are never read.

use std::fs;
use std::path::{Path, PathBuf};

use cope_gate::programs::find;

/// Made-up folders for one test, removed when dropped.
struct Folders(PathBuf);

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Two made-up folders, to be looked through in this order. The first holds, for the name 'zorp', a file with no
/// ending and a '.cmd'; the second, later one holds a '.exe' of that name. The first also holds a file with no ending
/// under the name 'plugh', and nothing else by that name is anywhere.
fn folders(test: &str) -> (Folders, Vec<PathBuf>) {
    let root = std::env::temp_dir().join(format!("cope-finder-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let (first, later) = (root.join("first folder"), root.join("later folder"));
    fs::create_dir_all(&first).unwrap();
    fs::create_dir_all(&later).unwrap();
    // And, as on the machine the fault was met on, 'npm' with no ending beside 'npm.cmd'.
    for file in [first.join("zorp"), first.join("zorp.cmd"), later.join("zorp.exe"), first.join("plugh"), first.join("npm"), first.join("npm.cmd")] {
        fs::write(file, "made up\n").unwrap();
    }
    (Folders(root), vec![first, later])
}

fn endings(list: &[&str]) -> Vec<String> {
    list.iter().map(|ending| ending.to_string()).collect()
}

fn shown(folder: &Path) -> String {
    folder.display().to_string()
}

#[test]
fn the_cmd_in_the_first_folder_is_picked_and_never_the_file_with_no_ending_beside_it() {
    let (_kept, looked_in) = folders("cmd-picked");
    // '.exe' stands first on the list of endings, and the '.exe' is in the later folder: the folders are looked
    // through in order, so the earlier folder's '.cmd' is the pick.
    let picked = find("zorp", &looked_in, &endings(&[".exe", ".cmd"])).expect("a file Windows can run has this name");
    assert_eq!(picked, looked_in[0].join("zorp.cmd"));
    assert_ne!(picked, looked_in[0].join("zorp"), "the file with no ending is never the pick");
    // For 'npm' beside 'npm.cmd' the pick is 'npm.cmd'.
    assert_eq!(find("npm", &looked_in, &endings(&[".exe", ".cmd"])).unwrap(), looked_in[0].join("npm.cmd"));
}

#[test]
fn with_the_ending_taken_off_the_list_the_pick_changes() {
    let (_kept, looked_in) = folders("ending-off");
    let picked = find("zorp", &looked_in, &endings(&[".exe"])).expect("the later folder's '.exe' can still be run");
    assert_eq!(picked, looked_in[1].join("zorp.exe"), "'.cmd' is off the list, so the first folder holds nothing to run");
    // And with '.exe' taken off instead, the '.cmd' is the only file left that can be run.
    assert_eq!(find("zorp", &looked_in, &endings(&[".cmd"])).unwrap(), looked_in[0].join("zorp.cmd"));
    // With no ending on the list nothing can be run, the file with no ending least of all.
    let not_found = find("zorp", &looked_in, &endings(&[])).expect_err("no ending is on the list");
    assert_eq!((not_found.name.as_str(), &not_found.folders), ("zorp", &looked_in));
}

#[test]
fn a_name_with_nothing_runnable_is_not_found_and_the_answer_holds_the_name_and_the_folders() {
    let (_kept, looked_in) = folders("not-found");
    // 'plugh' is there only as a file with no ending; 'xyzzy' is nowhere.
    for name in ["plugh", "xyzzy"] {
        let not_found = find(name, &looked_in, &endings(&[".exe", ".cmd"])).expect_err("nothing Windows can run has this name");
        assert_eq!(not_found.name, name);
        assert_eq!(not_found.folders, looked_in, "the folders looked in, in the order they were looked through");
        let said = not_found.to_string();
        assert!(said.contains("not found"), "{said}");
        assert!(said.contains(name), "{said}");
        for folder in &looked_in {
            assert!(said.contains(&shown(folder)), "the words name {}: {said}", shown(folder));
        }
    }
}
