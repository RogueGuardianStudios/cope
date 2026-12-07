//! A stand-in for the agent host, for checks and for trying a PlayBook's roles against the Gate.
//!
//! The Dispatcher starts it exactly as it starts the real host, with the same arguments. Where the real host
//! has a model decide what to do, this follows a script written into the task itself, between `<<<standin` and
//! `standin>>>`: a JSON list of steps. So a check can say "start this role, have it make these calls, then
//! report", and see what the Gate recorded and refused. It costs nothing and does the same thing every time.
//!
//! The steps:
//!   {"call": "read", "args": {"path": "src/a.txt"}}   call one of the Gate's tools
//!   {"report": {"outcome": "done"}}                    hand in a report
//!   {"sleep_ms": 500}                                  wait
//!   {"list_tools_as": ["mcp__gate__read"]}             say it has these tools, whatever it was offered; without
//!                                                      it, it lists the names after `--tools` and the Gate's
//!   {"on_resume": [ ...steps... ]}                     what to do if this session is resumed later
//!   {"cannot_be_taken_up": true}                       be a session that cannot be resumed: resumed later, it says
//!                                                      on its error output that it found no such session and ends
//!                                                      with exit code 1, before its session begins
//!   {"exit": 3}                                        end now, with this code
//!   {"if_task_has": "text", "then": [...], "else": [...]}   steps chosen by what its task says
//!   {"keep_start_in": "C:/a/file.json"}                keep in this file what it was started with, the
//!                                                      instructions file's text and the input's among it
//!   {"use_program_tool": "WebSearch"}                  say it uses one of the program's own tools, in the shape
//!                                                      the real host prints it; nothing is reached
//!   {"search": "the words"}                            say it searches for these words with the program's search
//!                                                      tool, as the real host prints it; nothing is reached
//!   {"read_page": "https://...", "asking": "..."}      say it reads the page at this address with the program's
//!                                                      page reader, as the real host prints it; nothing is reached
//!
//! It takes its task in two forms. The present one: the task is the word after `-p`. The new one, which is the
//! form the real host takes: `-p` with no task after it, the task on standard input, and the instructions named
//! as a file after `--system-prompt-file` and not carried on the start line. The script is looked for in the
//! task wherever the task came from.
//!
//! It reaches the Gate the way the real host does: over HTTP, with the session's secret, from the configuration
//! it is given. It has no other way in.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

struct Reach {
    host: String,
    path: String,
    auth: String,
}

fn reach(config: &str) -> Option<Reach> {
    let v: Value = serde_json::from_str(config).ok()?;
    let server = v["mcpServers"].as_object()?.values().next()?;
    let rest = server["url"].as_str()?.strip_prefix("http://")?;
    let (host, path) = rest.split_once('/')?;
    Some(Reach { host: host.to_string(), path: format!("/{path}"), auth: server["headers"]["Authorization"].as_str().unwrap_or("").to_string() })
}

/// One message to the Gate, and its answer.
fn ask(r: &Reach, id: u64, method: &str, params: Value) -> Result<Value, String> {
    let body = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string();
    let mut s = TcpStream::connect(&r.host).map_err(|e| format!("the Gate could not be reached: {e}"))?;
    write!(s, "POST {} HTTP/1.1\r\nHost: {}\r\nAuthorization: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", r.path, r.host, r.auth, body.len()).map_err(|e| e.to_string())?;
    // The answer is read to the length it says it has. The Gate keeps a connection open for the next request, so
    // waiting for it to close would be waiting for ever.
    let mut head = Vec::new();
    let mut b = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if s.read(&mut b).map_err(|e| e.to_string())? == 0 {
            return Err("the Gate closed the connection before it answered".into());
        }
        head.push(b[0]);
    }
    let head = String::from_utf8_lossy(&head).to_string();
    if !head.starts_with("HTTP/1.1 200") {
        return Err(format!("the Gate answered {}", head.lines().next().unwrap_or("")));
    }
    let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse::<usize>().ok())).unwrap_or(0);
    let mut reply = vec![0u8; len];
    s.read_exact(&mut reply).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_slice(&reply).map_err(|e| format!("the Gate's answer could not be read: {e}"))?;
    match v.get("error") {
        Some(e) => Err(e.to_string()),
        None => Ok(v["result"].clone()),
    }
}

fn say(v: Value) {
    println!("{v}");
    let _ = std::io::stdout().flush();
}

/// A use of one of the program's own tools, as the real host prints it on its output: an assistant message holding
/// a tool use, with its name and what it was given. Nothing is reached.
fn program_tool_use(turn: u64, name: &str, input: Value) -> Value {
    json!({ "type": "assistant", "message": { "role": "assistant", "content": [{ "type": "tool_use", "id": format!("toolu_standin_{turn}"), "name": name, "input": input }] } })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("version") {
        println!("{}", cope_gate::version_line());
        return;
    }
    let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let (true, Some(config)) = (args.iter().any(|a| a == "-p"), after("--mcp-config")) else {
        eprintln!("usage: standin-host version | standin-host -p [<task>] --mcp-config <json> [--system-prompt-file <file>] [--resume <session>]   (with no task after -p, the task is read from standard input)");
        std::process::exit(2);
    };
    // The task: after `-p` in the present form. In the new form nothing of the task is on the start line: `-p` is
    // the last word or is followed by another option, and the task is everything that comes on standard input.
    let on_the_line = after("-p").filter(|word| !word.starts_with("--"));
    let came_in: Option<String> = on_the_line.is_none().then(|| {
        let mut bytes = Vec::new();
        let _ = std::io::stdin().read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).to_string()
    });
    let prompt = on_the_line.or(came_in.clone()).unwrap_or_default();
    let began = Instant::now();
    let resumed = after("--resume");
    let session = resumed.clone().unwrap_or_else(|| format!("standin-{}-{}", std::process::id(), cope_gate::clock::now_secs()));
    let memory = std::env::temp_dir().join(format!("cope-standin-{session}.json"));

    // The script: in the task, or for a session that is resumed, what the first run said to do then.
    let written: Option<Value> = prompt.split_once("<<<standin").and_then(|(_, rest)| rest.split_once("standin>>>")).and_then(|(script, _)| serde_json::from_str(script.trim()).ok());
    let kept: Option<Value> = resumed.as_ref().and_then(|_| std::fs::read_to_string(&memory).ok()).and_then(|t| serde_json::from_str(&t).ok());
    // A session that cannot be taken up, resumed, ends as the real host does when it finds no session by that name:
    // with words on its error output and an exit code, before its session begins.
    if written.is_none() && kept.as_ref().is_some_and(|k| k["cannot_be_taken_up"] == true) {
        eprintln!("No conversation found with session ID: {}", resumed.as_deref().unwrap_or(""));
        std::process::exit(1);
    }
    let steps: Vec<Value> = match (written, &resumed) {
        (Some(Value::Array(steps)), _) => steps,
        (_, Some(_)) => kept.and_then(|k| serde_json::from_value(k).ok()).unwrap_or_default(),
        _ => Vec::new(),
    };
    // Steps chosen by what the task says, so that a stand-in can answer differently to what it is given. The
    // script itself is left out of what is looked at, or a word it tests for would always be found.
    let told = match (prompt.find("<<<standin"), prompt.find("standin>>>")) {
        (Some(a), Some(b)) if a < b => format!("{}{}", &prompt[..a], &prompt[b + "standin>>>".len()..]),
        _ => prompt.clone(),
    };
    let steps: Vec<Value> = steps.into_iter().flat_map(|s| match s["if_task_has"].as_str() {
        Some(text) => s[if told.contains(text) { "then" } else { "else" }].as_array().cloned().unwrap_or_default(),
        None => vec![s],
    }).collect();
    if let Some(later) = steps.iter().find_map(|s| s.get("on_resume")) {
        let _ = std::fs::write(&memory, later.to_string());
    }
    if steps.iter().any(|s| s["cannot_be_taken_up"] == true) {
        let _ = std::fs::write(&memory, json!({ "cannot_be_taken_up": true }).to_string());
    }
    // What it was started with, kept where the script says, so a check can read how the Gate started it: the
    // start line word for word, the file it was pointed at and whether it could read it (both null where it was
    // pointed at none), and the length of the input, counted in characters (null where the input was not read,
    // which is the present form). With them, what the file held and what came in on the input, word for word (null
    // where there was no file, it could not be read, or nothing was read from the input), so a check can read them
    // before the Gate removes the file.
    if let Some(place) = steps.iter().find_map(|s| s["keep_start_in"].as_str()) {
        let pointed_at = after("--system-prompt-file");
        let held = pointed_at.as_ref().and_then(|file| std::fs::read_to_string(file).ok());
        let read = pointed_at.as_ref().map(|file| std::fs::read(file).is_ok());
        let kept = json!({ "start_line": &args[1..], "instructions_file": pointed_at, "instructions_file_read": read, "instructions_text": held, "input_length": came_in.as_ref().map(|text| text.chars().count()), "input_text": &came_in });
        let _ = std::fs::write(place, kept.to_string());
    }

    let Some(r) = reach(&config) else {
        eprintln!("standin-host: the configuration names no Gate to reach");
        std::process::exit(2);
    };
    let mut n = 0;
    let mut id = || { n += 1; n };
    let _ = ask(&r, id(), "initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "standin-host", "version": "0" } }));
    // A session the Gate holds nothing for is offered nothing, and says so, as the real host does.
    let offered: Vec<Value> = ask(&r, id(), "tools/list", json!({})).ok().and_then(|v| v["tools"].as_array().cloned()).unwrap_or_default();
    // The program's own tools switched on after `--tools`, as the real host lists them: by their names, before the
    // Gate's. None where the flag is empty.
    let mut listed: Vec<String> = after("--tools").unwrap_or_default().split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect();
    listed.extend(offered.iter().filter_map(|t| t["name"].as_str()).map(|t| format!("mcp__gate__{t}")));
    if let Some(other) = steps.iter().find_map(|s| s["list_tools_as"].as_array()) {
        listed = other.iter().filter_map(|t| t.as_str().map(String::from)).collect();
    }
    say(json!({ "type": "system", "subtype": "init", "session_id": session, "tools": listed, "resumed": resumed.is_some() }));

    let mut turns = 0;
    for step in &steps {
        if let Some(ms) = step["sleep_ms"].as_u64() {
            std::thread::sleep(Duration::from_millis(ms));
        } else if let Some(name) = step["use_program_tool"].as_str() {
            // As the real host prints a use of one of its own tools: an assistant message holding a tool use.
            turns += 1;
            say(program_tool_use(turns, name, json!({})));
        } else if let Some(words) = step["search"].as_str() {
            // A search, with what the real host was seen to give its search tool behind a real Gate.
            turns += 1;
            say(program_tool_use(turns, "WebSearch", json!({ "query": words, "mode": "standard" })));
        } else if let Some(address) = step["read_page"].as_str() {
            // A page read, with what the real host was seen to give its page reader: the address and a question.
            turns += 1;
            let asking = step["asking"].as_str().unwrap_or("What does this page say?");
            say(program_tool_use(turns, "WebFetch", json!({ "url": address, "prompt": asking })));
        } else if let Some(code) = step["exit"].as_i64() {
            std::process::exit(code as i32);
        } else if step.get("call").is_some() || step.get("report").is_some() {
            let (name, arguments) = match step.get("report") {
                Some(report) => ("report".to_string(), json!({ "report": report })),
                None => (step["call"].as_str().unwrap_or("").to_string(), step.get("args").cloned().unwrap_or(json!({}))),
            };
            turns += 1;
            let reply = ask(&r, id(), "tools/call", json!({ "name": name, "arguments": arguments }));
            let shown = match &reply {
                Ok(v) => serde_json::from_str::<Value>(v["content"][0]["text"].as_str().unwrap_or("null")).unwrap_or(Value::Null),
                Err(e) => json!({ "could_not_be_asked": e }),
            };
            say(json!({ "type": "assistant", "called": name, "reply": shown }));
        }
    }
    say(json!({ "type": "result", "subtype": "success", "session_id": session, "usage": { "input_tokens": 0, "output_tokens": 0 }, "total_cost_usd": 0.0, "num_turns": turns, "duration_ms": began.elapsed().as_millis() as u64 }));
}
