//! F5 of spec 08: when the Orc writes the never-read list, an entry that would match nothing (one that is neither a
//! whole path from a drive nor begins with `**/`) is refused with a hint, and the whole list is left as it was.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::guard;
use cope_gate::names;
use serde_json::{json, Value};

const WORDS: &str = "yes, set the list like that";

fn orc(w: &World, list: Value) -> (Value, bool) {
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "write_setting", "arguments": { "setting": names::NEVER_READ, "value": list, "users_words": WORDS } } });
    let reply = cope_gate::orc::handle(&w.shared, &call).expect("answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn file_of(w: &World) -> std::path::PathBuf {
    w.project.join(".cope").join("settings.json")
}

fn set_up(name: &str) -> World {
    let w = world_with(name, json!({}));
    let held = lock(&w.shared).settings.clone();
    std::fs::write(file_of(&w), serde_json::to_string_pretty(&held).unwrap()).unwrap();
    w
}

fn held(w: &World) -> Value {
    lock(&w.shared).settings.clone()
}

#[test]
fn an_entry_that_would_match_nothing_is_refused_with_the_hint_and_the_list_is_left_as_it_was() {
    let w = set_up("never-read-refused");
    let (file_before, held_before) = (std::fs::read(file_of(&w)).unwrap(), held(&w));
    for bad in ["secrets/**", "*.pem"] {
        // A good entry beside the bad one: the whole list is refused, not the bad entry alone.
        let (said, refused) = orc(&w, json!(["**/fine", bad]));
        assert!(refused, "{bad}: {said}");
        let why = said["why"].as_str().unwrap();
        assert!(why.contains(bad), "the refusal names the entry: {why}");
        assert!(why.contains(&format!("**/{bad}")), "the refusal gives the hint to write **/<entry>: {why}");
        assert!(why.contains("whole path"), "and the hint of a whole path: {why}");
        assert_eq!(std::fs::read(file_of(&w)).unwrap(), file_before, "the file is unchanged, byte for byte");
        assert_eq!(held(&w), held_before, "the running Gate's settings are unchanged");
    }
}

#[test]
fn an_entry_that_begins_with_double_star_slash_or_is_a_whole_path_from_a_drive_is_taken() {
    let w = set_up("never-read-taken");
    for list in [json!(["**/secrets/**"]), json!(["C:/made-up/secrets", r"D:\made-up\keys"])] {
        let (said, refused) = orc(&w, list.clone());
        assert!(!refused, "{list}: {said}");
        assert_eq!(held(&w)[names::NEVER_READ], list);
        let in_file: Value = serde_json::from_str(&std::fs::read_to_string(file_of(&w)).unwrap()).unwrap();
        assert_eq!(in_file[names::NEVER_READ], list);
    }
}

#[test]
fn the_list_as_it_first_stands_is_taken_whole() {
    let w = set_up("never-read-at-first");
    let list: Vec<Value> = guard::NEVER_READ_AT_FIRST.iter().map(|e| json!(e)).collect();
    let (said, refused) = orc(&w, Value::Array(list.clone()));
    assert!(!refused, "{said}");
    assert_eq!(held(&w)[names::NEVER_READ], Value::Array(list));
}
