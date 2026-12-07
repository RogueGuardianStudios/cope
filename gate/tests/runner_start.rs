//! How a Runner is started (spec 07, A1): a short start line that holds neither the role, the memory nor the task;
//! the Runner's one file, role on top and memory under it, named on the line for the Claude program to load; the
//! task on the program's input. With the stand-in agent host, which keeps what it was started with.

mod common;
use common::world::*;
use cope_gate::dispatch;
use cope_gate::gate::lock;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The Runner PlayBook as it is kept in this repository.
fn runner_book() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("runner")
}

/// Every role card under the Runner PlayBook, read from the folder: each card whose front matter says it is a Role,
/// by the name its front matter gives.
fn role_cards(book: &Path) -> Vec<String> {
    let mut roles = Vec::new();
    for dir in std::fs::read_dir(book).unwrap().flatten().filter(|e| e.path().is_dir()) {
        for card in std::fs::read_dir(dir.path()).unwrap().flatten() {
            let text = std::fs::read_to_string(card.path()).unwrap_or_default();
            let Some(front) = text.strip_prefix("---").and_then(|t| t.split("\n---").next()) else { continue };
            if !front.lines().any(|l| l.trim() == "type: Role") {
                continue;
            }
            if let Some(name) = front.lines().find_map(|l| l.strip_prefix("role:")) {
                roles.push(name.trim().to_string());
            }
        }
    }
    roles.sort();
    roles
}

/// A folder of this test's own for what the stand-in keeps.
fn kept_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cope-runner-start-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// What the stand-in kept of how it was started.
fn kept(at: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(at).unwrap_or_else(|e| panic!("nothing kept at {}: {e}", at.display()))).unwrap()
}

/// A task of more than `length` characters: the script first, then words, then a mark that ends it.
fn long_task(steps: &Value, length: usize) -> String {
    let mut task = format!("Follow this. <<<standin {steps} standin>>>\n\n");
    while task.len() < length {
        task.push_str("The plan goes on at length here. ");
    }
    task.push_str("END-OF-THE-LONG-TASK");
    task
}

fn start_on(w: &World, role: &str, ticket: Option<&str>, of: Option<&str>, task: &str) -> String {
    let asked = dispatch::Ask { role, ticket, question: Some(task), worktree_of: of, pointers: None, hand_in: None, one_tier_up: false };
    dispatch::start(&w.shared, &asked).unwrap_or_else(|e| panic!("{role} was not started: {e}"))["session"].as_str().unwrap().to_string()
}

/// Start `role` in its slot of the first of the PlayBook's patterns that has a slot for it, on `task`, and wait for the
/// step to end. The session started in that slot.
fn start_in_its_pattern(w: &World, book: &Path, role: &str, task: &str) -> String {
    let found = cope_gate::engine::names(book).into_iter().find_map(|name| {
        let def = cope_gate::engine::read_file(book, &name).ok()?;
        let slot = def["slots"].as_object()?.iter().find(|(_, s)| s["role"] == role)?.0.clone();
        Some((name, slot))
    });
    let (pattern, slot) = found.unwrap_or_else(|| panic!("no pattern of the PlayBook has a slot for {role}"));
    let step = cope_gate::engine::start(&w.shared, &pattern, None, None, &json!({ slot.clone(): task }), &[]).unwrap_or_else(|e| panic!("{role} was not started through {pattern}: {e}"))["step"].as_str().unwrap().to_string();
    let ended = cope_gate::engine::wait(&w.shared, &step).unwrap();
    ended["sessions"][&slot].as_str().unwrap_or_else(|| panic!("{role} was not started in {slot}: {ended}")).to_string()
}

fn line(kept: &Value) -> String {
    kept["start_line"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect::<Vec<_>>().join(" ")
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn every_role_of_the_runner_playbook_is_started_by_a_short_line_with_its_file_named_and_its_task_on_the_input() {
    let book = runner_book();
    let roles = role_cards(&book);
    assert!(roles.len() >= 10 && roles.contains(&"builder".to_string()), "the role cards were read from the folder: {roles:?}");
    // The Internet allowed, so that a role whose card names a tool of the Claude program's own may be started; and a
    // made-up machine, so that a role that reads the machine is given a made-up place and not the real drives.
    let dir = kept_dir("every-role");
    let machine = dir.join("machine");
    std::fs::create_dir_all(&machine).unwrap();
    let w = world_on_machine("start-every-role", json!({ "playbook": book, cope_gate::names::INTERNET: true }), &[machine]);
    let ticket = w.ticket(HOST, &["version"]);

    // The builder first, since the roles that work in another's worktree are started in its.
    let mut order: Vec<String> = roles.iter().filter(|r| *r == "builder").cloned().collect();
    order.extend(roles.iter().filter(|r| *r != "builder").cloned());
    let mut builder = None;
    for role in &order {
        let at = dir.join(format!("{role}.json"));
        let task = long_task(&json!([{ "keep_start_in": at }, { "exit": 0 }]), 120_500);
        assert!(task.chars().count() > 120_000);
        // What the role needs and where it works is read from its card, as the Gate reads it.
        let card = cope_gate::playbook::load(&book, role).unwrap();
        let ticket = card.needs.iter().any(|n| n == "ticket").then_some(ticket.as_str());
        let of = (card.worktree == "shared").then(|| builder.clone().expect("the builder was started first"));
        // A role whose card names a tool of the Claude program's own is started only through a pattern that screens
        // its report: it is started in its slot of the PlayBook's pattern that has one for it.
        let id = if card.program_tools.is_empty() { start_on(&w, role, ticket, of.as_deref(), &task) } else { start_in_its_pattern(&w, &book, role, &task) };
        if role == "builder" {
            builder = Some(id.clone());
        }
        w.ended(&id);
        let k = kept(&at);
        let started = line(&k);
        let told = lock(&w.shared).session(&id).unwrap().system.clone();
        let role_words: String = card.guidance.trim_end().chars().rev().take(60).collect::<Vec<_>>().into_iter().rev().collect();

        // The line is short, and holds neither the role, the memory nor the task.
        assert!(started.chars().count() < 2_000, "{role}: the start line is {} characters", started.chars().count());
        for not_there in ["END-OF-THE-LONG-TASK", "The plan goes on at length", "<<<standin", "# Your memory", "# What every role holds to", role_words.as_str()] {
            assert!(!started.contains(not_there), "{role}: the start line holds {not_there:?}: {started}");
        }
        assert!(!k["start_line"].as_array().unwrap().contains(&json!("--system-prompt")), "{role}: the instructions are not carried on the line");
        // The Claude program is pointed at the one file, which was there to be read, and holds what the Gate made.
        assert!(k["instructions_file"].is_string(), "{role}: {k}");
        assert_eq!(k["instructions_file_read"], true, "{role}");
        assert_eq!(k["instructions_text"], json!(told), "{role}: the file holds the role and the memory the Gate made");
        // The task came in on the input, whole.
        assert!(k["input_length"].as_u64().unwrap() > 120_000, "{role}: {}", k["input_length"]);
        assert!(k["input_text"].as_str().unwrap().contains(&task), "{role}: the whole task came in on the input");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn the_start_line_for_a_task_of_100_characters_and_one_of_120000_differ_only_by_the_lengths_of_paths() {
    let w = world_with("start-short-long", json!({ "playbook": runner_book() }));
    // The stand-in starts in the Gate's folder for Runners, so a file named there needs no long path.
    let script = |file: &str| json!([{ "keep_start_in": file }, { "exit": 0 }]);
    let mut short = format!("<<<standin {} standin>>>", script("s.json"));
    while short.len() < 100 {
        short.push('.');
    }
    assert_eq!(short.chars().count(), 100);
    let long = long_task(&script("l.json"), 120_000);
    let seat = w.project.join(".cope").join("seat");
    let a = start_on(&w, "finder", None, None, &short);
    w.ended(&a);
    let b = start_on(&w, "finder", None, None, &long);
    w.ended(&b);
    let (a, b) = (kept(&seat.join("s.json")), kept(&seat.join("l.json")));

    // Each line with its instructions file and its way to the Gate set aside: the way to the Gate carries the
    // session's secret, which is a different one each time and the same length.
    let without = |k: &Value| -> Vec<String> {
        k["start_line"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).map(|w| {
            if Some(w.as_str()) == k["instructions_file"].as_str() {
                "<the file>".to_string()
            } else if let Some(mut reach) = serde_json::from_str::<Value>(&w).ok().filter(|v| v.get("mcpServers").is_some()) {
                reach["mcpServers"]["gate"]["headers"]["Authorization"] = json!("<the secret>");
                reach.to_string()
            } else {
                w
            }
        }).collect()
    };
    assert_eq!(without(&a), without(&b), "the same line, word for word, but for the paths");
    let length = |k: &Value| line(k).chars().count() as i64;
    let path = |k: &Value| k["instructions_file"].as_str().unwrap().chars().count() as i64;
    assert_eq!(length(&b) - length(&a), path(&b) - path(&a), "the lengths differ by the paths' lengths and nothing else");
    assert!(b["input_length"].as_u64().unwrap() > a["input_length"].as_u64().unwrap() + 119_000);
}

// shows: guidance:memory-file
#[test]
fn the_runners_one_file_holds_its_role_on_top_and_its_memory_under_it() {
    // A project that holds C++, so the builder's memory has a WorkBook's part in it under the role.
    let kept_books = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("workbooks");
    let book = runner_book();
    let w = world_with("start-one-file", json!({ "playbook": book, "guidance": [kept_books] }));
    std::fs::write(w.project.join("src").join("engine.cpp"), "// c++\n").unwrap();
    cope_gate::git::run(&w.project, &["add", "-A"]).unwrap();
    cope_gate::git::run(&w.project, &["commit", "-q", "-m", "c++"]).unwrap();
    let dir = kept_dir("one-file");
    let at = dir.join("builder.json");
    let ticket = w.ticket(HOST, &["version"]);
    let id = start_on(&w, "builder", Some(&ticket), None, &long_task(&json!([{ "keep_start_in": at }, { "exit": 0 }]), 100));
    w.ended(&id);
    let held = kept(&at)["instructions_text"].as_str().unwrap().to_string();
    let card = cope_gate::playbook::load(&book, "builder").unwrap();
    // The role on top: what every role holds to, then the builder's own card.
    assert!(held.starts_with("# What every role holds to"), "the file begins with the role: {}", &held[..200.min(held.len())]);
    assert!(held.starts_with(card.guidance.trim_end()), "the role's words, whole, on top");
    // The memory under it: the Gate's word that this is the Runner's memory, then what its WorkBooks gave.
    let memory = held.find("# Your memory\n\nYou began with no memory.").expect("the memory is in the same file");
    assert!(memory >= card.guidance.len(), "under the role, not above it");
    let workbook = held.find("# From the cpp WorkBook").expect("a WorkBook's part, from the memory");
    assert!(memory < workbook, "the WorkBook's part is in the memory, under the role");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The way from a Runner's root to a file of the project, as a path relative to that root.
fn from_root(project: &Path, root: &Path, file: &Path) -> String {
    let exact = |p: &Path| cope_gate::paths::plain(&std::fs::canonicalize(p).unwrap());
    let (project, root, file) = (exact(project), exact(root), exact(file));
    let up = root.strip_prefix(&project).map(|r| r.components().count()).unwrap();
    let rel = file.strip_prefix(&project).unwrap().to_string_lossy().replace('\\', "/");
    format!("{}{rel}", "../".repeat(up))
}

// shows: guard:checks-then-carries-out
#[test]
fn no_runner_can_read_or_write_the_runners_file_through_the_gates_tools() {
    let w = world("start-file-out-of-reach");
    let dir = kept_dir("out-of-reach");
    let at = dir.join("a.json");
    let ticket = w.ticket(HOST, &["version"]);
    // One Runner at work, whose file is there while it works.
    let a = w.start("builder", Some(&ticket), None, json!([{ "keep_start_in": at }, { "sleep_ms": 6000 }, report(json!({ "outcome": "done", "files_changed": [] }))]));
    let end = Instant::now() + Duration::from_secs(20);
    while !at.is_file() {
        assert!(Instant::now() < end, "it never began");
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(200));
    let file = PathBuf::from(kept(&at)["instructions_file"].as_str().unwrap());
    let held = std::fs::read_to_string(&file).unwrap();

    // A Runner whose root is the project, and one in a worktree of its own: each is aimed at the file every way it has.
    let root_of = |id: &str| PathBuf::from(w.kept(id, cope_gate::names::kinds::TASK)[0]["root"].as_str().unwrap());
    let from_project = from_root(&w.project, &w.project, &file);
    let parent = |p: &str| p.rsplit_once('/').unwrap().0.to_string();
    let reader = w.start("reader", None, None, json!([
        read(&from_project),
        { "call": "list", "args": { "path": parent(&from_project) } },
        { "call": "search", "args": { "path": parent(&from_project), "query": "memory", "kind": "content" } },
        report(json!({ "outcome": "done" })),
    ]));
    w.ended(&reader);
    // Every builder's worktree is as deep in the project as the next, and is known once one is made: the way from
    // one is the way from all.
    let probe = w.start("builder", Some(&ticket), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    w.ended(&probe);
    let theirs = from_root(&w.project, &root_of(&probe), &file);
    assert!(theirs.starts_with("../"), "{theirs}");
    let tries = json!([
        read(&theirs),
        write(&theirs, "taken over\n"),
        { "call": "edit", "args": { "path": theirs, "old": "# Your memory", "new": "# Not yours" } },
        { "call": "delete", "args": { "path": theirs } },
        { "call": "move", "args": { "from": theirs, "to": "src/stolen.md" } },
        report(json!({ "outcome": "done", "files_changed": [] })),
    ]);
    let other = w.start("builder", Some(&ticket), None, tries);
    w.ended(&other);
    assert_eq!(from_root(&w.project, &root_of(&other), &file), theirs);

    // Reading, writing, editing, deleting and moving it are refused. A listing or a search of where it is shows
    // nothing of it.
    let name = file.file_name().unwrap().to_string_lossy().to_string();
    for (id, refused) in [(&reader, 1), (&other, 5)] {
        assert_eq!(w.kept(id, cope_gate::names::kinds::REFUSAL).len(), refused, "{id}: {:?}", w.kept(id, cope_gate::names::kinds::RESULT));
        for result in w.kept(id, cope_gate::names::kinds::RESULT) {
            let said = result.to_string();
            assert!(!said.contains(&name) && !said.contains("You began with no memory"), "{id} was shown the file: {said}");
        }
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), held, "the file is as the Gate wrote it");
    assert!(!w.project.join("src").join("stolen.md").exists());
    w.ended(&a);
    let _ = std::fs::remove_dir_all(&dir);
}

// shows: starting-state:resumed-session
#[test]
fn a_resumed_session_is_started_the_same_way_and_still_has_its_instructions_named() {
    let w = world_with("start-resumed", json!({ "playbook": runner_book() }));
    let dir = kept_dir("resumed");
    let (first, again) = (dir.join("first.json"), dir.join("again.json"));
    let task = long_task(&json!([{ "keep_start_in": first }, { "on_resume": [{ "keep_start_in": again }, { "exit": 0 }] }, { "exit": 0 }]), 120_000);
    let id = start_on(&w, "finder", None, None, &task);
    w.ended(&id);
    let host = lock(&w.shared).session(&id).unwrap().host_session.clone().unwrap();

    let resumed = dispatch::resume_session(&w.shared, &id, "Carry on from where you were, and hand in your report.").unwrap();
    let later = resumed["session"].as_str().unwrap().to_string();
    w.ended(&later);
    let (a, b) = (kept(&first), kept(&again));
    let words: Vec<&str> = b["start_line"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    let at = words.iter().position(|w| *w == "--resume").expect("it is started as a session carried on");
    assert_eq!(words[at + 1], host, "the host's own session");
    assert!(b["instructions_file"].is_string(), "its instructions are still named: {b}");
    assert_eq!(b["instructions_file_read"], true);
    assert_eq!(b["instructions_text"], a["instructions_text"], "the same instructions it began with");
    assert_eq!(b["input_text"], "Carry on from where you were, and hand in your report.", "what it is told goes in on the input");
    assert!(!line(&b).contains("Carry on"), "and not on the line");
    assert!(line(&b).chars().count() < 2_000);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Where a session's one file is while it is kept.
fn file_of(w: &World, id: &str) -> PathBuf {
    w.project.join(".cope").join("seat").join(dispatch::memory_name(id))
}

/// Wait until none of these files is there, or say which still are.
fn gone(files: &[PathBuf]) -> Result<(), Vec<PathBuf>> {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let left: Vec<PathBuf> = files.iter().filter(|f| f.exists()).cloned().collect();
        if left.is_empty() {
            return Ok(());
        }
        if Instant::now() > end {
            return Err(left);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The sessions started on a ticket, in the order they were started.
fn sessions_on(w: &World, ticket: &str) -> Vec<String> {
    w.entries().into_iter().filter(|e| e["kind"] == cope_gate::names::kinds::TASK && e["body"]["ticket"] == ticket).map(|e| e["session"].as_str().unwrap().to_string()).collect()
}

/// The notes that have each slot of the test PlayBook's build pattern play its part, on a check that passes.
fn build_notes() -> Value {
    let script = |steps: Value| format!("<<<standin {steps} standin>>>");
    json!({
        "builder": script(json!([write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))])),
        "checker": script(json!([{ "call": "run", "args": { "program": HOST, "args": ["version"] } }, report(json!({ "outcome": "ran" }))])),
        "reviewer": script(json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))])),
    })
}

// shows: guidance:memory-file
#[test]
fn a_runners_file_is_kept_while_the_gate_can_take_its_session_up_and_goes_when_its_step_has_ended() {
    let w = world("start-closed-for-good-step");
    // Ended, outside a step, on a ticket that has not landed: the Gate can still take it up, so its file stays.
    let open = w.ticket(HOST, &["version"]);
    let (id, _) = w.run("builder", Some(&open), None, json!([report(json!({ "outcome": "done", "files_changed": [] }))]));
    std::thread::sleep(Duration::from_millis(300));
    assert!(file_of(&w, &id).is_file(), "the session has ended and can be taken up again: its file is kept");
    let resumed = dispatch::resume_session(&w.shared, &id, "Carry on. <<<standin [{\"report\": {\"outcome\": \"done\", \"files_changed\": []}}] standin>>>").unwrap();
    assert_eq!(w.ended(resumed["session"].as_str().unwrap()), "the report was accepted");

    // A step that has ended, here by landing its ticket: every file of every session it started goes.
    let t = w.ticket(HOST, &["version"]);
    let step = cope_gate::engine::start(&w.shared, "build", Some(&t), None, &build_notes(), &[]).unwrap()["step"].as_str().unwrap().to_string();
    assert_eq!(cope_gate::engine::wait(&w.shared, &step).unwrap()["outcome"], "landed");
    let started = sessions_on(&w, &t);
    assert_eq!(started.len(), 3, "a builder, a checker and a reviewer: {started:?}");
    if let Err(left) = gone(&started.iter().map(|s| file_of(&w, s)).collect::<Vec<_>>()) {
        panic!("closed for good, and still there: {left:?}");
    }
    // The one outside the step is not touched by the step's end.
    assert!(file_of(&w, &id).is_file());
}

// shows: guidance:memory-file
#[test]
fn a_runners_file_goes_once_its_ticket_has_landed_outside_a_step() {
    let w = world("start-closed-for-good-landed");
    let t = w.ticket(HOST, &["version"]);
    let (b, _) = w.run("builder", Some(&t), None, json!([write("src/made.txt", "right\n"), report(json!({ "outcome": "done", "files_changed": ["src/made.txt"] }))]));
    let (c, _) = w.run("checker", Some(&t), Some(&b), json!([{ "call": "run", "args": { "program": HOST, "args": ["version"] } }, report(json!({ "outcome": "ran" }))]));
    let (r, _) = w.run("ticket-reviewer", Some(&t), Some(&b), json!([report(json!({ "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" }))]));
    let files: Vec<PathBuf> = [&b, &c, &r].iter().map(|s| file_of(&w, s)).collect();
    assert!(files.iter().all(|f| f.is_file()), "before the ticket lands, each can be taken up again");
    cope_gate::land::land(&w.shared, &t, &b, &c, &r).unwrap();
    // A Runner started, or ending, after the landing: by then the files of the landed ticket's sessions are gone.
    let (other, _) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done" }))]));
    if let Err(left) = gone(&files) {
        panic!("its ticket has landed, and they are still there: {left:?}");
    }
    assert!(file_of(&w, &other).is_file(), "a Runner with no ticket and no step keeps its file");
}

// shows: guidance:memory-file, starting-state:read-back-after-restart
#[test]
fn a_start_of_the_gate_removes_every_runners_file_left_over() {
    let w = world("start-closed-for-good-restart");
    let (id, _) = w.run("reporter", None, None, json!([report(json!({ "outcome": "done" }))]));
    let left = file_of(&w, &id);
    assert!(left.is_file());
    // One left by a Gate that stopped, from a session this Gate never knew.
    let stray = file_of(&w, "finder-99999");
    std::fs::write(&stray, "left over").unwrap();
    // Something else of the Gate's in the same folder is not a Runner's file, and is left alone.
    let other = w.project.join(".cope").join("seat").join("notes.json");
    std::fs::write(&other, "{}").unwrap();
    let mut later = cope_gate::gate::Gate::new(cope_gate::ledger::Ledger::open(&w.project.join(".cope").join("gate")).unwrap(), w.project.clone(), json!({ "machine_settings": common::made_up_machine_settings(&w.project) }));
    dispatch::restore(&mut later);
    assert!(!left.exists() && !stray.exists(), "a start of the Gate removes any file left over");
    assert!(other.is_file());
}
