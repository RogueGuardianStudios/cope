//! Installing COPE on a machine from the one folder it was unpacked to: spec 06.
//!
//! - `cope-gate install --look` only looks: what is here and what is missing. Nothing is written.
//! - `cope-gate install` installs.
//! - `--replace` installs over a COPE that was installed from another folder, and over something named as COPE's
//!   that the install did not write, first copying each file it replaces beside itself.
//! - `--folder <folder>` names the COPE folder. Without it, it is the parent of the folder this program sits in.
//!
//! One report is printed on standard output, as JSON, and nothing else is printed there.
//!
//! # The report
//!
//! The report is the one thing that says what a run came to. It is one JSON object, printed on standard output with
//! nothing before it and nothing after it, whatever the run came to. Only a run that was asked for with words this
//! program does not know prints none: it says so on standard error and ends with code 2. A look-only run that could
//! look ends with code 0. An install ends with 0 for the outcome 'installed', 3 for 'not installed: something is
//! missing', 4 for 'not installed: COPE is installed from another folder' and 5 for 'failed part-way'. A test pins
//! the set of keys for a look-only run and for each of the four outcomes (install_report.rs among the Gate's tests).
//!
//! Always there, in a look-only run and in an install alike:
//! - `run`: 'look' or 'install'.
//! - `folder` and `home`: the COPE folder and the home folder, each a whole path. `home` is null where the home
//!   folder is not known or is not a whole path; every path under it is then null too (in `files` and in
//!   `places_outside_the_folder`), and an install that gets as far as writing fails part-way.
//! - `programs`: each thing COPE needs on the machine, by the `name` the list gives it, with `state` 'found' and
//!   then its whole `path` and the `version` it printed, or `state` 'missing' and then `get`, the line that says
//!   how to get it.
//! - `pieces`: each piece of the folder, by `name`, with `state` 'found' or 'missing' and its whole `path`.
//! - `missing`: the names of what is missing, of the programs and then of the pieces; empty where nothing is.
//! - `is_installed`: whether COPE was installed on the machine as the look found it, before this run wrote
//!   anything: 'not at all'; 'from this folder', where all three places are this folder's; a sentence that begins
//!   'from this folder, but not in full' where only some are; one that begins 'from this folder, which was moved';
//!   'from another folder'; one that begins 'not by COPE's install', where something named as COPE's is the
//!   person's own; or one that begins 'cannot be said'. Where something is missing the list of plugins is not asked
//!   for, only the two files are judged, and the words say so after a comma.
//! - `already_there`: for each of the three places (the defaults file, the command file, the plugin's entry) what the
//!   look found there under `is`, and where it applies the COPE `folder` it names, `why`, and for the plugin's entry
//!   `also`, a sentence for each other entry of the plugin's name that is listed beside this folder's.
//! - `places_outside_the_folder`: the three places outside the COPE folder that an install writes to, so that an
//!   install can be undone by hand: each with its `name`, its whole `path` and `how` it is written to. The third is
//!   the folder the agent host keeps its plugins in, which is changed only by calling the agent host.
//!
//! Always there in an install, beside those:
//! - `outcome`: one of the four, word for word.
//! - `files`: the defaults file, the plugin's server file and the command file, in the order they are written, each
//!   with its `name`, its whole `path` and its `state`: 'written', 'as it was', 'not written', or 'replaced, copy
//!   kept at' and the copy's place, which then stands under `copy` too.
//! - `plugin_entry`: what was done with the plugin's entry in the agent host: 'written', 'as it was' or 'not written'.
//! - `next`: what the person is to do next, in plain words. For 'installed' it is to open another folder in a new
//!   session and run the command. For each of the other three it says that nothing was written or what was, and
//!   what to do to get COPE installed. For 'failed part-way' it says that what was written can stay only where the
//!   run wrote something, and otherwise that it wrote nothing.
//! - `why`, on every outcome but 'installed': what was missing, what was found, or what failed.
//!
//! There only where it applies:
//! - `plugin`: what the list of plugins read by the look held of the plugin; where nothing is missing.
//! - `calls_made`, `plugin_in_place`, `plugin_after`: where the step that puts the plugin in place was gone through:
//!   the calls of the agent host that ended with 0, whether the plugin is in place, and what the list read after the
//!   calls held. On a run where the look's list already showed the plugin in place none of the calls is made, the
//!   folder is not validated again, and `plugin_after` is not there.
//! - `failed_call`: the one call of a program that failed, with what it printed.
//! - `gate_version`: the version line of the Gate in the folder, where it was asked for and gave one.
//! - `gate_tried`: what the try of the Gate came to, where it was started.
//! - `settings_rewritten`: which of the four settings that name a path were rewritten in a defaults file.
//! - `earlier_projects`: a sentence on projects set up before; wherever the look found the folder moved, and
//!   wherever an install rewrote or replaced a setting of the defaults that names a path.
//! - `moved_from` and `moved`: where the look found the folder moved, whatever the run then came to. The first is
//!   the old place, a path. The second is one sentence that fits the run: a look says an install will mend the paths,
//!   'installed' says they were mended, 'something is missing' says nothing was mended, and 'failed part-way' says
//!   the install did not finish.
//! - `other_folder` and `points_at_it`: the other COPE folder that is still there, and which of the three places
//!   name it. `the_persons_own`: which of the three hold something the install did not write.
//! - `cannot_look`: why the look could not be made, where the folder's list is not there or cannot be read, or
//!   gives a place that could be outside the folder. Such a report holds only `run`, `folder`, `home` and this, and
//!   in an install `outcome`, `why` and `next`. A look-only run that cannot look ends with code 3, as an install
//!   does, and its report says nothing of what to do next: `cannot_look` says what is wrong with the folder.
//!
//! A look-only report can hold, of these, `plugin`, `failed_call`, `moved_from`, `moved`, `earlier_projects`,
//! `other_folder`, `points_at_it`, `the_persons_own` and `cannot_look`, and none of the others. Where the agent
//! host's list of plugins was asked for and could not be read, `plugin` is null and `failed_call` holds the call;
//! a look ends with 0 all the same, and an install then writes nothing and fails part-way.
//!
//! # Every path comes from the machine
//!
//! This program holds no path of its own. Every path it writes or reports is under the home folder it read, under
//! the COPE folder it was run from, or where it found a program, with two kinds beside them that are reported and
//! never written. The first is the folder made for the try of the Gate: it is made in the system's temp folder, is
//! removed before the run ends, and is named under `gate_tried` in the report, which is printed and is written to no
//! file. The second is a COPE folder that the machine's own files name: the place the folder was moved from, and
//! another COPE folder that COPE is installed from. No file this program writes holds either; only the copy kept
//! of a file that was replaced holds what that file held, byte for byte. A folder counts as a COPE folder that is
//! still there by what the file that names it points at: for the defaults file, where the very place its setting
//! for the PlayBook names is a folder; for the command file, where the command's text is at its place inside the
//! folder; for the plugin's entry from this marketplace, where the folder the plugin is read from exists; and for each, where the folder
//! holds the list. Only where none of that holds is the folder gone. So an old place left empty is gone, and a
//! folder that still holds what a file points at stops the run, whether or not it is a COPE the install put there.
//!
//! This file names nothing that ships: no program COPE needs, no tool, and no place of a piece of the folder. All
//! of them are read from one file in the folder, and its place is the only place inside the folder held here. What
//! is held here beside it is the names that file gives four of the folder's pieces, to look them up by, and what
//! is true of the agent host alone: the usual place it is installed to under the home folder.
//!
//! Asked to install, it looks first. With anything missing it writes nothing. With nothing missing it goes through
//! its steps in order (`STEPS`), each of which writes one thing or tries one thing; the first that fails ends the
//! run. There are four: the defaults file, the plugin, the person's own command file, and the try of the Gate.
//! Where all four went through the outcome is 'installed'.
//!
//! The look also judges whose what is already on the machine is (`Standing`): the defaults file, the command file,
//! and the plugin's entry in the agent host's list. A look-only run says it, and an install acts on it. That is the
//! place of every judgement that is made before anything is written (`before_the_steps`).
//!
//! Each of the three is this folder's, another COPE folder's, a COPE folder's that is gone, the person's own, or
//! cannot be read. Another COPE folder
//! is found as a path: from the marker of the command file, which holds it whole; from the defaults file's setting
//! for the PlayBook, worked back from the PlayBook's place inside a COPE folder as the list gives it; and from the
//! folder the agent host says it reads the plugin from, worked back from the plugin's place inside a COPE folder
//! as the marketplace file gives it. The copy the agent host keeps of a plugin in a folder of its own is never a
//! COPE folder. Where another COPE folder is still there, or one of the three is the person's own (a command file
//! with no marker, a defaults file whose setting names no COPE folder, a plugin of the name from another
//! marketplace), an install stops before anything is written and says so, unless it was asked to replace. Asked
//! to replace, it goes on as on a machine that has none of them: the agent host is called just as it is there,
//! and nothing is taken out of its plugins.
//!
//! Where the defaults file or the command file names a COPE folder that is no longer there, that folder is found as
//! a path in the same two ways, and nothing names another COPE folder that is there, and nothing is the person's
//! own, the folder was moved: this folder is that one at a new place. An install then mends the paths with no word
//! to replace. Of the defaults file only the four settings that name a path are rewritten, the command file is
//! written again, each first copied beside itself; the server file is written and the agent host is called as on a
//! machine that has no COPE, which is what mends the plugin there. The report says where the folder was moved from,
//! and that projects set up before the move keep the old paths in their own settings, which the install does not
//! change. A look-only run says the same and writes nothing. For the plugin a move is not read from the agent
//! host's list: after a move the list names no folder for it, only the copy the agent host keeps, and such an entry
//! never stops a run. Where one place names a folder that is gone and another names one that is there, or is the
//! person's own, it is no move: the run stops as it does for COPE from another folder, and says so. It is no move
//! either where two of the three places name two different folders that are gone (the two files, or a file and the
//! folder the plugin's entry is read from): the run stops in the same way, and the reason names both.
//!
//! No file a person may have written in is lost. A file that is replaced, or that is this folder's and is written
//! again because it differs from what would be written, is first copied beside itself under a name that holds the
//! date and that nothing has, and the report says where the copy is.
//!
//! Run again from the same folder, an install changes nothing. A file that already holds what would be written is
//! left, and reported 'as it was'. Of a defaults file that is this folder's, only the four settings that name a
//! path are the program's to rewrite, and the report names those it rewrote. A defaults file that cannot be read
//! as settings is not put right: nothing is written in that run. The command file is known as this folder's by one marker line the install writes into it
//! and reads back, whose words are the list's, never by its other words. The try of the Gate is made on every run.
//!
//! The agent host is called in one order, and by the whole path the look found it at. The look asks it for its
//! version, by the command the list gives, and, where nothing is missing, once for its list of plugins. Nothing is
//! written before these two. After the defaults file and the plugin's server file are written come the four calls
//! of `place_plugin`, with nothing between them; where the list the look read already shows the plugin in place,
//! none of the four is made. The step after them calls no program, and the last step calls the Gate in the folder
//! and no other program.
//!
//! The try at the end starts the Gate in the folder, by its whole path, in a folder made for the purpose in the
//! system's temp folder under a name nothing has, hands it the home folder this install was given, and gives it a
//! time limit. However the try ends, the Gate is stopped and that folder is removed.
//!
//! One file is written into the agent host's own folder under the home folder by this program itself: the command
//! file, and beside it the copy of a command file it replaced. Its place there, the place of the text it names and
//! its words are the list's.

use crate::{clock, paths, setup};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const USAGE: &str = "cope-gate install [--look] [--replace] [--folder <COPE folder>]";

/// The codes the install program ends with.
pub const DONE: i32 = 0;
pub const WRONG_USAGE: i32 = 2;
pub const SOMETHING_MISSING: i32 = 3;
pub const FROM_ANOTHER_FOLDER: i32 = 4;
pub const PART_WAY: i32 = 5;

/// The report's outcomes.
pub const INSTALLED: &str = "installed";
pub const NOT_INSTALLED_MISSING: &str = "not installed: something is missing";
pub const NOT_INSTALLED_OTHER_FOLDER: &str = "not installed: COPE is installed from another folder";
pub const FAILED_PART_WAY: &str = "failed part-way";

/// The file in the COPE folder that says what the folder holds and what COPE needs on the machine.
pub const LIST: &str = "tools/install/install.json";

/// The names the list gives the folder's pieces that the install program looks up by name.
pub const PIECE_GATE: &str = "gate";
pub const PIECE_DEFAULTS_TEMPLATE: &str = "defaults_template";
pub const PIECE_PLAYBOOK: &str = "playbook";
pub const PIECE_WORKBOOKS: &str = "workbooks";

/// The key under which the list gives the place of the defaults file under the home folder: the place the Gate
/// reads COPE's defaults from when it sets a folder up.
pub const DEFAULTS_FILE: &str = "defaults_file";

/// The key under which the list says what is the person's own command file: its place under the home folder, the
/// place in the COPE folder of the text it tells a session to read, and the lines it says. Where a line holds
/// `THE_TEXT`, the whole path of that text stands in the file.
pub const COMMAND_FILE: &str = "command_file";
pub const THE_TEXT: &str = "{text}";

/// The key, under the command file's, of the marker: the one fixed line the install writes into the command file
/// and reads back, to know a file already there as this folder's. Where the line holds `THE_FOLDER`, the whole path
/// of the COPE folder stands in the file, written with forward slashes.
pub const MARKER: &str = "marker";
pub const THE_FOLDER: &str = "{folder}";

/// What the report says of a file, and of the plugin's entry.
pub const WRITTEN: &str = "written";
pub const NOT_WRITTEN: &str = "not written";
pub const AS_IT_WAS: &str = "as it was";
/// What it says of a file that was replaced, before the place of the copy that was kept of it.
pub const REPLACED: &str = "replaced, copy kept at";

/// How long a program is given to print its version. One that has not ended by then is stopped, and is missing.
pub const LIMIT: Duration = Duration::from_secs(10);

/// How long the agent host is given for one of its plugin commands. It is longer than the limit for a version:
/// such a command may fetch, copy or write before it ends.
pub const HOST_LIMIT: Duration = Duration::from_secs(120);

/// The key under which the list says what is the plugin's: its name, the place of the marketplace file that names
/// the marketplace, the place of its server file, and the server that file is to name with its arguments.
pub const PLUGIN: &str = "plugin";

/// The agent host's command that prints what plugins it has, in a form a program can read.
pub const HOST_LISTS_PLUGINS: [&str; 3] = ["plugin", "list", "--json"];

/// Where the agent host is when it was installed the usual way, under the home folder. The agent host's entry
/// among what COPE needs is the one whose program has this file's name.
const HOST_USUAL_PLACE: &str = ".local/bin/claude.exe";

/// What was asked for on the command line.
pub struct Asked {
    pub look: bool,
    pub replace: bool,
    pub folder: Option<PathBuf>,
}

pub fn asked(args: &[String]) -> Result<Asked, String> {
    let mut asked = Asked { look: false, replace: false, folder: None };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--look" => asked.look = true,
            "--replace" => asked.replace = true,
            "--folder" => match args.next() {
                Some(folder) if !folder.is_empty() => asked.folder = Some(PathBuf::from(folder)),
                _ => return Err("--folder is to be followed by the COPE folder".into()),
            },
            other => return Err(format!("install does not know '{other}'")),
        }
    }
    Ok(asked)
}

/// Whether a text the list gives as a place inside a folder could be a place outside it: it holds '..', begins
/// with a slash, or names a drive.
fn could_leave(place: &str) -> bool {
    place.starts_with(['/', '\\']) || place.contains(':') || place.split(['/', '\\']).any(|part| part == "..")
}

/// Every place the list gives: of the folder's pieces, of the tools, of the defaults file under the home folder,
/// of the plugin's two files and of the folder the agent host keeps its plugins in, and of the command file under
/// the home folder and the text it names.
fn places_of(list: &Value) -> Vec<&str> {
    let each = |key: &str, place: &str| list[key].as_array().into_iter().flatten().filter_map(|entry| entry[place].as_str()).collect::<Vec<_>>();
    let mut places = each("pieces", "place");
    for key in WITH_TOOLS {
        places.extend(each(key, "tool"));
    }
    places.extend([&list[DEFAULTS_FILE], &list[PLUGIN]["marketplace_file"], &list[PLUGIN]["server_file"], &list[PLUGIN][KEPT_UNDER], &list[COMMAND_FILE]["place"], &list[COMMAND_FILE]["text"]].into_iter().filter_map(Value::as_str));
    places
}

/// A place inside a folder, given with forward slashes.
fn inside(folder: &Path, place: &str) -> PathBuf {
    place.split('/').filter(|part| !part.is_empty()).fold(folder.to_path_buf(), |at, part| at.join(part))
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

/// A path written with forward slashes, in its plain form: the form the defaults file holds.
pub fn forward(path: &Path) -> String {
    paths::plain_str(&path.to_string_lossy()).replace('\\', "/")
}

/// The code that goes with an outcome of the report.
pub fn code_of(outcome: &str) -> Option<i32> {
    [(INSTALLED, DONE), (NOT_INSTALLED_MISSING, SOMETHING_MISSING), (NOT_INSTALLED_OTHER_FOLDER, FROM_ANOTHER_FOLDER), (FAILED_PART_WAY, PART_WAY)].into_iter().find(|(words, _)| *words == outcome).map(|(_, code)| code)
}

/// The machine the look is made on: the home folder, and the folders of the PATH.
pub struct Machine {
    pub home: Option<PathBuf>,
    pub path: Vec<PathBuf>,
}

/// The machine this program runs on. The home folder is read the one way the Gate reads it.
pub fn machine() -> Machine {
    let path: OsString = std::env::var_os("PATH").unwrap_or_default();
    Machine { home: setup::home(), path: std::env::split_paths(&path).collect() }
}

/// One thing COPE needs on the machine, as the list names it, and where the look found it.
pub struct Need {
    /// The name the list gives it, which the report gives too.
    pub name: String,
    /// The program its command runs: the first word of the command.
    pub program: String,
    /// The line that says how to get it.
    pub get: String,
    /// The whole path of the program that ran the command, where it is found.
    pub path: Option<PathBuf>,
    /// The version it printed, where it is found.
    pub version: Option<String>,
}

/// One piece of the COPE folder, as the list names it.
pub struct Piece {
    pub name: String,
    /// What a person is told it is, as the list says it; its name where the list says nothing.
    pub said: String,
    /// Its whole path, where the list gives it a place.
    pub path: Option<PathBuf>,
    /// Whether it is there, as the file or the folder the list says it is.
    pub there: bool,
}

/// One entry for the defaults, as the list gives it, joined to what the look found.
pub struct Entry {
    pub name: String,
    /// The whole path of the program the entry names, where that program is found.
    pub program: Option<PathBuf>,
    /// The whole path of the entry's tool in the COPE folder.
    pub tool: PathBuf,
    /// The arguments that follow the tool.
    pub args: Vec<String>,
}

/// What the look found.
pub struct Looked {
    pub folder: PathBuf,
    pub home: Option<PathBuf>,
    pub needs: Vec<Need>,
    pub pieces: Vec<Piece>,
    /// The list, as it was read from the COPE folder.
    pub list: Value,
    /// Each program a command of the list runs, with the whole path it was found at.
    programs: BTreeMap<String, Option<PathBuf>>,
    /// What the agent host's list of plugins holds of the plugin, or the call that failed. None where the list was
    /// not asked for, which is where something is missing.
    pub plugins: Option<Result<Vec<Listed>, FailedCall>>,
    /// Whose what is already on the machine is, judged while looking and before anything is written.
    pub standing: Standing,
}

/// Whose something that is already on the machine is, as far as this Gate can say.
#[derive(Clone, Debug, PartialEq)]
pub enum Whose {
    /// Nothing is at its place.
    NotThere,
    /// It is this COPE folder's.
    ThisFolders,
    /// It is there and cannot be read, with the reason, which says what the person can do.
    CannotBeRead(String),
    /// It is another COPE folder's, and that folder is still there: the folder, and what shows it.
    AnotherFolders { folder: PathBuf, why: String },
    /// It is the person's own: something named as COPE's that the install did not write, with what shows it.
    ThePersonsOwn(String),
    /// It names a COPE folder that is no longer there: the folder, and what shows it. Where the defaults file or
    /// the command file is so, and nothing else stands against it, the folder was moved (`Standing::moved_from`).
    AGoneFolders { folder: PathBuf, why: String },
    /// Of the plugin's entry alone: the agent host lists the plugin from this marketplace and names no folder it is
    /// read from, only the copy it keeps, with what shows it. That is how a plugin is listed after its folder was
    /// moved. It names no folder, stops no run, and is mended by the calls that put the plugin in place.
    OnlyACopy(String),
    /// Of the plugin's entry alone: the agent host's list of plugins was not asked for, which is where something
    /// is missing. Nothing is then known of the entry, and it is not said to be not there.
    NotAskedFor,
}

/// What the report says of each.
pub const NOT_THERE: &str = "not there";
pub const THIS_FOLDERS: &str = "this folder's";
pub const CANNOT_BE_READ: &str = "cannot be read";
pub const A_GONE_FOLDERS: &str = "left from a COPE folder that is no longer there";
pub const ONLY_A_COPY: &str = "listed with no folder it is read from";
pub const ANOTHER_FOLDERS: &str = "another folder's";
pub const THE_PERSONS_OWN: &str = "the person's own";
pub const NOT_ASKED_FOR: &str = "not asked for";

impl Whose {
    fn report(&self) -> Value {
        match self {
            Whose::NotThere => json!({ "is": NOT_THERE }),
            Whose::ThisFolders => json!({ "is": THIS_FOLDERS }),
            Whose::CannotBeRead(why) => json!({ "is": CANNOT_BE_READ, "why": why }),
            Whose::AnotherFolders { folder, why } => json!({ "is": ANOTHER_FOLDERS, "folder": shown(folder), "why": why }),
            Whose::ThePersonsOwn(why) => json!({ "is": THE_PERSONS_OWN, "why": why }),
            Whose::AGoneFolders { folder, why } => json!({ "is": A_GONE_FOLDERS, "folder": shown(folder), "why": why }),
            Whose::OnlyACopy(why) => json!({ "is": ONLY_A_COPY, "why": why }),
            Whose::NotAskedFor => json!({ "is": NOT_ASKED_FOR }),
        }
    }
}

/// Whether COPE is installed on the machine, as the three places an install writes to outside its own steps show
/// it: the defaults file, the command file, and the plugin's entry in the agent host's list of plugins. It is judged
/// once, by the look, so a look-only run and an install say the same of it, and an install judges before any step
/// writes.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub defaults: Whose,
    pub command: Whose,
    /// From the list of plugins the look read. Where the list was not asked for, which is where something is
    /// missing, this is `NotAskedFor`.
    pub plugin: Whose,
}

/// The report's key for whether COPE is installed, and what it says.
pub const IS_INSTALLED: &str = "is_installed";
pub const FROM_THIS_FOLDER: &str = "from this folder";
pub const NOT_AT_ALL: &str = "not at all";
pub const FROM_ANOTHER: &str = "from another folder";
/// What it says where none of the three is another folder's and one of them is the person's own.
pub const NOT_BY_THE_INSTALL: &str = "not by COPE's install: something named as COPE's is there that the install did not write";
/// What it says where none of the three is another folder's or the person's own, and one of them cannot be read, or
/// the plugin's entry alone names no COPE folder that is there.
pub const CANNOT_BE_SAID: &str = "cannot be said: something is there that cannot be read, or the plugin is listed and nothing says what COPE folder it is from";
/// What it says where what is there is this folder's, and not all three of the places hold it.
pub const IN_PART: &str = "from this folder, but not in full: one or two of the defaults file, the command file and the plugin's entry are not in place. Installing COPE from this folder puts them in place";
/// What it says where two of the three places name two different COPE folders, neither of them there.
pub const TWO_GONE_FOLDERS: &str = "cannot be said: what is on this machine names two different COPE folders, and neither of them is there any more";
/// What follows any of them where the list of plugins was not asked for, so that only the two files were judged.
pub const AS_FAR_AS_THE_FILES_SHOW: &str = ", as far as the defaults file and the command file show: the list of plugins was not asked for, because something is missing";
/// What it says where the folder was moved: see `Standing::moved_from`.
pub const MOVED: &str = "from this folder, which was moved: what is on the machine names the place it was moved from, which is no longer there";

/// The report's keys for a move: the place the folder was moved from, the sentence that says so, and the sentence on
/// projects set up before the move.
pub const MOVED_FROM: &str = "moved_from";
pub const MOVED_SAID: &str = "moved";
pub const EARLIER_PROJECTS: &str = "earlier_projects";

/// The report's key for the three places outside the COPE folder that an install writes to, each by its whole path.
pub const PLACES_OUTSIDE: &str = "places_outside_the_folder";
/// The key, under the plugin's, of the folder under the home folder that the agent host keeps its plugins in.
pub const KEPT_UNDER: &str = "kept_under";

/// The report's keys for the other COPE folder that COPE is installed from, for which of the three places point at
/// it, and for which of the three hold something of the person's own.
pub const OTHER_FOLDER: &str = "other_folder";
pub const POINTS_AT_IT: &str = "points_at_it";
pub const PERSONS_OWN: &str = "the_persons_own";

/// The report's key for what was found at each of the three places.
pub const ALREADY_THERE: &str = "already_there";

impl Standing {
    /// The three places, each by the name the report gives it.
    fn each(&self) -> [(&'static str, &Whose); 3] {
        [(THE_DEFAULTS_FILE, &self.defaults), (THE_COMMAND_FILE, &self.command), (THE_PLUGINS_ENTRY, &self.plugin)]
    }

    /// Whether COPE is installed: not at all where none of the three is there; from another folder where one of
    /// them is another folder's; from this folder, moved, where the folder was moved; from this folder where all
    /// three are this folder's, and from this folder but not in full where only some are. Where the list of plugins
    /// was not asked for, only the two files are judged, and that is said after it.
    pub fn is(&self) -> String {
        let any = |of: fn(&Whose) -> bool| self.each().iter().any(|(_, whose)| of(whose));
        let said = if !any(|whose| !matches!(whose, Whose::NotThere | Whose::NotAskedFor)) {
            NOT_AT_ALL
        } else if any(|whose| matches!(whose, Whose::AnotherFolders { .. })) {
            FROM_ANOTHER
        } else if any(|whose| matches!(whose, Whose::ThePersonsOwn(_))) {
            NOT_BY_THE_INSTALL
        } else if any(|whose| matches!(whose, Whose::CannotBeRead(_))) {
            CANNOT_BE_SAID
        } else if self.moved_from().is_some() {
            MOVED
        } else if self.gone_differ() {
            TWO_GONE_FOLDERS
        } else if any(|whose| matches!(whose, Whose::AGoneFolders { .. } | Whose::OnlyACopy(_))) {
            CANNOT_BE_SAID
        } else if any(|whose| *whose == Whose::NotThere) {
            IN_PART
        } else {
            FROM_THIS_FOLDER
        };
        if self.plugin == Whose::NotAskedFor {
            format!("{said}{AS_FAR_AS_THE_FILES_SHOW}")
        } else {
            said.to_string()
        }
    }

    /// The two files, each by the name the report gives it. A move is read from these and never from the plugin's
    /// entry, which after a move names no folder.
    fn files(&self) -> [(&'static str, &Whose); 2] {
        [(THE_DEFAULTS_FILE, &self.defaults), (THE_COMMAND_FILE, &self.command)]
    }

    /// Which of the two files name a COPE folder that is no longer there, each with that folder.
    pub fn gone_folders(&self) -> Vec<(&'static str, &Path)> {
        self.files().into_iter().filter_map(|(name, whose)| match whose {
            Whose::AGoneFolders { folder, .. } => Some((name, folder.as_path())),
            _ => None,
        }).collect()
    }

    /// Which of the three places name a COPE folder that is no longer there, each with that folder and what shows it.
    pub fn all_gone(&self) -> Vec<(&'static str, &Path, &str)> {
        self.each().into_iter().filter_map(|(name, whose)| match whose {
            Whose::AGoneFolders { folder, why } => Some((name, folder.as_path(), why.as_str())),
            _ => None,
        }).collect()
    }

    /// Whether two of the three places name two different COPE folders that are gone. That shows no move: not two
    /// files that name two folders, and not two files that name one and a plugin's entry read from another.
    pub fn gone_differ(&self) -> bool {
        let gone = self.all_gone();
        gone.iter().any(|(_, folder, _)| !same_folder(&shown(folder), gone[0].1))
    }

    /// The place this folder was moved from, where it was moved: the folder that the defaults file or the command
    /// file names and that is no longer there. It was moved where at least one of the two names such a folder, no
    /// other of the three places names a different folder that is gone, and none of the three names another COPE
    /// folder that is there, holds something of the person's own, or cannot be read. Otherwise None: a machine where
    /// one place names a folder that is gone and another stands against it is not taken as a move. A plugin's entry
    /// alone shows no move: after a move the agent host's list names no folder for it.
    pub fn moved_from(&self) -> Option<&Path> {
        let against = self.each().iter().any(|(_, whose)| matches!(whose, Whose::AnotherFolders { .. } | Whose::ThePersonsOwn(_) | Whose::CannotBeRead(_)));
        self.gone_folders().first().map(|(_, folder)| *folder).filter(|_| !against && !self.gone_differ())
    }

    /// The other COPE folder that COPE is installed from: the one the first of the three places that is another
    /// folder's points at.
    pub fn other_folder(&self) -> Option<&Path> {
        self.each().into_iter().find_map(|(_, whose)| match whose {
            Whose::AnotherFolders { folder, .. } => Some(folder.as_path()),
            _ => None,
        })
    }

    /// Which of the three places point at a folder.
    pub fn points_at(&self, other: &Path) -> Vec<&'static str> {
        self.each().into_iter().filter(|(_, whose)| matches!(whose, Whose::AnotherFolders { folder, .. } if same_folder(&shown(folder), other))).map(|(name, _)| name).collect()
    }

    /// Which of the three places hold something of the person's own, each with what shows it.
    pub fn the_persons_own(&self) -> Vec<(&'static str, &str)> {
        self.each().into_iter().filter_map(|(name, whose)| match whose {
            Whose::ThePersonsOwn(why) => Some((name, why.as_str())),
            _ => None,
        }).collect()
    }
}

/// One entry of the agent host's list of plugins, as far as it is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// What the list calls it: the plugin's name, and after an '@' the marketplace it is from.
    pub id: String,
    pub enabled: Option<bool>,
    pub scope: Option<String>,
    /// The folder it was installed from, as the list gives it: the place that is judged. Where the list gives no
    /// such folder, this is the copy.
    pub place: Option<String>,
    /// The copy the agent host keeps of it in a folder of its own, as the list gives it.
    pub copy: Option<String>,
    /// The folder the agent host says it reads the plugin from, where the list gives one: the plugin's own folder.
    /// The copy is never this.
    pub read_from: Option<String>,
}

impl Listed {
    fn report(&self) -> Value {
        json!({ "id": self.id, "enabled": self.enabled, "scope": self.scope, "place": self.place, "copy": self.copy })
    }
}

/// What the report says of the plugin after a list was read: its name, and each entry the list holds of it.
fn listed_report(name: &str, listed: &[Listed]) -> Value {
    json!({ "name": name, "listed": listed.iter().map(Listed::report).collect::<Vec<_>>() })
}

/// A call of a program that failed: it could not be started, did not end in time, ended with a code that is not 0,
/// or printed what could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct FailedCall {
    pub program: PathBuf,
    /// The arguments it was called with.
    pub call: Vec<String>,
    pub code: Option<i32>,
    /// What it printed, on standard output and then on standard error.
    pub printed: String,
    pub why: String,
}

impl FailedCall {
    pub fn report(&self) -> Value {
        json!({ "program": shown(&self.program), "call": self.call, "code": self.code, "printed": self.printed, "why": self.why })
    }
}

impl Looked {
    /// The whole path of a program, by the name a command of the list runs it by. This is the name an entry for
    /// the defaults names its program by. None where it is not found.
    pub fn program(&self, program: &str) -> Option<&Path> {
        self.programs.get(program).and_then(|at| at.as_deref())
    }

    /// The whole path of the agent host, where it is found.
    pub fn host(&self) -> Option<&Path> {
        self.program(&host_program())
    }

    /// The whole path of a piece of the folder, by the name the list gives it. None where it is not there.
    pub fn piece(&self, name: &str) -> Option<&Path> {
        self.pieces.iter().find(|piece| piece.name == name && piece.there).and_then(|piece| piece.path.as_deref())
    }

    /// The entries the list holds under one of its keys for the defaults, each joined to the program it names.
    pub fn entries(&self, key: &str) -> Vec<Entry> {
        let words = |v: &Value| v.as_array().into_iter().flatten().filter_map(|a| a.as_str().map(str::to_string)).collect();
        let entry = |e: &Value| Entry { name: e["name"].as_str().unwrap_or("").to_string(), program: self.program(e["program"].as_str().unwrap_or("")).map(Path::to_path_buf), tool: inside(&self.folder, e["tool"].as_str().unwrap_or("")), args: words(&e["args"]) };
        self.list[key].as_array().into_iter().flatten().map(entry).collect()
    }

    /// The name the list gives the agent host: the name of the first thing COPE needs whose command runs it. This
    /// is what a reason a person reads calls it.
    pub fn host_name(&self) -> &str {
        let host = host_program();
        self.needs.iter().find(|need| need.program == host && !need.name.is_empty()).map_or("the program COPE's sessions run in", |need| need.name.as_str())
    }

    /// The name the list gives the plugin.
    pub fn plugin_name(&self) -> &str {
        self.list[PLUGIN]["name"].as_str().unwrap_or("")
    }

    /// The names of what is missing: first of what COPE needs on the machine, then of the folder's pieces.
    pub fn missing(&self) -> Vec<String> {
        let needs = self.needs.iter().filter(|need| need.path.is_none()).map(|need| need.name.clone());
        needs.chain(self.pieces.iter().filter(|piece| !piece.there).map(|piece| piece.name.clone())).collect()
    }

    /// The report of the look.
    pub fn report(&self) -> Value {
        let need = |need: &Need| match (&need.path, &need.version) {
            (Some(at), Some(version)) => json!({ "name": need.name, "state": "found", "path": shown(at), "version": version }),
            _ => json!({ "name": need.name, "state": "missing", "get": need.get }),
        };
        let piece = |piece: &Piece| json!({ "name": piece.name, "state": if piece.there { "found" } else { "missing" }, "path": piece.path.as_deref().map(shown) });
        let mut report = json!({
            "folder": shown(&self.folder),
            "home": self.home.as_deref().map(shown),
            "missing": self.missing(),
            "programs": self.needs.iter().map(need).collect::<Vec<_>>(),
            "pieces": self.pieces.iter().map(piece).collect::<Vec<_>>(),
        });
        report[IS_INSTALLED] = json!(self.standing.is());
        report[PLACES_OUTSIDE] = places_outside(self);
        if let Some(other) = self.standing.other_folder() {
            report[OTHER_FOLDER] = json!(shown(other));
            report[POINTS_AT_IT] = json!(self.standing.points_at(other));
        }
        let own: Vec<&str> = self.standing.the_persons_own().into_iter().map(|(name, _)| name).collect();
        if !own.is_empty() {
            report[PERSONS_OWN] = json!(own);
        }
        if let Some(old) = self.standing.moved_from() {
            report[MOVED_FROM] = json!(shown(old));
            report[MOVED_SAID] = json!(format!("{} Installing COPE from this folder mends the paths; you do not have to say that anything is to be replaced.", was_moved(old, &self.folder)));
            report[EARLIER_PROJECTS] = json!(earlier_projects(self, true));
        }
        let mut plugin = self.standing.plugin.report();
        let also = other_entries(self);
        if !also.is_empty() {
            plugin["also"] = json!(also);
        }
        let mut there = serde_json::Map::new();
        there.insert(THE_DEFAULTS_FILE.into(), self.standing.defaults.report());
        there.insert(THE_COMMAND_FILE.into(), self.standing.command.report());
        there.insert(THE_PLUGINS_ENTRY.into(), plugin);
        report[ALREADY_THERE] = Value::Object(there);
        match &self.plugins {
            Some(Ok(listed)) => report[PLUGIN] = listed_report(self.plugin_name(), listed),
            Some(Err(failed)) => {
                report[PLUGIN] = Value::Null;
                report[FAILED_CALL] = failed.report();
            }
            None => {}
        }
        report
    }
}

/// The name the agent host's program is run by: the name of the file at its usual place.
fn host_program() -> String {
    let file = HOST_USUAL_PLACE.rsplit('/').next().unwrap_or("");
    file.strip_suffix(std::env::consts::EXE_SUFFIX).unwrap_or(file).to_string()
}

/// Everything a program writes to one of its outputs, read on a thread of its own so that a program that writes
/// much is not held up, and a program that never closes its output holds nothing up here.
fn all_of(mut output: impl std::io::Read + Send + 'static) -> std::sync::mpsc::Receiver<Vec<u8>> {
    let (send, read) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = output.read_to_end(&mut bytes);
        let _ = send.send(bytes);
    });
    read
}

/// How one run of a program ended: its code, and what it printed on standard output and on standard error.
struct Ended {
    code: Option<i32>,
    out: Vec<u8>,
    err: Vec<u8>,
}

/// Run a program, named by its whole path, with nothing to read on its standard input. Refused, with the reason,
/// if it cannot be started or has not ended within the limit: it is then stopped.
fn run_within(program: &Path, args: &[String], limit: Duration) -> Result<Ended, String> {
    let mut child = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("it could not be started: {e}"))?;
    let (out, err) = (child.stdout.take().map(all_of), child.stderr.take().map(all_of));
    let end = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("it had not ended after {} seconds, and was stopped", limit.as_secs()));
            }
        }
    };
    // The program has ended, so what it printed is read at once, unless something it started holds its output open.
    let printed = |read: Option<std::sync::mpsc::Receiver<Vec<u8>>>| read.and_then(|read| read.recv_timeout(Duration::from_secs(2)).ok()).unwrap_or_default();
    Ok(Ended { code: status.code(), out: printed(out), err: printed(err) })
}

/// Run a program, named by its whole path, and read the version it prints: the first line it prints that holds
/// anything. None if it cannot be run, ends with a code that is not 0, or prints nothing. None too if it has not
/// ended within the limit: it is then stopped.
fn version(program: &Path, args: &[String], limit: Duration) -> Option<String> {
    let ended = run_within(program, args, limit).ok().filter(|ended| ended.code == Some(0))?;
    let first = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_string);
    first(ended.out).or_else(|| first(ended.err))
}

/// Call a program by its whole path and wait for it to end, within a limit. Gives what it printed on standard
/// output, or the call as one that failed. Every call of the agent host is made this way, by the whole path it
/// was found at, and so is the call that asks the Gate in the folder for its version.
fn host_call(host: &Path, args: &[&str], limit: Duration) -> Result<String, FailedCall> {
    let call: Vec<String> = args.iter().map(|word| word.to_string()).collect();
    let failed = |code: Option<i32>, printed: String, why: String| FailedCall { program: host.to_path_buf(), call: call.clone(), code, printed, why };
    let ended = run_within(host, &call, limit).map_err(|why| failed(None, String::new(), why))?;
    let (out, err) = (String::from_utf8_lossy(&ended.out).to_string(), String::from_utf8_lossy(&ended.err).to_string());
    match ended.code {
        Some(0) => Ok(out),
        code => Err(failed(code, out + &err, format!("it ended with {}", code.map_or("no code".to_string(), |code| format!("code {code}"))))),
    }
}

/// The plugins a list of the agent host's holds: the list itself, or the list under one of these keys of an object.
/// Keys that are not known are passed over. None where the text cannot be read so.
fn plugins_in(text: &str) -> Option<Vec<Value>> {
    let read = |text: &str| serde_json::from_str::<Value>(text.trim()).ok();
    // Anything printed before the list is passed over.
    let value = read(text).or_else(|| text.find(['[', '{']).and_then(|from| read(&text[from..])))?;
    match value {
        Value::Array(plugins) => Some(plugins),
        Value::Object(mut holds) => ["plugins", "installed"].iter().find_map(|key| match holds.remove(*key) {
            Some(Value::Array(plugins)) => Some(plugins),
            _ => None,
        }),
        _ => None,
    }
}

/// What a list of the agent host's holds of the plugin of this name. An entry is the plugin's where the name it
/// gives, or what stands before the '@' of its id, is this name. The agent host gives no name: its id is the
/// plugin's name, an '@', and the name of the marketplace it is from.
///
/// The place of an entry is the folder the agent host says it reads the plugin from, which it gives for a plugin
/// installed from a folder. Its install path is a copy in a cache of its own, and is the place only where no such
/// folder is given. A text that is empty is taken as not given.
fn listed_of(text: &str, name: &str) -> Option<Vec<Listed>> {
    let word = |entry: &Value, keys: &[&str]| keys.iter().find_map(|key| entry[*key].as_str().filter(|text| !text.is_empty()).map(str::to_string));
    let listed = |entry: &Value| {
        let id = word(entry, &["id", "name"])?;
        let named = entry["name"].as_str().unwrap_or_else(|| id.split('@').next().unwrap_or(""));
        let copy = word(entry, &["installPath", "install_path", "path"]);
        let read_from = word(entry, &["readFromFolder"]);
        (named == name).then(|| Listed { id: id.clone(), enabled: entry["enabled"].as_bool(), scope: word(entry, &["scope"]), place: read_from.clone().or_else(|| copy.clone()), copy, read_from })
    };
    Some(plugins_in(text)?.iter().filter_map(listed).collect())
}

/// Ask the agent host what plugins it has, and read what its list holds of the plugin of this name. Gives that,
/// and the list as it was printed.
fn list_plugins(host: &Path, name: &str, limit: Duration) -> Result<(Vec<Listed>, String), FailedCall> {
    let printed = host_call(host, &HOST_LISTS_PLUGINS, limit)?;
    listed_of(&printed, name).map(|listed| (listed, printed.clone())).ok_or_else(|| FailedCall { program: host.to_path_buf(), call: HOST_LISTS_PLUGINS.iter().map(|word| word.to_string()).collect(), code: Some(0), printed, why: "what it printed is not a list of plugins that can be read".to_string() })
}

/// The machine's own list of the endings Windows can run, as this program's environment holds it, each with its dot
/// and in the list's order, written small: the list is in capitals on most machines, Windows does not tell the two
/// apart, and a path the install reports or writes then ends as Windows' files are usually named. Nothing is added
/// to the list: where the machine gives none, no file is one that can be run.
pub fn endings() -> Vec<String> {
    std::env::var("PATHEXT").unwrap_or_default().split(';').map(str::trim).filter(|ending| !ending.is_empty()).map(str::to_lowercase).collect()
}

/// Find a program by its name: the file the one finder of programs names for the folders of the PATH and the
/// machine's list of endings, where it runs the command and prints a version; and for the agent host, where that is
/// not so, the one at its usual place under the home folder. The program is run by the whole path found. Handed a
/// bare name, the system would look in more places than the PATH, and could run a program the PATH does not hold.
fn find(m: &Machine, endings: &[String], program: &str, args: &[String], limit: Duration) -> Option<(PathBuf, String)> {
    if program.is_empty() || program.contains(['/', '\\', ':']) {
        return None;
    }
    // Only a whole path is a folder a program can be said to be in.
    let folders: Vec<PathBuf> = m.path.iter().filter(|folder| folder.is_absolute()).cloned().collect();
    let picked = crate::programs::find(program, &folders, endings).ok();
    // After the PATH, the agent host's usual place under the home folder. No other program has one.
    let usual = m.home.as_ref().filter(|_| program == host_program()).map(|home| inside(home, HOST_USUAL_PLACE));
    picked.into_iter().chain(usual).filter(|place| place.is_file()).find_map(|place| version(&place, args, limit).map(|v| (place, v)))
}

/// Look for everything COPE needs on the machine. Each entry of the list has a name, the command that shows it is
/// there (a program and its arguments) and the line that says how to get it.
///
/// The order of the list carries one rule. The first entry for a program finds that program; a later entry whose
/// command runs the same program is run with the one already found, and no other is looked for. So an entry for a
/// library that a program loads comes after the entry for that program, and is tried with that program alone:
/// where that one cannot load it, the library is missing, whatever another copy of the program could load.
fn needs(m: &Machine, endings: &[String], list: &[Value], limit: Duration) -> (Vec<Need>, BTreeMap<String, Option<PathBuf>>) {
    let mut programs: BTreeMap<String, Option<PathBuf>> = BTreeMap::new();
    let mut said = Vec::new();
    for need in list {
        let command: Vec<String> = need["command"].as_array().map(|c| c.iter().map(|part| part.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
        let (program, args) = match command.split_first() {
            Some((program, args)) => (program.as_str(), args),
            None => ("", &[][..]),
        };
        let found = match programs.get(program) {
            Some(at) => at.as_ref().and_then(|at| version(at, args, limit).map(|v| (at.clone(), v))),
            None => {
                let found = find(m, endings, program, args, limit);
                programs.insert(program.to_string(), found.as_ref().map(|(at, _)| at.clone()));
                found
            }
        };
        let (path, version) = found.unzip();
        said.push(Need { name: need["name"].as_str().unwrap_or("").to_string(), program: program.to_string(), get: need["get"].as_str().unwrap_or("").to_string(), path, version });
    }
    (said, programs)
}

/// The keys of the list that each hold entries for the defaults, every one with a tool that is a file in the folder.
const WITH_TOOLS: [&str; 2] = ["map_checks", "after_map_change"];

/// Whether each piece of the folder that the list names is there. The list gives each piece a name, its place
/// inside the folder, and whether it is a file or a folder. A piece it gives no place for is missing.
fn pieces(folder: &Path, list: &Value) -> Vec<Piece> {
    let piece = |name: &Value, said: &Value, place: &Value, is_folder: bool| {
        let path = place.as_str().filter(|place| !place.is_empty()).map(|place| inside(folder, place));
        let there = path.as_ref().is_some_and(|at| if is_folder { at.is_dir() } else { at.is_file() });
        let name = name.as_str().unwrap_or("").to_string();
        Piece { said: said.as_str().filter(|said| !said.is_empty()).unwrap_or(&name).to_string(), name, path, there }
    };
    let mut said: Vec<Piece> = list["pieces"].as_array().into_iter().flatten().map(|entry| piece(&entry["name"], &entry["said"], &entry["place"], entry["is"] == "folder")).collect();
    for key in WITH_TOOLS {
        said.extend(list[key].as_array().into_iter().flatten().map(|entry| piece(&entry["name"], &entry["said"], &entry["tool"], false)));
    }
    said
}

/// Look, on a machine that is handed over, and write nothing. A program is given `limit` to print its version.
/// Refused, with the reason, where the list is not in the folder or cannot be read: then nothing can be looked for.
///
/// Where nothing is missing, the agent host that was found is asked once for its list of plugins, and what the
/// list holds of the plugin is kept. Where something is missing it is not asked.
pub fn look_on(folder: &Path, m: &Machine, limit: Duration) -> Result<Looked, String> {
    look_on_within(folder, m, limit, HOST_LIMIT)
}

/// The look, with the limit for the agent host's plugin commands handed over too.
///
/// A home folder that is not a whole path is no home folder: what is placed under it would be placed under the
/// folder this program was started in. It is taken as not known, so nothing is looked for under it and no step
/// writes under it.
pub fn look_on_within(folder: &Path, m: &Machine, limit: Duration, host_limit: Duration) -> Result<Looked, String> {
    look_on_with(folder, m, &endings(), limit, host_limit)
}

/// The look, with the machine's list of the endings Windows can run handed over too, each with its dot: a program
/// is found as the one finder of programs finds it with that list.
pub fn look_on_with(folder: &Path, m: &Machine, endings: &[String], limit: Duration, host_limit: Duration) -> Result<Looked, String> {
    let m = &Machine { home: m.home.clone().filter(|home| home.is_absolute()), path: m.path.clone() };
    let at = inside(folder, LIST);
    let list: Value = std::fs::read_to_string(&at).ok().and_then(|text| serde_json::from_str(&text).ok()).ok_or_else(|| format!("{} is not there or cannot be read, so this is not a COPE folder that can be installed from", shown(&at)))?;
    // A place that could be outside the folder it is to be inside is refused before anything is looked for.
    if let Some(place) = places_of(&list).into_iter().find(|place| could_leave(place)) {
        return Err(format!("{} gives the place '{place}', which holds '..', begins with a slash or names a drive, so it is not a place inside a folder", shown(&at)));
    }
    let (needs, programs) = needs(m, endings, list["needs"].as_array().map(Vec::as_slice).unwrap_or(&[]), limit);
    let nothing = Standing { defaults: Whose::NotThere, command: Whose::NotThere, plugin: Whose::NotThere };
    let mut looked = Looked { folder: folder.to_path_buf(), home: m.home.clone(), needs, pieces: pieces(folder, &list), list, programs, plugins: None, standing: nothing };
    if looked.missing().is_empty() {
        let unread = |mut call: FailedCall| {
            call.why = format!("{}'s list of plugins could not be read: {}", looked.host_name(), call.why);
            call
        };
        looked.plugins = looked.host().map(|host| list_plugins(host, looked.plugin_name(), host_limit).map(|(listed, _)| listed).map_err(unread));
    }
    looked.standing = Standing { defaults: whose_defaults(&looked), command: whose_command(&looked), plugin: whose_plugin(&looked) };
    Ok(looked)
}

/// Look, on the machine this program runs on, and write nothing.
pub fn look(folder: &Path) -> Result<Looked, String> {
    look_on(folder, &machine(), LIMIT)
}

/// The COPE folder: the one named, or the parent of the folder this program sits in.
fn cope_folder(asked: &Asked) -> Option<PathBuf> {
    match &asked.folder {
        Some(folder) => std::path::absolute(folder).ok().map(|f| paths::plain(&f)),
        None => std::env::current_exe().ok().and_then(|me| me.parent().and_then(Path::parent).map(paths::plain)),
    }
}

/// What a step did with one file, for the report.
pub struct File {
    pub name: &'static str,
    pub path: Option<PathBuf>,
    pub state: String,
    /// The copy that was kept of the file as it was, where it was replaced.
    pub copy: Option<PathBuf>,
}

impl File {
    fn report(&self) -> Value {
        let mut said = json!({ "name": self.name, "state": self.state, "path": self.path.as_deref().map(shown) });
        if let Some(copy) = &self.copy {
            said["copy"] = json!(shown(copy));
        }
        said
    }

    /// A file that was not written.
    fn not_written(name: &'static str, path: Option<PathBuf>) -> File {
        File { name, path, state: NOT_WRITTEN.to_string(), copy: None }
    }

    /// A file, with what a step did with it; and where the step failed, why.
    fn after(name: &'static str, path: Option<PathBuf>, did: Result<Did, String>) -> (File, Option<String>) {
        let mut file = File::not_written(name, path);
        match did {
            Ok(Did::Written) => file.state = WRITTEN.to_string(),
            Ok(Did::LeftAsItWas) => file.state = AS_IT_WAS.to_string(),
            Ok(Did::Replaced(copy)) => {
                file.state = format!("{REPLACED} {}", shown(&copy));
                file.copy = Some(copy);
            }
            Err(why) => return (file, Some(why)),
        }
        (file, None)
    }
}

/// What a step did with a file: wrote it where none was, left it as it was, or replaced it, keeping a copy.
enum Did {
    Written,
    LeftAsItWas,
    Replaced(PathBuf),
}

/// How a step went: the files it has to report, what else it has to say in the report, each under a key of the
/// report, and where it failed, why. A step that failed has written nothing it does not report.
pub struct Stepped {
    pub files: Vec<File>,
    pub said: Vec<(&'static str, Value)>,
    pub failed: Option<String>,
}

/// The report's key for a call of a program that failed: the program, the call, its code and what it printed.
pub const FAILED_CALL: &str = "failed_call";

/// What a reason a person reads calls the list the first time it names it: `LIST`, said by what it is.
const THE_LIST: &str = "the list in the COPE folder of what COPE needs";

/// Why a file that goes under the home folder has no place.
const NO_PLACE_UNDER_HOME: &str = "the home folder is not known or is not a whole path, or the list in the COPE folder of what COPE needs gives this file no place under it";

const THE_DEFAULTS_FILE: &str = "the defaults file";
const THE_SERVER_FILE: &str = "the plugin's server file";
const THE_COMMAND_FILE: &str = "the command file";
const THE_PLUGINS_ENTRY: &str = "the plugin's entry";

/// Where the defaults file is to be: under the home folder, at the place the list gives.
fn defaults_place(looked: &Looked) -> Option<PathBuf> {
    let place = looked.list[DEFAULTS_FILE].as_str().filter(|place| !place.is_empty());
    looked.home.as_ref().zip(place).map(|(home, place)| inside(home, place))
}

/// Where the plugin's server file is to be: in the COPE folder, at the place the list gives.
fn server_place(looked: &Looked) -> Option<PathBuf> {
    looked.list[PLUGIN]["server_file"].as_str().filter(|place| !place.is_empty()).map(|place| inside(&looked.folder, place))
}

/// Where the command file is to be: under the home folder, at the place the list gives.
fn command_place(looked: &Looked) -> Option<PathBuf> {
    let place = looked.list[COMMAND_FILE]["place"].as_str().filter(|place| !place.is_empty());
    looked.home.as_ref().zip(place).map(|(home, place)| inside(home, place))
}

/// Every file an install writes, in the order they are written, each as not written. A step that is added and
/// writes a file adds it here.
fn every_file(looked: &Looked) -> Vec<File> {
    let file = File::not_written;
    vec![file(THE_DEFAULTS_FILE, defaults_place(looked)), file(THE_SERVER_FILE, server_place(looked)), file(THE_COMMAND_FILE, command_place(looked))]
}

/// Whether two texts name the same folder, however their slashes are written and in whatever letter case.
fn same_folder(one: &str, other: &Path) -> bool {
    within(one, other) && within(&shown(other), Path::new(one))
}

/// Whether a folder holds the list at its place: one that does is a COPE folder that is still there, whatever else it
/// lacks. One that does not may be there all the same: each of the three places is judged by what it points at.
fn holds_cope(folder: &Path) -> bool {
    inside(folder, LIST).is_file()
}

/// What the report calls the line the install puts into a command file to know it again.
const THE_LINE: &str = "the line COPE's install puts at the end of a command file it writes";

/// What a person is to do with a file that cannot be read as settings.
const MEND_IT: &str = "Mend the file, or move it away, and run the install again";

/// What is wrong with a defaults file that cannot be read as settings, and what to do.
fn not_settings(at: &Path) -> String {
    format!("{} is not a settings file COPE can read: it is damaged, or what it holds is not a set of settings, which is names, each with its value, between curly brackets. {MEND_IT}", shown(at))
}

/// Whose a defaults file that is already there is. It is this folder's where it reads as settings and the setting
/// that names the PlayBook names a place inside this COPE folder. One that cannot be read as settings cannot be
/// judged, and is not put right.
fn whose_defaults(looked: &Looked) -> Whose {
    let Some(at) = defaults_place(looked).filter(|at| at.symlink_metadata().is_ok()) else {
        return Whose::NotThere;
    };
    let settings: Option<Value> = std::fs::read_to_string(&at).ok().and_then(|text| serde_json::from_str(&text).ok()).filter(Value::is_object);
    let Some(settings) = settings else {
        return Whose::CannotBeRead(not_settings(&at));
    };
    // Another COPE folder is worked back from the place of the PlayBook inside a COPE folder, as the list gives it.
    let place = looked.list["pieces"].as_array().into_iter().flatten().find(|piece| piece["name"] == PIECE_PLAYBOOK).and_then(|piece| piece["place"].as_str());
    match settings[PIECE_PLAYBOOK].as_str() {
        Some(named) if within(named, &looked.folder) => Whose::ThisFolders,
        Some(named) => match place.and_then(|place| worked_back(named, place)) {
            // Still there: the very place the setting names is a folder, or the folder it is inside holds the list.
            Some(folder) if Path::new(named).is_dir() || holds_cope(&folder) => Whose::AnotherFolders { why: format!("its '{PIECE_PLAYBOOK}' setting names {named}, the place of a PlayBook inside the folder {}, which is still there", shown(&folder)), folder },
            Some(folder) => Whose::AGoneFolders { why: format!("its '{PIECE_PLAYBOOK}' setting names {named}, which is the PlayBook's place inside a COPE folder, {}, that is no longer there", shown(&folder)), folder },
            None => Whose::ThePersonsOwn(format!("its '{PIECE_PLAYBOOK}' setting names {named}, which is not the PlayBook's place inside a COPE folder")),
        },
        None => Whose::ThePersonsOwn(format!("it has no '{PIECE_PLAYBOOK}' setting that names a place")),
    }
}

/// The folder that a place is inside, where the place ends as a place inside a folder does: `ends` is that place,
/// given with forward slashes, as a list or a file of this folder gives it. The folder is worked back by taking
/// those names off the end of the place, in whatever letter case and however its slashes are written. None where
/// the place does not end so, or what is left is not a whole path.
fn worked_back(place: &str, ends: &str) -> Option<PathBuf> {
    let mut at = Path::new(place);
    for part in ends.split(['/', '\\']).filter(|part| !part.is_empty() && *part != ".").rev() {
        if at.file_name()?.to_string_lossy().to_lowercase() != part.to_lowercase() {
            return None;
        }
        at = at.parent()?;
    }
    at.is_absolute().then(|| at.components().collect())
}

/// The marker's two halves, as the list gives them: what stands before the folder's path and what stands after it.
/// None where the list gives no marker, or one that does not say where the path goes or has nothing before it.
fn marker(looked: &Looked) -> Option<(&str, &str)> {
    looked.list[COMMAND_FILE][MARKER].as_str().and_then(|line| line.split_once(THE_FOLDER)).filter(|(before, _)| !before.trim().is_empty())
}

/// The folder a command file's marker names: the path in the first line of the text that begins and ends as the
/// marker does. None where no line does.
fn marked_folder<'a>(text: &'a str, (before, after): (&str, &str)) -> Option<&'a str> {
    text.lines().find_map(|line| line.strip_prefix(before).and_then(|rest| rest.strip_suffix(after)))
}

/// Whose a command file that is already there is. It is judged by the marker and the path in it, never by its
/// other words: it is this folder's where its marker names this COPE folder, another folder's where its marker
/// names another folder that is there, and a gone folder's where it names one that is not. One with no marker is
/// the person's own. What is at its place and is not a file cannot be read, and neither can any file where the list
/// gives no marker to judge it by.
fn whose_command(looked: &Looked) -> Whose {
    let Some(at) = command_place(looked).filter(|at| at.symlink_metadata().is_ok()) else {
        return Whose::NotThere;
    };
    let Some(marker) = marker(looked) else {
        return Whose::CannotBeRead(format!("{} is already there, and {THE_LIST} does not give the line that COPE's install puts into a command file to know it again, so it cannot be said whose it is. That is a fault in this COPE folder: unpack COPE again and run the install from there", shown(&at)));
    };
    // A file of the person's own may hold bytes that are not text: it is read all the same, and holds no marker.
    let Some(text) = Some(&at).filter(|at| at.is_file()).and_then(|at| std::fs::read(at).ok()).map(|bytes| String::from_utf8_lossy(&bytes).to_string()) else {
        return Whose::CannotBeRead(format!("{} is already there and is not a file that can be read. Move it away and run the install again", shown(&at)));
    };
    let text_place = looked.list[COMMAND_FILE]["text"].as_str().filter(|place| !place.is_empty());
    match marked_folder(&text, marker) {
        Some(folder) if same_folder(folder, &looked.folder) => Whose::ThisFolders,
        Some(folder) => match Some(Path::new(folder)).filter(|folder| folder.is_absolute()).map(|folder| folder.components().collect::<PathBuf>()) {
            // Still there: the command's text is at its place inside that folder, or the folder holds the list.
            Some(other) if text_place.is_some_and(|place| inside(&other, place).is_file()) || holds_cope(&other) => Whose::AnotherFolders { why: format!("{THE_LINE} says it was written for the COPE folder {}, which is still there", shown(&other)), folder: other },
            Some(other) => Whose::AGoneFolders { why: format!("{THE_LINE} says it was written for the COPE folder {}, which is no longer there", shown(&other)), folder: other },
            None => Whose::ThePersonsOwn(format!("{THE_LINE} names '{folder}' in it, which is not the whole path of a folder")),
        },
        None => Whose::ThePersonsOwn("COPE's install did not write it: it does not hold the line the install puts at the end of a command file it writes".to_string()),
    }
}

/// The place of the plugin's own folder inside a COPE folder, as the marketplace file in this folder gives it for
/// the plugin: its 'source'. None where the file does not give one as a place.
fn plugin_source(looked: &Looked) -> Option<String> {
    let place = looked.list[PLUGIN]["marketplace_file"].as_str().filter(|place| !place.is_empty())?;
    let file: Value = std::fs::read_to_string(inside(&looked.folder, place)).ok().and_then(|text| serde_json::from_str(&text).ok())?;
    let plugin = file["plugins"].as_array()?.iter().find(|plugin| plugin["name"] == looked.plugin_name())?;
    plugin["source"].as_str().map(str::to_string)
}

/// Whose one entry of the plugin in the agent host's list is. It is this folder's where its place is inside this COPE
/// folder. Otherwise it is judged by the folder the agent host says it reads the plugin from, which is the plugin's
/// own folder: the COPE folder is worked back from it by the plugin's place in a COPE folder, as the marketplace file
/// gives it. Where that COPE folder is still there the entry is another folder's, from whatever marketplace. Where
/// it is not: an entry from another marketplace is the person's own; one read from the plugin's place inside a COPE
/// folder that is gone is a gone folder's; one read from any other folder is the person's own; and one that gives
/// only the copy the agent host keeps in a folder of its own, which is never a COPE folder, shows no folder at all.
fn whose_entry(looked: &Looked, l: &Listed, market: Option<&str>, source: Option<&str>) -> Whose {
    if l.place.as_deref().is_some_and(|place| within(place, &looked.folder)) {
        return Whose::ThisFolders;
    }
    let (name, host) = (looked.plugin_name(), looked.host_name());
    let from = l.read_from.as_deref().map(|read_from| (read_from, source.and_then(|source| worked_back(read_from, source))));
    let other_market = l.id.split_once('@').zip(market).is_some_and(|((_, from), market)| from != market);
    if let Some((read_from, Some(folder))) = &from {
        // Still there: the folder it is inside holds the list; or, for an entry from this folder's marketplace, the
        // plugin's own folder exists. A plugin of the name from another marketplace, read from a folder that holds
        // no list, is the person's own and not another COPE.
        if holds_cope(folder) || (!other_market && Path::new(read_from).is_dir()) {
            return Whose::AnotherFolders { why: format!("{host} lists '{}' as read from {read_from}, the plugin's place inside the folder {}, which is still there", l.id, shown(folder)), folder: folder.clone() };
        }
    }
    if other_market {
        return Whose::ThePersonsOwn(format!("{host} lists '{}', a plugin of the name '{name}' from another marketplace, which the install did not put there", l.id));
    }
    match from {
        Some((read_from, Some(folder))) => Whose::AGoneFolders { why: format!("{host} lists '{}' as read from {read_from}, which is the plugin's place inside a COPE folder, {}, that is no longer there", l.id, shown(&folder)), folder },
        Some((read_from, None)) => Whose::ThePersonsOwn(format!("{host} lists '{}' as read from {read_from}, which is not the plugin's place inside a COPE folder", l.id)),
        None => Whose::OnlyACopy(format!("{host} lists '{name}' and names no folder it is read from, only the copy it keeps, which is not a COPE folder. That is how it lists a plugin whose folder was moved or removed; installing from this folder, {}, puts the plugin in place from here", shown(&looked.folder))),
    }
}

/// Whose each entry of the plugin in the list the look read is. Nothing where the list was not read.
fn whose_entries(looked: &Looked) -> Vec<Whose> {
    let (market, source) = (marketplace_name(looked).ok(), plugin_source(looked));
    let listed = looked.plugins.as_ref().and_then(|read| read.as_ref().ok());
    listed.into_iter().flatten().map(|l| whose_entry(looked, l, market.as_deref(), source.as_deref())).collect()
}

/// Whose the plugin's entry in the agent host's list is, from the list the look read: see `whose_entry`. Where an
/// entry is this folder's, the plugin's entry is this folder's, whatever else is listed (`other_entries` says what).
/// Otherwise it is another folder's where an entry is, then the person's own, then a gone folder's, and where the
/// entries give only the agent host's own copy, that. An entry that gives only a copy shows no other folder, which
/// is how the agent host lists a plugin whose folder was moved, with or without the errors it then gives.
fn whose_plugin(looked: &Looked) -> Whose {
    match &looked.plugins {
        None => return Whose::NotAskedFor,
        Some(Err(call)) => return Whose::CannotBeRead(call.why.clone()),
        Some(Ok(listed)) if listed.is_empty() => return Whose::NotThere,
        Some(Ok(_)) => {}
    }
    let entries = whose_entries(looked);
    let first = |of: fn(&Whose) -> bool| entries.iter().find(|whose| of(whose)).cloned();
    first(|whose| *whose == Whose::ThisFolders)
        .or_else(|| first(|whose| matches!(whose, Whose::AnotherFolders { .. })))
        .or_else(|| first(|whose| matches!(whose, Whose::ThePersonsOwn(_))))
        .or_else(|| first(|whose| matches!(whose, Whose::AGoneFolders { .. })))
        .or_else(|| entries.first().cloned())
        .unwrap_or(Whose::NotThere)
}

/// What else the agent host lists of the plugin's name where the plugin's entry is this folder's: each entry that
/// is another COPE folder's or the person's own, as a sentence. Such an entry stops nothing, since the plugin is in
/// place from this folder, and the install takes nothing out of the agent host's plugins; it is said, so that the
/// person can take out the one they do not want.
fn other_entries(looked: &Looked) -> Vec<String> {
    if looked.standing.plugin != Whose::ThisFolders {
        return Vec::new();
    }
    let host = looked.host_name();
    let said = |why: &str| format!("Beside this folder's, {why}. Two plugins of one name are then in {host}; take out the one you do not want in {host}'s own plugin screen, which opens when you type /plugin in {host}.");
    whose_entries(looked).iter().filter_map(|whose| match whose {
        Whose::AnotherFolders { why, .. } | Whose::ThePersonsOwn(why) => Some(said(why)),
        _ => None,
    }).collect()
}

/// The three places outside the COPE folder that an install writes to, each by its whole path, for the report: the
/// defaults file and the command file, which this program writes itself, and the folder under the home folder that
/// the agent host keeps its plugins in, which this program writes to only by calling the agent host.
fn places_outside(looked: &Looked) -> Value {
    let host = looked.host_name();
    let kept = looked.list[PLUGIN][KEPT_UNDER].as_str().filter(|place| !place.is_empty());
    let kept = looked.home.as_ref().zip(kept).map(|(home, place)| inside(home, place));
    let by_the_install = "written by the install itself";
    json!([
        { "name": THE_DEFAULTS_FILE, "path": defaults_place(looked).as_deref().map(shown), "how": by_the_install },
        { "name": THE_COMMAND_FILE, "path": command_place(looked).as_deref().map(shown), "how": by_the_install },
        { "name": THE_PLUGINS_ENTRY, "path": kept.as_deref().map(shown), "how": format!("kept by {host} in files of its own under this path, and changed by the install only through {host}'s own plugin commands") },
    ])
}

/// That the folder was moved, from where to where, as the report says it.
fn was_moved(old: &Path, new: &Path) -> String {
    format!("COPE on this machine was installed from {}, which is no longer there, so this folder is taken as that one, moved from {} to {}.", shown(old), shown(old), shown(new))
}

/// The two names that lead to the setting for the agent host's program in the defaults, as the report gives them.
const HOST_PROGRAM: &str = "host.program";

/// What the report says of projects set up before a move, or before an install that rewrote or replaced a setting
/// of the defaults that names a path: they keep their own copy, the install does not change it, and how a person
/// mends one.
fn earlier_projects(looked: &Looked, moved: bool) -> String {
    let (before, keep) = if moved { ("the move", "the old paths") } else { ("this install", "the paths they were given") };
    let (host, program) = HOST_PROGRAM.split_once('.').unwrap_or((HOST_PROGRAM, ""));
    let names: Vec<String> = [format!("'{PIECE_PLAYBOOK}'"), format!("the {program} setting under '{host}'")].into_iter().chain(WITH_TOOLS.iter().map(|name| format!("'{name}'"))).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let at = defaults_place(looked).map(|at| format!(", {}", shown(&at))).unwrap_or_default();
    format!("Projects set up before {before} keep {keep} in their own settings: each project holds a copy of the defaults, made when it was set up, in the file {} in the project's folder. The install does not change them. To mend a project, open that file and give its settings {} the values they now have in the defaults file{at}.", setup::PROJECT_SETTINGS, listed_in_words(&names))
}

/// The defaults, as they are to be written: the template with the four settings that name a path, each a whole
/// path the look found, written with forward slashes. Refused where the template cannot be read as settings.
pub fn defaults(looked: &Looked) -> Result<Value, String> {
    let found = |what: Option<&Path>, name: &str| what.map(forward).ok_or_else(|| format!("{name} was not found"));
    let template = looked.piece(PIECE_DEFAULTS_TEMPLATE).ok_or("the template of the defaults is not in the folder")?;
    let mut settings: Value = std::fs::read_to_string(template).ok().and_then(|text| serde_json::from_str(&text).ok()).filter(Value::is_object).ok_or_else(|| format!("{} cannot be read as settings", shown(template)))?;
    settings[PIECE_PLAYBOOK] = json!(found(looked.piece(PIECE_PLAYBOOK), "the PlayBook")?);
    // The program's path goes into the settings under 'host'. What the template holds there is kept, so it has to
    // be a set of settings, or not there.
    if !(settings["host"].is_null() || settings["host"].is_object()) {
        return Err(format!("{} holds a 'host' that is not a set of settings, so the program's path cannot be put into it. That is a fault in this COPE folder: unpack COPE again and install from there", shown(template)));
    }
    settings["host"]["program"] = json!(found(looked.host(), looked.host_name())?);
    for key in WITH_TOOLS {
        let mut entries = Vec::new();
        for entry in looked.entries(key) {
            let program = found(entry.program.as_deref(), &format!("the program of '{}'", entry.name))?;
            let args: Vec<String> = std::iter::once(forward(&entry.tool)).chain(entry.args).collect();
            entries.push(json!({ "name": entry.name, "program": program, "args": args }));
        }
        settings[key] = json!(entries);
    }
    Ok(settings)
}

/// The defaults file that is already there and is this folder's, as a second run is to leave it: every setting as
/// it stands, but for the four that name a path, which are the program's to rewrite. A setting the person changed is
/// kept, and a setting the file lacks is not given back. Gives the settings as they were read too.
fn defaults_again(at: &Path, whole: &Value) -> Result<(Value, Value), String> {
    let was: Value = std::fs::read_to_string(at).ok().and_then(|text| serde_json::from_str(&text).ok()).filter(Value::is_object).ok_or_else(|| not_settings(at))?;
    let mut settings = was.clone();
    if !(settings["host"].is_null() || settings["host"].is_object()) {
        return Err(format!("In {}, 'host' is not a set of settings in braces, so the program's path cannot be put into it. {MEND_IT}", shown(at)));
    }
    settings[PIECE_PLAYBOOK] = whole[PIECE_PLAYBOOK].clone();
    settings["host"]["program"] = whole["host"]["program"].clone();
    for key in WITH_TOOLS {
        settings[key] = whole[key].clone();
    }
    Ok((was, settings))
}

/// The report's key for which of the four settings that name a path were rewritten in a defaults file of this
/// folder's.
pub const SETTINGS_REWRITTEN: &str = "settings_rewritten";

/// Which of the four settings that name a path differ between a defaults file as it was and as it is to be: each
/// by its name in the file, and the program's by the two names that lead to it.
fn rewritten(was: &Value, settings: &Value) -> Vec<String> {
    let mut names = Vec::new();
    if was[PIECE_PLAYBOOK] != settings[PIECE_PLAYBOOK] {
        names.push(PIECE_PLAYBOOK.to_string());
    }
    if was["host"]["program"] != settings["host"]["program"] {
        names.push(HOST_PROGRAM.to_string());
    }
    names.extend(WITH_TOOLS.iter().filter(|key| was[**key] != settings[**key]).map(|key| key.to_string()));
    names
}

/// The step that writes the defaults file under the home folder, at the place the list gives. Nothing else in the
/// folder it is in is touched. Where no file is there it is written whole. Where this folder's is there, only the
/// four settings that name a path are rewritten, and where they are already right the file is left as it was, byte
/// for byte; where one of them is not, the file is first copied beside itself, and the report names the settings
/// that were rewritten. One that names a COPE folder that is no longer there is mended in the same way: only the
/// four are rewritten, so every setting the person changed is kept. Where another COPE folder's is there, or one of the person's own, and the install was asked to replace,
/// it is copied beside itself and then written whole, as where no file is there.
fn write_defaults(looked: &Looked, asked: &Asked) -> Stepped {
    let at = defaults_place(looked);
    let mut said = Vec::new();
    let mut wrote = || -> Result<Did, String> {
        let at = at.as_ref().ok_or(NO_PLACE_UNDER_HOME)?;
        let text = |settings: &Value| serde_json::to_string_pretty(settings).map(|text| text + "\n").map_err(|e| e.to_string());
        match &looked.standing.defaults {
            Whose::NotThere => write_whole(at, &text(&defaults(looked)?)?).map(|_| Did::Written),
            Whose::ThisFolders | Whose::AGoneFolders { .. } => {
                let (was, settings) = defaults_again(at, &defaults(looked)?)?;
                if was == settings {
                    return Ok(Did::LeftAsItWas);
                }
                // The whole file is written again in this program's own form, so what the person had is kept.
                let copy = replace_whole(at, &text(&settings)?)?;
                said.push((SETTINGS_REWRITTEN, json!(rewritten(&was, &settings))));
                said.push((EARLIER_PROJECTS, json!(earlier_projects(looked, false))));
                Ok(Did::Replaced(copy))
            }
            Whose::AnotherFolders { .. } | Whose::ThePersonsOwn(_) if asked.replace => {
                let copy = replace_whole(at, &text(&defaults(looked)?)?)?;
                said.push((EARLIER_PROJECTS, json!(earlier_projects(looked, false))));
                Ok(Did::Replaced(copy))
            }
            // Judged before the steps: where it is none of these, no step is gone through.
            _ => Err(format!("{} is already there and is not this step's to write", shown(at))),
        }
    };
    let did = wrote();
    let (file, failed) = File::after(THE_DEFAULTS_FILE, at.clone(), did);
    Stepped { files: vec![file], said, failed }
}

/// The scope the plugin is installed at: for this person, in every project.
const HOST_SCOPE: &str = "user";

/// The report's keys for what the agent host's list of plugins holds of the plugin after it was installed, and
/// for whether that is the plugin in place.
pub const PLUGIN_AFTER: &str = "plugin_after";
pub const PLUGIN_IN_PLACE: &str = "plugin_in_place";

/// The report's key for what was done with the plugin's entry in the agent host: 'written' where the four calls
/// put it in place, 'as it was' where it was in place already and none was made, 'not written' otherwise.
pub const PLUGIN_ENTRY: &str = "plugin_entry";

/// The report's key for the calls of the plugin's step that ended with 0, in order, each with the call and its
/// code: what the agent host had already taken when a later call failed.
pub const CALLS_MADE: &str = "calls_made";

/// Whether a place a list gives is inside a folder, or is the folder: however its slashes are written, and in
/// whatever letter case.
/// A place that holds '.' or '..' is judged by the folder those come to; one that climbs above its own top is
/// inside nothing.
fn within(place: &str, folder: &Path) -> bool {
    let parts = |text: &str| -> Option<Vec<String>> {
        let mut parts = Vec::new();
        for part in forward(Path::new(text)).to_lowercase().split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                part => parts.push(part.to_string()),
            }
        }
        Some(parts)
    };
    match (parts(place), parts(&shown(folder))) {
        (Some(place), Some(folder)) => !folder.is_empty() && place.starts_with(&folder),
        _ => false,
    }
}

/// The marketplace's name, read from the marketplace file in the COPE folder, at the place the list gives.
fn marketplace_name(looked: &Looked) -> Result<String, String> {
    let place = looked.list[PLUGIN]["marketplace_file"].as_str().filter(|place| !place.is_empty()).ok_or_else(|| format!("{THE_LIST} gives the marketplace file no place"))?;
    let at = inside(&looked.folder, place);
    let file: Option<Value> = std::fs::read_to_string(&at).ok().and_then(|text| serde_json::from_str(&text).ok());
    let name = file.as_ref().and_then(|file| file["name"].as_str()).filter(|name| !name.is_empty());
    name.map(str::to_string).ok_or_else(|| format!("{} is not there or gives the marketplace no name", shown(&at)))
}

/// The plugin's server file, as it is to be written: one server, by the name the list gives, whose command is the
/// whole path of the Gate in this folder, with the arguments the list gives.
fn server_file(looked: &Looked) -> Result<Value, String> {
    let server = looked.list[PLUGIN]["server"].as_str().filter(|name| !name.is_empty()).ok_or_else(|| format!("{THE_LIST} gives the plugin's server no name"))?;
    let gate = looked.piece(PIECE_GATE).ok_or("the Gate is not in the folder")?;
    let args: Vec<&str> = looked.list[PLUGIN]["server_args"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut servers = serde_json::Map::new();
    servers.insert(server.to_string(), json!({ "command": forward(gate), "args": args }));
    Ok(json!({ "mcpServers": servers }))
}

/// Make a file beside another, under a name that holds this run and the moment and that nothing has: it is made
/// only where nothing of that name is there, so it is never a file of the person's own.
fn new_beside(at: &Path) -> std::io::Result<(PathBuf, std::fs::File)> {
    let name = at.file_name().unwrap_or_default().to_string_lossy().to_string();
    let mut last = std::io::Error::other("no name beside it is free");
    for n in 0..100 {
        let moment = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
        let beside = at.with_file_name(format!("{name}.{}-{moment}-{n}.part", std::process::id()));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&beside) {
            Ok(file) => return Ok((beside, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

/// Write a file whole: to a new file beside it, which then takes its name. A write that fails half-way leaves the
/// file as it was, or not there, and no part of a file under its name. A write that fails leaves nothing else
/// either: the file beside it is removed, and so are the folders that were made for it.
fn write_whole(at: &Path, text: &str) -> Result<(), String> {
    // The folders on the way to it that are not there yet, the deepest first.
    let made: Vec<&Path> = at.ancestors().skip(1).take_while(|folder| !folder.as_os_str().is_empty() && !folder.exists()).collect();
    let wrote = || -> std::io::Result<()> {
        at.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        let (beside, mut file) = new_beside(at)?;
        let moved = file.write_all(text.as_bytes()).and_then(|_| file.flush()).and_then(|_| {
            drop(file);
            std::fs::rename(&beside, at)
        });
        if moved.is_err() {
            let _ = std::fs::remove_file(&beside);
        }
        moved
    };
    wrote().map_err(|e| {
        // Only a folder that holds nothing is removed, so nothing that was there before is.
        for folder in &made {
            let _ = std::fs::remove_dir(folder);
        }
        format!("{} could not be written: {e}", shown(at))
    })
}

/// Copy a file beside itself, byte for byte, under a name that holds today's date: the file's own name, and after
/// it an ending with the date, which no program reads the file by. The copy is made only where nothing of its name
/// is there, so no file of the person's own and no earlier copy is written over: where the name is taken, a
/// number is added to it. Gives the copy's place.
fn copy_beside(at: &Path) -> Result<PathBuf, String> {
    let could_not = |why: String| format!("{} could not be copied before it was replaced, so it was left as it is: {why}", shown(at));
    let bytes = std::fs::read(at).map_err(|e| could_not(e.to_string()))?;
    let name = at.file_name().unwrap_or_default().to_string_lossy().to_string();
    let now = clock::iso_now();
    let date = now.split('T').next().unwrap_or("");
    for n in 1..1000 {
        let numbered = if n == 1 { String::new() } else { format!("-{n}") };
        let copy = at.with_file_name(format!("{name}.replaced-{date}{numbered}"));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&copy) {
            Ok(mut file) => {
                return file.write_all(&bytes).and_then(|_| file.flush()).map(|_| copy.clone()).map_err(|e| {
                    drop(file);
                    let _ = std::fs::remove_file(&copy);
                    could_not(e.to_string())
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(could_not(e.to_string())),
        }
    }
    Err(could_not("every name tried for the copy is taken".to_string()))
}

/// Replace a file that is there: first copy it beside itself, then write it whole. Gives the copy's place. Where
/// the write fails the file is as it was, and the copy, which would be a copy of what is still there, is removed.
fn replace_whole(at: &Path, text: &str) -> Result<PathBuf, String> {
    let copy = copy_beside(at)?;
    write_whole(at, text).map(|_| copy.clone()).map_err(|why| {
        let _ = std::fs::remove_file(&copy);
        why
    })
}

/// Whether a list of the agent host's shows the plugin in place: an entry whose id is this plugin's name and this
/// marketplace's, enabled, at the scope it is installed at, with its place inside this folder. A plugin of the same
/// name from another marketplace is not this one.
fn shows_in_place(listed: &[Listed], from: &str, folder: &Path) -> bool {
    listed.iter().any(|l| l.id == from && l.enabled == Some(true) && l.scope.as_deref() == Some(HOST_SCOPE) && l.place.as_deref().is_some_and(|place| within(place, folder)))
}

/// The plugin, put in place. The server file is written, or left as it was where its text is already what would
/// be written. Where the list the look read already shows the plugin in place, that is all: the agent host is not
/// called again, and the plugin's entry is as it was. Otherwise the agent host is called four times, in this order
/// with nothing between them: to validate the folder, to add it as a marketplace, to install the plugin from it,
/// and to list its plugins. The first that fails ends it, and the later ones are not made. The plugin is then in
/// place only if that last list shows it so. The person's settings of the agent host are changed by these calls
/// and in no other way.
fn place(looked: &Looked, file: &mut File, said: &mut Vec<(&'static str, Value)>, made: &mut Vec<Value>) -> Result<&'static str, String> {
    let (host, host_name) = (looked.host().ok_or_else(|| format!("{} was not found", looked.host_name()))?, looked.host_name());
    let plugin = Some(looked.plugin_name()).filter(|name| !name.is_empty()).ok_or_else(|| format!("{THE_LIST} gives the plugin no name"))?;
    let market = marketplace_name(looked)?;
    let at = file.path.clone().ok_or_else(|| format!("{THE_LIST} gives the plugin's server file no place"))?;
    let text = serde_json::to_string_pretty(&server_file(looked)?).map_err(|e| e.to_string())? + "\n";
    if std::fs::read_to_string(&at).is_ok_and(|there| there == text) {
        file.state = AS_IT_WAS.to_string();
    } else {
        write_whole(&at, &text)?;
        file.state = WRITTEN.to_string();
    }

    let folder = shown(&looked.folder);
    let from = format!("{plugin}@{market}");
    if let Some(Ok(listed)) = &looked.plugins {
        if shows_in_place(listed, &from, &looked.folder) {
            said.push((PLUGIN_IN_PLACE, json!(true)));
            return Ok(AS_IT_WAS);
        }
    }
    let calls: [Vec<&str>; 3] = [vec!["plugin", "validate", &folder], vec!["plugin", "marketplace", "add", &folder, "--scope", HOST_SCOPE], vec!["plugin", "install", &from, "--scope", HOST_SCOPE]];
    let mut failed = |call: FailedCall| {
        let why = format!("{host_name}'s '{}' failed: {}", call.call.join(" "), call.why);
        said.push((FAILED_CALL, call.report()));
        why
    };
    let mut ended_with_0 = |call: &[&str]| made.push(json!({ "call": call, "code": 0 }));
    for call in &calls {
        host_call(host, call, HOST_LIMIT).map_err(&mut failed)?;
        ended_with_0(call);
    }
    let (listed, printed) = list_plugins(host, plugin, HOST_LIMIT).map_err(&mut failed)?;
    ended_with_0(&HOST_LISTS_PLUGINS);
    let in_place = shows_in_place(&listed, &from, &looked.folder);
    said.push((PLUGIN_AFTER, listed_report(plugin, &listed)));
    said.push((PLUGIN_IN_PLACE, json!(in_place)));
    if in_place {
        return Ok(WRITTEN);
    }
    // The call did not fail: it ended with 0. What it printed is kept with it, and the reason is what the list shows.
    let why = format!("{host_name}'s last list of plugins does not show '{from}' in place: enabled, at {HOST_SCOPE} scope, read from {folder}");
    said.push((FAILED_CALL, FailedCall { program: host.to_path_buf(), call: HOST_LISTS_PLUGINS.iter().map(|word| word.to_string()).collect(), code: Some(0), printed, why: why.clone() }.report()));
    Err(why)
}

/// The step that puts the plugin in place. See `place`.
fn place_plugin(looked: &Looked, _asked: &Asked) -> Stepped {
    let mut file = File::not_written(THE_SERVER_FILE, server_place(looked));
    let mut said = Vec::new();
    let mut made = Vec::new();
    let (entry, failed) = match place(looked, &mut file, &mut said, &mut made) {
        Ok(entry) => (entry, None),
        Err(why) => (NOT_WRITTEN, Some(why)),
    };
    said.push((PLUGIN_ENTRY, json!(entry)));
    said.push((CALLS_MADE, json!(made)));
    Stepped { files: vec![file], said, failed }
}

/// The command file, as it is to be written: the list's lines, with the whole path of the command's text in this
/// folder, written with forward slashes; then an empty line; then the marker, with the whole path of this folder,
/// written the same way. Refused where the list does not give what it takes, or the text it would name is not there.
fn command_text(looked: &Looked) -> Result<String, String> {
    let text = looked.list[COMMAND_FILE]["text"].as_str().filter(|place| !place.is_empty()).map(|place| inside(&looked.folder, place)).ok_or_else(|| format!("{THE_LIST} gives the command's text no place in the folder"))?;
    if !text.is_file() {
        return Err(format!("{} is not there, so a command file that names it would name nothing", shown(&text)));
    }
    let lines: Vec<&str> = looked.list[COMMAND_FILE]["says"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let says = lines.join("\n");
    if !says.contains(THE_TEXT) {
        return Err(format!("the words that {THE_LIST} gives for the command file do not hold '{THE_TEXT}', so they do not say where the command's text is"));
    }
    let (before, after) = marker(looked).ok_or_else(|| format!("{THE_LIST} does not give the line that is put at the end of the command file with '{THE_FOLDER}' in it, so a file that was written could not be known again as this folder's"))?;
    Ok(format!("{}\n\n{before}{}{after}\n", says.replace(THE_TEXT, &forward(&text)), forward(&looked.folder)))
}

/// The step that writes the person's own command file under the home folder, at the place the list gives. See
/// `command_text`. It is the one file this program itself writes into the agent host's folder, and nothing else
/// there is made, changed or removed but the copy kept of a file it replaces. Where this folder's command file is
/// already there, it is left as it was where its whole text is what would be written, and where its other words
/// differ it is copied beside itself and then written again, and so is one whose marker names a COPE folder that is
/// no longer there. Where another COPE folder's is there, or one of the person's own, and the install was asked
/// to replace, it is copied beside itself and then written.
fn write_command(looked: &Looked, asked: &Asked) -> Stepped {
    let at = command_place(looked);
    let wrote = || -> Result<Did, String> {
        let at = at.as_ref().ok_or(NO_PLACE_UNDER_HOME)?;
        let text = command_text(looked)?;
        match &looked.standing.command {
            Whose::NotThere => write_whole(at, &text).map(|_| Did::Written),
            Whose::ThisFolders if std::fs::read_to_string(at).is_ok_and(|there| there == text) => Ok(Did::LeftAsItWas),
            // Its other words differ: they may be the person's, so what was there is kept.
            Whose::ThisFolders | Whose::AGoneFolders { .. } => replace_whole(at, &text).map(Did::Replaced),
            Whose::AnotherFolders { .. } | Whose::ThePersonsOwn(_) if asked.replace => replace_whole(at, &text).map(Did::Replaced),
            // Judged before the steps: where it is none of these, no step is gone through.
            _ => Err(format!("{} is already there and is not this step's to write", shown(at))),
        }
    };
    let (file, failed) = File::after(THE_COMMAND_FILE, at.clone(), wrote());
    Stepped { files: vec![file], said: Vec::new(), failed }
}

/// The key under which the list says how the Gate in the folder is tried: the words that ask it for its version
/// ("version"), and the message that asks it where things stand once it is started ("asks"). It is started with
/// the arguments the list gives the plugin's server, so what is tried is what the plugin's server file names.
pub const TRY: &str = "try";

/// The report's keys for the Gate's version line, for what the try of the Gate came to, and for what to do next.
pub const GATE_VERSION: &str = "gate_version";
pub const GATE_TRIED: &str = "gate_tried";
pub const NEXT: &str = "next";

/// How much of what a tried Gate printed is kept for the report, in bytes: what comes after is passed over.
const KEPT: usize = 64 * 1024;

/// Keep more of what a program printed, while less than `KEPT` is held.
fn keep(printed: &mut String, more: &str) {
    if printed.len() < KEPT {
        printed.push_str(more);
    }
}

/// Each line a program writes to its output, as it comes, read on a thread of its own. Only so many lines are held
/// that have not been taken: a program that prints faster than it is read waits.
fn lines_of(output: impl std::io::Read + Send + 'static) -> Receiver<String> {
    let (send, read) = std::sync::mpsc::sync_channel(256);
    std::thread::spawn(move || {
        let mut output = std::io::BufReader::new(output);
        loop {
            let mut line = Vec::new();
            match output.read_until(b'\n', &mut line) {
                Ok(read) if read > 0 && send.send(String::from_utf8_lossy(&line).to_string()).is_ok() => {}
                _ => break,
            }
        }
    });
    read
}

/// The folder made for one try, and the Gate started in it. However the try ends, a failure among the ways, when
/// this is let go the Gate is stopped if it still runs and the folder is removed with whatever it holds.
struct Trying {
    folder: PathBuf,
    gate: Option<Child>,
    removed: bool,
}

impl Trying {
    /// Make a folder that was not there before: in the system's temp folder, under a name made from this run and
    /// the moment, and made only where nothing of that name is there. So it is nothing of the person's.
    fn in_a_new_folder() -> Result<Trying, String> {
        let temp = std::env::temp_dir();
        if !temp.is_absolute() {
            return Err(format!("the system's temp folder is given as '{}', which is not a whole path, so no folder was made for the try", shown(&temp)));
        }
        for n in 0..100 {
            let moment = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
            let folder = temp.join(format!("cope-install-try-{}-{moment}-{n}", std::process::id()));
            match std::fs::create_dir(&folder) {
                Ok(()) => return Ok(Trying { folder, gate: None, removed: false }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(format!("a folder for the try could not be made in {}: {e}", shown(&temp))),
            }
        }
        Err(format!("a folder for the try could not be made in {}: every name tried is taken", shown(&temp)))
    }

    /// Stop the Gate, if it still runs.
    fn stop(&mut self) {
        if let Some(mut gate) = self.gate.take() {
            let _ = gate.kill();
            let _ = gate.wait();
        }
    }

    /// Wait for the Gate to end by itself, and give the code it ended with. One that has not ended within the
    /// limit is stopped, and None is given.
    fn ended_within(&mut self, limit: Duration) -> Option<Option<i32>> {
        let mut gate = self.gate.take()?;
        let end = Instant::now() + limit;
        loop {
            match gate.try_wait() {
                Ok(Some(status)) => return Some(status.code()),
                Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
                _ => {
                    let _ = gate.kill();
                    let _ = gate.wait();
                    return None;
                }
            }
        }
    }

    /// The names of what the folder holds.
    fn holds(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.folder).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().to_string()).collect();
        names.sort();
        names
    }

    /// Remove the folder with whatever it holds, and say whether it is gone. A program that has just ended may
    /// hold its folder a moment longer, so this is tried for up to two seconds.
    fn remove(&mut self) -> bool {
        for _ in 0..50 {
            if self.removed || std::fs::remove_dir_all(&self.folder).is_ok() || !self.folder.exists() {
                self.removed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        self.removed
    }
}

impl Drop for Trying {
    fn drop(&mut self) {
        self.stop();
        self.remove();
    }
}

/// Start the Gate once, the way the plugin's server file names it, in a folder made for the purpose and handed the
/// home folder this install was given; ask it where things stand; read its answer; close it; and remove the
/// folder. The Gate has passed where its answer says the folder is a new project and the folder held nothing when
/// it was closed. What the try came to is put into `tried` however it went.
///
/// The Gate is given `limit` to answer, and the same again to end once its input is closed. The limit to answer is
/// one limit over the whole wait, whatever the Gate prints meanwhile. One that has not answered in time is stopped
/// and has failed. One that answered and does not end by itself is stopped, and that is
/// said in `tried`.
fn ask_gate(gate: &Path, start: &[String], asks: &Value, home: &Path, limit: Duration, tried: &mut serde_json::Map<String, Value>) -> Result<(), FailedCall> {
    let failed = |code: Option<i32>, printed: String, why: String| FailedCall { program: gate.to_path_buf(), call: start.to_vec(), code, printed, why };
    let mut trying = Trying::in_a_new_folder().map_err(|why| failed(None, String::new(), why))?;
    tried.insert("folder".into(), json!(shown(&trying.folder)));
    let mut child = Command::new(gate).args(start).current_dir(&trying.folder).env("USERPROFILE", home).env("HOME", home).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| failed(None, String::new(), format!("it could not be started: {e}")))?;
    let (mut input, lines, errors) = (child.stdin.take(), child.stdout.take().map(lines_of), child.stderr.take().map(all_of));
    trying.gate = Some(child);

    // It is asked once. Its answer is the line that carries the message's id. A Gate that has already ended cannot
    // be written to, and that shows below as a Gate that did not answer.
    if let Some(input) = input.as_mut() {
        let _ = writeln!(input, "{asks}").and_then(|_| input.flush());
    }
    let end = Instant::now() + limit;
    let (mut printed, mut reply, mut in_time) = (String::new(), None, true);
    while let (None, Some(lines)) = (&reply, &lines) {
        // The limit is over the whole wait: a Gate that goes on printing lines, none the answer, is out of time too.
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            in_time = false;
            break;
        }
        match lines.recv_timeout(left) {
            Ok(line) => {
                reply = serde_json::from_str::<Value>(&line).ok().filter(|said| said["id"] == asks["id"]);
                keep(&mut printed, &line);
            }
            Err(RecvTimeoutError::Timeout) => {
                in_time = false;
                break;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // It is closed as the agent host closes it: its input is closed, and it is to end by itself.
    drop(input.take());
    let ended = if in_time { trying.ended_within(limit) } else { None };
    trying.stop();
    // Whatever else it printed, on either output, before it ended: read for two seconds at the most.
    let rest = Instant::now() + Duration::from_secs(2);
    while let Some(Ok(line)) = lines.as_ref().map(|lines| lines.recv_timeout(rest.saturating_duration_since(Instant::now()))) {
        keep(&mut printed, &line);
    }
    printed.push_str(&errors.and_then(|read| read.recv_timeout(Duration::from_secs(2)).ok()).map(|bytes| String::from_utf8_lossy(&bytes).to_string()).unwrap_or_default());
    let (held, removed) = (trying.holds(), trying.remove());

    // The answer is the text of the tool's result, which is itself JSON.
    let answer: Value = reply.as_ref().and_then(|reply| reply["result"]["content"][0]["text"].as_str()).and_then(|text| serde_json::from_str(text).ok()).unwrap_or(Value::Null);
    let code = ended.flatten();
    tried.insert("answer".into(), answer.clone());
    tried.insert("folder_is".into(), answer["folder_is"].clone());
    tried.insert("ended_by_itself".into(), json!(ended.is_some()));
    tried.insert("ended_with".into(), json!(code));
    tried.insert("folder_held".into(), json!(held));
    tried.insert("folder_removed".into(), json!(removed));

    if !in_time {
        return Err(failed(None, printed, format!("it had not answered after {} seconds, and was stopped", limit.as_secs())));
    }
    if reply.is_none() {
        return Err(failed(code, printed, "it ended, or closed its output, without answering".to_string()));
    }
    if answer["folder_is"] != setup::NEW_PROJECT {
        return Err(failed(code, printed, format!("its answer does not say the folder is '{}'", setup::NEW_PROJECT)));
    }
    if !held.is_empty() {
        let names: Vec<String> = held.iter().map(|name| format!("'{name}'")).collect();
        return Err(failed(code, printed, format!("the folder made for the try held {} when the Gate was closed, and a Gate is to write nothing in a folder that is not set up", names.join(", "))));
    }
    if !removed {
        return Err(failed(code, printed, format!("the folder made for the try, {}, could not be removed", shown(&trying.folder))));
    }
    Ok(())
}

/// A call of the Gate that failed, put into the report, and the reason made from it.
fn gate_failed(gate: &Path, call: FailedCall, said: &mut Vec<(&'static str, Value)>) -> String {
    let why = format!("the try of the Gate at {} failed, at '{}': {}", shown(gate), call.call.join(" "), call.why);
    said.push((FAILED_CALL, call.report()));
    why
}

/// The try at the end: the Gate in the folder is asked for its version, and then started once and asked where
/// things stand. See `ask_gate`. The Gate is the one in the folder, called by its whole path, and each call of it
/// is given `limit`, the limit every program is given.
fn tried(looked: &Looked, limit: Duration, said: &mut Vec<(&'static str, Value)>) -> Result<(), String> {
    let words = |of: &Value| -> Vec<String> { of.as_array().into_iter().flatten().filter_map(|word| word.as_str().map(str::to_string)).collect() };
    let gate = looked.piece(PIECE_GATE).ok_or("the Gate is not in the folder")?;
    let home = looked.home.as_deref().ok_or("the home folder is not known or is not a whole path, so the Gate cannot be handed it")?;
    let (version, asks, start) = (words(&looked.list[TRY]["version"]), &looked.list[TRY]["asks"], words(&looked.list[PLUGIN]["server_args"]));
    if version.is_empty() || asks["id"].is_null() {
        return Err(format!("{THE_LIST} does not say how the Gate is tried: the words that ask it for its version, and the message, with its id, that asks it where things stand"));
    }
    let printed = match host_call(gate, &version.iter().map(String::as_str).collect::<Vec<_>>(), limit) {
        Ok(printed) => printed,
        Err(call) => return Err(gate_failed(gate, call, said)),
    };
    let Some(line) = printed.lines().map(str::trim).find(|line| !line.is_empty()) else {
        return Err(gate_failed(gate, FailedCall { program: gate.to_path_buf(), call: version, code: Some(0), printed, why: "it printed no version".to_string() }, said));
    };
    said.push((GATE_VERSION, json!(line)));

    let mut tried = serde_json::Map::new();
    tried.insert("gate".into(), json!(shown(gate)));
    tried.insert("started_with".into(), json!(start));
    let asked = ask_gate(gate, &start, asks, home, limit, &mut tried);
    said.push((GATE_TRIED, Value::Object(tried)));
    asked.map_err(|call| gate_failed(gate, call, said))
}

/// The step that tries the Gate. It writes no file. See `tried`.
fn try_gate(looked: &Looked, _asked: &Asked) -> Stepped {
    let mut said = Vec::new();
    let failed = tried(looked, LIMIT, &mut said).err();
    Stepped { files: Vec::new(), said, failed }
}

/// The steps of an install, in order, after a look that found nothing missing. The try of the Gate is the last.
const STEPS: [fn(&Looked, &Asked) -> Stepped; 4] = [write_defaults, place_plugin, write_command, try_gate];

/// What to do next once COPE is installed: the command is called by the name of the command file.
fn next_when_installed(looked: &Looked) -> String {
    let command = command_place(looked).and_then(|at| at.file_stem().map(|name| name.to_string_lossy().to_string())).unwrap_or_default();
    format!("Open another folder in a new session of {} and run '/{command}'.", looked.host_name())
}

/// What to do next where the run could not look at all: the folder is not one COPE can be installed from.
const NEXT_WHERE_IT_CANNOT_LOOK: &str = "Nothing was written. This folder is not a whole COPE folder. Unpack COPE's zip again into a new folder, open that folder as you opened this one, and say yes when you are asked whether to install COPE.";

/// What to do next, for each outcome of an install, in words a person who is not a programmer can act on.
///
/// `wrote` is whether the run wrote anything: a file, or something the agent host took in through one of its calls.
fn next_for(outcome: &str, looked: &Looked, wrote: bool) -> String {
    let host = looked.host_name();
    let again = format!("open this folder, {}, in {host} again and say yes when it asks whether to install COPE", shown(&looked.folder));
    let replace = format!("tell {host} that the install is to replace what is there: each file it replaces is first copied beside itself, and the report says where");
    if outcome == INSTALLED {
        next_when_installed(looked)
    } else if outcome == NOT_INSTALLED_MISSING {
        let needs: Vec<&str> = looked.needs.iter().filter(|need| need.path.is_none()).map(|need| need.name.as_str()).collect();
        let pieces: Vec<&str> = looked.pieces.iter().filter(|piece| !piece.there).map(|piece| piece.said.as_str()).collect();
        let mut said = "Nothing was written.".to_string();
        if !needs.is_empty() {
            said += &format!(" Get what is missing on this machine: {}. Each is listed under 'programs' in this report with a line that says how to get it. Then {again}.", listed_in_words(&needs));
        }
        if !pieces.is_empty() {
            said += &format!(" This folder lacks {}, so it is not a whole COPE folder: unpack COPE's zip again into a new folder, open that folder in {host}, and say yes when it asks whether to install COPE.", listed_in_words(&pieces));
        }
        said
    } else if outcome == NOT_INSTALLED_OTHER_FOLDER {
        match looked.standing.other_folder() {
            Some(other) => format!("Nothing was written. What is already on this machine points at another folder, {}. To leave that as it is, do nothing. To use this folder's COPE in its place, {replace}.", shown(other)),
            None if looked.standing.the_persons_own().is_empty() => format!("Nothing was written. The COPE that this machine points at is no longer there, and what is left of it names more than one place. To install COPE from this folder, {replace}."),
            None => format!("Nothing was written. Something named as COPE's is on this machine that COPE's install did not write; the reason given in this report, under 'why', says what it is and where. To have COPE installed, either put it out of the way as the reason says and install again, or {replace}."),
        }
    } else {
        let so_far = if wrote { "The install did not finish. What it wrote before it stopped can stay: run again, the install goes on from where it stopped and leaves alone what is already right." } else { "The install did not finish, and it wrote nothing." };
        format!("{so_far} If the reason given for the failure names something you can put right, put that right first. Run the install again: {again}. If it fails the same way again, show whoever gave you COPE the reason, which is in this report under 'why', and what the program that failed printed, which is under 'failed_call' where a program was called.")
    }
}

/// What every report of an install holds beside what the look and the steps put there, once the outcome is known:
/// what to do next; and, where the look found that the folder was moved, the sentence on the move that fits the
/// outcome and the sentence on projects set up before it.
fn said_of_the_run(looked: &Looked, outcome: &str, report: &mut Value) {
    if let Some(old) = looked.standing.moved_from() {
        let moved = was_moved(old, &looked.folder);
        if outcome == INSTALLED {
            report[MOVED_SAID] = json!(format!("COPE's folder was moved from {} to {}, and the install mended the paths: the settings that name a path in the defaults file, the command file, the plugin's server file and the plugin's entry in {} now name the new place.", shown(old), shown(&looked.folder), looked.host_name()));
        } else if outcome == NOT_INSTALLED_MISSING {
            report[MOVED_SAID] = json!(format!("{moved} Nothing was mended, because something is missing. Once it is there, installing COPE from this folder mends the paths."));
        } else {
            report[MOVED_SAID] = json!(format!("{moved} The install did not finish, so the paths may be mended only in part: 'files' in this report says what was written."));
        }
        report[EARLIER_PROJECTS] = json!(earlier_projects(looked, true));
    }
    report[NEXT] = json!(next_for(outcome, looked, wrote(report)));
}

/// Whether a run wrote anything, as its report shows it: a file that was written or replaced, the plugin's entry, or
/// a call of the agent host after the one that only reads the folder, which is the first of the plugin's step.
fn wrote(report: &Value) -> bool {
    let a_file = report["files"].as_array().into_iter().flatten().filter_map(|file| file["state"].as_str()).any(|state| state == WRITTEN || state.starts_with(REPLACED));
    a_file || report[PLUGIN_ENTRY] == WRITTEN || report[CALLS_MADE].as_array().is_some_and(|made| made.len() > 1)
}

/// The names of some of the three places, as a person reads them: 'a', 'a and b', 'a, b and c'.
fn listed_in_words(names: &[&str]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.join(""),
    }
}

/// Why an install that was not asked to replace stops, where one of the three places is another COPE folder's or
/// holds something of the person's own, or the defaults file and the command file name two different COPE folders
/// that are gone: what was found, where, and what the person can do. None where none of these is so.
fn why_it_stops(looked: &Looked) -> Option<String> {
    let standing = &looked.standing;
    let own = standing.the_persons_own();
    let place = |name: &str| -> Option<PathBuf> {
        if name == THE_DEFAULTS_FILE { defaults_place(looked) } else if name == THE_COMMAND_FILE { command_place(looked) } else { None }
    };
    let own_said: Vec<String> = own.iter().map(|(name, why)| format!("{name}{}: {why}", place(name).map(|at| format!(", {}", shown(&at))).unwrap_or_default())).collect();
    let (this, host) = (shown(&looked.folder), looked.host_name());
    let said = |name: &str, why: &str| format!("{name}{}: {why}", place(name).map(|at| format!(", {}", shown(&at))).unwrap_or_default());
    // Where something also names a COPE folder that is gone, the run says that it is not taken as a move.
    let gone: Vec<String> = standing.all_gone().iter().map(|(name, _, why)| said(name, why)).collect();
    let not_a_move = if gone.is_empty() { String::new() } else { format!(" Also: {}. Because of what else was found, this is not taken as COPE's folder having been moved, and nothing is mended.", gone.join("; ")) };
    let with_the_word = format!("run the install again from this folder with --replace (in {host}, say that it is to replace what is there). Each file it replaces is first copied beside itself under a name that holds the date, and the report says where; {host}'s plugins are changed only by adding this folder's, and nothing is taken out of them");
    match standing.other_folder() {
        Some(other) => {
            let points: Vec<String> = standing.each().into_iter().filter_map(|(name, whose)| match whose {
                Whose::AnotherFolders { folder, why } if same_folder(&shown(folder), other) => Some(said(name, why)),
                _ => None,
            }).collect();
            let also = if own_said.is_empty() { String::new() } else { format!(" Also there, and not written by COPE's install: {}.", own_said.join("; ")) };
            Some(format!("What is already on this machine points at another folder, {}, which is still there: {}.{also}{not_a_move} Nothing was written. To leave what is there as it is, do nothing. To install COPE from this folder, {this}, in its place, {with_the_word}.", shown(other), points.join("; ")))
        }
        None if own.is_empty() && standing.gone_differ() => Some(format!("What is on this machine names two different COPE folders: {}. Neither folder is there any more, so this is not taken as COPE's folder having been moved, and nothing is mended. Nothing was written. To install COPE from this folder, {this}, {with_the_word}.", gone.join("; "))),
        None if !own.is_empty() => {
            // What a person can do with it fits what it is: a file can be moved or renamed, a plugin is taken out.
            let mut keep = Vec::new();
            if own.iter().any(|(name, _)| *name != THE_PLUGINS_ENTRY) {
                keep.push("move it away or give it another name".to_string());
            }
            if own.iter().any(|(name, _)| *name == THE_PLUGINS_ENTRY) {
                keep.push(format!("take the plugin out in {host}'s own plugin screen, which opens when you type /plugin in {host}"));
            }
            Some(format!("This machine holds a 'cope' that COPE's install did not write, in {}: {}. It is yours, so it is left as it is.{not_a_move} Nothing was written. To keep it and have COPE too, {}, and run the install again. To have COPE's put in its place, {with_the_word}.", listed_in_words(&own.iter().map(|(name, _)| *name).collect::<Vec<_>>()), own_said.join("; "), keep.join("; and ")))
        }
        None => None,
    }
}

/// What is judged between the look and the steps, from what the look found and before any step writes: the outcome
/// and why no step is to be gone through, where that is so. Then nothing is written in the run and the agent host
/// is not called again.
///
/// It is so, as a run that failed, where the agent host's list of plugins could not be read, and where the defaults
/// file or what is at the command file's place cannot be read: such a file is not put right. It is so, as COPE
/// installed from another folder, where one of the three places is another COPE folder's or holds something of the
/// person's own and the install was not asked to replace. A file that names a COPE folder that is no longer there
/// stops nothing here: where nothing stands against it the folder was moved, and the steps mend it.
fn before_the_steps(looked: &Looked, asked: &Asked) -> Option<(&'static str, String)> {
    let failed = |why: String| Some((FAILED_PART_WAY, why));
    match &looked.plugins {
        Some(Err(call)) => return failed(format!("{}, so nothing was written", call.why)),
        None => return failed(format!("{}'s list of plugins was not asked for, so nothing was written", looked.host_name())),
        Some(Ok(_)) => {}
    }
    if let Some(why) = looked.standing.files().iter().find_map(|(_, whose)| match whose {
        Whose::CannotBeRead(why) => Some(why),
        _ => None,
    }) {
        return failed(format!("{why}; it is left as it is, and nothing was written"));
    }
    if !asked.replace {
        if let Some(why) = why_it_stops(looked) {
            return Some((NOT_INSTALLED_OTHER_FOLDER, why));
        }
    }
    None
}

/// Install, after a look that found nothing missing: go through the steps in order and stop at the first that
/// fails. Gives the outcome, and puts what each step did into the report. Where the agent host's list of plugins
/// could not be read by the look, no step is gone through and nothing is written.
fn install(looked: &Looked, asked: &Asked, report: &mut Value) -> &'static str {
    let mut files = every_file(looked);
    report[PLUGIN_ENTRY] = json!(NOT_WRITTEN);
    if let Some((outcome, why)) = before_the_steps(looked, asked) {
        report["files"] = json!(files.iter().map(File::report).collect::<Vec<_>>());
        report["why"] = json!(why);
        return outcome;
    }
    let mut failed = None;
    for step in STEPS {
        if failed.is_some() {
            break;
        }
        let stepped = step(looked, asked);
        for file in stepped.files {
            match files.iter_mut().find(|known| known.name == file.name) {
                Some(known) => *known = file,
                None => files.push(file),
            }
        }
        for (key, value) in stepped.said {
            report[key] = value;
        }
        failed = stepped.failed;
    }
    report["files"] = json!(files.iter().map(File::report).collect::<Vec<_>>());
    // COPE is installed where every step went through, the try of the Gate at the end among them.
    match failed {
        Some(why) => {
            report["why"] = json!(why);
            FAILED_PART_WAY
        }
        None => INSTALLED,
    }
}

/// What the report of an install holds where something is missing: every file and the plugin's entry as not
/// written, and why. Nothing is written in such a run.
fn nothing_written(looked: &Looked, report: &mut Value) {
    report["files"] = json!(every_file(looked).iter().map(File::report).collect::<Vec<_>>());
    report[PLUGIN_ENTRY] = json!(NOT_WRITTEN);
    let needs = looked.needs.iter().filter(|need| need.path.is_none()).map(|need| need.name.as_str());
    let missing: Vec<&str> = needs.chain(looked.pieces.iter().filter(|piece| !piece.there).map(|piece| piece.said.as_str())).collect();
    report["why"] = json!(format!("Missing: {}. Nothing was written.", listed_in_words(&missing)));
}

/// Run what was asked, print the one report, and give the code to end with.
pub fn run(asked: &Asked) -> i32 {
    let folder = cope_folder(asked);
    let looked = match &folder {
        Some(folder) => look(folder),
        None => Err("the COPE folder could not be found from where this program is; name it with --folder".to_string()),
    };
    let mut report = match &looked {
        Ok(looked) => looked.report(),
        Err(why) => json!({ "folder": folder.as_deref().map(shown), "home": setup::home().as_deref().map(shown), "cannot_look": why }),
    };
    report["run"] = json!(if asked.look { "look" } else { "install" });
    let outcome = match &looked {
        // A look that could look ends with 0, whatever it found.
        Ok(_) if asked.look => None,
        Err(_) if asked.look => Some(NOT_INSTALLED_MISSING),
        Ok(looked) if looked.missing().is_empty() => Some(install(looked, asked, &mut report)),
        Ok(looked) => {
            nothing_written(looked, &mut report);
            Some(NOT_INSTALLED_MISSING)
        }
        Err(why) => {
            report["why"] = json!(format!("{why}. Nothing was written."));
            report[NEXT] = json!(NEXT_WHERE_IT_CANNOT_LOOK);
            Some(NOT_INSTALLED_MISSING)
        }
    };
    if let (Some(outcome), false) = (outcome, asked.look) {
        report["outcome"] = json!(outcome);
        if let Ok(looked) = &looked {
            said_of_the_run(looked, outcome, &mut report);
        }
    }
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
    outcome.and_then(code_of).unwrap_or(DONE)
}
