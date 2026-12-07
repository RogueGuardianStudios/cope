//! The Orc starts a piece of its own work by a PlayBook it names: spec 04, "Starting the Orc's work by a
//! PlayBook" and "Handing back the method and the cards", all but what they say of decision tickets, and "The
//! Gate knows no PlayBook by name".
//!
//! Every test drives the Orc's tools by a script, one message at a time, on a Gate whose project's settings name
//! the test PlayBook. The work is started by a stand-in PlayBook kept beside that one, which the Gate has never
//! seen. Then the reply and the record are read. Nothing here reaches inside the Gate.

mod common;
use common::book::*;
use common::world::World;
use cope_gate::gate::lock;
use cope_gate::names::{kinds, senders};
use serde_json::{json, Value};

const START: &str = "start_work";

/// What the work is about, as the Orc gives it: space at both ends, a tab, quotes and letters beyond the plain
/// ones, all of which are kept.
const ABOUT: &str = "  How a refund is\tworked out, \"exactly\", für Zoë ";
const SETTLE: &str = "Whether a part refund is allowed, and who signs it off.";

/// What is sent to start work by the stand-in, from the cards given.
fn asking(cards: &[&str]) -> Value {
    json!({ "playbook": NAME, "about": ABOUT, "must_be_settled": SETTLE, "cards": cards })
}

/// Who each entry is from and of what kind, from one place in the record on.
fn trail(w: &World, from: usize) -> Vec<(String, String)> {
    w.entries()[from..].iter().map(|e| (e["session"].as_str().unwrap().to_string(), e["kind"].as_str().unwrap().to_string())).collect()
}

fn of(who: &str, kind: &str) -> (String, String) {
    (who.to_string(), kind.to_string())
}

// The spec's D1: the Desk gains a way to start a piece of work.
// shows: desk:starts-the-orcs-work-by-a-playbook
#[test]
fn the_tool_that_starts_work_is_in_the_orcs_list_of_tools() {
    let books = books("work-listed");
    let w = world_beside(&books, "work-listed", json!({}));
    let names: Vec<Value> = tools(&w).iter().map(|t| t["name"].clone()).collect();
    assert!(names.contains(&json!(START)), "the Orc's list of tools holds it: {names:?}");
}

// The stand-in itself, as the tests that follow rely on it: a PlayBook as any other is, with the two keys on its
// front card and one made-up role that can be read and asks for nothing the Gate refuses.
#[test]
fn the_stand_in_is_a_playbook_with_a_method_and_one_role_of_its_own() {
    let books = books("work-stand-in");
    assert_eq!(cope_gate::playbook::name_of(&books.stand_in), NAME);
    assert_eq!(cope_gate::playbook::says(&books.stand_in, "method").as_deref(), Some(METHOD_AT));
    assert_eq!(cope_gate::playbook::says(&books.stand_in, "finds_facts").as_deref(), Some(ROLE));
    assert_eq!(cope_gate::playbook::says(&books.stand_in, "no_such_key"), None);
    let role = cope_gate::playbook::load(&books.stand_in, ROLE).unwrap();
    assert_eq!((role.playbook.as_str(), role.version.as_str(), role.writing.as_str()), (NAME, VERSION, "none"));
    assert!(cope_gate::playbook::refused(&role).is_none(), "{:?}", cope_gate::playbook::refused(&role));
    assert_eq!(cope_gate::playbook::card_of(&books.stand_in, ROLE).unwrap(), ROLE_AT);
}

// The spec's D1, "Starting the Orc's work by a PlayBook": the first half of its check, all but the decision ticket.
// shows: desk:starts-the-orcs-work-by-a-playbook
#[test]
fn work_is_started_by_the_stand_ins_name_where_no_setting_names_it_and_the_record_holds_one_entry_for_each_start() {
    let books = books("work-started");
    let w = world_beside(&books, "work-started", json!({}));
    // The project's settings name the test PlayBook, and nothing in them mentions the stand-in.
    let settings = lock(&w.shared).settings.clone();
    assert_eq!(settings["playbook"], json!(books.in_settings));
    assert!(!settings.to_string().contains(NAME), "{settings}");
    card(&w, "/parts/a.md", "A", "The first part.", "# Purpose\n\nTo be first.");
    assert!(recorded(&w, kinds::WORK_STARTED).is_empty());

    let from = w.entries().len();
    let (got, refused) = call(&w, START, &asking(&["/parts/a.md"]));
    assert!(!refused, "{got}");
    // The reply holds the name the work goes by from then on.
    assert_eq!(got["work"], "work-1", "{got}");
    // One entry for the start, of a kind of its own: what the work is about, what must be settled, what it starts
    // from, and the PlayBook with its version. What the Orc said is kept as it was given.
    assert_eq!(trail(&w, from), vec![of(senders::ORC, kinds::CALL), of(senders::GATE, kinds::WORK_STARTED), of(senders::ORC, kinds::RESULT)]);
    assert_eq!(recorded(&w, kinds::WORK_STARTED), vec![json!({
        "work": "work-1", "about": ABOUT, "must_be_settled": SETTLE,
        "starts_from": { "cards": ["/parts/a.md"] },
        "playbook": { "name": NAME, "version": VERSION },
    })]);

    // The cards may be none: work can start from a subject the user names. A second start is a second entry, and
    // the work goes by a name of its own.
    let (second, refused) = call(&w, START, &json!({ "playbook": NAME, "about": "A subject the user named", "must_be_settled": SETTLE }));
    assert!(!refused, "{second}");
    assert_eq!(second["work"], "work-2", "{second}");
    let kept = recorded(&w, kinds::WORK_STARTED);
    assert_eq!(kept.len(), 2, "one entry for each start");
    assert_eq!(kept[1], json!({
        "work": "work-2", "about": "A subject the user named", "must_be_settled": SETTLE,
        "starts_from": { "cards": [] },
        "playbook": { "name": NAME, "version": VERSION },
    }));
}

/// A call that must be refused: it comes back marked as refused, the record holds the call and the refusal and
/// nothing as started, and what it said is returned.
fn refused_and_nothing_started(w: &World, args: &Value) -> String {
    let (from, started) = (w.entries().len(), recorded(w, kinds::WORK_STARTED));
    let (got, refused) = call(w, START, args);
    assert!(refused, "it comes back marked as refused: {got}");
    assert_eq!(got["refused"], true, "{got}");
    assert_eq!(trail(w, from), vec![of(senders::ORC, kinds::CALL), of(senders::ORC, kinds::REFUSAL)], "nothing is recorded but the call and its refusal");
    assert_eq!(recorded(w, kinds::WORK_STARTED), started, "nothing is recorded as started");
    got["why"].as_str().unwrap_or_else(|| panic!("the refusal gives no reason: {got}")).to_string()
}

// The spec's D1: the second half of its check, and the refusals the ticket adds to it.
// shows: desk:starts-the-orcs-work-by-a-playbook
#[test]
fn a_start_that_cannot_be_made_is_refused_and_nothing_is_recorded_as_started() {
    let books = books("work-refused");
    let w = world_beside(&books, "work-refused", json!({}));
    card(&w, "/parts/a.md", "A", "The first part.", "# Purpose\n\nTo be first.");

    // A PlayBook's name that is not there.
    let why = refused_and_nothing_started(&w, &json!({ "playbook": "no-such-book", "about": ABOUT, "must_be_settled": SETTLE, "cards": ["/parts/a.md"] }));
    assert!(why.contains("there is no PlayBook called no-such-book"), "{why}");
    // A card named that is not on the map, beside one that is.
    let why = refused_and_nothing_started(&w, &asking(&["/parts/a.md", "/parts/not-there.md"]));
    assert!(why.contains("/parts/not-there.md") && !why.contains("/parts/a.md"), "it says which card: {why}");
    // A PlayBook whose front card does not say which of its cards is its method. It is found, beside the others.
    put(&books.home.join("playbooks").join("blorping").join("PLAYBOOK.md"), "---\ntype: PlayBook\nname: blorping\nversion: 0.0.1\nfinds_facts: nobody\n---\n\n# What every role holds to\n\nNothing.\n");
    put(&books.home.join("playbooks").join("blorping").join("method.md"), "A card at the usual place, which the front card does not name.\n");
    let why = refused_and_nothing_started(&w, &json!({ "playbook": "blorping", "about": ABOUT, "must_be_settled": SETTLE }));
    assert!(why.contains("blorping") && why.contains("`method`"), "{why}");
    // One that names as its method a card it does not hold.
    put(&books.home.join("playbooks").join("blorping").join("PLAYBOOK.md"), "---\ntype: PlayBook\nname: blorping\nversion: 0.0.1\nmethod: lost.md\n---\n");
    let why = refused_and_nothing_started(&w, &json!({ "playbook": "blorping", "about": ABOUT, "must_be_settled": SETTLE }));
    assert!(why.contains("lost.md"), "{why}");
    // A name that two of the PlayBooks kept there give themselves means neither.
    put(&books.home.join("playbooks").join("blorping-again").join("PLAYBOOK.md"), "---\ntype: PlayBook\nname: blorping\nversion: 0.0.2\nmethod: method.md\n---\n");
    put(&books.home.join("playbooks").join("blorping-again").join("method.md"), "The second of that name.\n");
    let why = refused_and_nothing_started(&w, &json!({ "playbook": "blorping", "about": ABOUT, "must_be_settled": SETTLE }));
    assert!(why.contains("more than one PlayBook") && why.contains("blorping-again"), "{why}");

    // No PlayBook named, nothing said of what the work is about, or of what must be settled.
    let why = refused_and_nothing_started(&w, &json!({ "about": ABOUT, "must_be_settled": SETTLE }));
    assert!(why.contains("no PlayBook is named"), "{why}");
    let why = refused_and_nothing_started(&w, &json!({ "playbook": NAME, "about": "  ", "must_be_settled": SETTLE }));
    assert!(why.contains("it does not say what the work is about"), "{why}");
    let why = refused_and_nothing_started(&w, &json!({ "playbook": NAME, "about": ABOUT }));
    assert!(why.contains("it does not say what must be settled"), "{why}");
    // Cards given in a shape the tool does not take are not quietly left out.
    let why = refused_and_nothing_started(&w, &json!({ "playbook": NAME, "about": ABOUT, "must_be_settled": SETTLE, "cards": "/parts/a.md" }));
    assert!(why.contains("`cards` must be a list in which every entry is a string"), "{why}");

    // What was refused is refused for itself: the same start, sound, is made.
    let (got, refused) = call(&w, START, &asking(&["/parts/a.md"]));
    assert!(!refused, "{got}");
    assert_eq!(recorded(&w, kinds::WORK_STARTED).len(), 1);
}

/// The map of a project in which refunds are worked out. A links to B and to C. B links on to a card two links
/// from A. D holds the subject's words, and no card links to it. Returns the text of A and of B, whole.
fn map_of_refunds(w: &World) -> (String, String) {
    let a = card(w, "/parts/a.md", "Refunds", "How a refund is worked out.", "# Purpose\n\nA refund is taken from [the till](/parts/b.md) and written in [the ledger](/deeper/c.md#history). WORDS-ONLY-A-HOLDS.");
    let b = card(w, "/parts/b.md", "The till", "Where money is taken.", "# Purpose\n\nIt holds the float, and is counted by [the counter](/parts/far.md). WORDS-ONLY-B-HOLDS.");
    card(w, "/deeper/c.md", "The ledger", "What was paid, and when.", "# Purpose\n\nEvery payment, in order. WORDS-ONLY-C-HOLDS.");
    card(w, "/parts/far.md", "The counter", "Who counts the till.", "# Purpose\n\nCounts it nightly. WORDS-ONLY-FAR-HOLDS.");
    card(w, "/parts/d.md", "An old note", "How a refund is worked out, exactly.", "# Purpose\n\nHow a refund is worked out, exactly, für Zoë. WORDS-ONLY-D-HOLDS.");
    (a, b)
}

// The spec's D2, "Handing back the method and the cards", with its second addition of 2026-11-23: its check, all
// but the decision ticket.
// shows: desk:starts-the-orcs-work-by-a-playbook
#[test]
fn the_start_hands_back_the_method_word_for_word_each_card_named_whole_and_a_pointer_for_each_card_one_link_on() {
    let books = books("work-handed");
    let w = world_beside(&books, "work-handed", json!({}));
    let (a, b) = map_of_refunds(&w);

    // One card named, which links to two others.
    let (got, refused) = call(&w, START, &asking(&["/parts/a.md"]));
    assert!(!refused, "{got}");
    assert_eq!(got, json!({
        "started": true, "work": "work-1",
        // The method of made-up words, word for word as the stand-in holds it, with its version.
        "playbook": { "name": NAME, "version": VERSION },
        "method": METHOD,
        // The card named, whole.
        "cards": [{ "card": "/parts/a.md", "text": a }],
        // Each of the two it links to, as a pointer: where it is, its title and what it is about.
        "pointers": [
            { "card": "/parts/b.md", "title": "The till", "description": "Where money is taken." },
            { "card": "/deeper/c.md", "title": "The ledger", "description": "What was paid, and when." },
        ],
        "links_that_led_nowhere": [],
    }));
    // A pointer is without its card's text. The card that holds the subject's words and is linked from none of
    // them is not handed back at all, and neither is the card two links on.
    let all = got.to_string();
    for absent in ["WORDS-ONLY-B-HOLDS", "WORDS-ONLY-C-HOLDS", "/parts/d.md", "An old note", "WORDS-ONLY-D-HOLDS", "/parts/far.md", "The counter", "WORDS-ONLY-FAR-HOLDS"] {
        assert!(!all.contains(absent), "the reply holds {absent:?}: {all}");
    }

    // Two cards named, one of them twice and without its leading slash, and one linked from the other. Each is
    // handed back whole, once, in the order given, and a card that is handed back whole is not a pointer too.
    let (got, refused) = call(&w, START, &asking(&["/parts/a.md", "/parts/b.md", "parts/a.md"]));
    assert!(!refused, "{got}");
    assert_eq!(got["cards"], json!([{ "card": "/parts/a.md", "text": a }, { "card": "/parts/b.md", "text": b }]));
    assert_eq!(got["pointers"], json!([
        { "card": "/deeper/c.md", "title": "The ledger", "description": "What was paid, and when." },
        { "card": "/parts/far.md", "title": "The counter", "description": "Who counts the till." },
    ]));
    assert_eq!(recorded(&w, kinds::WORK_STARTED)[1]["starts_from"], json!({ "cards": ["/parts/a.md", "/parts/b.md"] }));

    // No card named: the method and its version, and no card of the map, whole or as a pointer.
    let (got, refused) = call(&w, START, &json!({ "playbook": NAME, "about": ABOUT, "must_be_settled": SETTLE }));
    assert!(!refused, "{got}");
    assert_eq!((&got["method"], &got["playbook"]), (&json!(METHOD), &json!({ "name": NAME, "version": VERSION })));
    assert_eq!((&got["cards"], &got["pointers"], &got["links_that_led_nowhere"]), (&json!([]), &json!([]), &json!([])));
}

// The spec's D2, as the ticket holds it: a link that leads to no card on the map.
// shows: desk:starts-the-orcs-work-by-a-playbook
#[test]
fn a_link_that_leads_to_no_card_gives_no_pointer_the_reply_says_which_it_was_and_the_work_is_started_all_the_same() {
    let books = books("work-nowhere");
    let w = world_beside(&books, "work-nowhere", json!({}));
    map_of_refunds(&w);
    // A card that links to one card there is, and holds a bare word that reads as a link, with no card behind it.
    let e = card(&w, "/parts/e.md", "Large refunds", "Refunds over a hundred.", "# Purpose\n\nThey go to [the till](/parts/b.md). The old rule was kept at /nowhere/at-all.md, which nobody wrote.");

    let (got, refused) = call(&w, START, &asking(&["/parts/e.md"]));
    assert!(!refused, "the work is started all the same: {got}");
    assert_eq!(got["work"], "work-1");
    assert_eq!(recorded(&w, kinds::WORK_STARTED).len(), 1, "and its start is recorded");
    assert_eq!(got["cards"], json!([{ "card": "/parts/e.md", "text": e }]));
    assert_eq!(got["pointers"], json!([{ "card": "/parts/b.md", "title": "The till", "description": "Where money is taken." }]), "no pointer is given for it");
    assert_eq!(got["links_that_led_nowhere"], json!([{ "on": "/parts/e.md", "link": "/nowhere/at-all.md" }]), "the reply says which link led nowhere");
}

/// The method card as a project keeps it for itself, and as a studio keeps it. Each is made-up words of its own.
const OURS: &str = "---\ntype: Method\ntitle: \"How this project wumples\"\n---\n\nIn this project the doshes are distimmed first.\n";
const STUDIOS: &str = "---\ntype: Method\ntitle: \"How the studio wumples\"\n---\n\nIn this studio nobody wumples on a Friday.\n";

/// A studio's folder that holds its own method card and its own front card, at the places the stand-in keeps its.
fn studio(books: &Books) -> std::path::PathBuf {
    let at = books.home.join("studio");
    put(&at.join(METHOD_AT), STUDIOS);
    put(&at.join("PLAYBOOK.md"), "---\ntype: PlayBook\nname: wumpling\nversion: 9.9.9\nmethod: wumple.md\nfinds_facts: thrum-seeker\n---\n\n# What every role holds to\n\nAs the studio has it.\n");
    at
}

// The spec's D2: "Put a project's own version of the method card in place: the reply holds that one."
// shows: desk:starts-the-orcs-work-by-a-playbook, librarian:playbook-cards-are-layered
#[test]
fn the_projects_own_version_of_the_method_card_is_the_one_handed_back() {
    let books = books("work-own-method");
    let w = world_beside(&books, "work-own-method", json!({}));
    let start = || call(&w, START, &json!({ "playbook": NAME, "about": ABOUT, "must_be_settled": SETTLE })).0;
    assert_eq!(start()["method"], METHOD, "with no version of the project's own, the PlayBook's");

    // The project's own layer of a PlayBook is where it is for the PlayBook the settings name: a folder called by
    // the PlayBook's name, among the Gate's own things.
    put(&w.project.join(".cope").join("gate").join("playbooks").join(NAME).join(METHOD_AT), OURS);
    let got = start();
    assert_eq!(got["method"], OURS, "{got}");
    assert_eq!(got["playbook"], json!({ "name": NAME, "version": VERSION }), "the version is still the PlayBook's own");
    assert_eq!(std::fs::read_to_string(books.stand_in.join(METHOD_AT)).unwrap(), METHOD, "the PlayBook as its author wrote it was not changed");
}

// The spec's first addition of 2026-11-23, "A studio's version waits".
// shows: desk:starts-the-orcs-work-by-a-playbook, librarian:playbook-cards-are-layered
#[test]
fn a_studios_folder_named_in_the_settings_changes_nothing_for_a_playbook_found_by_its_name() {
    let books = books("work-studio");
    let layers = json!({ "playbook_layers": [{ "layer": "studio", "folder": studio(&books) }] });
    let (plain, layered) = (world_beside(&books, "work-studio-plain", json!({})), world_beside(&books, "work-studio-layered", layers));
    let (a, _) = map_of_refunds(&plain);
    assert_eq!(map_of_refunds(&layered).0, a);

    let (got, refused) = call(&layered, START, &asking(&["/parts/a.md"]));
    assert!(!refused, "{got}");
    // Neither the studio's method card nor the studio's front card stands in place of the PlayBook's.
    assert_eq!(got["method"], METHOD, "{got}");
    assert_eq!(got["playbook"], json!({ "name": NAME, "version": VERSION }), "{got}");
    // And the whole reply is what a project with no such setting is given.
    assert_eq!(got, call(&plain, START, &asking(&["/parts/a.md"])).0);

    // The project's own version still stands in place of the PlayBook's, with the studio's folder named.
    put(&layered.project.join(".cope").join("gate").join("playbooks").join(NAME).join(METHOD_AT), OURS);
    assert_eq!(call(&layered, START, &asking(&["/parts/a.md"])).0["method"], OURS);
}

// The ticket's rule for the name of the PlayBook the settings name: it is read as that PlayBook is in force.
// shows: desk:starts-the-orcs-work-by-a-playbook, librarian:playbook-cards-are-layered
#[test]
fn work_started_by_the_playbook_the_settings_name_is_handed_that_playbook_as_it_is_in_force_with_every_layer() {
    let books = books("work-in-force");
    // Here the settings name the stand-in itself, and a studio's folder over it.
    let w = world_beside(&books, "work-in-force", json!({ "playbook": books.stand_in, "playbook_layers": [{ "layer": "studio", "folder": studio(&books) }] }));
    let start = || call(&w, START, &json!({ "playbook": NAME, "about": ABOUT, "must_be_settled": SETTLE })).0;
    let got = start();
    assert_eq!(got["method"], STUDIOS, "the studio's version stands in place of the PlayBook's: {got}");
    assert_eq!(got["playbook"], json!({ "name": NAME, "version": "9.9.9" }), "{got}");
    // And the project's own stands in place of the studio's.
    put(&w.project.join(".cope").join("gate").join("playbooks").join(NAME).join(METHOD_AT), OURS);
    assert_eq!(start()["method"], OURS);
}

/// Every file under a folder, however deep.
fn files_under(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        if e.path().is_dir() {
            files_under(&e.path(), out);
        } else {
            out.push(e.path());
        }
    }
}

// The spec's D3, "The Gate knows no PlayBook by name": the search of the Gate's code. Every other test here is run
// with the stand-in, which the Gate has never seen.
// shows: desk:starts-the-orcs-work-by-a-playbook
#[test]
fn the_gates_code_holds_neither_that_word_nor_any_of_the_stand_ins_made_up_names() {
    let mut files = Vec::new();
    files_under(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    for must in ["work.rs", "orc.rs", "playbook.rs", "names.rs"] {
        assert!(files.iter().any(|f| f.ends_with(must)), "the search reads the Gate's code, and {must} is not among what it read");
    }
    // The word is held here as two halves joined, so that this file does not hold it whole either.
    let mut sought = vec![["gril", "ling"].concat(), "blorping".to_string()];
    sought.extend(MADE_UP.iter().map(|name| name.to_lowercase()));
    for file in &files {
        let text = String::from_utf8_lossy(&std::fs::read(file).unwrap()).to_lowercase();
        for name in &sought {
            assert!(!text.contains(name.as_str()), "{} holds {name:?}, in some letter case", file.display());
        }
    }
}
