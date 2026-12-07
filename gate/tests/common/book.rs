//! A stand-in for a PlayBook the Orc works by, and the Orc's tools sent one message at a time.
//!
//! The stand-in is a PlayBook the Gate has never seen: a made-up name, a method of made-up words and a made-up
//! role. It is made in a temporary folder beside a copy of the test PlayBook, as COPE's own PlayBooks are kept
//! beside each other, and a project's settings name the copy of the test PlayBook and say nothing of the stand-in.

use super::world::{world_with, World};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The name the stand-in gives itself on its front card. Its folder is called the same.
pub const NAME: &str = "wumpling";
/// The version its front card gives.
pub const VERSION: &str = "7.3.1";
/// Where its method card is kept in it, which its front card says under `method`.
pub const METHOD_AT: &str = "wumple.md";
/// Its one role, which its front card names under `finds_facts`.
pub const ROLE: &str = "thrum-seeker";
/// Where that role's card is kept in it.
pub const ROLE_AT: &str = "seeking/thrum-seeker.md";
/// Every made-up name of the stand-in. None of them may be written in the Gate's code.
pub const MADE_UP: [&str; 5] = [NAME, ROLE, "wumple", "gostak", "distimmed"];

/// Its front card, whole.
pub const FRONT: &str = "---\ntype: PlayBook\nname: wumpling\nversion: 7.3.1\nstate: for checks only\nmethod: wumple.md\nfinds_facts: thrum-seeker\ndescription: \"A stand-in for a PlayBook the Orc works by. Its method is made-up words and its one role is made up.\"\nstatus: draft\n---\n\n# What this is\n\nA PlayBook the Gate has never seen. It exists only so that a check can show what the Gate does for any PlayBook the Orc works by.\n\n# What every role holds to\n\nFollow the script in your task, step by step, and nothing else.\n";

/// Its method card, whole: made-up words, with marks a careless reader would change.
pub const METHOD: &str = "---\ntype: Method\ntitle: \"How to wumple\"\ndescription: \"The stand-in's method, in made-up words.\"\nstatus: draft\n---\n\n# How to wumple\n\nFlibber the gostak before the doshes are distimmed.\n\n- Never wumple twice in one sitting.\n-  Two spaces, a tab\there, and \"quotes\" stay as they are: ünïcödé too.\n";

/// The card of its one role, whole.
pub const ROLE_CARD: &str = "---\ntype: Role\nrole: thrum-seeker\nwriting: none\nworktree: none\ntools: [read, list, search, card, guidance, record, history, past, memory, report]\nsession: fresh\nneeds: [question]\ntier: low\nguidance_in_full: []\nguidance_rules: []\nguidance_listed: []\nreturns: [outcome, answer, facts, came_from, not_found]\nstatus: draft\n---\n\n# Thrum-seeker\n\nFor checks only. It seeks what its task's script says.\n";

/// The PlayBooks a test has, kept beside each other in a temporary folder that is taken away when this is dropped.
pub struct Books {
    /// The temporary folder: the PlayBooks are in its `playbooks` folder.
    pub home: PathBuf,
    /// The copy of the test PlayBook: the one a project's settings name.
    pub in_settings: PathBuf,
    /// The stand-in, beside it. No setting names it.
    pub stand_in: PathBuf,
}

impl Drop for Books {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.home);
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let at = to.join(e.file_name());
        if e.path().is_dir() {
            copy(&e.path(), &at);
        } else {
            fs::copy(e.path(), at).unwrap();
        }
    }
}

/// Write a file, making the folders it is in.
pub fn put(at: &Path, text: &str) {
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, text).unwrap();
}

/// A copy of the test PlayBook, and the stand-in beside it.
pub fn books(name: &str) -> Books {
    let home = std::env::temp_dir().join(format!("cope-books-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let (in_settings, stand_in) = (home.join("playbooks").join("test"), home.join("playbooks").join(NAME));
    copy(&repo.join("playbooks").join("test"), &in_settings);
    put(&stand_in.join("PLAYBOOK.md"), FRONT);
    put(&stand_in.join(METHOD_AT), METHOD);
    put(&stand_in.join(ROLE_AT), ROLE_CARD);
    Books { home, in_settings, stand_in }
}

/// A world whose settings name the copy of the test PlayBook and say nothing of the stand-in, with a map of its
/// own in the folder `map`, and any other settings changed as given.
pub fn world_beside(books: &Books, name: &str, change: Value) -> World {
    let mut settings = json!({ "playbook": books.in_settings, "cards": "map" });
    for (k, v) in change.as_object().into_iter().flatten() {
        settings[k] = v.clone();
    }
    let w = world_with(name, settings);
    fs::create_dir_all(w.project.join("map")).unwrap();
    w
}

/// Put a card on a world's map, at a path from the root of the cards such as `/parts/a.md`. Returns its text, whole.
pub fn card(w: &World, path: &str, title: &str, description: &str, body: &str) -> String {
    let text = format!("---\ntype: Note\ntitle: \"{title}\"\ndescription: \"{description}\"\nstatus: draft\n---\n\n{body}\n");
    put(&w.project.join("map").join(path.trim_start_matches('/')), &text);
    text
}

/// One message sent as the Orc sends it, through `orc::handle`, and the one reply.
pub fn sent(w: &World, method: &str, params: Value) -> Value {
    cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })).expect("a message with an id is answered")["result"].clone()
}

/// One call of a tool, sent as the Orc sends it: what the reply holds, and whether it came back marked as refused.
pub fn call(w: &World, tool: &str, args: &Value) -> (Value, bool) {
    let reply = sent(w, "tools/call", json!({ "name": tool, "arguments": args }));
    let text = reply["content"][0]["text"].as_str().unwrap_or_else(|| panic!("the reply holds no text: {reply}"));
    (serde_json::from_str(text).unwrap(), reply["isError"] == true)
}

/// The Orc's list of tools.
pub fn tools(w: &World) -> Vec<Value> {
    sent(w, "tools/list", json!({}))["tools"].as_array().cloned().unwrap()
}

/// The bodies of the record's entries of one kind, in order, whoever they are from.
pub fn recorded(w: &World, kind: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kind).map(|e| e["body"].clone()).collect()
}
