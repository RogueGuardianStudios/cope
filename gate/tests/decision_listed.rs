//! Open decision tickets where the Orc and the user see them: in the Gate's answer to "where am I", and on the
//! page. The listing behaviours of spec 03, "Decision tickets, first cut".
//!
//! Each test is on a Gate whose ticket store is the in-memory stand-in. It asks "where am I" as the Orc would,
//! one message in and one reply out, or asks for what the page reads, and compares. Nothing here reaches inside.

mod common;
use common::world::{world, World};
use cope_gate::decisions::{self, Asked};
use cope_gate::gate::lock;
use cope_gate::names::{kinds, standings};
use cope_gate::tracker::{InMemory, Tickets};
use serde_json::{json, Value};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// The user's words agreeing to a ticket's question.
const AGREED: &str = "yes, write that one down";

const A: (&str, &str) = ("The standing word", "What does the user say once that holds until they take it back?");
const B: (&str, &str) = ("Taking a change back", "May a Retro propose taking a change back?");
const C: (&str, &str) = ("What a handoff holds", "Is a handoff written for work that was put down?");
const D: (&str, &str) = ("Whether decision tickets are needed", "Are decision tickets built now, or after charting?");

/// What the ticket that builds is called.
const T: &str = "The page lists the open decisions";

/// Where the answer to "where am I" holds the open decision tickets, and where it says they could not be read.
const LISTED: &str = "open_decision_tickets";
const NOT_READ: &str = "decision_tickets_could_not_be_read";

/// Ask the Tracker to write one, with the user's words agreeing to it. Returns the id the store gave it.
fn write(w: &World, (name, question): (&str, &str), waits_on: &[String]) -> String {
    let cards = vec!["/records/first.md".to_string()];
    let said = decisions::write(&mut lock(&w.shared), &Asked { name, question, kind: None, cards: &cards, waits_on, users_words: AGREED }).unwrap();
    said["decision_ticket"]["id"].as_str().unwrap_or_else(|| panic!("the reply names no ticket: {said}")).to_string()
}

/// One call of a tool, sent as the Orc sends it: what the reply holds, and whether it came back marked as refused.
fn call(w: &World, tool: &str, args: Value) -> (Value, bool) {
    let reply = cope_gate::orc::handle(&w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } })).expect("a message with an id is answered")["result"].clone();
    let text = reply["content"][0]["text"].as_str().unwrap_or_else(|| panic!("the reply holds no text: {reply}"));
    (serde_json::from_str(text).unwrap(), reply["isError"] == true)
}

/// "Where am I", called as the Orc would call it. It is an answer and never a refusal.
fn where_am_i(w: &World) -> Value {
    let (said, refused) = call(w, "where_am_i", json!({}));
    assert!(!refused, "{said}");
    said
}

/// A that can be taken now, B waiting on A, C taken up and D settled, with T, a ticket that builds, ready beside
/// them.
struct Four {
    w: World,
    t: String,
    a: String,
    b: String,
    c: String,
    d: String,
}

fn four(name: &str) -> Four {
    let w = world(name);
    let t = w.store.create(T, "what it delivers", &json!({ "checks": [], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
    w.store.approve(&[t.clone()]).unwrap();
    let a = write(&w, A, &[]);
    let b = write(&w, B, &[a.clone()]);
    let c = write(&w, C, &[]);
    let d = write(&w, D, &[]);
    decisions::take_up(&mut lock(&w.shared), &c).unwrap();
    decisions::close(&mut lock(&w.shared), &d, "ok so we need Decision Teckets then").unwrap();
    Four { w, t, a, b, c, d }
}

// The spec's desk:lists-open-decision-tickets, "Listing them in 'where am I'", in its first case.
// shows: desk:lists-open-decision-tickets
#[test]
fn where_am_i_lists_exactly_the_open_ones_by_name_marks_the_one_that_can_be_taken_now_and_the_one_taken_up() {
    let x = four("decision-listed-where");
    let said = where_am_i(&x.w);

    // Exactly A, B and C, each by its name with its id beside it. Only A is marked as one that can be taken now.
    // B is given as waiting, with what it waits on by name. C is marked as taken up. D, which is settled, is absent.
    assert_eq!(said[LISTED], json!([
        { "id": x.a, "name": A.0, "standing": "can be taken now", "still_waits_on": [] },
        { "id": x.b, "name": B.0, "standing": "waiting", "still_waits_on": [{ "id": x.a, "name": A.0 }] },
        { "id": x.c, "name": C.0, "standing": "taken up", "still_waits_on": [] },
    ]), "{said}");
    assert_eq!(said[NOT_READ], Value::Null, "the store was asked, and answered");
    let whole = said.to_string();
    assert!(!whole.contains(D.0) && !whole.contains(&format!("\"{}\"", x.d)), "a settled one is nowhere in the answer: {whole}");
    // The marks are the Tracker's own words for how a ticket stands.
    assert_eq!((standings::CAN_BE_TAKEN_NOW, standings::WAITING, standings::TAKEN_UP), ("can be taken now", "waiting", "taken up"));

    // They are apart from the plan, which lists exactly the ticket that builds.
    assert_eq!(said["tickets"].as_array().unwrap().iter().map(|t| t["ticket"].clone()).collect::<Vec<_>>(), vec![json!(x.t)], "{said}");
}

/// What the page reads: the one read the Gate gives it, which is GET /api/state.
fn page_reads(w: &World) -> Value {
    cope_gate::api::state(&lock(&w.shared))
}

// The spec's desk:lists-open-decision-tickets, "Listing them in 'where am I'", in its second case.
// shows: desk:lists-open-decision-tickets
#[test]
fn where_the_store_cannot_be_asked_the_answer_says_so_plainly_and_gives_no_list_that_reads_as_no_open_decisions() {
    // With no decision ticket written, the answer holds a list with nothing in it, and says nothing of not reading.
    let none = world("decision-listed-none");
    let said = where_am_i(&none);
    assert_eq!((&said[NOT_READ], &said[LISTED]), (&Value::Null, &json!([])), "{said}");

    // With the stand-in made to fail, the answer says the tickets could not be read, in the store's words, and
    // holds no list at all.
    let x = four("decision-listed-fails");
    *x.w.store.fail.lock().unwrap() = Some("Beads could not be run".into());
    let said = where_am_i(&x.w);
    assert_eq!(said[NOT_READ], "Beads could not be run", "{said}");
    assert_eq!(said[LISTED], Value::Null, "there is no list, and so none that reads as no open decisions: {said}");
    // The page is told the same.
    let page = page_reads(&x.w);
    assert_eq!((&page["situation"][NOT_READ], &page["situation"][LISTED]), (&json!("Beads could not be run"), &Value::Null), "{page}");
}

/// The answer, in the user's words, a spelling slip included.
const ANSWER: &str = "ok so we need Decision Teckets then";

// The spec's desk:says-which-were-taken-up-and-not-settled, "Telling a later Orc what was taken up", as its check
// has it: one stand-in handed to two Gates in turn.
// shows: desk:lists-open-decision-tickets
#[test]
fn a_gate_started_later_over_the_same_store_lists_what_was_taken_up_and_it_is_read_whole_and_closed_with_no_second_taking_up() {
    let first = world("decision-listed-first");
    let c = write(&first, C, &[]);
    let (took, refused) = call(&first, "take_up_decision_ticket", json!({ "ticket": c }));
    assert!(!refused, "{took}");

    // A second Gate, which holds nothing of the first: a record of its own and nothing in memory. All the two
    // share is the ticket store, put where Beads would be.
    let later = world("decision-listed-later");
    lock(&later.shared).tickets = first.store.clone();
    assert!(later.entries().iter().all(|e| !e.to_string().contains(C.0)), "the later Gate's record says nothing of the ticket");

    // "Where am I" on the second lists the ticket, by name, as taken up.
    assert_eq!(where_am_i(&later)[LISTED], json!([{ "id": c, "name": C.0, "standing": "taken up", "still_waits_on": [] }]));

    // Read whole, it gives its question and its cards.
    let (whole, refused) = call(&later, "read_decision_ticket", json!({ "ticket": c }));
    assert!(!refused, "{whole}");
    assert_eq!((&whole["name"], &whole["question"], &whole["cards"], &whole["standing"]), (&json!(C.0), &json!(C.1), &json!(["/records/first.md"]), &json!("taken up")), "{whole}");

    // A close with the user's words then succeeds, with no second taking up.
    let (closed, refused) = call(&later, "close_decision_ticket", json!({ "ticket": c, "answer": ANSWER }));
    assert!(!refused, "{closed}");
    assert_eq!((&closed["decision_ticket"]["standing"], &closed["decision_ticket"]["answer"]), (&json!("settled"), &json!(ANSWER)), "{closed}");
    assert_eq!(first.store.get(&c).unwrap()["answer"].as_str(), Some(ANSWER), "the answer is on the ticket in the store");
    let taken = |w: &World| w.entries().iter().filter(|e| e["kind"] == kinds::DECISION_TICKET_TAKEN_UP || e["body"]["tool"] == "take_up_decision_ticket").count();
    assert_eq!(taken(&later), 0, "the later Gate was never asked to take it up, and did not");
    assert_eq!(taken(&first), 2, "it was taken up once, on the first Gate: the Orc's call and the Tracker's entry");
    assert_eq!(where_am_i(&later)[LISTED], json!([]), "settled, it is no longer listed");
}

/// The decision tickets an answer lists, each by its name with how it is marked.
fn names_and_marks(listed: &Value) -> Vec<(String, String)> {
    listed.as_array().unwrap_or_else(|| panic!("no list: {listed}")).iter().map(|d| (d["name"].as_str().unwrap().to_string(), d["standing"].as_str().unwrap().to_string())).collect()
}

fn named(name: &str, mark: &str) -> (String, String) {
    (name.to_string(), mark.to_string())
}

/// In what the page reads, the decisions are apart from the plan: no decision ticket is among the tickets that
/// build, and no ticket that builds is among the decisions.
fn apart_from_the_plan(x: &Four, page: &Value, open: &[&String]) {
    let ids = |list: &Value, key: &str| list.as_array().unwrap_or_else(|| panic!("no list: {page}")).iter().map(|t| t[key].clone()).collect::<Vec<_>>();
    // The tickets that build, as the page is given them beside where things stand, and as the plan lists them in it.
    assert_eq!(ids(&page["tickets"], "name"), vec![json!(x.t)], "the tickets that build are exactly the one: {page}");
    assert_eq!(ids(&page["situation"]["tickets"], "ticket"), vec![json!(x.t)], "the plan lists exactly the one: {page}");
    assert_eq!(ids(&page["situation"][LISTED], "id"), open.iter().map(|id| json!(id)).collect::<Vec<_>>(), "the decisions are exactly the open decision tickets: {page}");
    assert!(!open.contains(&&x.t), "and the ticket that builds is none of them");
}

// The spec's frontend:lists-open-decision-tickets, "Listing them on the page", the automatic half: what the page
// reads, before and after a close made through the Gate, held beside "where am I".
// shows: desk:lists-open-decision-tickets
#[test]
fn what_the_page_reads_holds_the_same_decision_tickets_names_and_marks_as_where_am_i_before_and_after_a_close() {
    let x = four("decision-listed-page-reads");

    let (page, said) = (page_reads(&x.w), where_am_i(&x.w));
    assert_eq!((&page["situation"][LISTED], &page["situation"][NOT_READ]), (&said[LISTED], &said[NOT_READ]), "the page reads what the Orc is told");
    assert_eq!(names_and_marks(&page["situation"][LISTED]), vec![named(A.0, "can be taken now"), named(B.0, "waiting"), named(C.0, "taken up")]);
    apart_from_the_plan(&x, &page, &[&x.a, &x.b, &x.c]);

    // A is closed through the Gate, as the Orc closes one.
    let (closed, refused) = call(&x.w, "close_decision_ticket", json!({ "ticket": x.a, "answer": ANSWER }));
    assert!(!refused, "{closed}");

    // The page's next read shows it gone, and B, which waited only on it, marked as one that can be taken now.
    let (page, said) = (page_reads(&x.w), where_am_i(&x.w));
    assert_eq!((&page["situation"][LISTED], &page["situation"][NOT_READ]), (&said[LISTED], &said[NOT_READ]), "the page reads what the Orc is told");
    assert_eq!(page["situation"][LISTED], json!([
        { "id": x.b, "name": B.0, "standing": "can be taken now", "still_waits_on": [] },
        { "id": x.c, "name": C.0, "standing": "taken up", "still_waits_on": [] },
    ]), "{page}");
    apart_from_the_plan(&x, &page, &[&x.b, &x.c]);
}

const E: (&str, &str) = ("Code written outside the process", "Are the three pieces kept or taken out?");

// The spec's orc:calls-one-by-its-name, "Calling one by its name", for every decision ticket in "where am I".
// shows: desk:lists-open-decision-tickets
#[test]
fn every_decision_ticket_listed_holds_its_name_beside_its_id_and_the_name_of_each_ticket_it_waits_on() {
    let x = four("decision-listed-names");
    // E waits on the ticket that builds, which has not landed.
    let e = write(&x.w, E, &[x.t.clone()]);

    for listed in [where_am_i(&x.w)[LISTED].clone(), page_reads(&x.w)["situation"][LISTED].clone()] {
        let by_name: Vec<(Value, Value)> = listed.as_array().unwrap().iter().map(|d| (d["id"].clone(), d["name"].clone())).collect();
        assert_eq!(by_name, vec![(json!(x.a), json!(A.0)), (json!(x.b), json!(B.0)), (json!(x.c), json!(C.0)), (json!(e), json!(E.0))], "each holds its name beside its id");
        let waits_on = |id: &str| listed.as_array().unwrap().iter().find(|d| d["id"] == id).unwrap()["still_waits_on"].clone();
        assert_eq!(waits_on(&x.b), json!([{ "id": x.a, "name": A.0 }]), "B's entry holds A's name beside A's id");
        assert_eq!(waits_on(&e), json!([{ "id": x.t, "name": T }]), "and E's holds what the ticket that builds is called");
    }
}

/// The stand-in with one thing changed: asked for a single ticket, it counts the asking and fails. Everything
/// else is the stand-in's.
struct CountsSingleAskings {
    store: Arc<InMemory>,
    asked: AtomicUsize,
}

impl Tickets for CountsSingleAskings {
    fn list(&self) -> Result<Vec<Value>, String> {
        self.store.list()
    }
    fn create(&self, title: &str, delivers: &str, cope: &Value) -> Result<String, String> {
        self.store.create(title, delivers, cope)
    }
    fn blocks(&self, name: &str, on: &str) -> Result<(), String> {
        self.store.blocks(name, on)
    }
    fn set(&self, name: &str, cope: &Value) -> Result<(), String> {
        self.store.set(name, cope)
    }
    fn approve(&self, names: &[String]) -> Result<(), String> {
        self.store.approve(names)
    }
    fn claim(&self, name: &str) -> Result<(), String> {
        self.store.claim(name)
    }
    fn put_down(&self, name: &str) -> Result<(), String> {
        self.store.put_down(name)
    }
    fn close(&self, name: &str, why: &str) -> Result<(), String> {
        self.store.close(name, why)
    }
    fn close_decision(&self, id: &str, answer: &str) -> Result<(), String> {
        self.store.close_decision(id, answer)
    }
    fn write_decision(&self, name: &str, question: &str, kind: &str, cards: &[String], waits_on: &[String]) -> Result<String, String> {
        self.store.write_decision(name, question, kind, cards, waits_on)
    }
    fn decisions(&self) -> Result<Vec<Value>, String> {
        self.store.decisions()
    }
    fn get(&self, name: &str) -> Result<Value, String> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        Err(format!("the store was asked for the one ticket {name}"))
    }
}

/// GET `route` on the Gate's listener, as a browser asks: the status and what came back.
fn get(w: &World, route: &str) -> (u16, String) {
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    common::read_reply(&mut s)
}

// What the list is made from, for the spec's desk:lists-open-decision-tickets: the page reads where things stand
// every few seconds with the Gate held, and asking Beads for one ticket empties what it keeps and asks afresh.
// shows: desk:lists-open-decision-tickets
#[test]
fn the_list_is_made_without_asking_the_store_for_any_single_ticket_by_where_am_i_and_by_the_pages_read() {
    let x = four("decision-listed-no-single");
    let want = where_am_i(&x.w)[LISTED].clone();
    assert_eq!(names_and_marks(&want), vec![named(A.0, "can be taken now"), named(B.0, "waiting"), named(C.0, "taken up")]);

    let counting = Arc::new(CountsSingleAskings { store: x.w.store.clone(), asked: AtomicUsize::new(0) });
    lock(&x.w.shared).tickets = counting.clone();
    let said = where_am_i(&x.w);
    assert_eq!((&said[LISTED], &said[NOT_READ]), (&want, &Value::Null), "the same list, names beside ids, with no further asking");
    assert_eq!(page_reads(&x.w)["situation"][LISTED], want);
    // And as the page asks for it, over the Gate's listener.
    let (code, read) = get(&x.w, "/api/state");
    assert_eq!(code, 200, "{read}");
    assert_eq!(serde_json::from_str::<Value>(&read).unwrap()["situation"][LISTED], want);
    assert_eq!(counting.asked.load(Ordering::SeqCst), 0, "the store was asked for no single ticket");
}

// The spec's frontend:lists-open-decision-tickets, "Listing them on the page": the list drawn on the page. That
// the drawing is there is what this checks. That it reads rightly is the spec's check by eye.
// shows: desk:lists-open-decision-tickets
#[test]
fn the_page_the_gate_serves_has_a_heading_for_the_open_decisions_and_draws_the_list_from_the_part_of_the_read_that_holds_them() {
    let x = four("decision-listed-page");
    let (code, page) = get(&x.w, "/");
    assert_eq!(code, 200);

    // A heading of their own, which is not the plan's.
    assert!(page.contains("\"Open decisions\""), "the page has no heading for the open decisions");
    // The list is drawn from the part of the page's one read that holds them, and where they could not be read
    // the page is told so from the same read.
    assert!(page.contains("api/state"), "the page asks for its one read");
    assert!(page.contains(&format!("S.situation.{LISTED}")), "the page does not draw from {LISTED}");
    assert!(page.contains(&format!("S.situation.{NOT_READ}")), "the page does not say where they could not be read");
    // That part of the read, as the page is given it over the listener, is what "where am I" gives.
    let (code, read) = get(&x.w, "/api/state");
    assert_eq!(code, 200, "{read}");
    let read: Value = serde_json::from_str(&read).unwrap();
    assert_eq!(read["situation"][LISTED], where_am_i(&x.w)[LISTED]);
    assert_eq!(names_and_marks(&read["situation"][LISTED]), vec![named(A.0, "can be taken now"), named(B.0, "waiting"), named(C.0, "taken up")]);
    // The two marks the page draws are the Tracker's words for how a ticket stands.
    for mark in [standings::CAN_BE_TAKEN_NOW, standings::TAKEN_UP] {
        assert!(page.contains(&format!("\"{mark}\"")), "the page does not mark one that stands as {mark:?}");
    }
    // Nothing on the page takes one up, puts one down, closes one or writes one: it names none of those acts.
    for act in ["take_up_decision_ticket", "put_down_decision_ticket", "close_decision_ticket", "write_decision_ticket"] {
        assert!(!page.contains(act), "the page names {act}");
    }
}

// The spec's frontend:lists-open-decision-tickets, "Where the list is on the page", as the Overview now has it
// (spec 09, S9): the goal under its label, then "Waiting on you" with the open decisions first and the landed
// work after them, then "Happening now". This holds the order in which the page's source draws the Overview,
// line by line. No check runs the page's script, so it does not hold what a person sees: that is the user's look
// at the page.
// shows: desk:lists-open-decision-tickets
#[test]
fn the_overview_draws_the_goal_under_its_label_then_waiting_on_you_with_the_open_decisions_first_then_happening_now() {
    let x = four("decision-listed-page-order");
    let (code, page) = get(&x.w, "/");
    assert_eq!(code, 200);

    // What draws the Overview: from `function overview()` to the next function.
    let from = page.find("function overview()").expect("the page has no function overview()");
    let overview = &page[from..];
    let overview = &overview[..overview[1..].find("\nfunction ").expect("no function follows overview()") + 1];
    let lines: Vec<&str> = overview.lines().map(str::trim).collect();
    let at = |what: &str| -> usize {
        let found: Vec<usize> = (0..lines.len()).filter(|&n| lines[n].contains(what)).collect();
        assert_eq!(found.len(), 1, "the Overview draws {what} once: {overview}");
        found[0]
    };

    // The goal is drawn once, its label directly above it, and the columns directly after it.
    let goal = at("class: \"lead");
    assert!(lines[goal - 1].contains("\"Goal\"),"), "the goal's label stands directly above the goal: {}", lines[goal - 1]);
    assert!(lines[goal + 1].contains("class: \"cols\""), "the columns stand directly after the goal: {}", lines[goal + 1]);
    // Directly after the label Waiting on you: the open decisions, then the landed work, with nothing between
    // them; then the end of that column and the start of the next, whose first line is the label Happening now.
    let waiting = at("\"Waiting on you\"");
    assert_eq!(goal + 2, waiting - 1, "the first column starts directly after the columns' opening");
    assert_eq!(lines[waiting - 1], "h(\"div\", {},");
    assert_eq!(lines[waiting + 1..waiting + 5].to_vec(), vec!["openDecisions(),", "landedLine(),", "),", "h(\"div\", {},"], "what is drawn directly after Waiting on you");
    assert!(lines[waiting + 5].contains("\"Happening now\""), "Happening now stands directly after the landed work: {}", lines[waiting + 5]);
    assert_eq!(at("\"Happening now\""), waiting + 5);
    // What the Overview used to put between the goal and "Now" is gone.
    assert!(!overview.contains("\"Now\""), "the old heading Now is gone from the Overview");

    // The Overview calls openDecisions() once, counted in its source.
    assert_eq!(overview.matches("openDecisions()").count(), 1, "the Overview calls openDecisions() once");

    // The heading Open decisions is in the page once, as a quoted string, and it is the one the open decisions' box
    // takes: openDecisions() draws its box under BOXES.decisions, which is that string.
    assert_eq!(page.matches("\"Open decisions\"").count(), 1, "the heading Open decisions is in the page once");
    assert!(page.contains("decisions: \"Open decisions\""), "BOXES.decisions is the quoted heading");
    let from = page.find("function openDecisions()").expect("the page has no function openDecisions()");
    let drawn = &page[from..];
    let drawn = &drawn[..drawn[1..].find("\n}").expect("openDecisions() has no end") + 2];
    assert!(drawn.contains("cappedBox(\"decisions\", BOXES.decisions"), "the box of the open decisions takes its heading from BOXES.decisions: {drawn}");
}

/// The tools of the Orc's that only read, each with why it is set aside. Every other tool of the Orc's writes
/// something (a card, a setting, a ticket, a Runner, the record, the project), and the page names none of them.
const ONLY_READ: &[(&str, &str)] = &[
    ("card", "reads one card of the map"),
    ("taxonomy", "tells the kinds of thing in the workspace"),
    ("look_at_map", "looks at another project's map before it is brought in"),
    ("runner_record", "tells what the record holds about one Runner"),
    ("wait_for", "waits for a Runner and tells how it ended"),
    ("wait_for_step", "waits for a step and tells how it ended"),
    ("wait_for_first_contact", "waits for First Contact and tells what it came to"),
    ("map_standing", "tells what the map holds"),
    ("map_against_code", "holds the map up against the code and says what differs"),
    ("standing", "tells what has landed and is not yet in the project"),
    ("proposals", "lists the proposals Retros have made"),
    ("read_chart", "reads the open chart"),
    ("read_decision_ticket", "reads one decision ticket"),
    ("open_decision_tickets", "lists the open decision tickets"),
    ("where_am_i", "tells where things stand"),
];

// The spec's frontend S1: the page names none of the Orc's writing tools. A tool's name is matched as a quoted
// string literal, in double quotes, single quotes or backticks, and never as a bare substring: "land" is inside
// "landed" and "withdraw" inside "withdrawn", which the page needs, and first_contact and set_up are keys of the
// situation the page reads by a dot.
// shows: desk:lists-open-decision-tickets
#[test]
fn the_page_names_none_of_the_orcs_tools_that_write_as_a_quoted_name() {
    let x = four("decision-listed-page-writes-none");
    let listed = cope_gate::orc::handle(&x.w.shared, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).expect("answered")["result"]["tools"].clone();
    let names: Vec<String> = listed.as_array().expect("a list of tools").iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    for (read, why) in ONLY_READ {
        assert!(names.iter().any(|n| n == read), "{read} ({why}) is set aside as only reading and is not a tool of the Orc's any more");
    }
    let writing: Vec<&String> = names.iter().filter(|n| !ONLY_READ.iter().any(|(r, _)| r == &n.as_str())).collect();
    assert!(writing.len() > 20, "the tools that write are taken from the list: {writing:?}");
    let (code, page) = get(&x.w, "/");
    assert_eq!(code, 200);
    for name in writing {
        for quote in ['"', '\'', '`'] {
            assert!(!page.contains(&format!("{quote}{name}{quote}")), "the page names the writing tool {name} as {quote}{name}{quote}");
        }
    }
}
