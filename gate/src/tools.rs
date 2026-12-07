//! The tools a Runner is offered (spec 01, section 6): what each is called, what it takes, and which of them a
//! session has.

use crate::gate::Session;
use crate::guard::Refusal;
use serde_json::{json, Value};

pub(crate) type Outcome = Result<Value, Result<Refusal, String>>;

pub(crate) fn arg<'a>(a: &'a Value, k: &str) -> &'a str {
    a[k].as_str().unwrap_or("")
}

pub(crate) fn tool(name: &str, does: &str, props: Value, required: &[&str]) -> Value {
    json!({ "name": name, "description": does, "inputSchema": { "type": "object", "properties": props, "required": required } })
}

// carries out: profile:only-its-tools, profile:no-tool-to-land
pub(crate) fn tools(s: &Session) -> Vec<Value> {
    let path = json!({ "path": { "type": "string", "description": "Relative to the root of your task" } });
    let all = vec![
        tool("read", "Return a file's contents. The path must be in your task's read set. An answer is held to the answer cap and is made of whole lines; a cut one ends with a closing line that says how many lines are left and which line to start from.", json!({ "path": { "type": "string", "description": "Relative to the root of your task" }, "start_line": { "type": "integer", "description": "To go on from a cut answer: the line its closing line gives. Leave out to begin at the first line" } }), &["path"]),
        tool("list", "List a folder. Only what is in your task's read set is shown.", path.clone(), &["path"]),
        tool("search", "Search file names (kind name) or file contents (kind content) under a folder or file. Only files in your task's read set are searched. Results come by path, then by line; an answer is held to the answer cap, and a cut one ends with a closing line that says where to start again.", json!({ "path": { "type": "string", "description": "A folder or file under the root. Leave out for the root" }, "query": { "type": "string" }, "kind": { "type": "string", "enum": ["name", "content"] }, "start_path": { "type": "string", "description": "To go on from a cut answer: the path its closing line gives" }, "start_line": { "type": "integer", "description": "To go on from a cut answer: the line its closing line gives" } }), &["query", "kind"]),
        tool("write", "Create or replace a file. The path must be in your task's write set.", json!({ "path": { "type": "string" }, "content": { "type": "string" } }), &["path", "content"]),
        tool("edit", "Replace exact text in a file. The text must appear exactly once.", json!({ "path": { "type": "string" }, "old": { "type": "string" }, "new": { "type": "string" } }), &["path", "old", "new"]),
        tool("move", "Move or rename a file. Both places must be in your task's write set.", json!({ "from": { "type": "string" }, "to": { "type": "string" } }), &["from", "to"]),
        tool("delete", "Remove one file, or one empty folder, in your task's write set.", path.clone(), &["path"]),
        tool("run", "Run a command you were granted, exactly as granted. No shell is involved. Returns the exit code and a pointer to the output.", json!({ "program": { "type": "string" }, "args": { "type": "array", "items": { "type": "string" } } }), &["program", "args"]),
        tool("record", "Read part of the output of a command you ran.", json!({ "output": { "type": "string", "description": "The pointer run returned" }, "last": { "type": "integer", "description": "How many lines from the end. Leave out for all of it" } }), &["output"]),
        tool("card", "Return a card of the project's map: one your task points to, or one such a card links to.", json!({ "path": { "type": "string", "description": "From the root of the cards, such as /gate/guard.md" } }), &["path"]),
        tool("guidance", "Guidance for kinds of work, kept as WorkBooks. With nothing: the WorkBooks there are and what each is about. With unit: that WorkBook's index, which names its entries and when each is for use. With unit and entry: that entry in full.", json!({ "unit": { "type": "string", "description": "The name of a WorkBook, such as cpp" }, "entry": { "type": "string", "description": "The name of an entry, as the index gives it" } }), &[]),
        tool("memory", "Your memory file for this task, as it was made for you when you started. Read it again when you begin a kind of action you have not yet done in this task.", json!({}), &[]),
        tool("history", "Read the project's history: kind log (commits and the files they changed), file (a past version of a file, at rev), or diff (what changed from one point to another). Only files in your task's read set are shown.", json!({ "kind": { "type": "string", "enum": ["log", "file", "diff"] }, "path": { "type": "string" }, "rev": { "type": "string" }, "from": { "type": "string" }, "to": { "type": "string" } }), &["kind"]),
        tool("past", "Read the project's record: what every Runner was asked, what it called, what was refused, and what it handed in. With nothing: an overview, with what was marked for a Retro, which Runners were sent back and why, and every session. With session: that session, call by call. With kind: every entry of one kind. With entry: one entry in full. With memory_of: the memory a session was started with, which holds its role's rules and what its WorkBooks added.", json!({
            "session": { "type": "string", "description": "A session's name, such as mapper-12" },
            "kind": { "type": "string", "description": "A kind of entry, as the overview names them" },
            "entry": { "type": "integer", "description": "An entry's number" },
            "memory_of": { "type": "string", "description": "A session's name: returns what that Runner was told when it started" },
            "from": { "type": "integer", "description": "An entry number to start at, where an answer did not hold everything" },
        }), &[]),
        tool("report", "Hand in your report and end your work.", json!({ "report": { "type": "object", "description": "Must have the keys your role asks for" } }), &["report"]),
    ];
    all.into_iter().filter(|t| s.tools.iter().any(|n| n == t["name"].as_str().unwrap())).collect()
}
