//! The words the page holds, asked for over the Gate's listener as a browser asks. The page only reads: where
//! something can be changed, its view says so in one set phrase, and says to tell the Orc.
//!
//! Nothing here runs the page's script, so what a person sees is the user's look. This holds only that the words
//! are in the page the Gate serves.

mod common;
use common::world::world;
use cope_gate::gate::lock;
use std::io::Write;

// The spec's frontend S1, "Where something in a view can be changed, the view gives its exact name and 'to change
// this, tell the Orc'". Page-file check.
#[test]
fn the_page_the_gate_serves_holds_to_change_this_tell_the_orc() {
    let w = world("page-words-tell-the-orc");
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let (code, page) = common::read_reply(&mut s);
    assert_eq!(code, 200);
    assert!(page.contains("to change this, tell the Orc"), "the page does not say 'to change this, tell the Orc'");
}

// The spec's frontend S6, "the line 'One project is open in each sitting...' goes". Page-file check.
#[test]
fn the_page_no_longer_says_one_project_is_open_in_each_sitting() {
    let w = world("page-words-one-project");
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let (code, page) = common::read_reply(&mut s);
    assert_eq!(code, 200);
    assert!(!page.contains("One project is open in each sitting"), "the page still holds the line about one project in each sitting");
}

// The spec's frontend T2: the top bar has six tabs, in this order. Page-file check: the labels are read from the
// page's own list of tabs (`TABS`), so the old labels as tabs of the bar make it fail.
#[test]
fn the_top_bar_has_six_tabs_in_order_and_the_graphs_are_one_of_them() {
    let w = world("page-words-six-tabs");
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let (code, page) = common::read_reply(&mut s);
    assert_eq!(code, 200);
    let at = page.find("const TABS = [").expect("the page holds no list of tabs, TABS");
    let list = &page[at + "const TABS = ".len()..];
    let list = &list[..list.find("];").expect("the list of tabs does not end")];
    let mut labels = Vec::new();
    for pair in list.split("[\"").skip(1) {
        let rest = &pair[pair.find('"').unwrap() + 1..];
        let rest = rest.trim_start_matches(|c: char| c == ',' || c == ' ').trim_start_matches('"');
        labels.push(rest[..rest.find('"').unwrap()].to_string());
    }
    assert_eq!(labels, ["Overview", "Plan", "Guidance", "Wiki", "Graphs", "Record"], "the top bar's tabs are {labels:?}");
    for old in ["PlayBooks", "Ontology graph", "Code graph", "Knowledge graph"] {
        assert!(!list.contains(old), "the top bar still has the old tab {old}");
    }
}

/// The source of one function of the page: from the line that begins `start` to the next line that begins `function `.
fn cut_out(page: &str, start: &str) -> String {
    let at = page.find(&format!("\n{start}")).unwrap_or_else(|| panic!("the page holds no line that begins {start}")) + 1;
    let rest = &page[at..];
    let end = rest[1..].find("\nfunction ").map(|e| e + 1).unwrap_or(rest.len());
    rest[..end].to_string()
}

// The spec's frontend T14, "the Wiki shows the card's Behaviours section under the label 'What it does'". Page-file
// check, on the source of what draws a card in the Wiki: `wiki()` draws a card's text through `cardText(`, so the
// test cuts that out (as decision_listed.rs cuts out `function overview()`). The label is already in the ontology
// graph's side panel, so the words anywhere in the page would prove nothing.
#[test]
fn the_wikis_drawing_of_a_card_labels_its_behaviours_section_what_it_does() {
    let w = world("page-words-what-it-does");
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let (code, page) = common::read_reply(&mut s);
    assert_eq!(code, 200);
    let wiki = cut_out(&page, "function wiki()");
    assert!(wiki.contains("cardText("), "wiki() no longer draws a card's text through cardText(; the test must name the function that does");
    // Comments are taken out first, whole lines and the end of a code line: a line is cut at the first `//` that follows a
    // space and is not inside a quoted string (' " or `), so an address such as "http://" is kept. Only code can satisfy the test.
    let draws: String = cut_out(&page, "function cardText(").lines().map(code_of).collect::<Vec<_>>().join("\n");
    assert!(draws.contains("Behaviours"), "cardText( does not look for the Behaviours section");
    assert!(draws.contains("\"What it does\""), "the Wiki's drawing of a card (cardText) does not hold 'What it does' as the label of the Behaviours section");
}

/// A line of the page's script without its `//` comment.
fn code_of(line: &str) -> &str {
    let (mut quote, mut prev) = (None::<char>, ' ');
    for (i, ch) in line.char_indices() {
        match quote {
            Some(q) => { if ch == q && prev != '\\' { quote = None; } }
            None => {
                if matches!(ch, '\'' | '"' | '`') { quote = Some(ch); }
                else if ch == '/' && line[i + 1..].starts_with('/') && (prev.is_whitespace() || i == 0) { return &line[..i]; }
            }
        }
        prev = ch;
    }
    line
}

// The spec's frontend T1, T9: the far-left strip has three buttons, "Projects and COPE", "Guidance" and "Settings".
// Page-file check on the strip's own drawing, `drawRail()`, comments taken out. "Guidance" is a tab's label and
// "Projects and COPE" is also the left panel's heading, so the words anywhere in the page would prove nothing.
#[test]
fn the_far_left_strip_draws_three_buttons_projects_and_cope_guidance_and_settings() {
    let w = world("page-words-the-strip");
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let (code, page) = common::read_reply(&mut s);
    assert_eq!(code, 200);
    let rail: String = cut_out(&page, "function drawRail()").lines().map(code_of).collect::<Vec<_>>().join("\n");
    for label in ["Projects and COPE", "Guidance", "Settings"] {
        assert!(rail.contains(&format!("\"{label}\"")), "the far-left strip (drawRail) does not draw a button labelled {label}");
    }
    assert!(!rail.contains("Guidance and tools"), "the far-left strip still labels its second button 'Guidance and tools'");
}

/// The page the Gate serves, asked for as a browser asks.
fn the_page(name: &str) -> String {
    let w = world(name);
    let port = lock(&w.shared).port;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let (code, page) = common::read_reply(&mut s);
    assert_eq!(code, 200);
    page
}

/// A page's source without its `//` comments.
fn without_comments(source: &str) -> String {
    source.lines().map(code_of).collect::<Vec<_>>().join("\n")
}

/// Every file under a folder, with its text.
fn cards_under(dir: &std::path::Path, found: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let path = e.unwrap().path();
        if path.is_dir() { cards_under(&path, found); } else if path.extension().is_some_and(|x| x == "md") { found.push(std::fs::read_to_string(&path).unwrap()); }
    }
}

/// The names of the PlayBooks, the roles and the patterns that the playbooks folder at the root of the project holds,
/// read from the front of each card: `name:` of a PlayBook and of an agent pattern, `role:` of a role.
fn names_in_the_playbooks_folder() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("playbooks");
    let mut cards = Vec::new();
    cards_under(&root, &mut cards);
    let mut names = Vec::new();
    for text in cards {
        let front: Vec<&str> = text.strip_prefix("---").map(|r| r.split("\n---").next().unwrap_or("").lines().collect()).unwrap_or_default();
        let said = |key: &str| front.iter().find_map(|l| l.strip_prefix(key).map(|v| v.trim().trim_matches('"').to_string()));
        let kind = said("type:").unwrap_or_default();
        let name = match kind.as_str() { "PlayBook" | "Agent pattern" => said("name:"), "Role" => said("role:"), _ => None };
        if let Some(n) = name.filter(|n| !n.is_empty()) { if !names.contains(&n) { names.push(n); } }
    }
    names
}

// The ticket's "the page names none of today's PlayBooks, roles or patterns, read by the test from the playbooks
// folder at the root of the project and looked for as quoted names in the page's source (the Plan tab's key 'plan'
// is today such a name and is renamed)". A name is looked for between double quotes, single quotes and backticks,
// in the page's code with its comments taken out.
#[test]
fn the_page_names_no_playbook_role_or_pattern_of_the_playbooks_folder_as_a_quoted_name() {
    let code = without_comments(&the_page("page-words-no-names"));
    let names = names_in_the_playbooks_folder();
    for must in ["charting", "grilling", "runner", "test", "builder", "plan", "build"] {
        assert!(names.iter().any(|n| n == must), "the playbooks folder gives no name {must}: the test reads {names:?}");
    }
    let mut found = Vec::new();
    for n in &names {
        for q in ['"', '\'', '`'] {
            if code.contains(&format!("{q}{n}{q}")) { found.push(format!("{q}{n}{q}")); }
        }
    }
    assert!(found.is_empty(), "the page's code holds names of the playbooks folder as quoted names: {found:?}");
}

// The ticket's "A kind with none shows the Gate's line for the kind (ticket 10) and that none exists yet; the line
// comes from the Gate, not from text fixed in the page", and the selector: "take the names and their order from the
// guidance answer". Page-file check on the Guidance tab's drawing, comments taken out: it draws a selector through
// `choiceBar(`, takes a kind's line from the answer (`.line`), and none of the Gate's lines is in the page.
#[test]
fn the_guidance_tab_draws_a_selector_and_a_kinds_line_from_the_answer_and_holds_none_of_the_lines() {
    let page = the_page("page-words-guidance-tab");
    let tab = without_comments(&cut_out(&page, "function guidanceTab()"));
    assert!(tab.contains("choiceBar("), "the Guidance tab draws no selector (choiceBar)");
    assert!(without_comments(&cut_out(&page, "function askGuidance(")).contains("api/guidance"), "the page does not read the guidance answer from /api/guidance");
    let lines = without_comments(&cut_out(&page, "function emptyKind("));
    assert!(lines.contains(".line"), "a kind with none does not show the line the Gate sent");
    for (what, line) in [("domain ontologies", cope_gate::page::DOMAIN_ONTOLOGY_LINE), ("LawBooks", cope_gate::page::LAWBOOK_LINE), ("WorkBooks", cope_gate::page::WORKBOOK_LINE)] {
        assert!(!page.contains(line), "the page holds the Gate's line for {what}");
        assert!(!page.contains(&line[..30]), "the page holds the start of the Gate's line for {what}");
    }
}

// The ticket's "The guidance answer is not part of the 4-second state read: ask for it when the Guidance tab is
// opened". Page-file check: neither the refresh every 4 seconds nor `draw()` asks for it by address; only the tab's own
// drawing does.
#[test]
fn the_guidance_answer_is_asked_for_when_the_tab_opens_and_not_by_the_refresh() {
    let page = the_page("page-words-guidance-not-refreshed");
    let refresh = without_comments(&cut_out(&page, "async function refresh("));
    assert!(!refresh.contains("api/guidance") && !refresh.contains("askGuidance("), "the refresh every 4 seconds asks for the guidance answer");
    let draw = without_comments(&cut_out(&page, "function draw("));
    assert!(!draw.contains("api/guidance") && !draw.contains("askGuidance("), "draw() asks for the guidance answer whatever tab is open");
    let tab = without_comments(&cut_out(&page, "function guidanceTab()"));
    assert!(tab.contains("askGuidance("), "the Guidance tab does not ask for the answer when it is opened");
    assert!(tab.contains("waitPlace(") || tab.contains("waiting("), "the Guidance tab shows no waiting mark while it waits");
}

// The ticket's "PlayBooks are grouped by who follows them, worked out from what each holds and not from its name: a
// PlayBook with a method ... one with agent patterns ...". Page-file check on the grouping: it reads the PlayBook's
// `method` and its cards' places under `patterns/`.
#[test]
fn playbooks_are_grouped_by_what_each_holds() {
    let page = the_page("page-words-grouped-by-what-they-hold");
    let groups = without_comments(&cut_out(&page, "function playbookGroups("));
    assert!(groups.contains(".method"), "the grouping does not read whether a PlayBook has a method");
    assert!(groups.contains("patterns/"), "the grouping does not read whether a PlayBook holds agent patterns");
    assert!(groups.contains("named_by_settings"), "the PlayBook the settings name is not put first");
}

// The ticket's "Above it a strip shows the patterns with work under way and the patterns most used, by their count of
// steps". Page-file check on the strip's drawing: it counts the steps of each pattern and those not ended.
#[test]
fn the_strip_above_the_catalogue_counts_steps_and_work_under_way() {
    let page = the_page("page-words-pattern-strip");
    let strip = without_comments(&cut_out(&page, "function patternStrip("));
    assert!(strip.contains("stepEnded("), "the strip does not tell work under way from work that ended");
    assert!(strip.contains(".steps"), "the strip does not count the steps of a pattern");
}

// The spec's frontend T3, "The fixed text 'None installed yet.' goes" and "the page no longer reads state.guidance's
// tiers, tools, grants or command_environment". Page-file check, comments taken out: the text is gone, and none of the
// four keys is read from `S.guidance` (also `?.` forms), nor from any name the page binds to `S.guidance`.
#[test]
fn the_panel_holds_no_none_installed_yet_and_the_page_reads_none_of_the_four_keys_of_the_guidance_state() {
    let page = the_page("page-words-the-panel");
    let code = without_comments(&page);
    assert!(!page.contains("None installed yet."), "the page still holds the fixed text 'None installed yet.'");
    let keys = ["tiers", "tools", "grants", "command_environment"];
    for k in keys {
        for dot in [".", "?."] {
            assert!(!code.contains(&format!("S.guidance{dot}{k}")), "the page reads S.guidance{dot}{k}");
            assert!(!code.contains(&format!("S?.guidance{dot}{k}")), "the page reads S?.guidance{dot}{k}");
        }
        for q in ["\"", "'"] { assert!(!code.contains(&format!("guidance[{q}{k}{q}]")), "the page reads guidance[{q}{k}{q}]"); }
    }
    // Every name bound to S.guidance (`const g = S.guidance || {}`, `S && S.guidance`, a destructuring): the keys are not read from it.
    let mut names: Vec<String> = Vec::new();
    for line in code.lines() {
        let mut from = 0;
        while let Some(at) = line[from..].find("S.guidance") {
            let at = from + at;
            from = at + "S.guidance".len();
            // a binding is `<name> = S.guidance` or `<name> = (S && S.guidance` / `= S?.guidance` before it on the same line
            let before = line[..at].trim_end_matches(|c: char| c == ' ' || c == '(' || c == '&' || c == '|');
            let before = before.trim_end_matches("S").trim_end_matches(|c: char| c == ' ' || c == '&' || c == '(');
            if let Some(eq) = before.strip_suffix('=') {
                let name: String = eq.trim_end().chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$').collect::<Vec<_>>().into_iter().rev().collect();
                if !name.is_empty() && !names.contains(&name) { names.push(name); }
            }
        }
    }
    for n in &names {
        for k in keys {
            for dot in [".", "?."] {
                let read = format!("{n}{dot}{k}");
                let hit = code.match_indices(&read).any(|(i, _)| !code[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$' || c == '.'));
                assert!(!hit, "the page reads {read}, and {n} is bound to S.guidance");
            }
        }
    }
}

// The ticket's "draw() never asks for the PlayBook answer": the refresh and the opening of a view ask for it, not the
// drawing. Page-file check on the source of `draw()`, comments taken out: neither the asking function nor its address.
#[test]
fn draw_holds_no_asking_for_the_playbook_answer() {
    let page = the_page("page-words-draw-asks-no-playbooks");
    let draw = without_comments(&cut_out(&page, "function draw("));
    assert!(draw.contains("drawGuidance("), "the test does not read the source of draw(): it must name the function that draws");
    assert!(!draw.contains("askPlaybooks("), "draw() asks for the PlayBook answer");
    assert!(!draw.contains("api/playbooks"), "draw() holds the address of the PlayBook answer");
}

// The ticket's "COPE's first values are not in the page": the Settings table (the words of each setting, the refusals
// row, and a tier's effort) holds none of the first values that it held, which were copied by hand from the Gate's code.
// Page-file check on the source of `SETTING_WORDS`, `refusalsDrawn`, `tierWords` and `tierView`, comments taken out.
#[test]
fn the_settings_table_holds_none_of_copes_first_values() {
    let page = the_page("page-words-no-first-values");
    let table: String = ["const SETTING_WORDS", "function refusalsDrawn(", "const tierWords", "function tierView("].iter().map(|s| without_comments(&cut_out(&page, s))).collect::<Vec<_>>().join("\n");
    assert!(table.contains("fix_rounds") && table.contains("never_read"), "the test does not read the Settings table: it must name the code that holds it");
    // These are the values that were removed: the words and numbers that stood in those four places before this ticket.
    let removed = [
        "COPE's first value is", "COPE's first values are", "COPE's first list is", "first value holds (", // the lines that gave a value
        "5 plain and 1 probing", "plain: 5", "probing: 1",              // refusals
        "10 minutes", "20 minutes",                                       // the command limit, the research limit
        "32 MB", "33,554,432",                                            // the part size
        "is 500", "40,000", "120,000", "two minutes",                     // the line cap, the answer cap, the search time limit
        "node_modules", ".beads", "build, target",                        // the list of build folders
        "the inside of every .git", ".ssh", ".aws", "credential",         // the Gate's own never-read list
        "medium",                                                          // a tier's effort where none is set
    ];
    let found: Vec<&str> = removed.iter().copied().filter(|w| table.contains(w)).collect();
    assert!(found.is_empty(), "the Settings table still holds first values: {found:?}");
}

// The ticket's "the right-hand panel lists every PlayBook the Gate sends, grouped as the Guidance tab groups them, and
// First Contact has a line of its own, shown where the PlayBook answer has `first_contact`; the open panel is not a view that
// keeps the PlayBook answer fresh". Page-file check on the source of the panel's drawing (`drawGuidance` and the
// functions it calls for the PlayBooks and First Contact), comments taken out, and of `usesPlaybooks`.
#[test]
fn the_panel_draws_the_playbooks_the_gate_lists_and_first_contact_and_the_open_panel_does_not_keep_the_answer_fresh() {
    let page = the_page("page-words-panel-playbooks");
    let panel: String = ["function drawGuidance(", "function panelBooks(", "function panelFirstContact(", "function fcAnswer("].iter().map(|s| without_comments(&cut_out(&page, s))).collect::<Vec<_>>().join("\n");
    let drawn = without_comments(&cut_out(&page, "function drawGuidance("));
    assert!(drawn.contains("panelBooks(") && drawn.contains("panelFirstContact("), "drawGuidance does not call the two functions that draw the PlayBooks and First Contact");
    assert!(panel.contains(".kept"), "the panel does not read the PlayBooks the Gate lists (PB.kept)");
    assert!(panel.contains("first_contact"), "the panel does not read the First Contact answer (PB.first_contact)");
    assert!(panel.contains("playbookGroups("), "the panel does not group the PlayBooks as the Guidance tab does (playbookGroups)");
    assert!(panel.contains("openBook("), "a PlayBook's name in the panel does not open its front page");
    let uses = without_comments(&page.lines().find(|l| l.starts_with("const usesPlaybooks")).expect("the page holds no usesPlaybooks"));
    assert!(!uses.contains("view.right"), "the open panel counts as a view that keeps the PlayBook answer fresh: it only shows the one held");
}

// The ticket's "the right-hand panel is open the first time the page is opened in a browser, where nothing is
// remembered; a person's own choice, remembered, holds". Page-file check on the line that makes `view` (comments taken
// out): `right` is read from the remembered `cope.right` with the first value "1" (open), and `left` is left as it was.
#[test]
fn the_right_hand_panel_is_open_at_first_where_nothing_is_remembered() {
    let page = the_page("page-words-panel-starts-open");
    let line = without_comments(&page.lines().find(|l| l.starts_with("const view = ")).expect("the page holds no line that makes `view`"));
    assert!(line.contains("right: store.get(\"cope.right\", \"1\") === \"1\""), "the panel's first value is not open where nothing is remembered: {line}");
    assert!(line.contains("left: store.get(\"cope.left\", \"1\") === \"1\""), "the left panel's first value changed");
}
