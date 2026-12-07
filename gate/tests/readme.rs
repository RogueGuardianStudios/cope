//! The README at the top of the folder: spec 06, "The README", and note (e) of the spec, on the Gate's own README.
//!
//! Each test reads a file of the repository as text and looks for what the spec says it holds. The command and the
//! line of each program are read from the file that ships them, `tools/install/install.json`, so the README cannot
//! say one thing and the install program another.
//!
//! The tests of the first part run nothing. Those of the last part, "The README against the finished install", tie
//! the names the README states as fact to the real thing, and some of them run the built Gate on a made-up machine:
//! a made-up home folder and COPE folder with stand-in programs. The real home folder, the real PATH and the real
//! Claude program are never read or run.

mod common;

use common::machine::{in_folder, machine_the_plugin_goes_in_on, Machine};
use cope_gate::install as i;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

/// The top of the repository: the folder above the Gate's.
fn top() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn readme() -> String {
    fs::read_to_string(top().join("README.md")).expect("README.md is at the top of the repository")
}

/// What COPE needs on the machine, as the file that ships holds it.
fn needs() -> Vec<Value> {
    let text = fs::read_to_string(top().join("tools").join("install").join("install.json")).unwrap();
    let list: Value = serde_json::from_str(&text).unwrap();
    list["needs"].as_array().unwrap().clone()
}

/// A command as a person types it: its words with a space between, and a word that holds a space in double quotes.
fn typed(command: &Value) -> String {
    let word = |w: &Value| {
        let w = w.as_str().unwrap();
        if w.contains(' ') { format!("\"{w}\"") } else { w.to_string() }
    };
    command.as_array().unwrap().iter().map(word).collect::<Vec<_>>().join(" ")
}

/// The lines of the README that stand inside a code block.
fn in_code_blocks(readme: &str) -> Vec<String> {
    let mut inside = false;
    let mut lines = Vec::new();
    for line in readme.lines() {
        if line.trim_start().starts_with("```") {
            inside = !inside;
        } else if inside {
            lines.push(line.trim().to_string());
        }
    }
    lines
}

#[test]
fn the_list_that_ships_names_the_five_programs_and_the_yaml_library() {
    let names: Vec<String> = needs().iter().map(|need| need["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(names, ["Claude Code", "git", "Beads", "Python", "Node", "the YAML library for Python"]);
}

#[test]
fn the_readme_gives_each_programs_command_whole_in_a_code_block_as_the_list_holds_it() {
    let readme = readme();
    let code = in_code_blocks(&readme);
    for need in needs() {
        let command = typed(&need["command"]);
        assert!(code.contains(&command), "the README has no code block with the line: {command}");
    }
    // The six, as a person types them, so that a list that lost one would be seen here.
    for command in ["claude --version", "git --version", "bd --version", "python --version", "node --version", "python -c \"import yaml; print(yaml.__version__)\""] {
        assert!(code.iter().any(|line| line == command), "the README has no code block with the line: {command}");
    }
}

#[test]
fn the_readme_gives_each_programs_line_for_getting_it_word_for_word_as_the_list_holds_it() {
    let readme = readme();
    let needs = needs();
    assert_eq!(needs.len(), 6);
    for need in needs {
        let get = need["get"].as_str().unwrap();
        assert!(get.len() > 20, "the list holds a line for {}", need["name"]);
        assert!(readme.contains(get), "the README does not hold, word for word: {get}");
    }
}

#[test]
fn the_readme_names_each_of_the_five_programs() {
    let readme = readme();
    for name in ["Claude Code", "git", "Beads", "`bd`", "Python", "YAML library", "Node"] {
        assert!(readme.contains(name), "the README does not name {name}");
    }
}

#[test]
fn the_readme_says_claude_code_is_to_be_installed_with_its_own_installer_and_not_as_an_npm_package() {
    let readme = readme();
    assert!(readme.contains("only as a file whose name ends in `.exe`"), "the README does not say how a program is found");
    assert!(readme.contains("not as an npm package"), "the README does not say how Claude Code is not to be installed");
}

/// The README holds each of these, word for word.
fn holds(readme: &str, phrases: &[&str]) {
    for phrase in phrases {
        assert!(readme.contains(phrase), "the README does not say: {phrase}");
    }
}

/// The build command, as the build step's own file and the note for Claude give it.
const BUILD: &str = r"powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1";

/// The command that clones the public repo.
const CLONE: &str = "git clone https://github.com/RogueGuardianStudios/cope.git";

#[test]
fn the_readme_says_windows_only_and_that_rust_is_needed_to_build_cope() {
    let readme = readme();
    holds(&readme, &["COPE runs on Windows only", "a sixth, Rust, to build it"]);
    let rust = under(&readme, "### 6. Rust");
    holds(&rust, &["The install does not look for Rust", "The build step does", "https://rustup.rs/"]);
    assert!(in_code_blocks(&rust).iter().any(|line| line == "cargo --version"), "the Rust part gives the command that shows Rust is there");
    for gone in ["Rust is not needed to run COPE", "built and ready"] {
        assert!(!readme.contains(gone), "the README still says: {gone}");
    }
}

#[test]
fn the_readme_says_to_keep_the_folder_where_it_was_cloned_and_why() {
    holds(&readme(), &["keep the folder where you cloned it", "COPE runs from that folder", "COPE breaks if the folder is moved"]);
}

// The README names the release once near the top, and no other version of COPE: the Gate's own version, which is
// the version of its build file.
#[test]
fn the_readme_names_the_release_by_the_gates_own_version() {
    let readme = readme();
    let version = env!("CARGO_PKG_VERSION");
    assert!(readme.find(&format!("This is COPE {version}")).is_some_and(|at| at < readme.find("\n## ").unwrap()), "the release is named before the first part");
    assert!(under(&readme, "### Build").contains(&format!("holds the version, `{version}`")), "the build step's line is said with the version");
}

// A person who clones: the programs, then the clone, then the build, then the install. Nothing tells them to unpack.
#[test]
fn the_readme_has_a_person_clone_then_build_then_install() {
    let readme = readme().replace("\r\n", "\n");
    in_order(&readme, &["## What to have before you start", "### 6. Rust", "## Getting COPE and building it", "### Clone", CLONE, "### Build", BUILD, "## Installing", "/cope"]);
    let code = in_code_blocks(&readme);
    for command in [CLONE, BUILD] {
        assert_eq!(code.iter().filter(|line| *line == command).count(), 1, "the README gives this once, whole, in a code block: {command}");
    }
    assert!(top().join("build.ps1").is_file(), "the build command names a file that is not in the repository");
    for gone in ["unpacked", "Extract All", "Unpack the zip"] {
        assert!(!readme.contains(gone), "the README still says: {gone}");
    }
}

// What the build step does, said as its own file says it, and held against that file.
#[test]
fn the_readme_says_what_the_build_step_does_as_the_build_step_itself_does_it() {
    let build = under(&readme(), "### Build");
    holds(&build, &[
        "The build step builds the Gate and puts it where the install looks for it",
        "a line that starts with `The Gate is built:`",
        "If Rust is not there, it writes nothing and tells you so",
        "a Gate that was already in the `bin` folder is left as it was",
        "It writes in two places and no other",
    ]);
    assert!(build.contains(&format!("at `{}`", gate_typed())), "the place is the list's place for the Gate");
    let script = fs::read_to_string(top().join("build.ps1")).unwrap();
    for words in ["The Gate is built: ", "'bin'", "'cope-gate.exe'", "'gate\\Cargo.toml'", "'gate\\target'", "build --release", "https://rustup.rs/", BUILD] {
        assert!(script.contains(words), "the build step does not hold: {words}");
    }
    assert_eq!(place_of_piece(i::PIECE_GATE), "bin/cope-gate.exe", "the build step puts the Gate at the list's place");
}

// A newer COPE is pulled and built again, with every session closed first.
#[test]
fn the_readme_says_a_newer_cope_is_pulled_and_built_again() {
    let newer = under(&readme(), "### A newer COPE");
    in_order(&newer, &["Close every Claude Code session", "Windows does not replace a program that is running", "git pull", "Run the build step again", "say yes when Claude asks whether to install"]);
    assert!(in_code_blocks(&newer).iter().any(|line| line == "git pull"));
}

// The spec's "running the install again from the new place mends it for new projects only", as it is true of the
// finished install: installing from the new place mends COPE and every project set up from then on, and does not
// mend a project that was set up before the move.
#[test]
fn the_readme_says_installing_again_from_the_new_place_mends_cope_and_new_projects_and_not_a_project_set_up_before() {
    let readme = readme();
    holds(&readme, &["Open the folder, where it is now, in Claude Code", "This mends COPE itself, and every project you set up from now on", "It does not mend a project you set up before the move"]);
    // The command that installs is given whole, in a code block.
    assert!(in_code_blocks(&readme).iter().any(|line| line == r"bin\cope-gate.exe install"), "the README has no code block with the command that installs");
}

// What is known not to work: Windows only, that clone, build and install were never tried on a machine new to COPE,
// and the four limits of a Gate that ends with the session.
#[test]
fn the_readme_names_what_is_known_not_to_work() {
    let known = under(&readme(), "## What is known not to work");
    holds(&known, &[
        "**COPE runs on Windows only,**",
        "**Clone, build and install have not been tried on a machine that never had COPE.**",
        "**The Gate and any working Runners end when Claude closes.**",
        "**A Runner cannot ask a question.**",
        "**There is no stop command.**",
        "**A fix round cannot resume a builder from an earlier sitting.**",
    ]);
    // A Runner and a fix round are each said in a few words, since a bare name tells this reader nothing.
    holds(&known, &["A Runner is one of COPE's helpers", "A fix round sends a builder back to mend what a check found"]);
    assert!(!readme().contains("## What is new in this COPE"), "a first release has nothing earlier to be new against");
}

#[test]
fn the_readme_names_the_three_places_outside_the_folder_that_installing_writes_to_so_it_can_be_undone_by_hand() {
    holds(&readme(), &["three places outside the folder", "`.cope/defaults.json` in your home folder", "`.claude/commands/cope.md` in your home folder", "The plugin's entry in Claude Code", "undo the install by hand"]);
}

#[test]
fn the_readme_says_the_gate_keeps_a_list_of_the_projects_it_has_been_started_on_beside_the_defaults_file() {
    holds(&readme(), &["keeps a list of the projects it has been started on", "`projects.json`, beside the defaults file"]);
}

#[test]
fn the_readme_says_where_copes_own_map_is_and_gives_the_two_commands_that_check_it() {
    let readme = readme();
    holds(&readme, &["COPE's own map", "in the `map` folder"]);
    let code = in_code_blocks(&readme);
    // The check that the cards are OKF, and the map page's build.
    for command in ["python tools/okf/check.py map", "node tools/map-page/try-build.mjs map"] {
        assert!(code.iter().any(|line| line == command), "the README has no code block with the line: {command}");
    }
    // Each is a tool that is in the repository.
    for tool in ["tools/okf/check.py", "tools/map-page/try-build.mjs"] {
        assert!(top().join(tool).is_file(), "{tool} is not in the repository");
    }
    assert!(top().join("map").is_dir());
}

#[test]
fn the_readme_says_the_gate_is_built_from_what_is_in_the_gates_folder() {
    let build = under(&readme(), "### Build");
    holds(&build, &["holds what the Gate is built from, in the `gate` folder, and not the Gate itself"]);
    assert!(top().join("gate").join("Cargo.toml").is_file());
    // The build is the build step's: the README gives no step of cargo's own, and no longer leaves a built Gate to
    // the person.
    let readme = readme();
    assert!(!in_code_blocks(&readme).iter().any(|line| line.starts_with("cargo build")), "the README gives a build of its own beside the build step");
    assert!(!readme.contains("Putting a Gate you built to use is your own business"));
}

fn gates_readme() -> String {
    fs::read_to_string(top().join("gate").join("README.md")).unwrap()
}

#[test]
fn the_gates_readme_no_longer_says_how_the_plugin_is_loaded_on_the_authors_machine() {
    let readme = gates_readme();
    for gone in ["skills folder", "linked into", "on the machine it was written on", "by its full path on the machine", "cope-rc12"] {
        assert!(!readme.contains(gone), "the Gate's README still says: {gone}");
    }
}

#[test]
fn the_gates_readme_gives_the_install_command_and_says_the_plugins_server_file_is_written_by_it() {
    let readme = gates_readme();
    assert!(in_code_blocks(&readme).iter().any(|line| line == r"bin\cope-gate.exe install"), "the Gate's README has no code block with the command that installs");
    holds(&readme, &["The plugin's server file, `plugin/.mcp.json`, is written by the install", "The README at the top of the folder"]);
}

// ---- The README against the finished install ----
//
// What follows ties every name the README states as fact to the real thing: the folder's list, the plugin's manifest,
// the marketplace file, the install's own constants and usage text, and real reports of the built Gate, run on a
// made-up machine (a made-up home and COPE folder with stand-in programs; the real home is never read).

/// The folder's list, as it ships.
fn list() -> Value {
    serde_json::from_str(&fs::read_to_string(top().join("tools").join("install").join("install.json")).unwrap()).unwrap()
}

/// The place the list gives a piece of the folder, by the piece's name.
fn place_of_piece(name: &str) -> String {
    list()["pieces"].as_array().unwrap().iter().find(|piece| piece["name"] == name).unwrap_or_else(|| panic!("the list names the piece {name}"))["place"].as_str().unwrap().to_string()
}

/// The shipped Gate's place as a person types it in PowerShell.
fn gate_typed() -> String {
    place_of_piece(i::PIECE_GATE).replace('/', "\\")
}

fn text_of(list: &Value, keys: &[&str]) -> String {
    keys.iter().fold(list, |at, key| &at[*key]).as_str().unwrap_or_else(|| panic!("the list gives {keys:?}")).to_string()
}

/// The plugin's name from its own manifest, and the marketplace's from the marketplace file, at the places the list
/// gives.
fn plugin_and_marketplace() -> (String, String) {
    let read = |at: PathBuf| -> Value { serde_json::from_str(&fs::read_to_string(&at).unwrap_or_else(|why| panic!("{}: {why}", at.display()))).unwrap() };
    let market = read(in_folder(&top(), &text_of(&list(), &["plugin", "marketplace_file"])));
    let source = market["plugins"][0]["source"].as_str().unwrap().trim_start_matches("./").to_string();
    let manifest = read(top().join(source).join(".claude-plugin").join("plugin.json"));
    (manifest["name"].as_str().unwrap().to_string(), market["name"].as_str().unwrap().to_string())
}

/// The part of the README under one heading, up to the next heading of the same depth or a shallower one.
fn under(readme: &str, heading: &str) -> String {
    let depth = heading.chars().take_while(|c| *c == '#').count();
    let mut inside = false;
    let mut text = String::new();
    for line in readme.lines() {
        let hashes = line.chars().take_while(|c| *c == '#').count();
        if line == heading {
            inside = true;
        } else if inside && hashes > 0 && hashes <= depth && line[hashes..].starts_with(' ') {
            break;
        } else if inside {
            text.push_str(line);
            text.push('\n');
        }
    }
    assert!(inside, "the README has no heading: {heading}");
    text
}

/// Where each of these stands in a text, which is to hold them in this order.
fn in_order(text: &str, phrases: &[&str]) {
    let mut from = 0;
    for phrase in phrases {
        let at = text[from..].find(phrase).unwrap_or_else(|| panic!("the README does not say, after what comes before it: {phrase}"));
        from += at + phrase.len();
    }
}

/// The paragraph a place in the text is in: from the empty line before it to the empty line after it.
fn paragraph_at(text: &str, at: usize) -> &str {
    let start = text[..at].rfind("\n\n").map_or(0, |n| n + 2);
    let end = text[at..].find("\n\n").map_or(text.len(), |n| at + n);
    &text[start..end]
}

// How to open a terminal in the folder is said once, near the top: before the programs.
#[test]
fn the_readme_says_once_near_the_top_how_to_open_a_terminal_in_a_folder() {
    let readme = readme().replace("\r\n", "\n");
    in_order(&readme, &["### Open a terminal in a folder", "Open File Explorer", "Open the folder, so that you see what is in it", "Click the address bar", "Type `powershell` and press Enter", "## What to have before you start"]);
    assert_eq!(readme.matches("address bar").count(), 2, "the steps are given once: the address bar is named, and said what it is");
    assert_eq!(readme.matches("Type `powershell`").count(), 1);
}

// What a program that is not there looks like, near the top.
#[test]
fn the_readme_says_what_a_program_that_is_not_there_looks_like() {
    let readme = readme();
    in_order(&readme, &["`is not recognized`", "Python is different", "Microsoft Store", "`Python was not found`", "## What to have before you start"]);
}

// What the first start of Claude Code asks, so that the one yes to installing is not the first thing asked.
#[test]
fn the_readme_says_what_the_first_start_of_claude_code_asks_before_the_one_yes_to_installing() {
    let installing = under(&readme(), "## Installing");
    in_order(&installing, &["Expect up to three questions", "to sign in", "whether you trust the folder", "your leave to run it", "The command only looks", "This is the one question that installs", "Say yes"]);
    holds(&installing, &["none of them installs anything"]);
    // What Claude Code asks at first start was not seen: it is said as expected, and as the trial's to show.
    holds(&installing, &["is expected to ask", "The trial of the install shows what it does ask"]);
    for flat in ["it asks you to sign in", "it asks whether you trust the folder", "Claude Code asks your leave to run it"] {
        assert!(!installing.contains(flat), "said as shown: {flat}");
    }
}

// Beads is warned of as Claude Code is: it is to be installed in a way that gives bd.exe.
#[test]
fn the_readme_warns_that_beads_is_to_be_installed_in_a_way_that_gives_bd_exe() {
    let readme = readme();
    holds(&readme, &["only as a file whose name ends in `.exe`"]);
    let beads = under(&readme, "### 3. Beads");
    holds(&beads, &["The same warning as for Claude Code holds for Beads", "a file named `bd.exe`", "not the npm package", "COPE will report Beads as missing"]);
    // The program's name is the list's: the first word of the command that shows Beads is there.
    let need = needs().into_iter().find(|need| need["name"] == "Beads").unwrap();
    assert_eq!(format!("{}.exe", need["command"][0].as_str().unwrap()), "bd.exe");
    assert!(in_code_blocks(&beads).iter().any(|line| line == "where.exe bd"), "the Beads part gives the command that shows what file answers");
}

// 'npm', 'session' and 'card' are each said in a few words where first used.
#[test]
fn npm_session_and_card_are_each_said_in_a_few_words_where_first_used() {
    let readme = readme().replace("\r\n", "\n");
    for (word, said) in [("npm", "npm is a program that"), ("session", "A session is"), ("card", "A card is")] {
        let first = readme.find(word).unwrap_or_else(|| panic!("the README uses the word {word}"));
        let paragraph = paragraph_at(&readme, first);
        assert!(paragraph.contains(said), "'{word}' is first used in a paragraph that does not say what it is ('{said}'): {paragraph}");
    }
}

// The install's report is for Claude to read, and Claude says what it holds.
#[test]
fn the_readme_says_the_report_is_for_claude_to_read_and_that_claude_says_what_it_holds() {
    holds(&readme(), &["The report is written for Claude to read, not for you", "a block of text in curly brackets", "Claude reads it and tells you in plain words what it holds"]);
}

/// A made-up machine on which an install gets through every step: the repository's own template of the defaults
/// and a copy of the built Gate at the shipped Gate's place.
fn machine(name: &str) -> Machine {
    let m = machine_the_plugin_goes_in_on(name);
    let template = place_of_piece(i::PIECE_DEFAULTS_TEMPLATE);
    fs::copy(in_folder(&top(), &template), in_folder(&m.cope, &template)).unwrap();
    m.put_gate();
    m
}

/// A path under the made-up home, as the README writes a place in the home folder: from the home, forward slashes.
fn from_home(m: &Machine, path: &Value) -> String {
    let path = PathBuf::from(path.as_str().unwrap_or_else(|| panic!("a whole path: {path}")));
    path.strip_prefix(&m.home).unwrap_or_else(|_| panic!("{} is under the made-up home", path.display())).to_string_lossy().replace('\\', "/")
}

// The places installing writes to are named as the report names them: the three, with the Claude folder under the
// home for the plugin's entry. And the list gives the two files the same places.
#[test]
fn the_readme_names_the_places_installing_writes_to_as_a_real_report_names_them() {
    let readme = readme();
    let changes = under(&readme, "## What installing changes on your machine");
    let m = machine("readme-places");
    let look = m.install_from(&m.cope, &["--look"]);
    let places = look.report[i::PLACES_OUTSIDE].as_array().unwrap_or_else(|| panic!("{}", look.stdout)).clone();
    assert_eq!(places.len(), 3, "{}", look.stdout);
    let list = list();
    let (defaults, command, kept) = (text_of(&list, &[i::DEFAULTS_FILE]), text_of(&list, &[i::COMMAND_FILE, "place"]), text_of(&list, &[i::PLUGIN, i::KEPT_UNDER]));
    assert_eq!(places.iter().map(|place| from_home(&m, &place["path"])).collect::<Vec<_>>(), [defaults.clone(), command.clone(), kept.clone()], "{}", look.stdout);
    // Each by the name the report gives it, with its place in the home folder.
    let named = |n: usize| places[n]["name"].as_str().unwrap().to_string();
    let sentence = |name: &str| format!("{}{}", name[..1].to_uppercase(), &name[1..]);
    holds(&changes, &[
        "three places outside the folder",
        &format!("{}: `{defaults}` in your home folder", sentence(&named(0))),
        &format!("{}: `{command}` in your home folder", sentence(&named(1))),
        &format!("{} in Claude Code", sentence(&named(2))),
        &format!("in the `{kept}` folder of your home folder"),
        "through Claude Code's own plugin commands",
    ]);
    // The one file it writes inside the folder is at the place the list gives.
    holds(&changes, &[&format!("Inside the folder it writes one file, `{}`", text_of(&list, &[i::PLUGIN, "server_file"]))]);
}

// The copies the install keeps beside a file it replaces: their names end '.replaced-' and a date, and the install
// never removes them. And the folder made and removed under the system's temp folder to try the Gate. Each is held
// against a real install on the made-up machine.
#[test]
fn the_readme_names_the_copies_the_install_keeps_and_the_folder_it_makes_and_removes_as_a_real_install_does() {
    let changes = under(&readme(), "## What installing changes on your machine");
    holds(&changes, &["it first keeps a copy beside the file", "the file's name followed by `.replaced-` and the date", "The install never removes these copies", "in the system's temp folder", "removes the folder again"]);

    // A command file of the person's own, replaced on their word.
    let m = machine("readme-copies");
    let command = in_folder(&m.home, &text_of(&list(), &[i::COMMAND_FILE, "place"]));
    fs::create_dir_all(command.parent().unwrap()).unwrap();
    fs::write(&command, "the person's own\n").unwrap();
    let ran = m.install_from(&m.cope, &["--replace"]);
    assert_eq!(ran.report["outcome"], i::INSTALLED, "{}", ran.stdout);
    let copy = PathBuf::from(ran.report["files"][2]["copy"].as_str().unwrap_or_else(|| panic!("a copy was kept: {}", ran.stdout)));
    let (name, of) = (copy.file_name().unwrap().to_string_lossy().to_string(), command.file_name().unwrap().to_string_lossy().to_string());
    let date = name.strip_prefix(&format!("{of}.replaced-")).unwrap_or_else(|| panic!("the copy's name is the file's name, '.replaced-' and a date: {name}"));
    let digits = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    let parts: Vec<&str> = date.split('-').collect();
    assert!(parts.len() == 3 && parts[0].len() == 4 && parts[1].len() == 2 && parts[2].len() == 2 && parts.iter().all(|part| digits(part)), "a date: {date}");
    assert_eq!((copy.parent(), fs::read_to_string(&copy).unwrap().as_str()), (command.parent(), "the person's own\n"), "the copy is beside the file and holds what the file held");
    // The README's example of a copy's name has the same form.
    let example = changes.split('`').find(|span| span.contains(".replaced-2")).expect("the README gives an example of a copy's name");
    let (file, day) = example.split_once(".replaced-").unwrap();
    assert!(text_of(&list(), &[i::DEFAULTS_FILE]).ends_with(file) && day.split('-').map(str::len).collect::<Vec<_>>() == [4, 2, 2], "{example}");
    // The folder of the try was in the temp folder, and is gone.
    let tried = PathBuf::from(ran.report[i::GATE_TRIED]["folder"].as_str().unwrap_or_else(|| panic!("{}", ran.stdout)));
    assert!(tried.starts_with(&m.temp) && !tried.exists() && fs::read_dir(&m.temp).unwrap().next().is_none(), "{}", ran.stdout);
    // Later installs never remove the copy.
    m.install_from(&m.cope, &[]);
    m.install_from(&m.cope, &["--replace"]);
    assert!(copy.is_file(), "the copy is still there after two more installs");
}

// On a moved folder the README says what is true now.
#[test]
fn the_readme_says_what_is_true_of_a_folder_that_was_moved_copied_or_left_behind() {
    let readme = readme();
    let keep = under(&readme, "## Keep the folder where it is");
    in_order(&keep, &[
        "Open the folder, where it is now, in Claude Code",
        "Say yes",
        "This mends COPE itself, and every project you set up from now on",
        "It does not mend a project you set up before the move",
        &format!("`{}` in the project's folder", cope_gate::setup::PROJECT_SETTINGS),
        "keeps the old place",
        "You mend such a project by hand",
        "A move is only a move if the old folder is gone",
        "copied the folder and did not move it",
        "COPE is still in the old place",
        "takes the folder you opened as another folder",
        "It stops and writes nothing",
        "Tell Claude to replace",
    ]);
    // The plugin's half of a move was seen for a plugin added for one project only: the README says the trial shows it.
    holds(&keep, &["has not been tried", "The trial of the install shows it"]);
}

// Taking COPE off a machine: the real commands, made of the plugin's and the marketplace's own names, then the two
// files and any copies, the folder Claude Code keeps under its plugins cache for the marketplace, and the COPE folder.
#[test]
fn the_list_for_taking_cope_off_a_machine_names_the_real_commands_and_what_is_deleted_after_them() {
    let readme = readme();
    let off = under(&readme, "### Taking COPE off your machine");
    let (plugin, market) = plugin_and_marketplace();
    let list = list();
    assert_eq!(plugin, text_of(&list, &[i::PLUGIN, "name"]), "the manifest and the list name the plugin alike");
    let uninstall = format!("claude plugin uninstall {plugin}@{market} --scope user");
    let remove = format!("claude plugin marketplace remove {market} --scope user");
    let code = in_code_blocks(&off);
    assert_eq!(code, [uninstall.clone(), remove.clone()], "the two commands, each whole in a code block, and no other");
    let (defaults, command, kept) = (text_of(&list, &[i::DEFAULTS_FILE]), text_of(&list, &[i::COMMAND_FILE, "place"]), text_of(&list, &[i::PLUGIN, i::KEPT_UNDER]));
    in_order(&off, &[
        "undo the install by hand",
        &uninstall,
        &remove,
        &format!("Delete `{defaults}` in your home folder"),
        &format!("Delete `{command}` in your home folder"),
        "Delete any copies beside those two files",
        "`.replaced-`",
        &format!("Delete the folder `{kept}/plugins/cache/{market}` in your home folder"),
        "Delete the folder you cloned",
    ]);
    // Seen at project scope; user scope is the trial's.
    holds(&off, &["were seen to work for a plugin added for one project only", "has not been tried yet", "the trial of the install shows it"]);
}

// The table of what the folder holds: it names the marketplace file, the Gate's place and the template as the list
// gives them, and each thing it names is in the repository or is the Gate's place.
#[test]
fn each_thing_the_table_of_the_folder_names_is_in_the_repository_or_is_the_gates_place() {
    let table = under(&readme(), "## What else the folder holds");
    let named: Vec<String> = table.lines().filter(|line| line.starts_with("| `")).map(|line| line.split('`').nth(1).unwrap().to_string()).collect();
    assert!(named.len() >= 10, "{named:?}");
    let gate = place_of_piece(i::PIECE_GATE);
    for name in &named {
        assert!(*name == gate || in_folder(&top(), name).exists(), "the table names '{name}', which is not in the repository and is not the Gate's place");
    }
    let list = list();
    for must in [gate.clone(), place_of_piece(i::PIECE_DEFAULTS_TEMPLATE), text_of(&list, &[i::PLUGIN, "marketplace_file"]), "README.md".to_string(), "CLAUDE.md".to_string()] {
        assert!(named.contains(&must), "the table does not name '{must}': {named:?}");
    }
    // Every piece of the folder the list names is in the table, by its own place or by the folder it is in.
    for piece in list["pieces"].as_array().unwrap() {
        let place = piece["place"].as_str().unwrap();
        assert!(named.iter().any(|name| name == place || place.starts_with(&format!("{name}/"))), "the table names no '{place}': {named:?}");
    }
    holds(&table, &["The marketplace file"]);
}

// The Gate's place, and the words that look and replace, are the list's and the usage text's; the four outcomes are
// the install's own constants; and what a look and an install print is what the README says they print.
#[test]
fn the_commands_and_the_outcomes_the_readme_gives_are_the_installs_own() {
    let readme = readme();
    let code = in_code_blocks(&readme);
    let gate = gate_typed();
    for word in ["--look", "--replace"] {
        assert!(i::USAGE.contains(&format!("[{word}]")), "the usage text holds {word}: {}", i::USAGE);
        assert!(code.contains(&format!("{gate} install {word}")), "the README has no code block with the line: {gate} install {word}");
        let asked = i::asked(&[word.to_string()]).unwrap();
        assert_eq!((asked.look, asked.replace), (word == "--look", word == "--replace"));
    }
    assert!(i::USAGE.starts_with("cope-gate install ") && code.contains(&format!("{gate} install")));
    holds(&readme, &[&format!("It is the file `{gate}` in this folder")]);
    // Every line of a code block that runs the shipped Gate runs it from the list's place.
    assert!(code.iter().filter(|line| line.contains("cope-gate")).all(|line| line.starts_with(&gate) || line.starts_with("target\\release\\")), "{code:?}");
    for outcome in [i::INSTALLED, i::NOT_INSTALLED_MISSING, i::NOT_INSTALLED_OTHER_FOLDER, i::FAILED_PART_WAY] {
        assert!(readme.contains(&format!("- `{outcome}`: ")), "the README does not give the outcome, word for word: {outcome}");
    }
    assert!(readme.contains(&format!("`{}`", place_of_piece(i::PIECE_DEFAULTS_TEMPLATE))), "the README names the template as the list does");

    // What a look and an install print, on the made-up machine.
    let m = machine("readme-prints");
    let look = m.install_from(&m.cope, &["--look"]);
    holds(&readme, &["either `found` with where it is, or `missing` with how to get it"]);
    assert!(look.report["programs"].as_array().unwrap().iter().all(|program| program["state"] == "found" && program["path"].is_string()), "{}", look.stdout);
    m.take_away("bd");
    let look = m.install_from(&m.cope, &["--look"]);
    assert!(look.report["programs"].as_array().unwrap().iter().any(|program| program["state"] == "missing" && program["get"].is_string()), "{}", look.stdout);
    m.put_standin("bd");
    let ran = m.install_from(&m.cope, &[]);
    holds(&readme, &["a line that starts with `\"outcome\"`"]);
    assert!(ran.stdout.lines().any(|line| line.trim_start().starts_with("\"outcome\"") && line.contains(&format!("\"{}\"", i::INSTALLED))), "{}", ran.stdout);
    // A second run from the same folder: each file as it was.
    let again = m.install_from(&m.cope, &[]);
    holds(&readme, &["the report says each file is as it was"]);
    assert!(again.report["files"].as_array().unwrap().iter().all(|file| file["state"] == i::AS_IT_WAS), "{}", again.stdout);
}

// Nothing in the README says a trial showed a thing: the trial has not been run.
#[test]
fn the_readme_claims_nothing_was_shown_by_a_trial() {
    let readme = readme().to_lowercase();
    for claim in ["trial showed", "trial has shown", "shown by the trial", "was shown", "proven"] {
        assert!(!readme.contains(claim), "the README says: {claim}");
    }
}

// ---- The fix round: said as expected, and plain for a person who is not a programmer ----

// What only the trial can show is said as expected: that the plugin starts the Gate in each session, that COPE's
// main program runs in every session, and that Claude Code leaves its own copy behind at user scope.
#[test]
fn what_only_the_trial_can_show_is_said_as_expected_and_not_as_shown() {
    let readme = readme();
    for flat in ["it is what starts the Gate in each session", "COPE's main program runs in every session", "and does not remove it"] {
        assert!(!readme.contains(flat), "the README says as shown: {flat}");
    }
    holds(&readme, &["it is what is expected to start the Gate in each session", "COPE's main program is expected to run in every session"]);
    let off = under(&readme, "### Taking COPE off your machine");
    holds(&off, &["Claude Code was seen to leave its own copy of a plugin behind", "The two commands in steps 2 and 3, and the folder of step 7"]);
}

// Five more things only the trial can show are said as expected, each keeping what it tells the person to do or
// expect: that the shipped main program starts where Rust has never been, what COPE says in an empty folder, that the
// command file makes '/cope' work in every folder, where Claude Code keeps its plugins, and, near the top, that COPE
// can then be used in any project folder.
#[test]
fn five_more_things_only_the_trial_can_show_are_said_as_expected_and_not_flat() {
    let readme = readme().replace("
", "
");
    for flat in [
        "built and ready. Rust is needed only",
        "COPE says the folder is a new project and offers to set it up",
        "This is what makes `/cope` work in every folder",
        "Claude Code keeps its plugins in files of its own",
        "and then you can use it in any project folder",
    ] {
        assert!(!readme.contains(flat), "the README says as shown: {flat}");
    }
    // Rust: the folder no longer holds a built main program, so nothing is said of one starting where Rust never was.
    let rust = under(&readme, "### 6. Rust");
    // An empty folder: what to expect is kept.
    let installing = under(&readme, "## Installing");
    in_order(&installing, &[
        "It should start COPE in that folder.",
        "In an empty folder, COPE is expected to say the folder is a new project and to offer to set it up.",
    ]);
    // The command file and the plugins: both in the list of the three places.
    let command = readme.lines().find(|line| line.starts_with("2. The command file:")).expect("the line of the command file");
    assert!(command.contains("This is what is expected to make `/cope` work in every folder."), "{command}");
    let plugin = readme.lines().find(|line| line.starts_with("3. The plugin's entry in Claude Code.")).expect("the line of the plugin");
    assert!(plugin.contains("Claude Code is expected to keep its plugins in files of its own, in the `.claude` folder of your home folder."), "{plugin}");
    // Near the top: the first paragraph under the title.
    let top = paragraph_at(&readme, readme.find("You install it once").expect("the README says COPE is installed once"));
    assert!(readme.find("You install it once").unwrap() < readme.find("
## ").unwrap(), "it is said before the first part");
    assert!(top.contains("You install it once. After that, COPE is expected to work in any project folder when you type `/cope`."), "{top}");
    // None of the five says a trial showed it.
    for part in [rust.as_str(), installing.as_str(), command, plugin, top] {
        let low = part.to_lowercase();
        for claim in ["trial showed", "trial has shown", "shown by the trial", "was shown"] {
            assert!(!low.contains(claim), "the README says: {claim}");
        }
    }
}

// 'not installed: something is missing' is also said where the folder itself is not whole.
#[test]
fn the_readme_says_something_is_missing_is_also_said_where_the_folder_itself_is_not_whole() {
    let readme = readme();
    let line = readme.lines().find(|line| line.starts_with(&format!("- `{}`: ", i::NOT_INSTALLED_MISSING))).expect("the outcome's line");
    assert!(line.contains("a program") && line.contains("this folder itself is not whole") && line.contains("clone COPE again into a new folder, build it"), "{line}");
    // A real install from a folder that lacks a piece ends so. Its own words still speak of the zip COPE was first
    // handed on as, and the README says so and says what they mean for a clone.
    let m = machine("readme-not-whole");
    fs::remove_file(in_folder(&m.cope, &place_of_piece(i::PIECE_DEFAULTS_TEMPLATE))).unwrap();
    let ran = m.install_from(&m.cope, &[]);
    assert_eq!(ran.report["outcome"], i::NOT_INSTALLED_MISSING, "{}", ran.stdout);
    assert!(ran.report["next"].as_str().unwrap().contains("unpack COPE's zip again"), "{}", ran.stdout);
    assert!(line.contains("still say to unpack the zip again") && line.contains("for a clone they mean to clone again"), "{line}");
}

// 'your home folder' is said once, in a few words, where it is first used.
#[test]
fn your_home_folder_is_said_in_a_few_words_where_first_used() {
    let readme = readme().replace("\r\n", "\n");
    let said = "Your home folder is the folder named for you under `C:\\Users`";
    assert_eq!(readme.matches("Your home folder is").count(), 1);
    let first = readme.find("home folder").expect("the README speaks of the home folder");
    assert!(paragraph_at(&readme, first).contains(said), "where the home folder is first named it is not said what it is: {}", paragraph_at(&readme, first));
}

// The install starts in the folder that was cloned; and a new empty folder is made before a terminal is opened in it.
#[test]
fn the_readme_says_to_install_from_the_folder_that_was_cloned_and_to_make_a_new_empty_folder_for_the_first_project() {
    let readme = readme();
    let installing = under(&readme, "## Installing");
    in_order(&installing, &["Open a terminal in the folder you cloned", "If Claude says instead that COPE is not built yet", "Make a new empty folder", "open a terminal in it", "/cope"]);
    assert!(!readme.contains("Open a terminal in another folder"), "it does not say to make the folder first");
}

// The sentence on '.exe' is whole: the install also looks for Claude Code where its own installer puts it. A real
// look finds a Claude Code that is at that place and in no folder of the PATH.
#[test]
fn the_readme_says_the_install_also_looks_for_claude_code_where_its_own_installer_puts_it() {
    let readme = readme().replace("\r\n", "\n");
    let at = readme.find("only as a file whose name ends in `.exe`").expect("the sentence on .exe");
    assert!(paragraph_at(&readme, at).contains("also looks for Claude Code where its own installer puts it"), "{}", paragraph_at(&readme, at));
    let m = machine("readme-usual-place");
    m.take_away("claude");
    let usual = m.put_standin_in_home(".local/bin", "claude");
    let look = m.install_from(&m.cope, &["--look"]);
    let found = look.report["programs"].as_array().unwrap().iter().find(|program| program["name"] == "Claude Code").unwrap().clone();
    assert_eq!((found["state"].as_str(), found["path"].as_str()), (Some("found"), Some(usual.to_string_lossy().as_ref())), "{}", look.stdout);
}

// An empty line stands before each heading.
#[test]
fn an_empty_line_stands_before_each_heading_of_the_readme() {
    let readme = readme().replace("\r\n", "\n");
    let lines: Vec<&str> = readme.lines().collect();
    let mut inside = false;
    let mut headings = 0;
    for (n, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            inside = !inside;
        } else if !inside && line.starts_with('#') && n > 0 {
            headings += 1;
            assert!(lines[n - 1].trim().is_empty(), "no empty line stands before the heading: {line}");
        }
    }
    assert!(headings > 20, "{headings}");
}

// A Gate a person builds themselves holds the paths of their own folders in a few messages, and is not passed on.
#[test]
fn the_readme_says_a_gate_a_person_builds_holds_their_own_folders_paths_and_is_not_to_be_passed_on() {
    let building = under(&readme(), "### Build");
    holds(&building, &["A Gate you build yourself holds the paths of your own folders in a few of its messages", "Do not pass it on to anyone else"]);
}
