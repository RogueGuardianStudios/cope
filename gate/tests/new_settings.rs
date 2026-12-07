//! R11. Five new settings of the project's settings file, each read through one function of `caps` that gives its
//! first value when the setting is missing or has a shape it does not take. The Orc may not write any of them.

mod common;
use common::world::*;
use cope_gate::caps;
use cope_gate::gate::lock;
use cope_gate::names;
use serde_json::{json, Value};
use std::time::Duration;

fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

fn held(w: &World) -> Value {
    lock(&w.shared).settings.clone()
}

fn first_values(s: &Value) {
    assert_eq!(caps::part_size(s), 33_554_432);
    assert_eq!(caps::line_cap(s), 500);
    assert_eq!(caps::answer_cap(s), 40_000);
    assert_eq!(caps::search_time_limit(s), Duration::from_millis(120_000));
    assert_eq!(caps::build_folders(s), ["build", "target", "node_modules", ".git", ".cope", ".beads"]);
}

#[test]
fn with_none_of_the_five_in_the_settings_file_the_five_functions_give_the_first_values() {
    let w = world("new-settings-first");
    first_values(&held(&w));
    first_values(&Value::Null);
}

#[test]
fn a_setting_of_a_shape_it_does_not_take_gives_the_first_value() {
    for bad in [json!("x"), json!(0), json!(-3), json!(1.5), json!(null), json!([1]), json!({})] {
        let s = json!({ names::PART_SIZE: bad, names::LINE_CAP: bad, names::ANSWER_CAP: bad, names::SEARCH_TIME_LIMIT: bad, names::BUILD_FOLDERS: bad });
        first_values(&s);
    }
    first_values(&json!({ names::BUILD_FOLDERS: ["ok", 3] }));
    first_values(&json!({ names::BUILD_FOLDERS: ["ok", ""] }));
}

#[test]
fn with_each_one_changed_in_the_project_settings_file_the_gate_made_from_it_gives_the_new_value() {
    let w = world_with("new-settings-changed", json!({ names::PART_SIZE: 1024, names::LINE_CAP: 80, names::ANSWER_CAP: 900, names::SEARCH_TIME_LIMIT: 50, names::BUILD_FOLDERS: ["dist", "out"] }));
    let file = w.project.join(".cope").join("settings.json");
    std::fs::write(&file, serde_json::to_string_pretty(&held(&w)).unwrap()).unwrap();
    // The settings as a Gate reads them from the file.
    let s: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    for s in [s, held(&w)] {
        assert_eq!(caps::part_size(&s), 1024);
        assert_eq!(caps::line_cap(&s), 80);
        assert_eq!(caps::answer_cap(&s), 900);
        assert_eq!(caps::search_time_limit(&s), Duration::from_millis(50));
        assert_eq!(caps::build_folders(&s), ["dist", "out"]);
    }
}

#[test]
fn write_setting_refuses_each_of_the_five_names_and_leaves_the_file_unchanged() {
    let w = world("new-settings-refused");
    let file = w.project.join(".cope").join("settings.json");
    std::fs::write(&file, serde_json::to_string_pretty(&held(&w)).unwrap()).unwrap();
    let before = std::fs::read(&file).unwrap();
    let held_before = held(&w);
    for (name, value) in [(names::PART_SIZE, json!(1024)), (names::LINE_CAP, json!(80)), (names::ANSWER_CAP, json!(900)), (names::SEARCH_TIME_LIMIT, json!(50)), (names::BUILD_FOLDERS, json!(["dist"]))] {
        assert!(!names::SETTINGS_THE_ORC_MAY_WRITE.contains(&name), "{name}");
        let (said, refused) = orc(&w, "write_setting", json!({ "setting": name, "value": value, "users_words": "yes, set it" }));
        assert!(refused, "{name}: {said}");
        assert_eq!(std::fs::read(&file).unwrap(), before, "{name}: the file is unchanged");
        assert_eq!(held(&w), held_before, "{name}: the Gate's settings are unchanged");
    }
    assert_eq!(names::SETTINGS_THE_ORC_MAY_WRITE.len(), 6);
}
