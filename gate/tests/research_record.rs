//! The Gate keeps what was searched and read (spec 07, B5). For a Runner given a tool of the Claude program, the
//! Dispatcher's reading of the session's output writes to the record each search, with the words searched for, and
//! each page read, with its address, in the order they happened; the Orc reads them back through its tool for a
//! Runner's record. With the stand-in agent host, which prints a search and a page read as the Claude program does,
//! and the test PlayBook's cards.

mod common;
use common::world::*;
use cope_gate::gate::lock;
use cope_gate::names::{self, kinds};
use serde_json::{json, Value};

/// Run a role given a tool of the Claude program as it may be run (spec 07, B6): as the first slot of the test
/// PlayBook's pattern in which a reader with no tool but the report tool is given its report, with that slot's role
/// written for it through the project's own layer. Waits for the step to end. Returns the
/// role's session and the cause of its end.
fn run_screened(w: &World, role: &str, steps: Value) -> (String, String) {
    let book = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test");
    {
        let card = std::fs::read_to_string(book.join("patterns").join("sifted.md")).unwrap().replace("\"role\": \"far-reader\"", &format!("\"role\": \"{role}\""));
        let layer = cope_gate::playbook::project_layer(&w.project, "test").join("patterns");
        std::fs::create_dir_all(&layer).unwrap();
        std::fs::write(layer.join("sifted.md"), card).unwrap();
    }
    let script = |steps: Value| format!("<<<standin {steps} standin>>>");
    let notes = json!({ "far": script(steps), "sifter": script(json!([report(json!({ "outcome": "done", "report": {}, "taken_out": [] }))])) });
    let step = cope_gate::engine::start(&w.shared, "sifted", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = cope_gate::engine::wait(&w.shared, &step).unwrap();
    let id = ended["sessions"]["far"].as_str().unwrap_or_else(|| panic!("{role} was not started: {ended}")).to_string();
    let cause = lock(&w.shared).session(&id).unwrap().cause.clone().unwrap_or_default();
    (id, cause)
}

/// One call of the Orc's, as the Orc makes it: the reply, and whether it was refused.
fn orc(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("answered")["result"].clone();
    (serde_json::from_str(reply["content"][0]["text"].as_str().unwrap()).unwrap(), reply["isError"] == true)
}

/// A report in the shape the far-reader asks for.
fn done() -> Value {
    report(json!({ "outcome": "done", "answer": "a", "facts": [], "not_found": [], "second_hand": "all of it is at second hand" }))
}

/// Two searches and three page reads, mixed, in this order.
fn five_steps() -> Value {
    json!([
        { "search": "Rust 1.80 release notes" },
        { "read_page": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/" },
        { "read_page": "https://releases.rs/docs/1.80.0/" },
        { "search": "LazyLock stabilised" },
        { "read_page": "https://doc.rust-lang.org/std/sync/struct.LazyLock.html" },
    ])
}

/// The same, as the Orc's tool is to hand them back.
fn five_read_back() -> Value {
    json!([
        { "search": "Rust 1.80 release notes" },
        { "page": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/" },
        { "page": "https://releases.rs/docs/1.80.0/" },
        { "search": "LazyLock stabilised" },
        { "page": "https://doc.rust-lang.org/std/sync/struct.LazyLock.html" },
    ])
}

fn with_report(steps: Value) -> Value {
    let mut all = steps.as_array().unwrap().clone();
    all.push(done());
    json!(all)
}

// shows: dispatcher:starts-the-playbooks-runners, ledger:keeps-every-entry
#[test]
fn two_searches_and_three_page_reads_are_read_back_in_order_through_the_orcs_tool_for_a_runners_record() {
    let w = world_with("research-record", json!({ names::INTERNET: true }));
    let (id, cause) = run_screened(&w, "far-reader", with_report(five_steps()));
    assert_eq!(cause, "the report was accepted");
    let (reply, refused) = orc(&w, "runner_record", json!({ "session": id }));
    assert!(!refused, "{reply}");
    assert_eq!(reply["searches_and_pages_read"], five_read_back(), "{reply}");
    // They are in the record itself, in the order they happened, each with its words or its address.
    let kept: Vec<Value> = w.entries().into_iter().filter(|e| e["session"] == id.as_str() && (e["kind"] == kinds::SEARCH_MADE || e["kind"] == kinds::PAGE_READ)).map(|e| e["body"].clone()).collect();
    assert_eq!(kept, vec![
        json!({ "tool": "WebSearch", "words": "Rust 1.80 release notes" }),
        json!({ "tool": "WebFetch", "address": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/" }),
        json!({ "tool": "WebFetch", "address": "https://releases.rs/docs/1.80.0/" }),
        json!({ "tool": "WebSearch", "words": "LazyLock stabilised" }),
        json!({ "tool": "WebFetch", "address": "https://doc.rust-lang.org/std/sync/struct.LazyLock.html" }),
    ]);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_runner_given_only_the_search_tool_has_its_searches_kept_too() {
    let w = world_with("research-record-searcher", json!({ names::INTERNET: true }));
    let (id, cause) = run_screened(&w, "searcher", json!([{ "search": "first words" }, { "search": "second words" }, report(json!({ "outcome": "done" }))]));
    assert_eq!(cause, "the report was accepted");
    let (reply, _) = orc(&w, "runner_record", json!({ "session": id }));
    assert_eq!(reply["searches_and_pages_read"], json!([{ "search": "first words" }, { "search": "second words" }]), "{reply}");
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_runner_given_no_tool_of_the_program_has_none_written_and_its_record_says_none() {
    let w = world_with("research-record-none", json!({ names::INTERNET: true }));
    // Its output carries a search and a page read all the same; it was given no such tool, so none is kept.
    let (id, cause) = w.run("reporter", None, None, json!([{ "search": "words" }, { "read_page": "https://example.com/" }, report(json!({ "outcome": "done" }))]));
    assert_eq!(cause, "the report was accepted");
    assert!(w.kept(&id, kinds::SEARCH_MADE).is_empty() && w.kept(&id, kinds::PAGE_READ).is_empty());
    let (reply, _) = orc(&w, "runner_record", json!({ "session": id }));
    assert_eq!(reply["searches_and_pages_read"], json!([]), "{reply}");
}

/// The lines the real program printed in the trial behind a real Gate ("the research record", runs B1 and B2), word
/// for word for the call, as a tool use in an assistant message.
#[test]
fn the_reading_of_a_line_takes_the_words_and_the_address_as_the_real_program_prints_them() {
    let line = |name: &str, input: Value| json!({ "type": "assistant", "message": { "role": "assistant", "content": [{ "type": "text", "text": "Let me look." }, { "type": "tool_use", "id": "toolu_01", "name": name, "input": input }] } });
    let search = line("WebSearch", json!({ "query": "Rust 1.80 release notes", "mode": "standard" }));
    assert_eq!(cope_gate::research::read(&search), vec![json!({ "tool": "WebSearch", "words": "Rust 1.80 release notes" })]);
    let page = line("WebFetch", json!({ "url": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/", "prompt": "Quote the first two sentences of the article body word for word, then list every heading." }));
    assert_eq!(cope_gate::research::read(&page), vec![json!({ "tool": "WebFetch", "address": "https://blog.rust-lang.org/2024/07/25/Rust-1.80.0/" })]);
    // Not an assistant line, or a tool of the Gate's: nothing.
    assert!(cope_gate::research::read(&json!({ "type": "user", "message": search["message"] })).is_empty());
    assert!(cope_gate::research::read(&line("mcp__gate__report", json!({ "report": {} }))).is_empty());
    // Two in one message, in their order.
    let both = json!({ "type": "assistant", "message": { "content": [
        { "type": "tool_use", "name": "WebFetch", "input": { "url": "https://a.example/" } },
        { "type": "tool_use", "name": "WebSearch", "input": { "query": "b" } },
    ] } });
    assert_eq!(cope_gate::research::read(&both), vec![json!({ "tool": "WebFetch", "address": "https://a.example/" }), json!({ "tool": "WebSearch", "words": "b" })]);
}
