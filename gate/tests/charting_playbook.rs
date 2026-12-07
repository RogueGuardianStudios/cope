//! The Charting PlayBook as COPE ships it is found by its name with no setting: spec 05, "The Charting PlayBook
//! is two cards", the automatic half of its check.
//!
//! The test drives the Orc's tools by a script, one message at a time, on a Gate whose project's settings name
//! the repository's test PlayBook. The PlayBook the work is started by is the one kept beside it in the
//! repository. Then the reply is read. Nothing here reaches inside the Gate.

mod common;
use common::book::call;
use common::world::world_with;
use cope_gate::gate::lock;
use serde_json::json;
use std::path::PathBuf;

/// The name the PlayBook gives itself, which is all the Orc gives to have work started by it.
const NAME: &str = "charting";
/// The version its front card gives.
const VERSION: &str = "0.1.0";

// The spec's behaviour 1: "on a Gate driven by a script, start work by the name 'charting' in a project whose
// settings do not mention it; the reply holds the method card word for word and its version."
// shows: desk:starts-the-orcs-work-by-a-playbook
#[test]
fn work_is_started_by_the_name_charting_where_no_setting_names_it_and_the_method_card_comes_back_word_for_word_with_its_version() {
    let w = world_with("charting-playbook", json!({}));
    // The project's settings name the repository's test PlayBook, and nothing in them holds the word.
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let settings = lock(&w.shared).settings.clone();
    assert_eq!(settings["playbook"], json!(repo.join("playbooks").join("test")));
    assert!(!settings.to_string().to_lowercase().contains(NAME), "{settings}");

    let (got, refused) = call(&w, "start_work", &json!({ "playbook": NAME, "about": "A new project whose goal is pinned", "must_be_settled": "Its agreed spec" }));
    assert!(!refused, "{got}");
    // The method card, byte for byte as the PlayBook keeps it.
    let method = std::fs::read(repo.join("playbooks").join(NAME).join("method.md")).unwrap();
    assert_eq!(got["method"].as_str().map(str::as_bytes), Some(method.as_slice()), "the reply's method is the whole method card");
    // And the version its front card gives.
    let front = std::fs::read_to_string(repo.join("playbooks").join(NAME).join("PLAYBOOK.md")).unwrap();
    assert!(front.lines().any(|line| line == format!("version: {VERSION}")), "the front card gives the version {VERSION}");
    assert_eq!(got["playbook"], json!({ "name": NAME, "version": VERSION }), "{got}");
}
