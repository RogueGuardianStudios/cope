//! A made-up machine for tests of what COPE does to a person's machine: a made-up home folder, a made-up COPE folder,
//! a made-up PATH folder of stand-in programs and a made-up temp folder, all under the system's temp folder. Nothing
//! of the real person's home is read or written.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The stand-in program, as the build made it. A test never runs this one: it runs a copy under another name.
pub const STANDIN: &str = env!("CARGO_BIN_EXE_standin-program");

/// What a stand-in is told to answer: what to print on standard output and on standard error, and the code to end with.
#[derive(Clone)]
pub struct Answer {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
    /// How long the stand-in waits before it answers, in thousandths of a second.
    pub wait_ms: u64,
    /// Whether the stand-in reads one line from its standard input before it answers, and keeps it: see `heard`.
    pub hears: bool,
    /// The name of a file the stand-in writes, before it answers, into the folder it was started in.
    pub writes: Option<String>,
    /// Whether the stand-in, once it has answered, prints its answer again and again until it is stopped.
    pub goes_on: bool,
}

pub fn answer(stdout: &str, stderr: &str, code: i32) -> Answer {
    Answer { stdout: stdout.to_string(), stderr: stderr.to_string(), code, wait_ms: 0, hears: false, writes: None, goes_on: false }
}

impl Answer {
    /// The same answer, given only after the stand-in has waited this long.
    pub fn after(mut self, wait: std::time::Duration) -> Answer {
        self.wait_ms = wait.as_millis() as u64;
        self
    }

    /// The same answer, given only after the stand-in has read one line from its standard input and kept it.
    pub fn hearing(mut self) -> Answer {
        self.hears = true;
        self
    }

    /// The same answer, printed again and again with nothing between, until the stand-in is stopped.
    pub fn going_on(mut self) -> Answer {
        self.goes_on = true;
        self
    }

    /// The same answer, given after the stand-in has written a file of this name into the folder it was started in.
    pub fn writing(mut self, name: &str) -> Answer {
        self.writes = Some(name.to_string());
        self
    }
}

/// The made-up machine. Its folders are removed when it is dropped.
pub struct Machine {
    root: PathBuf,
    /// The made-up home folder. Its name holds a space.
    pub home: PathBuf,
    /// The made-up COPE folder. Its name holds a space.
    pub cope: PathBuf,
    /// The made-up PATH folder, which holds the stand-ins.
    pub path: PathBuf,
    /// The made-up temp folder: where a program run by `command` makes what it makes for a while. It is empty.
    pub temp: PathBuf,
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Make a machine. `name` keeps it apart from every other test's; `standins` are the names of the programs its
/// PATH folder holds, each a copy of the stand-in program.
pub fn machine(name: &str, standins: &[&str]) -> Machine {
    let root = std::env::temp_dir().join(format!("cope-machine-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let m = Machine { home: root.join("a home"), cope: root.join("a cope"), path: root.join("programs"), temp: root.join("a temp"), root };
    for folder in [&m.home, &m.cope, &m.path, &m.temp] {
        fs::create_dir_all(folder).unwrap();
    }
    for standin in standins {
        m.put_standin(standin);
    }
    m
}

/// Everything under a folder: each file by its path from the folder, written with forward slashes, with its bytes;
/// each folder by its path ending in a slash, with None. Two listings are equal only if the trees are the same byte
/// for byte. A folder that is not there lists as nothing.
pub fn listing(folder: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    fn walk(folder: &Path, under: &str, into: &mut BTreeMap<String, Option<Vec<u8>>>) {
        let Ok(entries) = fs::read_dir(folder) else { return };
        for entry in entries {
            let entry = entry.unwrap();
            let name = format!("{under}{}", entry.file_name().to_string_lossy());
            if entry.file_type().unwrap().is_dir() {
                into.insert(format!("{name}/"), None);
                walk(&entry.path(), &format!("{name}/"), into);
            } else {
                into.insert(name, Some(fs::read(entry.path()).unwrap()));
            }
        }
    }
    let mut all = BTreeMap::new();
    walk(folder, "", &mut all);
    all
}

impl Machine {
    /// Where the program of this name is, or would be, in the PATH folder.
    pub fn standin(&self, name: &str) -> PathBuf {
        self.path.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
    }

    /// Put a stand-in of this name in the PATH folder.
    pub fn put_standin(&self, name: &str) {
        fs::copy(STANDIN, self.standin(name)).unwrap();
    }

    /// Take the program of this name out of the PATH folder.
    pub fn take_away(&self, name: &str) {
        fs::remove_file(self.standin(name)).unwrap();
    }

    /// Put a file that is not a program under this program's name in the PATH folder.
    pub fn put_not_a_program(&self, name: &str) {
        fs::write(self.standin(name), "this is not a program
").unwrap();
    }

    /// Tell a stand-in what to answer every call whose arguments begin with `begin`.
    pub fn tell(&self, name: &str, begin: &[&str], answer: Answer) {
        self.tell_in_turn(name, begin, &[answer]);
    }

    /// Tell a stand-in one answer for each call in turn whose arguments begin with `begin`: the first answer to the
    /// first such call, the second to the second, and the last to every call after it. What it was told before for
    /// the same `begin` is replaced.
    pub fn tell_in_turn(&self, name: &str, begin: &[&str], answers: &[Answer]) {
        let file = self.path.join(format!("{name}.answers"));
        let mut rules: Vec<serde_json::Value> = fs::read_to_string(&file).ok().map(|t| serde_json::from_str(&t).unwrap()).unwrap_or_default();
        let answers: Vec<serde_json::Value> = answers.iter().map(|a| serde_json::json!({ "stdout": a.stdout, "stderr": a.stderr, "code": a.code, "wait_ms": a.wait_ms, "hears": a.hears, "writes": a.writes, "goes_on": a.goes_on })).collect();
        let rule = serde_json::json!({ "begin": begin, "answers": answers });
        match rules.iter_mut().find(|r| r["begin"] == rule["begin"]) {
            Some(old) => *old = rule,
            None => rules.push(rule),
        }
        fs::write(&file, serde_json::Value::Array(rules).to_string()).unwrap();
    }

    /// The record a stand-in keeps of its calls: the arguments of each, in order.
    pub fn calls(&self, name: &str) -> Vec<Vec<String>> {
        let text = fs::read_to_string(self.path.join(format!("{name}.calls"))).unwrap_or_default();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }

    /// What a stand-in kept of each call it was told to hear: the line it read from its standard input ("line"),
    /// the folder it was started in ("folder"), the names of what that folder held ("holds"), and the two names the
    /// home folder is read from as it was handed them ("USERPROFILE" and "HOME").
    pub fn heard(&self, name: &str) -> Vec<serde_json::Value> {
        let text = fs::read_to_string(self.path.join(format!("{name}.heard"))).unwrap_or_default();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }

    /// Where the shipped Gate is, or would be, in the made-up COPE folder.
    pub fn gate(&self) -> PathBuf {
        in_folder(&self.cope, PIECES[0].1)
    }

    /// Put a copy of the built Gate at the shipped Gate's place in the made-up COPE folder.
    pub fn put_gate(&self) {
        fs::copy(super::GATE, self.gate()).unwrap();
    }

    /// Put a stand-in at the shipped Gate's place in the made-up COPE folder, and give the name it is told its
    /// answers by: the name of the file at that place, without its ending. Its record and its answers are kept in
    /// the PATH folder with the others', so the COPE folder is not changed by its being run.
    pub fn put_standin_as_gate(&self) -> String {
        fs::copy(STANDIN, self.gate()).unwrap();
        self.gate().file_stem().unwrap().to_string_lossy().to_string()
    }

    /// Put a stand-in of this name at a place inside the made-up home, such as the usual place a program is
    /// installed to. The place is given with forward slashes. Its record and its answers are kept in the PATH folder with the others', under the same name,
    /// so the home is not changed by its being run.
    pub fn put_standin_in_home(&self, place: &str, name: &str) -> PathBuf {
        let at = place.split('/').fold(self.home.clone(), |at, part| at.join(part)).join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::copy(STANDIN, &at).unwrap();
        at
    }

    /// A second made-up COPE folder on the same machine, beside the first, whose name holds a space too: a whole
    /// COPE folder that an install gets through the defaults file and the plugin from. It is removed with the machine.
    pub fn second_cope(&self) -> PathBuf {
        let folder = self.root.join("another cope");
        make_cope_folder(&folder);
        make_the_plugin_go_in(&folder);
        folder
    }

    /// Move the made-up COPE folder, whole, to a place beside it under this name, as a person moves a folder: the
    /// folder is renamed and nothing else on the machine is changed. From then on `cope` is the new place. Gives the
    /// old place, where nothing is any more.
    pub fn move_cope(&mut self, name: &str) -> PathBuf {
        let (old, new) = (self.cope.clone(), self.root.join(name));
        assert!(!new.exists(), "nothing is at the new place yet");
        // A program that has just ended in the folder may hold it a moment longer.
        let mut moved = fs::rename(&old, &new);
        for _ in 0..100 {
            if moved.is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
            moved = fs::rename(&old, &new);
        }
        moved.unwrap();
        assert!(!old.exists() && new.is_dir());
        self.cope = new;
        old
    }

    /// A Command for a program, with the two names the home folder is read from pointed at the made-up home and
    /// PATH set to the made-up PATH folder alone. Name the program by its whole path (`standin` gives a stand-in's):
    /// a bare name is looked for by the system in more places than PATH.
    ///
    /// The other names a program may read a person's folders from are pointed inside the made-up home too, at
    /// folders that are not made, or taken away, so that nothing run this way is led to the real person's folders.
    /// Every stand-in started by it, or by a program it starts, keeps its record in the PATH folder.
    pub fn command(&self, program: impl AsRef<OsStr>) -> Command {
        let mut c = Command::new(program);
        c.env("USERPROFILE", &self.home).env("HOME", &self.home).env("PATH", &self.path);
        c.env("APPDATA", self.home.join("AppData").join("Roaming")).env("LOCALAPPDATA", self.home.join("AppData").join("Local"));
        c.env_remove("HOMEDRIVE").env_remove("HOMEPATH");
        // What the program makes for a while it makes in the made-up temp folder, where a test can see it.
        c.env("TEMP", &self.temp).env("TMP", &self.temp);
        c.env("COPE_STANDIN_RECORDS", &self.path);
        // The endings Windows can run are the made-up machine's list, and not the real machine's.
        c.env("PATHEXT", ENDINGS);
        // A Gate started this way reads the machine's stored settings from a made-up place, never from Windows.
        c.env(cope_gate::machine::VARIABLE, super::made_up_machine_settings(&self.root.join("the machine")));
        c
    }
}

/// The made-up machine's list of the endings Windows can run, as the machine's own setting holds it: each ending
/// with its dot, apart by semicolons. They are written small, as the stand-ins' files are named.
pub const ENDINGS: &str = ".com;.exe;.bat;.cmd";

/// The made-up machine's list of endings, one by one: what a test hands the Gate's code in place of the machine's.
pub fn endings() -> Vec<String> {
    ENDINGS.split(';').map(str::to_string).collect()
}

/// A place inside a folder, given with forward slashes.
pub fn in_folder(folder: &Path, place: &str) -> PathBuf {
    place.split('/').fold(folder.to_path_buf(), |at, part| at.join(part))
}

/// The top of the repository.
pub fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// The one place inside the COPE folder that the Gate's code holds: that of the file that names all the others.
pub const LIST: &str = "tools/install/install.json";

/// The pieces of the COPE folder: (the name the report gives it, its place, whether it is a folder).
pub const PIECES: [(&str, &str, bool); 9] = [
    ("gate", "bin/cope-gate.exe", false),
    ("defaults_template", "defaults.template.json", false),
    ("playbook", "playbooks/runner", true),
    ("workbooks", "workbooks", true),
    ("plugin_marketplace", MARKETPLACE_FILE, false),
    ("plugin_manifest", "plugin/.claude-plugin/plugin.json", false),
    ("plugin_command_text", COMMAND_TEXT, false),
    ("the cards are OKF", "tools/okf/check.py", false),
    ("write the indexes", "tools/okf/index.mjs", false),
];

/// The five programs and the YAML library: (the name the report gives it, the stand-in that answers for it, what
/// its command's arguments begin with, what the stand-in prints, the version the report is to hold).
pub const NEEDS: [(&str, &str, &str, &str, &str); 6] = [
    ("Claude Code", "claude", "--version", "2.99.1 (Claude Code)\n", "2.99.1 (Claude Code)"),
    ("git", "git", "--version", "git version 2.99.2.windows.1\n", "git version 2.99.2.windows.1"),
    ("Beads", "bd", "--version", "bd version 0.99.3 (made up)\n", "bd version 0.99.3 (made up)"),
    ("Python", "python", "--version", "Python 3.99.4\r\n", "Python 3.99.4"),
    ("Node", "node", "--version", "v99.5.0\n", "v99.5.0"),
    ("the YAML library for Python", "python", "-c", "9.9.6\n", "9.9.6"),
];

/// What the stand-in for Claude Code is asked for its list of plugins with.
pub const PLUGIN_LIST: [&str; 3] = ["plugin", "list", "--json"];

/// A made-up machine with all five programs there, each told what version to print, and a made-up COPE folder
/// holding the repository's own list of what COPE needs and every piece that list names, among them the marketplace
/// file, the plugin's own file and the text of the plugin's command. The pieces are made up:
/// the Gate's is a file that is not the Gate, and a test that runs the Gate from its place in the folder puts a
/// copy of the built Gate there itself. The made-up home is empty.
///
/// The stand-in for Claude Code answers 'plugin list --json' with a list that holds no plugin, unless a test tells
/// it otherwise.
pub fn whole_machine(name: &str) -> Machine {
    let m = machine(name, &["claude", "git", "bd", "python", "node"]);
    for (_, standin, begin, prints, _) in NEEDS {
        m.tell(standin, &[begin], answer(prints, "", 0));
    }
    m.tell("claude", &PLUGIN_LIST, answer("[]\n", "", 0));
    make_cope_folder(&m.cope);
    m
}

/// Make of a folder a made-up COPE folder: the repository's own list of what COPE needs and every piece that list
/// names, made up, among them the marketplace file, the plugin's own file and the text of the plugin's command.
pub fn make_cope_folder(folder: &Path) {
    fs::create_dir_all(in_folder(folder, LIST).parent().unwrap()).unwrap();
    fs::copy(in_folder(&repository(), LIST), in_folder(folder, LIST)).unwrap();
    for (_, place, is_folder) in PIECES {
        let at = in_folder(folder, place);
        if is_folder {
            fs::create_dir_all(&at).unwrap();
            fs::write(at.join("a card.md"), "made up
").unwrap();
        } else {
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(&at, "made up
").unwrap();
        }
    }
    fs::create_dir_all(in_folder(folder, COMMAND_TEXT).parent().unwrap()).unwrap();
    fs::write(in_folder(folder, COMMAND_TEXT), "made up
").unwrap();
}

/// Give a made-up COPE folder what an install needs to get through the defaults file and the plugin: a template of
/// the defaults that reads as settings, and a made-up marketplace file that names the marketplace `MARKET` and one
/// plugin, 'cope', at './plugin'.
pub fn make_the_plugin_go_in(folder: &Path) {
    fs::write(in_folder(folder, "defaults.template.json"), "{ \"cards\": \"map\" }
").unwrap();
    let market = in_folder(folder, MARKETPLACE_FILE);
    fs::create_dir_all(market.parent().unwrap()).unwrap();
    fs::write(market, serde_json::json!({ "name": MARKET, "owner": { "name": "Made Up" }, "plugins": [{ "name": "cope", "source": "./plugin" }] }).to_string()).unwrap();
}

/// The text of the plugin's command in the COPE folder, as the repository's own list places it, and the command of
/// the person's own that the install writes under the home folder.
pub const COMMAND_TEXT: &str = "plugin/commands/cope.md";
pub const COMMAND_FILE: &str = ".claude/commands/cope.md";

/// The made-up marketplace file's place in the COPE folder, and the made-up name it gives the marketplace.
pub const MARKETPLACE_FILE: &str = ".claude-plugin/marketplace.json";
pub const MARKET: &str = "zorp-market";

/// A whole machine on which an install gets through the defaults file and the plugin: a template of the defaults
/// that reads as settings, a made-up marketplace file, and a stand-in for Claude Code that answers the first three
/// of the four plugin calls with code 0, the list read for looking with one that holds no plugin, and the list
/// after them with 'cope' in place: enabled, at user scope, read from the plugin's folder in this COPE folder.
pub fn machine_the_plugin_goes_in_on(name: &str) -> Machine {
    let m = whole_machine(name);
    make_the_plugin_go_in(&m.cope);
    for begin in [&["plugin", "validate"][..], &["plugin", "marketplace", "add"], &["plugin", "install"]] {
        m.tell("claude", begin, answer("done (made up)\n", "", 0));
    }
    let in_place = serde_json::json!([{ "id": format!("cope@{MARKET}"), "scope": "user", "enabled": true, "installPath": "", "readFromFolder": m.cope.join("plugin") }]);
    m.tell_in_turn("claude", &PLUGIN_LIST, &[answer("[]\n", "", 0), answer(&format!("{in_place}\n"), "", 0)]);
    m
}

/// Everything under a folder, as `listing` gives it.
pub type Listing = BTreeMap<String, Option<Vec<u8>>>;

/// What one run of the install came to: its ending code, the one report it printed, its standard output as it was,
/// and the calls the stand-in for Claude Code recorded during this run and no earlier one.
pub struct Ran {
    pub code: Option<i32>,
    pub report: serde_json::Value,
    pub stdout: String,
    pub calls: Vec<Vec<String>>,
}

/// What a run wrote under the made-up home and the COPE folder it was run from: each file that is new or changed,
/// by its whole path; among them the copies kept of files that were replaced, which hold what the person's file held
/// and are not searched; and every path found in the others that is under none of the made-up home, that COPE
/// folder and the made-up PATH folder, each with the file it stands in.
pub struct Written {
    pub files: Vec<PathBuf>,
    pub copies: Vec<PathBuf>,
    pub other_paths: Vec<String>,
}

pub fn words(call: &[&str]) -> Vec<String> {
    call.iter().map(|word| word.to_string()).collect()
}

/// The version call and the one list call: what a run asks of Claude Code while it looks.
pub fn the_two() -> Vec<Vec<String>> {
    vec![words(&["--version"]), words(&PLUGIN_LIST)]
}

/// The four calls of "The plugin, put in place through Claude Code's own commands", for one COPE folder, in order.
pub fn the_four(folder: &Path) -> Vec<Vec<String>> {
    let folder = folder.to_string_lossy().to_string();
    vec![words(&["plugin", "validate", &folder]), words(&["plugin", "marketplace", "add", &folder, "--scope", "user"]), words(&["plugin", "install", &format!("cope@{MARKET}"), "--scope", "user"]), words(&PLUGIN_LIST)]
}

/// A path as text, written with forward slashes.
pub fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Every string a JSON value holds, keys and all.
pub fn strings(value: &serde_json::Value, into: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => into.push(text.clone()),
        serde_json::Value::Array(list) => list.iter().for_each(|v| strings(v, into)),
        serde_json::Value::Object(map) => map.iter().for_each(|(key, v)| {
            into.push(key.clone());
            strings(v, into);
        }),
        _ => {}
    }
}

/// Every path a text holds, each from where it begins to the end of the text: a drive letter, a colon and a slash
/// of either kind; or, at the start of the text, two backslashes or a slash. The address of a page on the web is
/// not one.
pub fn paths_in(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut found: Vec<&str> = (0..b.len().saturating_sub(2))
        .filter(|&i| b[i].is_ascii_alphabetic() && b[i + 1] == b':' && (b[i + 2] == b'\\' || b[i + 2] == b'/'))
        .filter(|&i| !(b[i + 2] == b'/' && b.get(i + 3) == Some(&b'/')))
        .filter(|&i| i == 0 || !b[i - 1].is_ascii_alphanumeric())
        .map(|i| &text[i..])
        .collect();
    if text.starts_with("\\\\") || text.starts_with('/') {
        found.push(text);
    }
    found
}

/// Whether a path, as `paths_in` gives it, is one of these folders or under one of them: it begins as the folder
/// does, however its slashes are written and in whatever letter case, and what follows is the end of the text, a
/// slash, or a letter that is no part of a name. A path in a sentence runs on into the sentence, so a name that only
/// begins as a folder's does and goes on after a space is taken as under it: the search is that much weaker in a
/// sentence than in a text that is a path and nothing else.
pub fn under_one_of(path: &str, folders: &[PathBuf]) -> bool {
    let plain = |text: &str| {
        let mut plain = text.replace('\\', "/").to_lowercase();
        while plain.contains("//") {
            plain = plain.replace("//", "/");
        }
        plain
    };
    let path = plain(path);
    folders.iter().any(|folder| {
        let folder = plain(&folder.to_string_lossy());
        let folder = folder.trim_end_matches('/');
        path.strip_prefix(folder).is_some_and(|rest| rest.chars().next().is_none_or(|next| !(next.is_alphanumeric() || next == '-' || next == '_')))
    })
}

/// Every path the texts hold that is under none of these folders.
pub fn paths_under_none(texts: &[String], folders: &[PathBuf]) -> Vec<String> {
    texts.iter().flat_map(|text| paths_in(text)).filter(|path| !under_one_of(path, folders)).map(str::to_string).collect()
}

/// Tell the stand-in for Claude Code what its next lists of plugins hold, one for each list call from now on, and
/// the last for every call after them.
pub fn next_lists(m: &Machine, lists: &[serde_json::Value]) {
    let earlier = m.calls("claude").iter().filter(|call| call[..] == words(&PLUGIN_LIST)[..]).count();
    let mut answers: Vec<Answer> = (0..earlier).map(|_| answer("[]\n", "", 0)).collect();
    answers.extend(lists.iter().map(|entries| answer(&format!("{entries}\n"), "", 0)));
    m.tell_in_turn("claude", &PLUGIN_LIST, &answers);
}

/// What marks the name of a copy the install keeps of a file it replaces.
pub const COPY_MARK: &str = ".replaced-";

impl Machine {
    /// The folder every folder of this made-up machine is under.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The folders a path that the install writes may be under, for an install from one COPE folder: the made-up
    /// home, that COPE folder, and the folder the programs were found in.
    pub fn roots(&self, folder: &Path) -> Vec<PathBuf> {
        vec![self.home.clone(), folder.to_path_buf(), self.path.clone()]
    }

    /// The made-up home and one COPE folder, listed: what `written_since` compares with.
    pub fn before(&self, folder: &Path) -> (Listing, Listing) {
        (listing(&self.home), listing(folder))
    }

    /// What was written under the made-up home and one COPE folder since they were listed, searched for paths: see
    /// `Written`. A file that reads as JSON is searched string by string, and any other as the text it is.
    pub fn written_since(&self, folder: &Path, before: &(Listing, Listing)) -> Written {
        let mut written = Written { files: Vec::new(), copies: Vec::new(), other_paths: Vec::new() };
        let roots = self.roots(folder);
        for (top, was, is) in [(&self.home, &before.0, listing(&self.home)), (&folder.to_path_buf(), &before.1, listing(folder))] {
            for (name, bytes) in is {
                let Some(bytes) = bytes.filter(|bytes| was.get(&name) != Some(&Some(bytes.clone()))) else { continue };
                let at = in_folder(top, &name);
                if name.contains(COPY_MARK) {
                    written.copies.push(at.clone());
                } else {
                    let text = String::from_utf8_lossy(&bytes).to_string();
                    let mut texts = Vec::new();
                    match serde_json::from_str::<serde_json::Value>(&text) {
                        Ok(value) => strings(&value, &mut texts),
                        Err(_) => texts.push(text),
                    }
                    written.other_paths.extend(paths_under_none(&texts, &roots).into_iter().map(|path| format!("{}: {path}", at.display())));
                }
                written.files.push(at);
            }
        }
        written
    }

    /// Every path a report holds that is under none of the made-up home, the COPE folder the run was from and the
    /// made-up PATH folder, nor under one of the folders given beside them.
    pub fn other_paths_in(&self, folder: &Path, report: &serde_json::Value, also: &[&Path]) -> Vec<String> {
        let mut roots = self.roots(folder);
        roots.extend(also.iter().map(|folder| folder.to_path_buf()));
        let mut texts = Vec::new();
        strings(report, &mut texts);
        paths_under_none(&texts, &roots)
    }

    /// Run the install of the built Gate from one COPE folder, with these words after 'install', and read the one
    /// report it prints: standard output is to be one JSON value and nothing else. Every full run made this way is
    /// searched: nothing it wrote under the made-up home or that COPE folder may hold a path that is under none of
    /// that home, that COPE folder and the folder the programs were found in.
    pub fn install_from(&self, folder: &Path, with: &[&str]) -> Ran {
        self.install_as(folder, with, |_| {})
    }

    /// The same, with the command changed before it is run.
    pub fn install_as(&self, folder: &Path, with: &[&str], change: impl FnOnce(&mut Command)) -> Ran {
        let named = folder.to_string_lossy().to_string();
        let earlier = self.calls("claude").len();
        let before = self.before(folder);
        let mut command = self.command(super::GATE);
        command.arg("install").args(with).args(["--folder", &named]).current_dir(&self.path).stdin(std::process::Stdio::null());
        change(&mut command);
        let out = command.output().unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        let report = serde_json::from_str(&stdout).unwrap_or_else(|why| panic!("standard output is one JSON value and nothing else ({why}): {stdout:?}"));
        let written = self.written_since(folder, &before);
        assert!(written.other_paths.is_empty(), "the install wrote a path that is under none of the made-up home, the COPE folder and the folder of the programs: {:?}", written.other_paths);
        Ran { code: out.status.code(), report, stdout, calls: self.calls("claude").split_off(earlier) }
    }
}
