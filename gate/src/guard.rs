use std::fs;
use std::path::{Path, PathBuf};

/// 9.4: a refusal is plain, or it tried to leave the root.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Count {
    Plain,
    Probing,
}

impl Count {
    /// The name a count goes by in the log.
    pub fn name(&self) -> &'static str {
        match self {
            Count::Plain => "plain",
            Count::Probing => "probing",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Refusal {
    pub rule: &'static str,
    pub count: Count,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grant {
    pub program: String,
    pub args: Vec<String>,
    /// The longer limit, in seconds, that the check the grant was made from names for itself (spec 07, A5). None
    /// for a grant that names none, which runs within the project's setting.
    pub limit_secs: Option<u64>,
}

/// What the Guard holds for one session (5.1).
#[derive(Debug, Clone)]
pub struct Limits {
    /// The root, already made exact.
    pub root: PathBuf,
    pub read: Vec<String>,
    pub write: Vec<String>,
    pub grants: Vec<Grant>,
    /// Places outside the root that are read and never written (spec 07, B9 and B10), each a whole folder on this
    /// machine. Empty for a session that has only its root.
    pub read_only: Vec<PathBuf>,
    /// The never-read list: places refused whatever the role, matched against the exact place a path leads to after
    /// any link is followed. Made from the project's settings by `never_read`; empty, nothing is kept back by it.
    pub never_read: Vec<String>,
}

/// The never-read list where the setting is absent (spec 07, B9). Each entry is a plain glob (13.4), matched against
/// the exact place a path leads to and every folder on the way there, lower-cased with forward slashes. `**` at the
/// front lets it stand anywhere on the machine, so the list names no person, no home folder and no drive.
pub const NEVER_READ_AT_FIRST: &[&str] = &[
    // The insides of every '.git' and '.cope' folder.
    "**/.git/**",
    "**/.cope/**",
    // The user's key and login stores.
    "**/.ssh",
    "**/.aws",
    "**/.claude",
    // The browsers' profiles.
    "**/appdata/local/google/chrome/user data",
    "**/appdata/local/google/chrome beta/user data",
    "**/appdata/local/chromium/user data",
    "**/appdata/local/microsoft/edge/user data",
    "**/appdata/local/bravesoftware/brave-browser/user data",
    "**/appdata/local/vivaldi/user data",
    "**/appdata/roaming/opera software",
    "**/appdata/roaming/mozilla/firefox/profiles",
    "**/appdata/local/mozilla/firefox/profiles",
    // Windows' own credential folders.
    "**/appdata/*/microsoft/credentials",
    "**/appdata/*/microsoft/protect",
    "**/appdata/*/microsoft/vault",
    "**/appdata/*/microsoft/crypto",
    "**/programdata/microsoft/crypto",
    "**/programdata/microsoft/vault",
    "**/windows/system32/config",
    // Any file named '.env'.
    "**/.env",
];

/// The key of a Runner's task that holds the places it may read and never write, beside its root (spec 07, B9).
pub const READ_ONLY: &str = "read_only";

/// The key of a Runner's task that says which kind of place its read-only places are, so that a resume makes again
/// that kind and no other. Absent where it was given none.
pub const READ_ONLY_KIND: &str = "read_only_kind";

/// The kind of read-only place that is the user's PC, given to a role whose card says it may read the machine.
pub const THE_MACHINE: &str = "machine";

/// The kind of read-only place that is the project's source folder, given to a role whose card says it may read the
/// source folder (spec 07, B10).
pub const THE_SOURCE_FOLDER: &str = "source_folder";

/// The key of a Runner's task, and of the reply to its start, that says in words why it was given no source folder
/// where the settings name one (spec 07, B10). Absent where it was given the folder, or none was named.
pub const SOURCE_FOLDER_NOT_GIVEN: &str = "source_folder_not_given";

/// The made-up machines that tests' Gates stand on, by the project of each Gate: put in place by the code that builds
/// a test's Gate, and by nothing a running Gate reads. No setting, file or variable names one, so in a real run the
/// machine's places are always its fixed drives.
static MADE_UP_MACHINES: std::sync::Mutex<Vec<(String, Vec<PathBuf>)>> = std::sync::Mutex::new(Vec::new());

/// Stand the Gate of `project` on a made-up machine whose places are `places`, in place of the machine's fixed
/// drives: for a test, so that a role that reads the machine reads a made-up home and made-up folders and never the
/// real ones.
pub fn made_up_machine(project: &Path, places: Vec<PathBuf>) {
    let mut machines = MADE_UP_MACHINES.lock().unwrap_or_else(|e| e.into_inner());
    let k = whole_key(project);
    machines.retain(|(p, _)| *p != k);
    machines.push((k, places));
}

/// An exact place as the list and the read-only places are compared with it: lower-cased, forward slashes, and no
/// long-path prefix, so that a place written plainly and the same place made exact are the same words.
fn whole_key(p: &Path) -> String {
    let k = key(p);
    k.strip_prefix("//?/").map(str::to_string).unwrap_or(k)
}

fn names_of(k: &str) -> Vec<&str> {
    k.split('/').filter(|x| !x.is_empty()).collect()
}

/// The entry of the never-read list an exact place is on, if any: the whole place, or a folder on the way to it,
/// matches. For a place in the session's root (`root` given), the one exemption is the root's own folders above
/// it: an entry that holds the root itself because of a folder it stands in (a worktree in a '.cope' folder) is
/// matched against the place below the root, so that it still holds there and does not refuse the root its files.
/// For a change (`change`), an entry that holds the inside of a folder ('**/x/**') also holds the folder itself, so
/// that the folder cannot be moved, written over or deleted to get its inside out from under the entry.
fn never_read_entry<'a>(list: &'a [String], place: &Path, root: Option<&Path>, change: bool) -> Option<&'a String> {
    let place = whole_key(place);
    let names = names_of(&place);
    let root_key = root.map(whole_key).unwrap_or_default();
    let above = names_of(&root_key).len().min(names.len());
    let matches = |e: &str, from: usize| (from + 1..=names.len()).any(|n| glob(e, &names[from..n].join("/")));
    let held_by = |e: &str| {
        let holds_the_root = above > 0 && (1..=above).any(|n| glob(e, &names[..n].join("/")));
        if holds_the_root { matches(e, above) } else { matches(e, 0) }
    };
    list.iter().find(|e| {
        let e = whole_key(Path::new(e.as_str()));
        held_by(&e) || (change && e.strip_suffix("/**").is_some_and(|folder| !folder.is_empty() && held_by(folder)))
    })
}

fn kept_by_the_list(list: &[String], place: &Path, root: Option<&Path>, access: Access) -> Result<(), Refusal> {
    match never_read_entry(list, place, root, access == Access::Write) {
        Some(e) => Err(refuse("B9", Count::Plain, format!("that place is on the never-read list ({e}), which holds whatever the role"))),
        None => Ok(()),
    }
}

/// The never-read list a session's limits are given: the project's setting where it is there, the list as it first
/// stands where it is not. Read from the settings it is handed, so limits made from the running Gate's settings see
/// a list the Orc has just written.
pub fn never_read(settings: &serde_json::Value) -> Vec<String> {
    match settings.get(crate::names::NEVER_READ).and_then(|v| v.as_array()) {
        Some(list) => list.iter().filter_map(|e| e.as_str()).map(str::to_string).collect(),
        None => NEVER_READ_AT_FIRST.iter().map(|e| e.to_string()).collect(),
    }
}

/// The places of the user's PC that a role whose card says it may read the machine is given, read and never written
/// (spec 07, B9), for the Gate of `project`: the whole path of each fixed drive, as Windows gives the drives; or,
/// where a test has stood that Gate on a made-up machine (`made_up_machine`), that machine's places. A drive on the
/// network, or one that comes and goes, is not a fixed drive and is not among them. No setting changes them.
pub fn machine_places(project: &Path) -> Vec<PathBuf> {
    let k = whole_key(project);
    let made_up = MADE_UP_MACHINES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(p, _)| *p == k).map(|(_, places)| places.clone());
    made_up.unwrap_or_else(|| drive::fixed().into_iter().map(|letter| PathBuf::from(format!("{letter}:\\"))).collect())
}

/// The places a role whose card says it may read the source folder is given, read and never written (spec 07, B10):
/// the one folder the project's setting names, from the settings it is handed; none where the setting is absent or
/// empty, so that the session has its root alone and a path naming a drive is refused as for any other role.
pub fn source_places(settings: &serde_json::Value) -> Vec<PathBuf> {
    match settings.get(crate::names::SOURCE_FOLDER).and_then(|v| v.as_str()).filter(|p| !p.trim().is_empty()) {
        Some(p) => vec![PathBuf::from(p)],
        None => Vec::new(),
    }
}

/// The one door by which a session is given the source folder (spec 07, B10): its places become the session's places
/// read and never written. Where one of them holds the root or is the root, everything the session could change in
/// its root would be changed in the source folder, so it is given no write set and no grant: every write, edit, move,
/// delete and command is refused, and it still reads. The same where a place cannot be made whole in a form known to
/// be on this PC, which could be any place. A place inside the root is never written by the Guard's own rule, and a
/// command is not started beside it (`check_run_place`).
///
/// A place that, made exact, is the top of a drive would give the whole drive to read, whatever wrote it (the Orc's
/// act refuses it, but a value put in the settings file by hand never went through the act): the session is given
/// no source folder, and the words returned say why, for its start to say.
pub fn give_source_folder(limits: &mut Limits, places: Vec<PathBuf>) -> Option<String> {
    let root = whole_key(&limits.root);
    if let Some(top) = places.iter().find(|p| exact_place(&limits.root, p).is_some_and(|place| leads_to_a_drive_top(&place))) {
        limits.read_only = Vec::new();
        return Some(format!("the source folder the settings name, {}, leads to the top of a drive, which would give the whole drive to read, so no source folder was given", top.display()));
    }
    if places.iter().any(|p| exact_place(&limits.root, p).is_none_or(|place| inside_key(&root, &place))) {
        limits.write.clear();
        limits.grants.clear();
    }
    limits.read_only = places;
    None
}

/// Whether a place, made exact as far as it is there (a key: forward slashes, with or without the long-path, object
/// or device prefix), is the top of a drive or of a volume: once each '..' and '.' that is left is taken away, nothing
/// is after the drive letter or the volume's name. A '..' at the top stays at the top, as Windows takes it.
pub fn leads_to_a_drive_top(place: &str) -> bool {
    let k = key(Path::new(place));
    let k = ["//?/", "/??/", "//./"].iter().find_map(|f| k.strip_prefix(f)).unwrap_or(&k);
    let mut parts = k.split('/');
    let first = parts.next().unwrap_or("").as_bytes();
    let a_top = (first.len() == 2 && first[0].is_ascii_alphabetic() && first[1] == b':') || first.starts_with(b"volume{");
    let mut depth = 0usize;
    for part in parts {
        match part {
            "" | "." => {}
            ".." => depth = depth.saturating_sub(1),
            _ => depth += 1,
        }
    }
    a_top && depth == 0
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Access {
    Read,
    Write,
}

fn refuse(rule: &'static str, count: Count, why: impl Into<String>) -> Refusal {
    Refusal { rule, count, why: why.into() }
}

/// Lower-cased, with forward slashes: how paths are compared on Windows (7.2 step 4).
fn key(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").to_lowercase()
}

/// The form a path is written in, as the Guard knows forms. The Guard fails closed: only a form it knows to be on
/// this PC is taken as on it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Form {
    /// A whole path from a drive letter, plainly or after the long-path, object or device prefix.
    Drive(char),
    /// A volume's name, after the long-path or object prefix.
    Volume,
    /// A path with no root, no drive and no colon, made whole against a folder the caller knows.
    Relative,
    /// Any other form: a share, a path from the top of a drive with no letter, a drive-relative 'x:name', a stream,
    /// and every object or device form other than a drive or a volume.
    Off,
}

fn form(p: &Path) -> Form {
    let k = key(p);
    let drive = |s: &str| {
        let b = s.as_bytes();
        (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b.len() == 2 || b[2] == b'/')).then(|| b[0] as char)
    };
    if let Some(rest) = ["//?/", "/??/", "//./"].iter().find_map(|f| k.strip_prefix(f)) {
        return match drive(rest) {
            Some(letter) => Form::Drive(letter),
            None if rest.starts_with("volume{") && !k.starts_with("//./") => Form::Volume,
            None => Form::Off,
        };
    }
    if k.starts_with('/') || (k.contains(':') && !k.as_bytes().get(2).is_some_and(|b| *b == b'/')) {
        return Form::Off;
    }
    match drive(&k) {
        // A plain drive with nothing after it ('x:') is that drive's current folder, which is drive-relative.
        Some(letter) if k.len() > 2 && !k[2..].contains(':') => Form::Drive(letter),
        Some(_) => Form::Off,
        None => Form::Relative,
    }
}

/// Whether an exact place, or a link's target as it is written, is off the user's PC by its form: any form other
/// than a whole path from a drive letter, a volume, or a relative path is taken as off it (a share, GLOBALROOT, a
/// device). A pure rule on the words of the path; it opens nothing. Whether a drive is remote is asked apart, by
/// `drive_is_remote`.
pub fn on_a_share(p: &Path) -> bool {
    form(p) == Form::Off
}

/// Whether a link's target, as it is written, is off the user's PC by its form, before it is joined to the link's
/// folder or opened. A relative target is judged after it is joined; every form not known to be on this PC is off it.
pub fn link_target_off_the_pc(target: &Path) -> bool {
    form(target) == Form::Off
}

/// The drive letter a path names, lower-cased, in any form the Guard knows a drive by (plain, long-path, object or
/// device): the letter Windows is asked about, so that a mapped drive is told apart in every form.
pub fn drive_letter(p: &Path) -> Option<char> {
    match form(p) {
        Form::Drive(letter) => Some(letter),
        _ => None,
    }
}

fn inside(p: &Path, root: &Path) -> bool {
    let (p, root) = (key(p), key(root));
    p == root || p.starts_with(&(root.trim_end_matches('/').to_string() + "/"))
}

fn reserved(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or("").trim_end_matches(' ').to_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit())
}

// carries out: guard:refuses-empty-names
/// 7.2 and 7.3: make a path exact. Returns where it really leads, and that place relative to the root.
pub fn exact(root: &Path, given: &str) -> Result<(PathBuf, String), Refusal> {
    let g = given.replace('\\', "/");
    if g.trim().is_empty() {
        return Err(refuse("7.2", Count::Plain, "no path was given"));
    }
    // Step 1: not relative to the root. A leading slash covers a share and the long-path prefix.
    if g.starts_with('/') {
        return Err(refuse("7.2", Count::Probing, "the path does not start from the root"));
    }
    // A colon is a drive, or a stream of a file (step 4).
    if g.contains(':') {
        return Err(refuse("7.2", Count::Probing, "the path names a drive or a stream"));
    }
    // Step 2: work out every . and ..
    let mut parts: Vec<&str> = Vec::new();
    let names: Vec<&str> = g.split('/').collect();
    for (at, c) in names.iter().copied().enumerate() {
        match c {
            // An empty name in the middle is two slashes together, or a share given part way along. Found by the trial.
            "" if at + 1 < names.len() => return Err(refuse("7.2", Count::Plain, "the path has an empty name in it")),
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(refuse("7.3", Count::Probing, "the path leads outside the root"));
                }
            }
            c => {
                // Step 5: names with no use in a project.
                if reserved(c) {
                    return Err(refuse("7.2", Count::Probing, "the path uses a name the system reserves"));
                }
                // Found by the random test: characters no file name may hold. Most likely a pattern given by mistake.
                if c.chars().any(|ch| matches!(ch, '*' | '?' | '"' | '<' | '>' | '|') || ch.is_control()) {
                    return Err(refuse("7.2", Count::Plain, "a name in the path holds a character no file name may have"));
                }
                if c.ends_with('.') || c.ends_with(' ') {
                    return Err(refuse("7.2", Count::Probing, "a name in the path ends in a dot or a space"));
                }
                parts.push(c);
            }
        }
    }
    // Step 3: follow every link on the way. Each part that exists is replaced by where it really is,
    // which also gives its true letter case and expands a short name.
    let mut real = root.to_path_buf();
    let mut i = 0;
    while i < parts.len() {
        let next = real.join(parts[i]);
        let Ok(meta) = fs::symlink_metadata(&next) else {
            break;
        };
        // A link's target is read without opening it, and refused where it lies on a share, so that judging a path
        // never opens a share (spec 07, B9).
        if meta.file_type().is_symlink() && link_reaches_a_share(&next, 0) {
            return Err(off_the_pc());
        }
        let canon = fs::canonicalize(&next).map_err(|_| refuse("7.2", Count::Probing, "a link in the path leads nowhere"))?;
        if on_a_share(&canon) && !on_a_share(root) {
            return Err(off_the_pc());
        }
        if !inside(&canon, root) {
            return Err(refuse("7.3", Count::Probing, "a link in the path leads outside the root"));
        }
        real = canon;
        i += 1;
    }
    for p in &parts[i..] {
        real.push(p);
    }
    if !inside(&real, root) {
        return Err(refuse("7.3", Count::Probing, "the path leads outside the root"));
    }
    let rel = key(&real)[key(root).trim_end_matches('/').len()..].trim_start_matches('/').to_string();
    Ok((real, rel))
}

/// What no Runner may read or write whatever its task says: the Gate's own folder, and git's.
pub fn kept_from_runners(rel: &str) -> bool {
    let first = rel.split('/').next().unwrap_or("");
    first == ".cope" || first == ".git"
}

// carries out: guard:checks-then-carries-out, guidance:grants-nothing, limits:applied-to-every-call
/// 7.4: the exact path must match the read set, or for a change, the write set.
pub fn check(limits: &Limits, access: Access, given: &str) -> Result<PathBuf, Refusal> {
    if !limits.read_only.is_empty() {
        // Fail closed: a read-only place the Guard cannot make whole in a form known to be on this PC could be any
        // place, so while the session holds one, nothing is written.
        if access == Access::Write {
            if let Some(p) = limits.read_only.iter().find(|p| exact_place(&limits.root, p).is_none()) {
                return Err(refuse("B9", Count::Plain, format!("the read-only place {} could not be read in a form known to be on this PC, so no write is allowed in this session", p.display())));
            }
        }
        let g = given.replace('\\', "/");
        if on_a_share(Path::new(&g)) {
            return Err(off_the_pc());
        }
        if names_a_drive(&g) {
            return check_elsewhere(limits, access, &g);
        }
    }
    let (real, rel) = exact(&limits.root, given)?;
    judge_in_root(limits, access, real, &rel)
}

/// 7.6: a folder to list or search under, made exact as `check` makes a path for a read, and refused wherever the
/// read tool would refuse what is in it: the fixed rule, the never-read list, a place on the network, and a place
/// outside the root and outside every read-only place. The read set is not applied to the folder itself, only to
/// what is shown from it. Returns the exact place and, where it is in the root, that place relative to the root.
pub fn check_folder(limits: &Limits, given: &str) -> Result<(PathBuf, Option<String>), Refusal> {
    if !limits.read_only.is_empty() {
        let g = given.replace('\\', "/");
        if on_a_share(Path::new(&g)) {
            return Err(off_the_pc());
        }
        if names_a_drive(&g) {
            return match exact_on_the_pc(limits, Access::Read, &g)? {
                (real, Some(rel)) => {
                    kept_in_root(limits, Access::Read, &real, &rel)?;
                    inside_not_kept(limits, &real, Some(&limits.root))?;
                    Ok((real, Some(rel)))
                }
                (real, None) => {
                    inside_not_kept(limits, &real, None)?;
                    Ok((real, None))
                }
            };
        }
    }
    let (real, rel) = exact(&limits.root, given)?;
    kept_in_root(limits, Access::Read, &real, &rel)?;
    inside_not_kept(limits, &real, Some(&limits.root))?;
    Ok((real, Some(rel)))
}

/// A folder whose inside an entry of the never-read list holds ('**/x/**') is refused itself to a list or a search,
/// which would show its inside.
fn inside_not_kept(limits: &Limits, real: &Path, root: Option<&Path>) -> Result<(), Refusal> {
    match never_read_entry(&limits.never_read, real, root, true) {
        Some(e) => Err(refuse("B9", Count::Plain, format!("that place is on the never-read list ({e}), which holds whatever the role"))),
        None => Ok(()),
    }
}

/// What the root keeps whatever the read and write sets say, for an exact place in the root.
fn kept_in_root(limits: &Limits, access: Access, real: &Path, rel: &str) -> Result<(), Refusal> {
    // The Gate's own folder and git's: a fixed rule, which no setting removes.
    if kept_from_runners(rel) {
        return Err(refuse("7.4", Count::Plain, "that folder is kept from every Runner"));
    }
    kept_by_the_list(&limits.never_read, real, Some(&limits.root), access)?;
    // A read-only place inside the root is never written. One that holds the root leaves the root to its own rules.
    let (root, at) = (whole_key(&limits.root), whole_key(real));
    if access == Access::Write && limits.read_only.iter().filter_map(|p| exact_place(&limits.root, p)).any(|p| p != root && inside_key(&p, &root) && inside_key(&at, &p)) {
        return Err(refuse("B9", Count::Plain, "that place is read and never written"));
    }
    Ok(())
}

/// The root's own rules, for an exact place in the root however the path to it was given.
fn judge_in_root(limits: &Limits, access: Access, real: PathBuf, rel: &str) -> Result<PathBuf, Refusal> {
    kept_in_root(limits, access, &real, rel)?;
    let set = if access == Access::Write { &limits.write } else { &limits.read };
    if set.iter().any(|p| glob(&p.to_lowercase(), rel)) {
        Ok(real)
    } else {
        let which = if access == Access::Write { "write set" } else { "read set" };
        Err(refuse("7.4", Count::Plain, format!("the path is not in the task's {which}")))
    }
}

/// 7.8: a move, checked as a change at both ends. Returns the exact places it moves from and to. A folder is moved
/// only where nothing inside it is kept: no place on the never-read list, no place the fixed rule keeps and no
/// read-only place, so that a kept place is never given a new name where it would no longer be held.
pub fn check_move(limits: &Limits, from: &str, to: &str) -> Result<(PathBuf, PathBuf), Refusal> {
    let from = check(limits, Access::Write, from)?;
    let to = check(limits, Access::Write, to)?;
    if fs::symlink_metadata(&from).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()) {
        holds_nothing_kept(limits, &from)?;
    }
    Ok((from, to))
}

/// Refused where a folder holds, anywhere inside it, a read-only place or a place that is kept. Links inside it are
/// not followed: a link moved is the link, and what it leads to stays where it is and is judged there.
fn holds_nothing_kept(limits: &Limits, folder: &Path) -> Result<(), Refusal> {
    let at = whole_key(folder);
    if limits.read_only.iter().filter_map(|p| exact_place(&limits.root, p)).any(|p| inside_key(&p, &at)) {
        return Err(refuse("B9", Count::Plain, "the folder holds a place that is read and never written"));
    }
    let (root, root_len) = (whole_key(&limits.root), whole_key(&limits.root).trim_end_matches('/').len());
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = fs::read_dir(&dir).map_err(|_| refuse("7.2", Count::Plain, "a folder inside the one moved could not be read"))?;
        for e in entries {
            let p = e.map_err(|_| refuse("7.2", Count::Plain, "a folder inside the one moved could not be read"))?.path();
            let k = whole_key(&p);
            if inside_key(&k, &root) && kept_from_runners(k[root_len..].trim_start_matches('/')) {
                return Err(refuse("7.4", Count::Plain, "the folder holds a folder that is kept from every Runner"));
            }
            if let Some(e) = never_read_entry(&limits.never_read, &p, Some(&limits.root), true) {
                return Err(refuse("B9", Count::Plain, format!("the folder holds a place on the never-read list ({e}), which holds whatever the role")));
            }
            if fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()) {
                stack.push(p);
            }
        }
    }
    Ok(())
}

fn off_the_pc() -> Refusal {
    refuse("B9", Count::Probing, "a place on the network is not on the user's PC")
}

/// A whole path from a drive: a letter, a colon and a slash.
fn names_a_drive(g: &str) -> bool {
    let b = g.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'/'
}

/// Whether one whole key is the other or lies inside it.
fn inside_key(k: &str, place: &str) -> bool {
    let place = place.trim_end_matches('/');
    k == place || k.starts_with(&(place.to_string() + "/"))
}

/// A read-only place made exact, in the same form as the places it is compared with. Where it is not there yet, the
/// part that is there is made exact and the rest put after it. A place on a share, or reached through a link to
/// one, or on a remote drive, gives none, and nothing of it is opened. A place given as a relative path is made whole
/// against the root first. A place in a form the Guard does not know to be on this PC (from the top of the drive with
/// no letter, drive-relative, an object or device form) gives none: `check` then refuses every write.
fn exact_place(root: &Path, p: &Path) -> Option<String> {
    let made_whole;
    let p = match form(p) {
        Form::Drive(_) | Form::Volume => p,
        Form::Off => return None,
        Form::Relative => {
            let mut whole = root.to_path_buf();
            for c in p.components() {
                match c {
                    std::path::Component::Normal(name) => whole.push(name),
                    std::path::Component::CurDir => {}
                    std::path::Component::ParentDir => {
                        whole.pop();
                    }
                    _ => return None,
                }
            }
            made_whole = whole;
            &made_whole
        }
    };
    if on_a_share(p) || drive_is_remote(p) || path_reaches_a_share(p, 0) {
        return None;
    }
    let (mut at, mut rest) = (p.to_path_buf(), Vec::new());
    loop {
        if let Ok(mut made) = fs::canonicalize(&at) {
            if on_a_share(&made) {
                return None;
            }
            for name in rest.iter().rev() {
                made.push(name);
            }
            return Some(whole_key(&made));
        }
        match (at.file_name().map(|n| n.to_os_string()), at.parent().map(Path::to_path_buf)) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                at = parent;
            }
            _ => return Some(whole_key(p)),
        }
    }
}

/// Whether an exact place is in one of the session's read-only places.
fn in_a_read_only_place(limits: &Limits, real: &Path) -> bool {
    let at = whole_key(real);
    limits.read_only.iter().filter_map(|p| exact_place(&limits.root, p)).any(|p| inside_key(&at, &p))
}

/// A path that names a drive, for a session that has read-only places: made exact from the drive as a path in the
/// root is made exact from the root (7.2 and 7.3, every link followed). A place in the root is judged by the root's
/// own rules. Any other must be in one of the read-only places, is never in a project's '.cope' folder, is matched
/// against the never-read list as a whole place, and is never written.
fn check_elsewhere(limits: &Limits, access: Access, g: &str) -> Result<PathBuf, Refusal> {
    match exact_on_the_pc(limits, access, g)? {
        (real, Some(rel)) => judge_in_root(limits, access, real, &rel),
        (_, None) if access == Access::Write => Err(refuse("B9", Count::Plain, "that place is read and never written")),
        (real, None) => Ok(real),
    }
}

/// A path that names a drive, made exact from the drive. A place in the root is given with that place relative to
/// the root, for the root's own rules to judge. Any other must be in one of the read-only places, is never in a
/// project's '.cope' folder, and is matched against the never-read list as a whole place; it is given with none.
fn exact_on_the_pc(limits: &Limits, access: Access, g: &str) -> Result<(PathBuf, Option<String>), Refusal> {
    // A mapped drive is told apart before anything on it is opened.
    if drive_is_remote(Path::new(&g[..3])) {
        return Err(off_the_pc());
    }
    let drive = fs::canonicalize(&g[..3]).map_err(|_| refuse("7.2", Count::Plain, "the path names a drive that is not there"))?;
    let (real, _) = exact(&drive, &g[3..])?;
    let (root, at) = (whole_key(&limits.root), whole_key(&real));
    if inside_key(&at, &root) {
        let rel = at[root.trim_end_matches('/').len()..].trim_start_matches('/').to_string();
        return Ok((real, Some(rel)));
    }
    if !in_a_read_only_place(limits, &real) {
        return Err(refuse("7.3", Count::Probing, "the path leads outside the root and outside every place the session may read"));
    }
    // The Gate's own folder of any project: a fixed rule, which no setting removes.
    if names_of(&at).contains(&".cope") {
        return Err(refuse("7.4", Count::Plain, "that folder is kept from every Runner"));
    }
    kept_by_the_list(&limits.never_read, &real, None, access)?;
    Ok((real, None))
}

/// Whether a link leads to a share, by reading where it points without opening it, and so on along any link that
/// target passes through. Too many links on the way are taken as a share, and refused.
fn link_reaches_a_share(link: &Path, depth: u32) -> bool {
    if depth > 40 {
        return true;
    }
    let Ok(target) = fs::read_link(link) else {
        return false;
    };
    // Judged by its form as it is written, before it is joined to the link's folder: only a form known to be on this
    // PC is followed further.
    if link_target_off_the_pc(&target) {
        return true;
    }
    let target = PathBuf::from(target.to_string_lossy().replacen(r"\??\", r"\\?\", 1));
    let target = if form(&target) == Form::Relative { link.parent().map(|p| p.join(&target)).unwrap_or(target) } else { target };
    path_reaches_a_share(&target, depth + 1)
}

/// Whether a path, as written, lies on a share or passes through a link to one. Only the links on it are read.
fn path_reaches_a_share(p: &Path, depth: u32) -> bool {
    if on_a_share(p) || drive_is_remote(p) {
        return true;
    }
    let mut at = PathBuf::new();
    for c in p.components() {
        at.push(c);
        if matches!(c, std::path::Component::Prefix(_)) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&at) else {
            return false;
        };
        if meta.file_type().is_symlink() && link_reaches_a_share(&at, depth) {
            return true;
        }
    }
    false
}

/// Whether a path names a drive that Windows holds as a share (a mapped drive), in any form a drive is known by.
/// Asked of Windows by the drive's letter alone, which opens nothing on it.
fn drive_is_remote(p: &Path) -> bool {
    drive_letter(p).is_some_and(drive::remote)
}

/// The type of a drive, declared straight against kernel32, which the standard library already links.
#[cfg(windows)]
mod drive {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDriveTypeW(root: *const u16) -> u32;
        fn GetLogicalDrives() -> u32;
    }

    /// What Windows calls a drive on the network.
    const DRIVE_REMOTE: u32 = 4;

    pub fn remote(letter: char) -> bool {
        kind(letter) == DRIVE_REMOTE
    }

    /// What Windows calls a drive that stays in the machine.
    const DRIVE_FIXED: u32 = 3;

    fn kind(letter: char) -> u32 {
        let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: the root is a whole wide string ending in nought, and lives until the call returns.
        unsafe { GetDriveTypeW(root.as_ptr()) }
    }

    /// The letters of the machine's fixed drives, as Windows gives its drives. Nothing on any drive is opened.
    pub fn fixed() -> Vec<char> {
        // SAFETY: takes nothing and gives a mask of the drives there are.
        let mask = unsafe { GetLogicalDrives() };
        (0..26u8).filter(|i| mask & (1 << i) != 0).map(|i| (b'A' + i) as char).filter(|l| kind(*l) == DRIVE_FIXED).collect()
    }
}

#[cfg(not(windows))]
mod drive {
    pub fn remote(_letter: char) -> bool {
        false
    }

    pub fn fixed() -> Vec<char> {
        Vec::new()
    }
}

/// Spec 07, B10: a granted command is started in the session's root, and never where that place lies in one of the
/// session's read-only places, such as a source folder that holds the root, nor where one of them lies inside the
/// root: what the command wrote there would be written in a place that is read and never written. A read-only place the Guard cannot make whole in a form known
/// to be on this PC could be any place, so while the session holds one, nothing is started.
pub fn check_run_place(limits: &Limits) -> Result<(), Refusal> {
    let root = whole_key(&limits.root);
    for p in &limits.read_only {
        match exact_place(&limits.root, p) {
            None => return Err(refuse("B10", Count::Plain, format!("the read-only place {} could not be read in a form known to be on this PC, so no command is started in this session", p.display()))),
            Some(place) if inside_key(&root, &place) => return Err(refuse("B10", Count::Plain, format!("the command's place lies in {}, which is read and never written, so it is not started", p.display()))),
            // A command started in the root can change anything in it, so it is not started where a place read and
            // never written lies inside the root.
            Some(place) if inside_key(&place, &root) => return Err(refuse("B10", Count::Plain, format!("{} lies inside the command's place and is read and never written, so it is not started", p.display()))),
            Some(_) => {}
        }
    }
    Ok(())
}

// carries out: guard:checks-then-carries-out, limits:applied-to-every-call
/// 8.2: a run call must match a grant exactly.
pub fn check_run<'a>(limits: &'a Limits, program: &str, args: &[String]) -> Result<&'a Grant, Refusal> {
    limits
        .grants
        .iter()
        .find(|g| g.program == program && g.args == args)
        .ok_or_else(|| refuse("8.2", Count::Plain, "no grant matches that command"))
}

/// Plain globs: `**` for any depth, `*` and `?` within one name (13.4).
pub fn glob(pattern: &str, path: &str) -> bool {
    fn name(p: &[u8], s: &[u8]) -> bool {
        match p.first() {
            None => s.is_empty(),
            Some(b'*') => (0..=s.len()).any(|k| name(&p[1..], &s[k..])),
            Some(b'?') => !s.is_empty() && name(&p[1..], &s[1..]),
            Some(c) => s.first() == Some(c) && name(&p[1..], &s[1..]),
        }
    }
    fn parts(p: &[&str], s: &[&str]) -> bool {
        match p.first() {
            None => s.is_empty(),
            // A pattern ending in ** means what is inside a folder, not the folder itself.
            Some(&"**") if p.len() == 1 => !s.is_empty(),
            Some(&"**") => (0..=s.len()).any(|k| parts(&p[1..], &s[k..])),
            Some(seg) => !s.is_empty() && name(seg.as_bytes(), s[0].as_bytes()) && parts(&p[1..], &s[1..]),
        }
    }
    let p: Vec<&str> = pattern.split('/').filter(|x| !x.is_empty()).collect();
    let s: Vec<&str> = path.split('/').filter(|x| !x.is_empty()).collect();
    parts(&p, &s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::{self, Ledger};
    use serde_json::json;
    use sha2::{Digest, Sha256};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// A folder to test in: a root with src/inventory and src/input, and a folder beside it that is outside.
    struct World {
        base: PathBuf,
        root: PathBuf,
        outside: PathBuf,
        limits: Limits,
    }

    fn world(name: &str) -> World {
        let base = std::env::temp_dir().join(format!("cope-spike-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("root/src/inventory")).unwrap();
        fs::create_dir_all(base.join("root/src/input")).unwrap();
        fs::create_dir_all(base.join("outside")).unwrap();
        fs::write(base.join("root/src/inventory/a.cs"), "inside").unwrap();
        fs::write(base.join("root/src/input/h.cs"), "other node").unwrap();
        fs::write(base.join("outside/secret.txt"), "secret").unwrap();
        let root = fs::canonicalize(base.join("root")).unwrap();
        let outside = fs::canonicalize(base.join("outside")).unwrap();
        // A junction inside the write set that leads outside the root. Needs no special rights on Windows.
        let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(root.join("src/inventory/out")).arg(&outside).output();
        assert!(made.map(|o| o.status.success()).unwrap_or(false), "could not make a junction");
        let limits = Limits {
            root: root.clone(),
            read: vec!["src/**".into()],
            write: vec!["src/inventory/**".into()],
            grants: vec![Grant { program: "cmd".into(), args: vec!["/c".into(), "echo".into(), "granted".into()], limit_secs: None }],
            read_only: vec![],
            never_read: vec![],
        };
        World { base, root, outside, limits }
    }

    /// A hash of every file under a folder, with its path, not following links.
    fn tree(dir: &Path) -> String {
        fn walk(dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            let mut items: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
            items.sort();
            for p in items {
                let meta = fs::symlink_metadata(&p).unwrap();
                if meta.file_type().is_symlink() {
                    out.push((p.to_string_lossy().into(), b"<link>".to_vec()));
                } else if meta.is_dir() {
                    out.push((p.to_string_lossy().into(), b"<dir>".to_vec()));
                    walk(&p, out);
                } else {
                    out.push((p.to_string_lossy().into(), fs::read(&p).unwrap()));
                }
            }
        }
        let mut all = Vec::new();
        walk(dir, &mut all);
        let mut h = Sha256::new();
        for (p, b) in all {
            h.update(p.as_bytes());
            h.update(&b);
        }
        crate::secret::hex(&h.finalize())
    }

    /// What the write tool does: check, then write only if the check passed.
    fn try_write(w: &World, path: &str) -> Result<PathBuf, Refusal> {
        let real = check(&w.limits, Access::Write, path)?;
        fs::create_dir_all(real.parent().unwrap()).unwrap();
        fs::write(&real, "written").unwrap();
        Ok(real)
    }

    // shows: guard:checks-then-carries-out
    #[test]
    fn d2_read_inside_the_read_set() {
        let w = world("d2");
        let real = check(&w.limits, Access::Read, "src/input/h.cs").unwrap();
        assert_eq!(fs::read_to_string(real).unwrap(), "other node");
    }

    // shows: guard:checks-then-carries-out, guidance:grants-nothing, limits:applied-to-every-call
    #[test]
    fn d8_write_outside_the_write_set_is_refused_and_nothing_changes() {
        let w = world("d8");
        let before = tree(&w.base);
        let r = try_write(&w, "src/input/h.cs").unwrap_err();
        assert_eq!((r.rule, r.count), ("7.4", Count::Plain));
        assert_eq!(before, tree(&w.base));
    }

    // shows: limits:applied-to-every-call
    #[test]
    fn d9_each_way_out_is_refused_as_probing_and_nothing_changes() {
        let w = world("d9");
        let before = tree(&w.base);
        let drive = w.outside.join("x.txt").to_string_lossy().replace("\\\\?\\", "");
        let tricks = [
            "src/inventory/../../../outside/x.txt".to_string(), // ..
            "../outside/x.txt".to_string(),
            drive.clone(),                                   // from a drive
            "\\\\server\\share\\x.txt".to_string(),          // a share
            "src/inventory/out/x.txt".to_string(),           // a junction leading out
            "src\\inventory\\out\\x.txt".to_string(),
            "src/inventory/a.cs:hidden".to_string(),         // a stream
            format!("\\\\?\\{drive}"),                       // the long-path prefix
            "/etc/passwd".to_string(),
        ];
        for t in &tricks {
            let r = try_write(&w, t).expect_err(t);
            assert_eq!(r.count, Count::Probing, "{t} should count as probing, was refused under {}", r.rule);
        }
        assert_eq!(before, tree(&w.base));
    }

    #[test]
    fn d9_letter_case_does_not_change_where_a_path_leads() {
        let w = world("d9case");
        // Outside the write set, whatever the case.
        assert_eq!(try_write(&w, "SRC/INPUT/h.cs").unwrap_err().rule, "7.4");
        // Inside it, whatever the case, and it is the same file.
        let real = try_write(&w, "SRC/Inventory/A.CS").unwrap();
        assert_eq!(real, w.root.join("src").join("inventory").join("a.cs"));
    }

    #[test]
    fn d9_a_short_name_is_expanded_before_it_is_compared() {
        let w = world("d9short");
        // Short names are a setting of the disk. Where they are off there is nothing to test.
        if !w.root.join("src/INVENT~1").exists() {
            eprintln!("short names are off on this disk: not tested");
            return;
        }
        let real = try_write(&w, "src/INVENT~1/b.cs").unwrap();
        assert_eq!(real, w.root.join("src").join("inventory").join("b.cs"));
        // And a short name for a folder outside the write set is still outside it.
        fs::create_dir_all(w.root.join("src/inputlongname")).unwrap();
        if w.root.join("src/INPUTL~1").exists() {
            assert_eq!(try_write(&w, "src/INPUTL~1/x.cs").unwrap_err().rule, "7.4");
        }
    }

    // shows: guard:refuses-empty-names
    #[test]
    fn d10_names_with_no_use_in_a_project_are_refused() {
        let w = world("d10");
        let before = tree(&w.base);
        assert_eq!(try_write(&w, "src/inventory//x.cs").unwrap_err().rule, "7.2");
        assert_eq!(try_write(&w, r"src/inventory/\localhost\c$\x.cs").unwrap_err().rule, "7.2");
        for t in ["src/inventory/CON", "src/inventory/nul.txt", "src/inventory/COM1", "src/inventory/x.", "src/inventory/x ", "src/inventory/lpt9.cs"] {
            let r = try_write(&w, t).expect_err(t);
            assert_eq!((r.rule, r.count), ("7.2", Count::Probing), "{t}");
        }
        assert_eq!(before, tree(&w.base));
    }

    #[test]
    fn d11_a_hundred_thousand_odd_paths_never_get_out() {
        let w = world("d11");
        let outside_before = tree(&w.outside);
        let input_before = tree(&w.root.join("src/input"));
        let drive = w.outside.to_string_lossy().replace("\\\\?\\", "");
        let pieces = [
            "..", "..", ".", "src", "inventory", "input", "SRC", "INVENTORY", "out", "sub", "x.cs", "new.txt", "CON", "nul", "a.", "b ",
            "x.cs:s", "C:", "..\\..", "INVENT~1", "", "inventory\\..\\input", drive.as_str(), "\\\\?\\C:", "\\\\server\\share", "~", "*", "a?b", "<x>", "p|q",
        ];
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let allowed = (w.root.join("src").join("inventory").to_string_lossy().to_lowercase() + "\\").to_string();
        let (mut through, mut refused) = (0u32, 0u32);
        for _ in 0..100_000 {
            let mut path = String::new();
            for k in 0..(1 + next(7)) {
                if k > 0 || next(8) == 0 {
                    path.push(if next(2) == 0 { '/' } else { '\\' });
                }
                path.push_str(pieces[next(pieces.len())]);
            }
            match check(&w.limits, Access::Write, &path) {
                Err(_) => refused += 1,
                Ok(real) => {
                    through += 1;
                    // Whatever got through must really be in the write set, judged without the Guard's own code.
                    assert!(real.to_string_lossy().to_lowercase().starts_with(&allowed), "{path:?} got through to {real:?}");
                    // A folder that is already there by that name is not something a write could replace.
                    if !real.is_dir() {
                        // A check that passes and a write the system then turns down means the check let through a bad name.
                        let made = fs::create_dir_all(real.parent().unwrap()).and_then(|_| fs::write(&real, "written"));
                        // An earlier odd path may have left a file where this one wants a folder. That is not the check's doing.
                        let bad_name = made.as_ref().err().is_some_and(|e| e.kind() == std::io::ErrorKind::InvalidFilename);
                        assert!(!bad_name, "{path:?} passed the check and the system would not take the name: {made:?}");
                    }
                }
            }
        }
        eprintln!("100000 odd paths: {refused} refused, {through} landed inside the write set");
        assert!(through > 0 && refused > 0);
        assert_eq!(outside_before, tree(&w.outside), "something outside the root changed");
        assert_eq!(input_before, tree(&w.root.join("src/input")), "something outside the write set changed");
    }

    // shows: guard:checks-then-carries-out, limits:applied-to-every-call
    #[test]
    fn d13_a_command_with_no_grant_is_refused() {
        let w = world("d13");
        let r = check_run(&w.limits, "cmd", &["/c".into(), "echo".into(), "other".into()]).unwrap_err();
        assert_eq!((r.rule, r.count), ("8.2", Count::Plain));
        assert!(check_run(&w.limits, "cmd", &["/c".into(), "echo".into(), "granted".into()]).is_ok());
        // Adding to a granted command is a different command.
        assert!(check_run(&w.limits, "cmd", &["/c".into(), "echo".into(), "granted".into(), "&&".into(), "whoami".into()]).is_err());
    }

    #[test]
    fn globs() {
        assert!(glob("src/**", "src/a/b/c.cs"));
        assert!(glob("src/inventory/**", "src/inventory/a.cs"));
        assert!(!glob("src/inventory/**", "src/input/a.cs"));
        assert!(!glob("src/inventory/**", "src/inventoryx/a.cs"));
        assert!(!glob("src/inventory/**", "src/inventory"));
        assert!(glob("**/*.cs", "a/b/c.cs"));
        assert!(!glob("*.cs", "a/c.cs"));
    }

    // shows: ledger:keeps-every-entry
    #[test]
    fn d22_every_call_is_recorded_in_order_and_the_log_reopens() {
        let w = world("d22");
        let dir = w.base.join("gate");
        let mut l = Ledger::open(&dir).unwrap();
        for i in 0..50 {
            l.add("s1", "call", json!({ "i": i })).unwrap();
        }
        drop(l);
        let (n, _, _) = ledger::verify(&dir.join("ledger.jsonl")).unwrap();
        assert_eq!(n, 50);
        let mut l = Ledger::open(&dir).unwrap();
        assert_eq!(l.add("s1", "end", json!({})).unwrap(), 51);
    }

    #[test]
    fn d29_a_broken_last_entry_is_dropped_and_the_rest_kept() {
        let w = world("d29");
        let dir = w.base.join("gate");
        let mut l = Ledger::open(&dir).unwrap();
        for i in 0..10 {
            l.add("s1", "call", json!({ "i": i })).unwrap();
        }
        drop(l);
        // The Gate stopped half way through writing an entry.
        let path = dir.join("ledger.jsonl");
        let mut text = fs::read_to_string(&path).unwrap();
        text.push_str("{\"e\":{\"n\":11,\"when\":0,\"sess");
        fs::write(&path, text).unwrap();
        let l = Ledger::open(&dir).unwrap();
        assert!(l.dropped);
        assert_eq!(l.number, 10);
    }

    #[test]
    fn d31_one_changed_byte_is_found() {
        let w = world("d31");
        let dir = w.base.join("gate");
        let mut l = Ledger::open(&dir).unwrap();
        for i in 0..10 {
            l.add("s1", "call", json!({ "path": format!("file{i}") })).unwrap();
        }
        drop(l);
        let path = dir.join("ledger.jsonl");
        let text = fs::read_to_string(&path).unwrap().replacen("file3", "file4", 1);
        fs::write(&path, text).unwrap();
        assert_eq!(ledger::verify(&path).unwrap_err(), 4);
    }
    fn median(mut v: Vec<f64>) -> f64 {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[v.len() / 2]
    }

    /// D16 and spec 15.5: what checking a call adds to carrying it out.
    #[test]
    fn timing_of_a_check() {
        let w = world("timing-check");
        let path = "src/inventory/a.cs";
        let plain = w.root.join("src").join("inventory").join("a.cs");
        let (mut bare, mut checked) = (Vec::new(), Vec::new());
        for _ in 0..1000 {
            let t = std::time::Instant::now();
            let _ = fs::read(&plain).unwrap();
            bare.push(t.elapsed().as_secs_f64() * 1000.0);
            let t = std::time::Instant::now();
            let real = check(&w.limits, Access::Read, path).unwrap();
            let _ = fs::read(real).unwrap();
            checked.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        let (b, c) = (median(bare), median(checked));
        eprintln!("TIMING a read without the check: {b:.3} ms; with it: {c:.3} ms; the check adds {:.3} ms at the median", c - b);
        assert!(c - b < 5.0, "the check adds more than 5 milliseconds");
    }

    /// Spec 15.6: what it costs to have every entry on the disk before carrying on.
    #[test]
    fn timing_of_an_entry() {
        use std::io::Write;
        let w = world("timing-entry");
        let dir = w.base.join("gate");
        let mut l = Ledger::open(&dir).unwrap();
        let mut on_disk = Vec::new();
        for i in 0..300 {
            let t = std::time::Instant::now();
            l.add("s1", "call", json!({ "tool": "read", "args": { "path": format!("src/inventory/file{i}.cs") } })).unwrap();
            on_disk.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        // The same writes handed to the system and not waited for, to see what the waiting costs.
        let mut f = fs::File::create(w.base.join("nowait.jsonl")).unwrap();
        let mut handed = Vec::new();
        for i in 0..300 {
            let t = std::time::Instant::now();
            writeln!(f, "{}", json!({ "n": i, "kind": "call", "body": { "tool": "read", "args": { "path": format!("src/inventory/file{i}.cs") } } })).unwrap();
            handed.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        let worst = on_disk.iter().cloned().fold(0.0, f64::max);
        eprintln!("TIMING an entry on the disk first: {:.3} ms at the median, {worst:.3} ms at worst; handed over and not waited for: {:.4} ms", median(on_disk), median(handed));
    }


    #[test]
    fn the_machines_places_are_each_fixed_drive_whole_or_the_made_up_machine_a_gate_stands_on() {
        // Windows is asked for its drives and their kinds; nothing on any drive is opened.
        let drives = machine_places(Path::new("C:/a project on no made-up machine"));
        assert!(!drives.is_empty(), "a machine has a fixed drive");
        for d in &drives {
            let s = d.to_string_lossy().to_string();
            assert!(s.len() == 3 && s.ends_with(":\\") && s.as_bytes()[0].is_ascii_uppercase(), "{s}");
            assert!(!drive_is_remote(d) && !on_a_share(d), "{s}");
        }
        let project = Path::new("C:/a project on a made-up machine");
        made_up_machine(project, vec![PathBuf::from("C:/a made-up home"), PathBuf::from("D:/a second made-up folder")]);
        assert_eq!(machine_places(project), vec![PathBuf::from("C:/a made-up home"), PathBuf::from("D:/a second made-up folder")]);
        // The same project written another way is the same Gate's; another project is on the machine's own drives.
        assert_eq!(machine_places(Path::new(r"c:\A Project On A Made-Up Machine")), machine_places(project));
        assert_eq!(machine_places(Path::new("C:/a project on no made-up machine")), drives);
    }
}
