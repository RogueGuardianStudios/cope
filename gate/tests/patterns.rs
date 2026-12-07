//! Steps, from start to end, with no model: a task put through an agent pattern of the test PlayBook.
//!
//! The Orc starts a step and waits for it. The Gate starts each Runner the pattern calls for and moves the work
//! on by what each returns. These look at where the work ended, and at the trail of tokens it left.

mod common;
use common::world::*;
use cope_gate::engine;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, states, INTEGRATION};
use cope_gate::tracker::Tickets;
use cope_gate::git;
use serde_json::{json, Value};

/// A ticket whose check is that the file the builder makes is the same as the one that says what is wanted, and
/// the notes that have each slot of the build pattern play its part. The builder writes `first`; if it is
/// resumed, it writes `then`.
fn build_case(w: &World, first: &str, then: &str) -> (String, Value) {
    let out = std::process::Command::new("where.exe").arg("git").output().unwrap();
    let program = String::from_utf8_lossy(&out.stdout).lines().next().unwrap().trim().replace('\\', "/");
    let args = ["diff", "--quiet", "--no-index", "src/expected.txt", "src/made.txt"];
    let t = w.ticket(&program, &args);
    let done = json!({ "report": { "outcome": "done", "files_changed": ["src/made.txt"] } });
    let make = |content: &str| json!({ "call": "write", "args": { "path": "src/made.txt", "content": content } });
    let script = |steps: Value| format!("<<<standin {steps} standin>>>");
    let notes = json!({
        "builder": script(json!([make(first), { "on_resume": [make(then), done.clone()] }, done])),
        "checker": script(json!([{ "call": "run", "args": { "program": program, "args": args } }, { "report": { "outcome": "ran" } }])),
        "reviewer": script(json!([{ "report": { "outcome": "delivered", "delivered": ["src/made.txt"], "missing": [], "summary": "" } }])),
    });
    (t, notes)
}

/// The step's tokens, in the order they were written.
fn trail(w: &World, step: &str) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["session"] == step && e["kind"] == kinds::TOKEN).collect()
}

fn roles_started(w: &World) -> Vec<String> {
    w.entries().iter().filter(|e| e["kind"] == kinds::TASK).map(|e| e["body"]["role"]["name"].as_str().unwrap().to_string()).collect()
}

// shows: starting-state:anothers-worktree
#[test]
fn a_ticket_put_through_the_build_pattern_lands_with_no_one_starting_its_runners() {
    let w = world("pattern-lands");
    let (t, notes) = build_case(&w, "right\n", "right\n");
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "landed", "{ended}");
    assert_eq!(roles_started(&w), ["builder", "checker", "ticket-reviewer"], "the Gate started each, in the pattern's order");
    assert_eq!(w.store.get(&t).unwrap()["state"], states::LANDED);
    assert_eq!(git::run(&w.project, &["show", &format!("{INTEGRATION}:src/made.txt")]).unwrap(), "right");

    // The trail: started, builder done, both looked, landed. Each token names the one before it.
    let tokens = trail(&w, &step);
    let then: Vec<String> = tokens.iter().map(|k| k["body"]["then"].to_string()).collect();
    assert_eq!(then, [r#"{"start":["builder"]}"#, r#"{"start":["checker","reviewer"]}"#, r#"{"start":["land"]}"#, r#"{"end":"landed"}"#]);
    assert!(tokens[0]["body"]["from"].is_null());
    for pair in tokens.windows(2) {
        assert_eq!(pair[1]["body"]["from"], pair[0]["n"], "a token names the token it came from");
    }
    assert_eq!(tokens[1]["body"]["outcomes"], json!({ "builder": "done" }));
    assert_eq!(tokens[3]["body"]["rounds_left"], json!({ "fix rounds": 1 }), "no round was needed");
    assert_eq!(tokens[3]["body"]["outcomes"], json!({ "land": "landed" }), "the last token says what the step ended on");
    assert!(tokens[3]["body"]["details"]["land"]["commit"].is_string(), "and carries the commit that landed");
    // One event tells the Orc the step has ended, with how.
    let ends: Vec<Value> = w.kept(&step, kinds::EVENT_FOR_THE_ORC);
    assert_eq!(ends.len(), 1);
    assert_eq!(ends[0]["more"]["outcome"], "landed");
}

// shows: starting-state:resumed-session
#[test]
fn work_that_does_not_land_goes_round_once_and_then_lands() {
    let w = world("pattern-round");
    let (t, notes) = build_case(&w, "wrong\n", "right\n");
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "landed", "{ended}");
    assert_eq!(roles_started(&w), ["builder", "checker", "ticket-reviewer", "builder", "checker", "ticket-reviewer"], "the builder was resumed, and its work was looked at afresh");
    let tokens = trail(&w, &step);
    let round = tokens.iter().find(|k| k["body"]["then"]["resume"] == "builder").expect("a token for the way back");
    assert_eq!(round["body"]["taking"], "fix rounds");
    assert_eq!(round["body"]["rounds_left"], json!({ "fix rounds": 0 }));
    assert_eq!(round["body"]["outcomes"], json!({ "land": "refused" }));
    assert!(round["body"]["details"]["land"]["why"].as_str().unwrap().contains("exit code 1"), "the token carries why the work did not land");
    assert_eq!(git::run(&w.project, &["show", &format!("{INTEGRATION}:src/made.txt")]).unwrap(), "right");
}

#[test]
fn when_the_rounds_are_used_up_the_work_goes_up_and_does_not_go_round_again() {
    let w = world("pattern-used-up");
    let (t, notes) = build_case(&w, "wrong\n", "still wrong\n");
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "rounds used up", "{ended}");
    assert!(ended["why"].as_str().unwrap().contains("exit code 1"), "it says what did not hold: {ended}");
    assert_eq!(roles_started(&w).iter().filter(|r| *r == "builder").count(), 2, "one round is what the settings allow");
    assert_eq!(w.store.get(&t).unwrap()["state"], states::BUILDING, "nothing landed");
    assert!(!git::has(&w.project, INTEGRATION));
    // Everything is kept: the worktree still holds the work as it was last left.
    let root = std::path::PathBuf::from(w.entries().iter().find(|e| e["kind"] == kinds::TASK).unwrap()["body"]["root"].as_str().unwrap());
    assert_eq!(std::fs::read_to_string(root.join("src").join("made.txt")).unwrap(), "still wrong\n");
}

#[test]
fn with_two_rounds_allowed_two_are_taken() {
    let w = world_with("pattern-two", json!({ "fix_rounds": 2 }));
    let (t, notes) = build_case(&w, "wrong\n", "still wrong\n");
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    assert_eq!(engine::wait(&w.shared, &step).unwrap()["outcome"], "rounds used up");
    assert_eq!(roles_started(&w).iter().filter(|r| *r == "builder").count(), 3, "the count is a setting, and it is what bounds the loop");
}

#[test]
fn a_builder_that_does_not_finish_ends_the_step_and_nothing_is_checked() {
    let w = world("pattern-stopped");
    let (t, mut notes) = build_case(&w, "right\n", "right\n");
    notes["builder"] = json!(format!("<<<standin {} standin>>>", json!([{ "report": { "outcome": "stopped", "files_changed": [] } }])));
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    assert_eq!(engine::wait(&w.shared, &step).unwrap()["outcome"], "stopped");
    assert_eq!(roles_started(&w), ["builder"]);
}

// shows: return:one-word-outcome
#[test]
fn a_step_of_one_slot_ends_in_whatever_that_slot_returned() {
    let w = world("pattern-one");
    let note = |outcome: &str| json!({ "reporter": format!("<<<standin {} standin>>>", json!([{ "report": { "outcome": outcome } }])) });
    for outcome in ["done", "nothing to say"] {
        let step = engine::start(&w.shared, "report", None, None, &note(outcome), &[]).unwrap()["step"].as_str().unwrap().to_string();
        assert_eq!(engine::wait(&w.shared, &step).unwrap()["outcome"], outcome);
    }
    assert_eq!(lock(&w.shared).runs.len(), 2);
}

#[test]
fn a_pattern_that_could_leave_work_with_no_way_on_is_not_started() {
    let w = world("pattern-refused");
    let said = engine::start(&w.shared, "no-way-on", None, None, &json!({}), &[]).unwrap_err();
    assert!(said.contains("cannot be run") && said.contains("may have no way on"), "{said}");
    assert!(engine::start(&w.shared, "no-such-pattern", None, None, &json!({}), &[]).unwrap_err().contains("no agent pattern called"));
    assert!(engine::start(&w.shared, "../work/builder", None, None, &json!({}), &[]).unwrap_err().contains("is not the name of a pattern"));
    assert!(lock(&w.shared).runs.is_empty());
    assert!(w.entries().iter().all(|e| e["kind"] != kinds::TOKEN && e["kind"] != kinds::TASK), "nothing was started and nothing written");
}

#[test]
fn a_step_that_cannot_start_its_first_runner_ends_as_failed_and_says_why() {
    let w = world("pattern-failed");
    // The build pattern needs a ticket for its builder, and none is given.
    let step = engine::start(&w.shared, "build", None, None, &json!({}), &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "failed");
    assert!(ended["why"].as_str().unwrap().contains("needs a ticket"), "{ended}");
}

// ---- The plan pattern: a planner, a critic who reads the plan once, and where the critic objects a fresh amender
// and a narrow checker. Nothing goes back to the planner.

/// Notes that have each slot named play its part: it hands in the report given for it, and nothing else.
fn plan_notes(parts: &[(&str, Value)]) -> Value {
    let mut notes = json!({});
    for (slot, report) in parts {
        notes[*slot] = json!(format!("Cut the spec into tickets. <<<standin {} standin>>>", json!([{ "report": report }])));
    }
    notes
}

fn sliced(plan: &str) -> Value {
    json!({ "outcome": "sliced", "plan": plan })
}

fn critic_said(outcome: &str, objections: &[&str]) -> Value {
    json!({ "outcome": outcome, "objections": objections })
}

fn amender_said(outcome: &str, plan: &str) -> Value {
    json!({ "outcome": outcome, "plan": plan, "changed": ["the second ticket"] })
}

fn checker_said(outcome: &str, left: &[&str]) -> Value {
    json!({ "outcome": outcome, "left": left })
}

const OBJECTION: &str = "the second ticket's paths are too narrow";

/// The entries that say a Runner was started or resumed, in the order they were written.
fn task_entries(w: &World) -> Vec<Value> {
    w.entries().into_iter().filter(|e| e["kind"] == kinds::TASK).collect()
}

fn tasks_of(w: &World, role: &str) -> Vec<String> {
    w.entries().iter().filter(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == role).map(|e| e["body"]["task"].as_str().unwrap().to_string()).collect()
}

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// The block of a pattern's card in the repository, as the Gate would read it.
fn block_of(playbook: &str, name: &str) -> Value {
    pattern_as_written(&repository().join("playbooks").join(playbook), name)
}

#[test]
fn a_plan_the_critic_cannot_fault_is_agreed_at_once() {
    let w = world("plan-agreed");
    let notes = plan_notes(&[("planner", sliced("a sound plan")), ("critic", critic_said("no objections", &[]))]);
    let step = engine::start(&w.shared, "plan", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "agreed", "{ended}");
    assert_eq!(roles_started(&w), ["slicer", "plan-critic"]);
    // The critic was given what the planner returned, and it is in the record that it was.
    let critic = &tasks_of(&w, "plan-critic")[0];
    assert!(critic.contains("What the planner returned") && critic.contains("a sound plan"), "{critic}");
}

#[test]
fn a_planner_that_cannot_plan_ends_the_step_in_its_own_word_and_no_critic_is_started() {
    let w = world("plan-not-ready");
    let notes = plan_notes(&[("planner", json!({ "outcome": "not ready", "plan": "" }))]);
    let step = engine::start(&w.shared, "plan", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    assert_eq!(engine::wait(&w.shared, &step).unwrap()["outcome"], "not ready");
    assert_eq!(roles_started(&w), ["slicer"]);
}

// ---- The Plan pattern as the Runner PlayBook ships it: the card's own block, read from the repository as the test runs.

/// A world whose PlayBook is a copy of the test PlayBook in which the Plan card is the Runner PlayBook's own,
/// byte for byte. Returns the world and the block of that card.
fn world_with_the_runner_playbooks_plan_card(name: &str) -> (World, Value) {
    let (w, book) = world_with_its_own_book(name);
    let card = book.join("patterns").join("plan.md");
    std::fs::remove_file(&card).unwrap();
    std::fs::write(&card, std::fs::read(repository().join("playbooks").join("runner").join("patterns").join("plan.md")).unwrap()).unwrap();
    (w, block_of("runner", "plan"))
}

/// Put a step through the Runner PlayBook's Plan card. Returns the world, the step and how it ended.
fn runner_plan_step(name: &str, parts: &[(&str, Value)]) -> (World, String, Value) {
    let (w, block) = world_with_the_runner_playbooks_plan_card(name);
    assert_eq!(drawn(&w, "plan")["def"], block, "the pattern the Gate holds for plan is the Runner PlayBook's own block");
    let step = engine::start(&w.shared, "plan", None, None, &plan_notes(parts), &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    (w, step, ended)
}

/// On a path with an amendment: the amender is a fresh session and not the planner taken up again, and each of
/// the two later slots is given what the card says it is given.
fn the_amender_is_fresh_and_each_is_given_what_the_card_says(w: &World, step: &str) {
    let tasks = task_entries(w);
    let of = |role: &str| tasks.iter().find(|e| e["body"]["role"]["name"] == role).unwrap_or_else(|| panic!("no {role} was started")).clone();
    let (planner, amender) = (of("slicer"), of("plan-amender"));
    assert_eq!(amender["body"]["session"], "fresh");
    assert_ne!(amender["session"], planner["session"], "the amender's session is not the planner's");
    assert!(tasks.iter().all(|e| e["body"]["session"] != "resumed"), "no Runner of the step was resumed");
    assert!(trail(w, step).iter().all(|k| k["body"]["then"]["resume"].is_null()), "no token of the step has a move that resumes");
    let given = amender["body"]["task"].as_str().unwrap();
    assert!(given.contains("What the planner returned") && given.contains("a first plan"), "{given}");
    assert!(given.contains("What the critic returned") && given.contains(OBJECTION), "{given}");
    let given = of("amendment-checker")["body"]["task"].as_str().unwrap().to_string();
    assert!(given.contains("What the critic returned") && given.contains(OBJECTION), "{given}");
    assert!(given.contains("What the amender returned") && given.contains("an amended plan"), "{given}");
    assert!(!given.contains("What the planner returned"), "{given}");
}

#[test]
fn the_runner_playbooks_plan_card_ends_agreed_when_the_critic_has_no_objections() {
    let (w, _, ended) = runner_plan_step("runner-plan-agreed", &[("planner", sliced("a first plan")), ("critic", critic_said("no objections", &[]))]);
    assert_eq!(ended["outcome"], "agreed", "{ended}");
    assert_eq!(roles_started(&w), ["slicer", "plan-critic"]);
}

#[test]
fn the_runner_playbooks_plan_card_ends_agreed_when_a_fresh_amender_meets_every_objection() {
    let (w, step, ended) = runner_plan_step("runner-plan-amended", &[
        ("planner", sliced("a first plan")), ("critic", critic_said("objections", &[OBJECTION])),
        ("amender", amender_said("amended", "an amended plan")), ("narrow-checker", checker_said("every objection met", &[])),
    ]);
    assert_eq!(ended["outcome"], "agreed", "{ended}");
    assert_eq!(roles_started(&w), ["slicer", "plan-critic", "plan-amender", "amendment-checker"]);
    the_amender_is_fresh_and_each_is_given_what_the_card_says(&w, &step);
}

#[test]
fn the_runner_playbooks_plan_card_ends_not_agreed_when_an_objection_is_left_with_no_further_round() {
    let (w, step, ended) = runner_plan_step("runner-plan-left", &[
        ("planner", sliced("a first plan")), ("critic", critic_said("objections", &[OBJECTION])),
        ("amender", amender_said("amended", "an amended plan")), ("narrow-checker", checker_said("objections left", &[OBJECTION])),
    ]);
    assert_eq!(ended["outcome"], "not agreed", "{ended}");
    assert_eq!(roles_started(&w), ["slicer", "plan-critic", "plan-amender", "amendment-checker"], "no second amender and no second critic");
    the_amender_is_fresh_and_each_is_given_what_the_card_says(&w, &step);
}

#[test]
fn the_runner_playbooks_plan_card_ends_as_the_planner_returned_when_it_cannot_plan() {
    let (w, _, ended) = runner_plan_step("runner-plan-not-ready", &[("planner", json!({ "outcome": "not ready", "plan": "" }))]);
    assert_eq!(ended["outcome"], "not ready", "{ended}");
    assert_eq!(roles_started(&w), ["slicer"], "no critic");
}

#[test]
fn the_runner_playbooks_plan_card_ends_as_the_amender_returned_when_it_cannot_amend() {
    let (w, _, ended) = runner_plan_step("runner-plan-not-amended", &[
        ("planner", sliced("a first plan")), ("critic", critic_said("objections", &[OBJECTION])),
        ("amender", amender_said("not ready", "")),
    ]);
    assert_eq!(ended["outcome"], "not ready", "{ended}");
    assert_eq!(roles_started(&w), ["slicer", "plan-critic", "plan-amender"], "no narrow checker");
}

// ---- The test PlayBook's own Plan card, and what is left of the old way back.

#[test]
fn the_test_playbooks_plan_card_has_the_same_slots_and_moves_as_the_runner_playbooks() {
    let (test, runner) = (block_of("test", "plan"), block_of("runner", "plan"));
    for key in ["slots", "start", "moves", "outcomes"] {
        assert!(!runner[key].is_null(), "the Runner PlayBook's card has no {key}");
        assert_eq!(test[key], runner[key], "{key}");
    }
    let card = std::fs::read_to_string(repository().join("playbooks").join("test").join("patterns").join("plan.md")).unwrap();
    assert!(!card.contains("plan_rounds") && !card.contains("resumed"), "the card still speaks of the old way back");
}

/// One value of a card's front matter, as the index tool reads it.
fn front(card: &str, key: &str) -> String {
    let text = card.replace("\r\n", "\n");
    let head = text.strip_prefix("---\n").unwrap().split_once("\n---\n").unwrap().0;
    let value = head.lines().find_map(|l| l.strip_prefix(&format!("{key}:"))).unwrap_or_else(|| panic!("no {key} in the front matter")).trim();
    if value.starts_with('"') { serde_json::from_str::<String>(value).unwrap() } else { value.to_string() }
}

#[test]
fn the_test_playbook_holds_its_four_stand_in_plan_roles_and_its_indexes_say_so() {
    let book = repository().join("playbooks").join("test");
    let work = book.join("work");
    let read = |file: PathBuf| std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display())).replace("\r\n", "\n");
    let cards: Vec<String> = std::fs::read_dir(&work).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".md") && n != "index.md").collect();
    for gone in ["planner.md", "critic.md"] {
        assert!(!work.join(gone).exists(), "{gone} is still under work");
    }
    let four = ["slicer.md", "plan-critic.md", "plan-amender.md", "amendment-checker.md"];
    for card in four {
        assert!(work.join(card).is_file(), "{card} is not under work");
    }

    // The index of the folder: one entry line for each card in it, no more and no fewer.
    let index = read(work.join("index.md"));
    let entries: Vec<&str> = index.lines().filter(|l| l.starts_with("* [")).collect();
    for card in &cards {
        assert_eq!(entries.iter().filter(|l| l.contains(&format!("({card})"))).count(), 1, "{card} in {index}");
    }
    assert_eq!(entries.len(), cards.len(), "{index}");
    for card in four {
        assert!(cards.iter().any(|c| c == card) && entries.iter().any(|l| l.contains(&format!("({card})"))), "{card}");
    }
    assert!(!index.contains("(planner.md)") && !index.contains("(critic.md)"), "{index}");

    // The index of the patterns: the Plan card under its title, with its description as it now is.
    let plan = read(book.join("patterns").join("plan.md"));
    let line = format!("* [{}](plan.md) - {}", front(&plan, "title"), front(&plan, "description"));
    let patterns = read(book.join("patterns").join("index.md"));
    assert!(patterns.lines().any(|l| l == line), "no line {line:?} in {patterns}");
    assert!(!patterns.contains("round by round"), "{patterns}");

    // The index at the root counts the cards of the folder.
    let root = read(book.join("index.md"));
    let line = format!("* [work](work/) - {} cards", cards.len());
    assert!(root.lines().any(|l| l == line), "no line {line:?} in {root}");
}

#[test]
fn no_test_shows_a_planner_resumed_with_objections() {
    fn files(dir: &Path, into: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() { files(&e.path(), into) } else { into.push(e.path()) }
        }
    }
    let gate = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    files(&gate.join("tests"), &mut all);
    files(&gate.join("src"), &mut all);
    assert!(all.len() > 2, "{all:?}");
    // Each is built from parts, so that this test does not find itself.
    let who = "planner";
    let gone = [
        format!("\"resume\": \"{who}\""),
        format!("[\"resume\"] == \"{who}\""),
        ["objections_go_back_to_the", who, "who_answers_them_and_a_fresh_critic_agrees"].join("_"),
        ["a_plan_that_is_never", "agreed_goes_up_with_both_sides_kept"].join("_"),
    ];
    for file in all {
        let text = String::from_utf8_lossy(&std::fs::read(&file).unwrap()).to_string();
        for words in &gone {
            assert!(!text.contains(words.as_str()), "{} still holds {words:?}", file.display());
        }
    }
}

// ---- A pattern is known by the hash of its contents, read once for each hash, and named by that hash in every token.

use cope_gate::gate::Gate;
use cope_gate::ledger::Ledger;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

/// A copy of the test PlayBook that a test may change, and a world that uses it.
fn world_with_its_own_book(name: &str) -> (World, PathBuf) {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { std::fs::copy(e.path(), to.join(e.file_name())).unwrap(); }
        }
    }
    let book = std::env::temp_dir().join(format!("cope-book-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&book);
    copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"), &book);
    (world_with(name, json!({ "playbook": book })), book)
}

/// Change the block of a pattern's card that the Gate reads, leaving the words around it as they are.
fn change_pattern(book: &Path, name: &str, change: impl Fn(&mut Value)) {
    let file = book.join("patterns").join(format!("{name}.md"));
    let text = std::fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
    let (before, rest) = text.split_once("```json\n").unwrap();
    let (block, after) = rest.split_once("\n```").unwrap();
    let mut def: Value = serde_json::from_str(block).unwrap();
    change(&mut def);
    std::fs::write(&file, format!("{before}```json\n{}\n```{after}", serde_json::to_string_pretty(&def).unwrap())).unwrap();
}

fn pattern_as_written(book: &Path, name: &str) -> Value {
    let text = std::fs::read_to_string(book.join("patterns").join(format!("{name}.md"))).unwrap().replace("\r\n", "\n");
    serde_json::from_str(text.split_once("```json\n").unwrap().1.split_once("\n```").unwrap().0).unwrap()
}

fn readings(w: &World) -> Vec<Value> {
    w.kept("gate", kinds::PATTERN_READ)
}

fn reporter(outcome: &str) -> Value {
    json!({ "reporter": format!("<<<standin {} standin>>>", json!([{ "report": { "outcome": outcome } }])) })
}

/// Put a task through the one-slot pattern. Returns the step, how it ended, and the hash its tokens carry.
fn one_step(w: &World, outcome: &str) -> (String, String, String) {
    let step = engine::start(&w.shared, "report", None, None, &reporter(outcome), &[]).unwrap()["step"].as_str().unwrap().to_string();
    let ended = engine::wait(&w.shared, &step).unwrap();
    let hashes: std::collections::BTreeSet<String> = trail(w, &step).iter().map(|k| k["body"]["pattern_hash"].as_str().unwrap().to_string()).collect();
    assert_eq!(hashes.len(), 1, "every token of a step names the same pattern");
    assert_eq!(ended["pattern_hash"], hashes.iter().next().unwrap().as_str());
    (step, ended["outcome"].as_str().unwrap().to_string(), hashes.into_iter().next().unwrap())
}

#[test]
fn a_pattern_is_read_once_however_many_steps_go_through_it() {
    let w = world("hash-once");
    let hashes: Vec<String> = (0..4).map(|_| one_step(&w, "done").2).collect();
    assert!(hashes.iter().all(|h| h == &hashes[0] && h.len() == 64));
    let read = readings(&w);
    assert_eq!(read.len(), 1, "four steps, one reading");
    assert_eq!(read[0]["pattern"], "report");
    assert_eq!(read[0]["hash"], hashes[0].as_str());
    assert_eq!(read[0]["verdict"], "sound");
    assert!(read[0]["said"].as_str().unwrap().starts_with("sound."));
    let (version, stamp) = cope_gate::identity();
    assert_eq!((read[0]["version"].as_str(), read[0]["stamp"].as_str()), (Some(version.as_str()), Some(stamp.as_str())), "it says which build of the Gate read it");
    // The reading is written before the first token that rests on it.
    let entries = w.entries();
    let first_token = entries.iter().find(|e| e["kind"] == kinds::TOKEN).unwrap()["n"].as_u64().unwrap();
    assert!(entries.iter().find(|e| e["kind"] == kinds::PATTERN_READ).unwrap()["n"].as_u64().unwrap() < first_token);
}

#[test]
fn the_words_on_a_patterns_card_and_the_spacing_of_its_block_are_not_the_pattern() {
    let (w, book) = world_with_its_own_book("hash-words");
    let before = one_step(&w, "done").2;
    let file = book.join("patterns").join("report.md");
    let text = std::fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
    let (head, rest) = text.split_once("```json\n").unwrap();
    let (block, tail) = rest.split_once("\n```").unwrap();
    let compact = serde_json::from_str::<Value>(block).unwrap().to_string();
    std::fs::write(&file, format!("{}\n\nA paragraph somebody added to explain it better.\n\n```json\n{compact}\n```{tail}\n\nAnd a note after it.\n", head.replace("Showing a step", "Showing, more clearly, a step"))).unwrap();
    assert_eq!(one_step(&w, "done").2, before);
    assert_eq!(readings(&w).len(), 1, "nothing the Gate acts on changed, so it was not read again");
}

#[test]
fn a_pattern_that_was_changed_is_a_new_pattern_and_is_read_again() {
    let (w, book) = world_with_its_own_book("hash-changed");
    let as_it_was = pattern_as_written(&book, "report");
    let (first, ended, before) = one_step(&w, "done");
    assert_eq!(ended, "done");
    change_pattern(&book, "report", |d| { d["moves"] = json!([{ "after": ["reporter"], "end": "finished" }]); d["outcomes"] = json!(["finished", "failed"]); });
    let (second, ended, after) = one_step(&w, "done");
    assert_eq!(ended, "finished", "the new pattern is the one that ran");
    assert_ne!(before, after);
    let read = readings(&w);
    assert_eq!(read.iter().map(|r| r["hash"].as_str().unwrap()).collect::<Vec<_>>(), [before.as_str(), after.as_str()]);
    // The record still says which pattern moved each piece of work.
    assert!(trail(&w, &first).iter().all(|k| k["body"]["pattern_hash"] == before.as_str()));
    assert!(trail(&w, &second).iter().all(|k| k["body"]["pattern_hash"] == after.as_str()));
    // Changed back, it is the first pattern again, and that one is already known.
    change_pattern(&book, "report", |d| *d = as_it_was.clone());
    assert_eq!(one_step(&w, "done").2, before);
    assert_eq!(readings(&w).len(), 2, "known by its contents, so not read a third time");
}

#[test]
fn a_step_under_way_keeps_the_pattern_it_started_with() {
    let (w, book) = world_with_its_own_book("hash-in-flight");
    let slow = json!({ "reporter": format!("<<<standin {} standin>>>", json!([{ "sleep_ms": 1500 }, { "report": { "outcome": "done" } }])) });
    let step = engine::start(&w.shared, "report", None, None, &slow, &[]).unwrap()["step"].as_str().unwrap().to_string();
    let started_under = trail(&w, &step)[0]["body"]["pattern_hash"].as_str().unwrap().to_string();
    // While its Runner works, the pattern's file is changed to end differently.
    change_pattern(&book, "report", |d| { d["moves"] = json!([{ "after": ["reporter"], "end": "finished" }]); d["outcomes"] = json!(["finished", "failed"]); });
    let (_, ended_new, new_hash) = one_step(&w, "done");
    assert_eq!(ended_new, "finished");
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "done", "it ended as the pattern it started under says, and not as the file now says");
    assert!(trail(&w, &step).iter().all(|k| k["body"]["pattern_hash"] == started_under.as_str()));
    assert_ne!(started_under, new_hash);
}

#[test]
fn a_pattern_that_was_sound_and_is_changed_to_one_that_is_not_is_refused() {
    let (w, book) = world_with_its_own_book("hash-broken");
    let (_, _, sound) = one_step(&w, "done");
    // Its name is the same. Its contents now leave a return with no move.
    change_pattern(&book, "report", |d| d["moves"] = json!([{ "after": ["reporter"], "if": { "reporter": "done" }, "end": "done" }]));
    let steps_before = lock(&w.shared).runs.len();
    for _ in 0..3 {
        let said = engine::start(&w.shared, "report", None, None, &reporter("done"), &[]).unwrap_err();
        assert!(said.contains("cannot be run") && said.contains("no way on"), "{said}");
    }
    assert_eq!(lock(&w.shared).runs.len(), steps_before, "nothing was started under it");
    let read = readings(&w);
    assert_eq!(read.len(), 2, "refused three times, read and written down once");
    assert_eq!(read[1]["verdict"], "refused");
    assert_ne!(read[1]["hash"], sound.as_str());
    assert!(read[1]["said"].as_str().unwrap().contains("no way on"));
    // Put right in a new way, it is a third pattern, read for the first time, and it runs.
    change_pattern(&book, "report", |d| { d["moves"] = json!([{ "after": ["reporter"], "if": { "reporter": "done" }, "end": "done" }, { "after": ["reporter"], "end": "something else" }]); d["outcomes"] = json!(["done", "something else", "failed"]); });
    assert_eq!(one_step(&w, "not done").1, "something else");
    assert_eq!(readings(&w).iter().map(|r| r["verdict"].as_str().unwrap()).collect::<Vec<_>>(), ["sound", "refused", "sound"]);
}

#[test]
fn a_pattern_that_is_not_well_formed_is_read_once_and_refused_each_time() {
    let (w, book) = world_with_its_own_book("hash-malformed");
    change_pattern(&book, "report", |d| d["start"] = json!(["nobody"]));
    for _ in 0..2 {
        assert!(engine::start(&w.shared, "report", None, None, &reporter("done"), &[]).unwrap_err().contains("which of its slots it starts with"));
    }
    assert_eq!(readings(&w).len(), 1);
    // A card whose block cannot be read at all has no contents to know it by, so nothing is kept for it.
    std::fs::write(book.join("patterns").join("report.md"), "---\ntype: Agent pattern\n---\n\n```json\n{ not json\n```\n").unwrap();
    assert!(engine::start(&w.shared, "report", None, None, &reporter("done"), &[]).unwrap_err().contains("cannot be read"));
    assert_eq!(readings(&w).len(), 1);
}

#[test]
fn many_steps_started_at_once_read_the_pattern_once() {
    let w = world("hash-at-once");
    let started: Vec<_> = (0..8).map(|_| {
        let shared = w.shared.clone();
        std::thread::spawn(move || engine::start(&shared, "report", None, None, &reporter("done"), &[]).unwrap()["step"].as_str().unwrap().to_string())
    }).collect();
    let steps: Vec<String> = started.into_iter().map(|t| t.join().unwrap()).collect();
    for step in &steps {
        assert_eq!(engine::wait(&w.shared, step).unwrap()["outcome"], "done");
    }
    assert_eq!(steps.iter().collect::<std::collections::BTreeSet<_>>().len(), 8, "eight steps, each with a name of its own");
    // And eight Runners, each with a name of its own. Two with one name would be taken for each other.
    let names: Vec<String> = w.entries().iter().filter(|e| e["kind"] == kinds::TASK).map(|e| e["session"].as_str().unwrap().to_string()).collect();
    assert_eq!(names.len(), 8);
    assert_eq!(names.iter().collect::<std::collections::BTreeSet<_>>().len(), 8, "{names:?}");
    assert_eq!(readings(&w).len(), 1, "eight at once, and still one reading");
}

/// A Gate started later on a copy of a world's log, with what `recall` took from it for the build named.
fn later_gate(w: &World, name: &str, version: &str, stamp: &str) -> (cope_gate::gate::Shared, PathBuf) {
    let dir = std::env::temp_dir().join(format!("cope-later-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(w.project.join(".cope").join("gate").join("ledger.jsonl"), dir.join("ledger.jsonl")).unwrap();
    let mut gate = Gate::new(Ledger::open(&dir).unwrap(), w.project.clone(), json!({ "machine_settings": common::made_up_machine_settings(&w.project) }));
    engine::recall(&mut gate, version, stamp);
    (Arc::new((Mutex::new(gate), Condvar::new())), dir)
}

fn read_in(shared: &cope_gate::gate::Shared) -> usize {
    lock(shared).ledger.entries().iter().filter(|e| e["kind"] == kinds::PATTERN_READ).count()
}

#[test]
fn a_gate_started_later_does_not_read_again_what_the_same_build_found_sound() {
    let w = world("hash-later");
    let hash = one_step(&w, "done").2;
    let book = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test");
    let (version, stamp) = cope_gate::identity();

    let (same, dir) = later_gate(&w, "same", &version, &stamp);
    assert!(lock(&same).readings.get(&hash).is_some_and(|r| r.is_ok()));
    assert_eq!(engine::pattern(&same, &book, "report").unwrap().1, hash);
    assert_eq!(read_in(&same), 1, "taken from the log, and not read or written again");
    let _ = std::fs::remove_dir_all(dir);

    // A Gate of another build may read more strictly, so it takes nothing on trust.
    for (name, v, s) in [("stamp", version.as_str(), "another-build"), ("version", "9.9.9", stamp.as_str())] {
        let (other, dir) = later_gate(&w, name, v, s);
        assert!(lock(&other).readings.is_empty(), "{name}");
        engine::pattern(&other, &book, "report").unwrap();
        assert_eq!(read_in(&other), 2, "{name}: read again, and written down again");
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn what_was_refused_is_never_taken_on_trust_by_a_later_gate() {
    let (w, book) = world_with_its_own_book("hash-later-refused");
    change_pattern(&book, "report", |d| d["moves"] = json!([{ "after": ["reporter"], "if": { "reporter": "done" }, "end": "done" }]));
    assert!(engine::start(&w.shared, "report", None, None, &reporter("done"), &[]).is_err());
    assert_eq!(readings(&w)[0]["verdict"], "refused");
    let (version, stamp) = cope_gate::identity();
    let (later, dir) = later_gate(&w, "refused", &version, &stamp);
    assert!(lock(&later).readings.is_empty());
    assert!(engine::pattern(&later, &book, "report").is_err(), "and it is still refused when read again");
    let _ = std::fs::remove_dir_all(dir);
}

// shows: dispatcher:assembles-the-task, guidance:named-by-hash
#[test]
fn a_task_names_the_guidance_its_runner_was_given_by_the_hash_of_its_words() {
    let (w, book) = world_with_its_own_book("hash-guidance");
    let guidance = |w: &World| -> Vec<String> { w.entries().iter().filter(|e| e["kind"] == kinds::TASK).map(|e| e["body"]["guidance"]["hash"].as_str().expect("a task names its guidance").to_string()).collect() };
    one_step(&w, "done");
    one_step(&w, "done");
    let seen = guidance(&w);
    assert_eq!(seen[0].len(), 64);
    assert_eq!(seen[0], seen[1], "the same words, the same hash");

    // The role's own words are changed, and the PlayBook's version is not.
    let role = book.join("work").join("reporter.md");
    std::fs::write(&role, std::fs::read_to_string(&role).unwrap() + "\nAnd say it briefly.\n").unwrap();
    one_step(&w, "done");
    let seen = guidance(&w);
    assert_ne!(seen[2], seen[0], "the record can tell which words a Runner was given, though the version is the same");

    // What every role holds to is part of what each is given.
    let top = book.join("PLAYBOOK.md");
    std::fs::write(&top, std::fs::read_to_string(&top).unwrap().replace("Follow the script in your task, step by step, and nothing else.", "Follow the script in your task, step by step, and nothing else. Do not improvise.")).unwrap();
    one_step(&w, "done");
    assert_ne!(guidance(&w)[3], seen[2]);
}

// shows: guidance:named-by-hash, starting-state:resumed-session
#[test]
fn a_resumed_runner_is_named_as_having_the_same_guidance_it_began_with() {
    let w = world("hash-resumed");
    // A builder whose first work fails its check is resumed on the build pattern's fix round.
    let (t, notes) = build_case(&w, "wrong\n", "right\n");
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    assert_eq!(engine::wait(&w.shared, &step).unwrap()["outcome"], "landed");
    let builders: Vec<Value> = w.entries().into_iter().filter(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == "builder").map(|e| e["body"].clone()).collect();
    assert_eq!(builders.len(), 2);
    assert_eq!(builders[1]["session"], "resumed");
    assert_eq!(builders[0]["guidance"]["hash"].as_str().map(str::len), Some(64));
    assert_eq!(builders[1]["guidance"]["hash"], builders[0]["guidance"]["hash"]);
}

/// What the page is told about one pattern.
fn drawn(w: &World, pattern: &str) -> Value {
    let all = cope_gate::api::playbooks(&lock(&w.shared));
    all["patterns"].as_array().unwrap().iter().find(|p| p["name"] == pattern).cloned().unwrap_or_else(|| panic!("no {pattern} in {all}"))
}

#[test]
fn the_page_is_told_each_pattern_as_a_net_and_the_trail_of_each_step() {
    let w = world("drawn-trail");
    let before = drawn(&w, "build");
    assert_eq!(before["sound"], true, "{before}");
    assert!(before["states"].as_u64().unwrap() > 1 && before["longest"].is_u64());
    assert_eq!(before["steps"], json!([]), "no work has been put through it");
    assert_eq!(before["counts"]["fix rounds"]["setting"], "fix_rounds");
    assert_eq!(before["roles"]["builder"]["role"], "builder");
    assert!(before["roles"]["land"].is_null(), "what the Gate carries out is no role");
    assert_eq!(before["def"]["start"], json!(["builder"]), "the net itself is given, to be drawn");

    let (t, notes) = build_case(&w, "wrong\n", "right\n");
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    assert_eq!(engine::wait(&w.shared, &step).unwrap()["outcome"], "landed");

    let after = drawn(&w, "build");
    let steps = after["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 1);
    let s = &steps[0];
    assert_eq!((&s["step"], &s["ticket"], &s["outcome"]), (&json!(step), &json!(t), &json!("landed")));
    assert_eq!(s["working"], json!([]));
    assert_eq!(s["not_held"], false);
    assert_eq!(s["pattern_hash"], after["hash"], "the step ran under the pattern as it is now");
    assert_eq!(s["rounds_left"], json!({ "fix rounds": 0 }), "it went round once");
    // The trail is the step's tokens, each with its number, the move taken and the word it turned on.
    let tokens = s["tokens"].as_array().unwrap();
    assert_eq!(tokens.len(), trail(&w, &step).len());
    let moves: Vec<u64> = tokens.iter().filter_map(|k| k["move"].as_u64()).collect();
    assert_eq!(moves, [1, 3, 5, 1, 3, 4], "built, looked at, sent back, built again, looked at again, landed");
    assert!(tokens.iter().all(|k| k["n"].is_u64() && k["details"].is_null()));
    // A Runner's task names its guidance by the hash the page shows for its role.
    let task = w.entries().into_iter().find(|e| e["kind"] == kinds::TASK && e["body"]["role"]["name"] == "builder").unwrap();
    assert_eq!(task["body"]["guidance"]["role_hash"], after["roles"]["builder"]["guidance_hash"]);

    // A pattern that cannot be run is shown as that, with what is wrong with it.
    let broken = drawn(&w, "no-way-on");
    assert_eq!(broken["sound"], false);
    assert!(!broken["problems"].as_array().unwrap().is_empty());
    // The other patterns hold none of this one's work.
    assert_eq!(drawn(&w, "plan")["steps"], json!([]));
}

#[test]
fn the_page_is_told_where_work_under_way_is_and_when_the_gate_no_longer_holds_it() {
    let w = world("drawn-under-way");
    let (t, mut notes) = build_case(&w, "right\n", "right\n");
    notes["builder"] = json!(format!("<<<standin {} standin>>>", json!([{ "sleep_ms": 1500 }, { "report": { "outcome": "done", "files_changed": [] } }])));
    let step = engine::start(&w.shared, "build", Some(&t), None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();

    let now = drawn(&w, "build");
    let s = &now["steps"][0];
    assert_eq!(s["outcome"], Value::Null);
    assert_eq!(s["working"], json!(["builder"]), "{s}");
    assert_eq!(s["not_held"], false);
    let builder = s["sessions"]["builder"].as_str().unwrap().to_string();

    // A Gate that was started again does not hold the step. The tokens still say where it had got to.
    let run = lock(&w.shared).runs.remove(&step).unwrap();
    let lost = drawn(&w, "build");
    assert_eq!(lost["steps"][0]["not_held"], true);
    assert_eq!(lost["steps"][0]["working"], json!(["builder"]), "read from its last token");
    // A token is written before its move is carried out, so it cannot name the Runner that move started. Until
    // the next token, the log alone does not tie the step to that Runner. Reading a step back will need it to.
    assert!(lost["steps"][0]["sessions"]["builder"].is_null() && !builder.is_empty());
    lock(&w.shared).runs.insert(step.clone(), run);
    assert_ne!(engine::wait(&w.shared, &step).unwrap()["outcome"], Value::Null, "put back, it runs to its end");
}

#[test]
fn the_gate_reads_the_code_graph_itself_where_no_tool_is_named_to_read_the_code() {
    let w = world("drawn-no-tool");
    let said = cope_gate::page::code_graph(&w.shared);
    assert!(said["why"].is_null(), "{said}");
    assert_eq!(said["read_by"], "the Gate");
    // The project has no map, so its files are tied to no part, and no WorkBook gives them a kind. Both are said.
    assert_eq!(said["nodes"][0]["title"], "Tied to no part", "{said}");
    assert!(said["nodes"][0]["files"].as_array().unwrap().iter().any(|f| f["file"] == "src/a.txt"), "{said}");
    assert!(said["problems"].as_array().unwrap().iter().any(|p| p.as_str().unwrap().contains("are of no kind")), "{said}");
}

/// The one-slot pattern made into three: a reporter, then a far-reader, whose card names tools of the Claude
/// program's own, and then a second reporter given what the far-reader returned, which has no tool but the report
/// tool and so screens it, as a far-reader is started only beside such a reader (spec 07, B6). `change` says what
/// the far-reader is given or how it comes back.
fn far_pattern(book: &Path, change: impl Fn(&mut Value)) {
    change_pattern(book, "report", |d| {
        *d = json!({
            "slots": { "reporter": { "role": "reporter" }, "far": { "role": "far-reader" }, "second": { "role": "reporter", "given": ["far"] } },
            "start": ["reporter"],
            "moves": [
                { "after": ["reporter"], "start": ["far"] },
                { "after": ["far"], "start": ["second"] },
                { "after": ["second"], "end_as": "second" }
            ],
            "outcomes": ["done", "no report", "marked", "failed"]
        });
        change(d);
    });
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_pattern_that_gives_a_slot_with_a_tool_of_the_program_another_slots_report_is_refused_when_it_is_read() {
    let (w, book) = world_with_its_own_book("pattern-far-given");
    far_pattern(&book, |_| {});
    assert!(engine::said_of(&book, "report").is_ok(), "{:?}", engine::said_of(&book, "report"));
    far_pattern(&book, |d| d["slots"]["far"]["given"] = json!(["reporter"]));
    for said in [engine::said_of(&book, "report").unwrap_err(), engine::start(&w.shared, "report", None, Some("q"), &json!({}), &[]).unwrap_err()] {
        assert!(said.contains("far") && said.contains("far-reader") && said.contains("reporter"), "the slot, its role and what it is given are named: {said}");
        assert!(said.contains("WebSearch"), "{said}");
    }
    assert!(lock(&w.shared).runs.is_empty(), "no step was started");
    assert!(roles_started(&w).is_empty());
    let _ = std::fs::remove_dir_all(&book);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_pattern_that_resumes_a_slot_with_a_tool_of_the_program_is_refused_when_it_is_read() {
    let (w, book) = world_with_its_own_book("pattern-far-resumed");
    far_pattern(&book, |d| {
        d["counts"] = json!({ "rounds": "fix_rounds" });
        d["start"] = json!(["far"]);
        d["moves"] = json!([
            { "after": ["far"], "start": ["reporter"] },
            { "after": ["reporter"], "if": { "reporter": "again" }, "taking": "rounds", "resume": "far" },
            { "after": ["reporter"], "end_as": "reporter" }
        ]);
        d["outcomes"] = json!(["done", "again", "no report", "marked", "failed"]);
    });
    assert!(engine::said_of(&book, "report").unwrap_err().contains("far-reader"), "sound as a net, and refused for the slot it resumes");
    let said = engine::start(&w.shared, "report", None, Some("q"), &json!({}), &[]).unwrap_err();
    assert!(said.contains("far") && said.contains("far-reader") && said.contains("resume"), "{said}");
    assert!(lock(&w.shared).runs.is_empty(), "no step was started");
    let _ = std::fs::remove_dir_all(&book);
}

// shows: dispatcher:starts-the-playbooks-runners
#[test]
fn a_slot_whose_card_comes_to_name_a_tool_of_the_program_while_the_step_is_under_way_is_not_given_another_slots_report() {
    let (w, book) = world_with_its_own_book("pattern-far-changed");
    lock(&w.shared).settings[cope_gate::names::INTERNET] = json!(true);
    // The far-reader's card with no tool of the program's: then the pattern is sound and the step starts.
    let card = book.join("work").join("far-reader.md");
    let with_tools = std::fs::read_to_string(&card).unwrap();
    std::fs::write(&card, with_tools.replace("program_tools: [WebSearch, WebFetch]\n", "")).unwrap();
    far_pattern(&book, |d| d["slots"]["far"]["given"] = json!(["reporter"]));
    let slow = format!("<<<standin {} standin>>>", json!([{ "sleep_ms": 1500 }, { "report": { "outcome": "done" } }]));
    let step = engine::start(&w.shared, "report", None, None, &json!({ "reporter": slow, "far": "q" }), &[]).unwrap()["step"].as_str().unwrap().to_string();
    // While the reporter works, the card comes to name them again.
    std::fs::write(&card, &with_tools).unwrap();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "failed", "{ended}");
    assert!(ended["why"].as_str().unwrap_or("").contains("far-reader"), "{ended}");
    assert_eq!(roles_started(&w), vec!["reporter".to_string()], "the far-reader was never started");
    let _ = std::fs::remove_dir_all(&book);
}

// shows: starting-state:resumed-session
#[test]
fn a_slot_given_nothing_whose_card_comes_to_name_a_tool_of_the_program_is_not_resumed_with_another_slots_report() {
    let (w, book) = world_with_its_own_book("pattern-far-resumed-later");
    lock(&w.shared).settings[cope_gate::names::INTERNET] = json!(true);
    let card = book.join("work").join("far-reader.md");
    let with_tools = std::fs::read_to_string(&card).unwrap();
    std::fs::write(&card, with_tools.replace("program_tools: [WebSearch, WebFetch]\n", "")).unwrap();
    // A first slot that works a while; then the far-reader, given nothing; then a slot, given what the far-reader
    // returned, whose word sends the work back to the far-reader, which resumes it with what that slot returned.
    far_pattern(&book, |d| {
        d["counts"] = json!({ "rounds": "fix_rounds" });
        d["moves"] = json!([
            { "after": ["reporter"], "start": ["far"] },
            { "after": ["far"], "start": ["second"] },
            { "after": ["second"], "if": { "second": "again" }, "taking": "rounds", "resume": "far" },
            { "after": ["second"], "end_as": "second" }
        ]);
        d["outcomes"] = json!(["done", "again", "no report", "marked", "failed"]);
    });
    let script = |steps: Value| format!("<<<standin {steps} standin>>>");
    let notes = json!({
        "reporter": script(json!([{ "sleep_ms": 1500 }, { "report": { "outcome": "done" } }])),
        "far": script(json!([{ "report": { "outcome": "done", "answer": "a", "facts": [], "not_found": [], "second_hand": "all of it is at second hand" } }])),
        "second": script(json!([{ "report": { "outcome": "again" } }])),
    });
    let step = engine::start(&w.shared, "report", None, None, &notes, &[]).unwrap()["step"].as_str().unwrap().to_string();
    // While the first slot works, the far-reader's card comes to name the tools again.
    std::fs::write(&card, &with_tools).unwrap();
    let ended = engine::wait(&w.shared, &step).unwrap();
    assert_eq!(ended["outcome"], "failed", "{ended}");
    assert!(ended["why"].as_str().unwrap_or("").contains("far"), "the slot is named: {ended}");
    // It was started once, with the tools, and never resumed.
    let far_tasks: Vec<Value> = task_entries(&w).into_iter().filter(|e| e["body"]["role"]["name"] == "far-reader").collect();
    assert_eq!(far_tasks.len(), 1, "{far_tasks:?}");
    assert_eq!(far_tasks[0]["body"]["program_tools"], json!(["WebSearch", "WebFetch"]));
    let _ = std::fs::remove_dir_all(&book);
}
