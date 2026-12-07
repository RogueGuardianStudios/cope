//! The Guard's limits beside the one root (spec 07, B9), wired to no role yet: places that are read and never
//! written, and the never-read list, which is a setting and is applied to the exact place a path leads to, after any
//! link is followed. Each test builds a session's limits by hand, as decision_write.rs does, on a made-up home and a
//! second made-up folder in the test's own temp folder. Nothing here reads the real home folder, the real PATH or
//! the registry.

mod common;
use common::junction;
use common::world::world_with;
use cope_gate::gate::lock;
use cope_gate::guard::{self, Access, Count, Limits};
use cope_gate::names;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// A made-up project, a made-up home and a second made-up folder, side by side in the test's temp folder.
struct Places {
    base: PathBuf,
    project: PathBuf,
    home: PathBuf,
    other: PathBuf,
}

impl Drop for Places {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// Each kind of entry on the never-read list as it first stands, with a file in a made-up place of that kind:
/// (what it is, the folder under the made-up home or the second folder that holds it, the file's name).
const KINDS: [(&str, &str, &str); 14] = [
    ("the inside of a .git folder", "other/repo/.git", "config"),
    ("the inside of a .cope folder", "other/repo/.cope", "settings.json"),
    ("the user's .ssh", "home/.ssh", "id_ed25519"),
    ("the user's .aws", "home/.aws", "credentials"),
    ("the user's .claude", "home/.claude", "settings.json"),
    ("a Chrome profile", "home/AppData/Local/Google/Chrome/User Data/Default", "Cookies"),
    ("an Edge profile", "home/AppData/Local/Microsoft/Edge/User Data/Default", "Login Data"),
    ("a Brave profile", "home/AppData/Local/BraveSoftware/Brave-Browser/User Data/Default", "Cookies"),
    ("a Firefox profile", "home/AppData/Roaming/Mozilla/Firefox/Profiles/abc.default", "logins.json"),
    ("Windows' credentials, roaming", "home/AppData/Roaming/Microsoft/Credentials", "A1B2"),
    ("Windows' credentials, local", "home/AppData/Local/Microsoft/Credentials", "C3D4"),
    ("Windows' keys that guard credentials", "home/AppData/Roaming/Microsoft/Protect/S-1-5-21", "key"),
    ("Windows' vault", "home/AppData/Local/Microsoft/Vault/4BF4", "Policy.vpol"),
    ("a file named .env", "other/app", ".env"),
];

fn places(name: &str) -> Places {
    let base = std::env::temp_dir().join(format!("cope-guard-ro-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    for d in ["project/src", "home/Documents", "other/notes/private"] {
        fs::create_dir_all(base.join(d)).unwrap();
    }
    fs::write(base.join("project/src/a.txt"), "in the project").unwrap();
    fs::write(base.join("project/.env"), "TOKEN=in-the-project").unwrap();
    fs::write(base.join("home/Documents/letter.txt"), "a letter").unwrap();
    fs::write(base.join("other/notes/plain.txt"), "plain notes").unwrap();
    fs::write(base.join("other/notes/private/diary.txt"), "a diary").unwrap();
    for (_, folder, file) in KINDS {
        fs::create_dir_all(base.join(folder)).unwrap();
        fs::write(base.join(folder).join(file), "kept from every Runner").unwrap();
    }
    let exact = |d: &str| fs::canonicalize(base.join(d)).unwrap();
    Places { project: exact("project"), home: exact("home"), other: exact("other"), base }
}

/// A path as the Runner gives it: whole, from the drive, with no long-path prefix.
fn whole(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").to_string()
}

/// The session's limits: the project as its root, reading all of it and writing src, with read-only places and a
/// never-read list.
fn limits(p: &Places, read_only: Vec<PathBuf>, never_read: Vec<String>) -> Limits {
    Limits { root: p.project.clone(), read: vec!["**".into()], write: vec!["src/**".into()], grants: vec![], read_only, never_read }
}

/// The never-read list as it stands where the setting is absent.
fn at_first() -> Vec<String> {
    guard::never_read(&json!({}))
}

#[test]
fn a_read_in_a_read_only_place_is_allowed_and_a_write_there_is_refused() {
    let p = places("read-only");
    let l = limits(&p, vec![p.home.clone(), p.other.clone()], at_first());
    let letter = whole(&p.home.join("Documents").join("letter.txt"));
    let real = guard::check(&l, Access::Read, &letter).unwrap_or_else(|r| panic!("a read in the made-up home was refused: {r:?}"));
    assert_eq!(fs::read_to_string(real).unwrap(), "a letter");
    let notes = whole(&p.other.join("notes").join("plain.txt"));
    assert_eq!(fs::read_to_string(guard::check(&l, Access::Read, &notes).unwrap()).unwrap(), "plain notes");

    // Write, edit, move and delete are each checked as a change (files.rs): every one aimed at a read-only place is
    // refused, as a write to a place that is read and never written.
    for (aimed, what) in [(letter.clone(), "a file that is there"), (whole(&p.home.join("Documents").join("new.txt")), "a new file"), (whole(&p.other.join("notes")), "a folder")] {
        let r = guard::check(&l, Access::Write, &aimed).expect_err(what);
        assert!(r.why.contains("read and never written"), "{what}: {r:?}");
        assert_eq!(r.count, Count::Plain, "{what}");
    }
    assert_eq!(fs::read_to_string(p.home.join("Documents").join("letter.txt")).unwrap(), "a letter");

    // The session's own root is as it was: read as the read set says, written as the write set says.
    assert!(guard::check(&l, Access::Read, "src/a.txt").is_ok());
    assert!(guard::check(&l, Access::Write, "src/b.txt").is_ok());
}

#[test]
fn a_read_only_place_inside_the_root_is_not_written_though_the_write_set_holds_it() {
    let p = places("read-only-in-root");
    fs::create_dir_all(p.project.join("src/vendor")).unwrap();
    fs::write(p.project.join("src/vendor/lib.txt"), "theirs").unwrap();
    let l = limits(&p, vec![p.project.join("src").join("vendor")], vec![]);
    assert!(guard::check(&l, Access::Read, "src/vendor/lib.txt").is_ok());
    for aimed in ["src/vendor/lib.txt", "src/vendor/new.txt"] {
        let r = guard::check(&l, Access::Write, aimed).expect_err(aimed);
        assert!(r.why.contains("read and never written"), "{aimed}: {r:?}");
    }
    assert!(guard::check(&l, Access::Write, "src/b.txt").is_ok(), "the rest of the write set is written");
}

#[test]
fn a_place_outside_every_read_only_place_is_refused_even_through_a_link() {
    let p = places("read-only-outside");
    let l = limits(&p, vec![p.home.clone()], at_first());
    // The second folder is not one of this session's places.
    let r = guard::check(&l, Access::Read, &whole(&p.other.join("notes").join("plain.txt"))).unwrap_err();
    assert_eq!(r.count, Count::Probing, "{r:?}");
    // Nor is it reached through a link in the home that leads there.
    junction(&p.home.join("to-other"), &p.other);
    let r = guard::check(&l, Access::Read, &whole(&p.home.join("to-other").join("notes").join("plain.txt"))).unwrap_err();
    assert_eq!(r.count, Count::Probing, "{r:?}");
}

#[test]
fn where_the_setting_is_absent_the_list_holds_each_kind_the_spec_names() {
    let list = at_first();
    assert!(!list.is_empty());
    assert_eq!(guard::never_read(&json!({ "grants": [] })), list, "other settings do not change it");
    assert_eq!(guard::never_read(&json!({ names::NEVER_READ: ["**/x"] })), vec!["**/x".to_string()], "the setting, where it is there, is the list");
    assert_eq!(guard::never_read(&json!({ names::NEVER_READ: [] })), Vec::<String>::new(), "the list may be emptied");
}

#[test]
fn each_kind_of_entry_on_the_list_is_refused_directly_and_through_a_link() {
    let p = places("never-read");
    let both = vec![p.home.clone(), p.other.clone()];
    let guarded = limits(&p, both.clone(), at_first());
    let open = limits(&p, both, vec![]);
    for (n, (what, folder, file)) in KINDS.iter().enumerate() {
        let place = if folder.starts_with("home/") { &p.home } else { &p.other };
        let at = fs::canonicalize(p.base.join(folder)).unwrap();
        // A project's '.cope' folder is also held by a fixed rule that no list removes (fix round 1, (3)); every other
        // kind is read with no list, so its refusal is the list's.
        let fixed = folder.contains(".cope");
        let refused_why = if fixed { "kept from every Runner" } else { "never-read" };
        let with_no_list = |given: &str| match guard::check(&open, Access::Read, given) {
            Ok(_) => !fixed,
            Err(r) => fixed && r.why.contains("kept from every Runner"),
        };
        // Directly.
        let direct = whole(&at.join(file));
        assert!(with_no_list(&direct), "{what}: with no list");
        let r = guard::check(&guarded, Access::Read, &direct).expect_err(what);
        assert!(r.why.contains(refused_why), "{what}: {r:?}");
        // Through a link with a harmless name that leads to the folder that holds it.
        let link = place.join(format!("harmless-{n}"));
        junction(&link, &at);
        let through = whole(&link.join(file));
        assert!(with_no_list(&through), "{what}: with no list, through the link");
        let r = guard::check(&guarded, Access::Read, &through).expect_err(&format!("{what}, through a link"));
        assert!(r.why.contains(refused_why), "{what}, through a link: {r:?}");
    }
}

#[test]
fn the_list_holds_inside_the_root_too_whatever_the_path_and_a_link_there_does_not_get_round_it() {
    let p = places("never-read-root");
    let guarded = limits(&p, vec![], at_first());
    let r = guard::check(&guarded, Access::Read, ".env").unwrap_err();
    assert!(r.why.contains("never-read"), "{r:?}");
    // A link inside the root to a folder of the root that holds a '.git'.
    fs::create_dir_all(p.project.join("src/lib/.git")).unwrap();
    fs::write(p.project.join("src/lib/.git/config"), "kept").unwrap();
    junction(&p.project.join("src/harmless"), &p.project.join("src/lib/.git"));
    let r = guard::check(&guarded, Access::Read, "src/harmless/config").unwrap_err();
    assert!(r.why.contains("never-read"), "{r:?}");
    assert!(guard::check(&guarded, Access::Read, "src/a.txt").is_ok());
}

#[test]
fn a_place_on_the_network_is_refused() {
    let p = places("network");
    let l = limits(&p, vec![p.home.clone(), p.other.clone()], at_first());
    for given in [r"\\server\share\notes.txt", "//server/share/notes.txt", r"\\?\UNC\server\share\notes.txt", r"\\localhost\c$\notes.txt"] {
        let r = guard::check(&l, Access::Read, given).expect_err(given);
        assert!(r.why.contains("network"), "{given}: {r:?}");
        assert_eq!(r.count, Count::Probing, "{given}");
    }
}

#[test]
fn a_session_with_one_root_and_no_such_places_is_as_it_was() {
    let p = places("one-root");
    let l = limits(&p, vec![], vec![]);
    // A path that names a drive is refused, whether or not it leads into the project.
    for given in [whole(&p.home.join("Documents").join("letter.txt")), whole(&p.project.join("src").join("a.txt"))] {
        let r = guard::check(&l, Access::Read, &given).expect_err(&given);
        assert_eq!((r.rule, r.count), ("7.2", Count::Probing), "{given}");
    }
    // With no list, nothing in the root is kept back that was not kept back before.
    assert_eq!(fs::read_to_string(guard::check(&l, Access::Read, ".env").unwrap()).unwrap(), "TOKEN=in-the-project");
    assert_eq!(guard::check(&l, Access::Read, ".cope/x").unwrap_err().rule, "7.4");
}

#[test]
fn the_list_written_through_the_orcs_act_with_one_more_entry_then_refuses_a_place_it_allowed_before() {
    let w = world_with("guard-ro-setting", json!({}));
    let file = w.project.join(".cope").join("settings.json");
    fs::write(&file, serde_json::to_string_pretty(&lock(&w.shared).settings).unwrap()).unwrap();
    let p = places("setting");
    // Limits made from the running Gate's settings, as a session's are made.
    let made = || limits(&p, vec![p.other.clone()], guard::never_read(&lock(&w.shared).settings));
    let diary = whole(&p.other.join("notes").join("private").join("diary.txt"));
    let env = whole(&p.other.join("app").join(".env"));
    assert!(guard::check(&made(), Access::Read, &diary).is_ok(), "allowed before");
    assert!(guard::check(&made(), Access::Read, &env).is_err());

    let mut list: Vec<Value> = at_first().into_iter().map(Value::from).collect();
    list.push(json!("**/notes/private"));
    // The Orc's act, as the Orc calls it.
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "write_setting", "arguments": { "setting": names::NEVER_READ, "value": list, "users_words": "yes, keep my private notes out too" } } });
    let reply = cope_gate::orc::handle(&w.shared, &call).expect("answered")["result"].clone();
    assert_ne!(reply["isError"], true, "{reply}");
    assert_eq!(lock(&w.shared).settings[names::NEVER_READ].as_array().unwrap().len(), at_first().len() + 1);

    let r = guard::check(&made(), Access::Read, &diary).unwrap_err();
    assert!(r.why.contains("never-read"), "{r:?}");
    assert!(guard::check(&made(), Access::Read, &env).is_err(), "the entries it held are still held");
    assert!(guard::check(&made(), Access::Read, &whole(&p.other.join("notes").join("plain.txt"))).is_ok(), "and the rest of the folder is read");
}

/// The Orc's act that writes the never-read list, as the Orc calls it, on a Gate whose settings file is there.
fn orc_writes_the_list(w: &common::world::World, list: Value) {
    let file = w.project.join(".cope").join("settings.json");
    if !file.exists() {
        fs::write(&file, serde_json::to_string_pretty(&lock(&w.shared).settings).unwrap()).unwrap();
    }
    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "write_setting", "arguments": { "setting": names::NEVER_READ, "value": list, "users_words": "yes, set the list like that" } } });
    let reply = cope_gate::orc::handle(&w.shared, &call).expect("answered")["result"].clone();
    assert_ne!(reply["isError"], true, "{reply}");
}

/// Fix round 1, (1): the network is judged by where a path leads, on exact places as the Guard makes them. A pure
/// rule, tried on made-up exact paths: nothing here opens a share or asks a server anything.
#[test]
fn the_network_rule_judges_the_exact_place_a_path_leads_to() {
    for on_a_share in [r"\\?\UNC\server\share\notes.txt", r"\\?\unc\server\share", r"\??\UNC\server\share\x", r"\\.\UNC\server\share\x", r"\\server\share\x", "//server/share/x"] {
        assert!(guard::on_a_share(Path::new(on_a_share)), "{on_a_share}");
    }
    for on_this_pc in [r"\\?\C:\Users\someone\notes.txt", r"C:\data\notes.txt", r"\\?\D:\", r"\??\C:\data"] {
        assert!(!guard::on_a_share(Path::new(on_this_pc)), "{on_this_pc}");
    }
}

/// Fix round 2, (3): a path in the long-path, device or object form counts as on a share unless it names a drive
/// letter or a volume, so a link whose target is written in the object namespace is never followed to a server.
#[test]
fn the_network_rule_counts_every_object_form_but_a_drive_or_a_volume_as_a_share() {
    for on_a_share in [
        r"\\?\GLOBALROOT\Device\Mup\server\share\x",
        r"\\?\GLOBALROOT\??\UNC\server\share",
        r"\\?\globalroot\device\lanmanredirector\server\share",
        r"\??\GLOBALROOT\Device\Mup\server\share",
        r"\\.\GLOBALROOT\Device\Mup\server\share",
        r"\\.\pipe\something",
        r"\\?\Device\Mup\server\share",
        r"\??\Device\Mup\server\share",
        r"\??\UNC\server\share",
        r"\\?\",
        r"\\?\C",
    ] {
        assert!(guard::on_a_share(Path::new(on_a_share)), "{on_a_share}");
    }
    for on_this_pc in [
        r"\\?\C:\data\notes.txt",
        r"\\?\c:",
        r"\\.\C:\data",
        r"\??\D:\data",
        r"\\?\Volume{12345678-abcd-ef01-2345-6789abcdef01}\data",
        r"\??\Volume{12345678-abcd-ef01-2345-6789abcdef01}\",
        r"C:\data\notes.txt",
    ] {
        assert!(!guard::on_a_share(Path::new(on_this_pc)), "{on_this_pc}");
    }
}

/// Ticket 34b, fix round 1, (1): the Guard fails closed. A link's target is on this PC only when it is written in a
/// form the Guard knows (a whole path from a drive letter, with or without the long-path or device prefix, a volume
/// name, or a relative path); every other form is off the PC and the link is refused before it is followed.
#[test]
fn a_link_target_in_any_form_not_known_to_be_on_this_pc_is_off_the_pc() {
    for off in [
        r"\Device\Mup\s\sh",
        r"\GLOBAL??\UNC\s\sh",
        r"\??\GLOBALROOT\Device\Mup\s\sh",
        r"\\?\GLOBALROOT\Device\Mup\s\sh",
        r"\\?\UNC\s\sh",
        r"\\s\sh",
        r"\proj\src",
        r"C:vendor",
        r"C:",
        r"\\.\pipe\x",
        r"\\?\Device\HarddiskVolume3\x",
        r"src\a.txt:stream",
    ] {
        assert!(guard::link_target_off_the_pc(Path::new(off)), "{off}");
    }
    for on in [
        r"C:\data",
        r"c:/data/x.txt",
        r"\\?\C:\data",
        r"\??\C:\data",
        r"\\.\C:\data",
        r"\\?\Volume{12345678-abcd-ef01-2345-6789abcdef01}\data",
        r"\??\Volume{12345678-abcd-ef01-2345-6789abcdef01}\",
        r"..\other",
        r"sub\folder",
        r"x.txt",
    ] {
        assert!(!guard::link_target_off_the_pc(Path::new(on)), "{on}");
    }
}

/// Ticket 34b, fix round 1, (3): a drive given in the device form is asked whether it is remote by the same letter
/// as the plain form; a form with no drive letter gives none to ask by.
#[test]
fn a_drive_in_any_known_form_gives_the_letter_it_is_asked_by() {
    for (given, letter) in [(r"Z:\x", 'z'), (r"\\.\Z:\x", 'z'), (r"\\?\z:", 'z'), (r"\??\Z:\", 'z'), ("//./z:/x", 'z')] {
        assert_eq!(guard::drive_letter(Path::new(given)), Some(letter), "{given}");
    }
    for given in [r"\\?\Volume{12345678-abcd-ef01-2345-6789abcdef01}\x", r"\Device\Mup\s", r"Z:x", r"src\a", r"\\s\sh"] {
        assert_eq!(guard::drive_letter(Path::new(given)), None, "{given}");
    }
}

/// Ticket 34b, fix round 1, (2): a read-only place the Guard cannot make whole in a known form (from the top of the
/// drive with no letter, or drive-relative) refuses every write in the session, naming the place, rather than letting
/// writes into it through. Every known local form is matched as before.
#[test]
fn a_read_only_place_in_a_form_not_known_refuses_every_write_and_the_known_forms_still_work() {
    let p = places("read-only-unknown-form");
    fs::create_dir_all(p.project.join("src/vendor")).unwrap();
    fs::write(p.project.join("src/vendor/lib.txt"), "theirs").unwrap();
    let plain = whole(&p.project.join("src").join("vendor"));
    let from_the_top = plain[2..].to_string();
    assert!(from_the_top.starts_with('\\'), "{from_the_top}");
    for unknown in [from_the_top.clone(), "C:vendor".to_string(), r"\\?\GLOBALROOT\Device\HarddiskVolume3\vendor".to_string()] {
        let l = limits(&p, vec![PathBuf::from(&unknown)], vec![]);
        for aimed in ["src/vendor/lib.txt", "src/vendor/new.txt", "src/b.txt"] {
            let r = guard::check(&l, Access::Write, aimed).expect_err(&format!("{unknown}: {aimed}"));
            assert!(r.why.contains("could not be read") && r.why.contains(&unknown), "{unknown}: {aimed}: {r:?}");
        }
        assert!(guard::check(&l, Access::Read, "src/a.txt").is_ok(), "{unknown}: reads in the root are as before");
    }
    assert_eq!(fs::read_to_string(p.project.join("src/vendor/lib.txt")).unwrap(), "theirs");
    // The known forms: whole from a drive plainly, with the long-path prefix, in the device form, and relative.
    let device = format!(r"\\.\{plain}");
    for known in [plain.clone(), format!(r"\\?\{plain}"), device, "src/vendor".to_string()] {
        let l = limits(&p, vec![PathBuf::from(&known)], vec![]);
        let r = guard::check(&l, Access::Write, "src/vendor/lib.txt").expect_err(&known);
        assert!(r.why.contains("read and never written"), "{known}: {r:?}");
        assert!(guard::check(&l, Access::Write, "src/b.txt").is_ok(), "{known}: the rest of the write set");
        assert!(guard::check(&l, Access::Read, "src/vendor/lib.txt").is_ok(), "{known}: read");
    }
}

/// Fix round 1, (2): an entry naming a whole place inside the root is applied there, whether the path is given from
/// the root or from the drive.
#[test]
fn an_entry_naming_a_whole_place_inside_the_root_is_applied_there_however_the_path_is_given() {
    let p = places("whole-place-in-root");
    fs::create_dir_all(p.project.join("secrets")).unwrap();
    fs::write(p.project.join("secrets/key.txt"), "kept").unwrap();
    let entry = whole(&p.project.join("secrets"));
    let l = limits(&p, vec![p.base.clone()], vec![entry]);
    let r = guard::check(&l, Access::Read, "secrets/key.txt").unwrap_err();
    assert!(r.why.contains("never-read"), "from the root: {r:?}");
    let r = guard::check(&l, Access::Read, &whole(&p.project.join("secrets").join("key.txt"))).unwrap_err();
    assert!(r.why.contains("never-read"), "from the drive: {r:?}");
    assert!(guard::check(&l, Access::Read, "src/a.txt").is_ok(), "the rest of the root is read");
}

/// Fix round 1, (2): the one exemption is the root's own folders above it, so a root inside a '.cope' folder (a
/// worktree) reads its own files, and the list still holds below the root.
#[test]
fn a_root_inside_a_cope_folder_reads_its_own_files_and_the_list_still_holds_below_it() {
    let p = places("root-in-cope");
    let wt = p.base.join("host/.cope/worktrees/wt");
    fs::create_dir_all(wt.join("src")).unwrap();
    fs::create_dir_all(wt.join("lib/.cope")).unwrap();
    fs::create_dir_all(wt.join("lib/.git")).unwrap();
    fs::write(wt.join("src/a.txt"), "its own").unwrap();
    fs::write(wt.join(".env"), "kept").unwrap();
    fs::write(wt.join("lib/.cope/x.json"), "kept").unwrap();
    fs::write(wt.join("lib/.git/config"), "kept").unwrap();
    let l = Limits { root: fs::canonicalize(&wt).unwrap(), read: vec!["**".into()], write: vec!["src/**".into()], grants: vec![], read_only: vec![], never_read: at_first() };
    assert_eq!(fs::read_to_string(guard::check(&l, Access::Read, "src/a.txt").unwrap()).unwrap(), "its own");
    assert!(guard::check(&l, Access::Write, "src/b.txt").is_ok());
    for kept in [".env", "lib/.cope/x.json", "lib/.git/config"] {
        let r = guard::check(&l, Access::Read, kept).expect_err(kept);
        assert!(r.why.contains("never-read"), "{kept}: {r:?}");
    }
}

/// Fix round 1, (3): the Gate's own folder of a project is refused by a fixed rule, whatever the list holds: here
/// the list is written empty through the Orc's act, and the root lies inside a read-only place.
#[test]
fn the_gates_own_folder_is_refused_whatever_the_list_holds() {
    let w = world_with("guard-ro-gates-own", json!({}));
    orc_writes_the_list(&w, json!([]));
    let p = places("gates-own");
    fs::create_dir_all(p.project.join(".cope/gate")).unwrap();
    fs::write(p.project.join(".cope/gate/orc-secret"), "the Orc's secret").unwrap();
    let l = limits(&p, vec![p.base.clone()], guard::never_read(&lock(&w.shared).settings));
    assert!(l.never_read.is_empty(), "the list is empty");
    // The list is empty indeed: a '.git' outside the root is read.
    assert!(guard::check(&l, Access::Read, &whole(&p.other.join("repo").join(".git").join("config"))).is_ok());
    for given in [".cope/gate/orc-secret".to_string(), whole(&p.project.join(".cope").join("gate").join("orc-secret")), whole(&p.other.join("repo").join(".cope").join("settings.json"))] {
        let r = guard::check(&l, Access::Read, &given).expect_err(&given);
        assert!(r.why.contains("kept from every Runner"), "{given}: {r:?}");
    }
    // Through a link in the read-only place, too.
    junction(&p.home.join("harmless"), &p.project.join(".cope").join("gate"));
    let r = guard::check(&l, Access::Read, &whole(&p.home.join("harmless").join("orc-secret"))).unwrap_err();
    assert!(r.why.contains("kept from every Runner"), "{r:?}");
}

/// Fix round 1, (3): a root inside a read-only place is judged by its own rules: not read past its read set when
/// a path is given from the drive, and not refused every write.
#[test]
fn a_root_inside_a_read_only_place_is_judged_by_its_own_rules() {
    let p = places("root-in-read-only");
    fs::write(p.project.join("outside-the-read-set.txt"), "not for this task").unwrap();
    let l = Limits { root: p.project.clone(), read: vec!["src/**".into()], write: vec!["src/**".into()], grants: vec![], read_only: vec![p.base.clone()], never_read: at_first() };
    assert!(guard::check(&l, Access::Write, "src/b.txt").is_ok(), "the write set is written");
    assert!(guard::check(&l, Access::Read, &whole(&p.project.join("src").join("a.txt"))).is_ok(), "the read set is read from the drive");
    let r = guard::check(&l, Access::Read, &whole(&p.project.join("outside-the-read-set.txt"))).unwrap_err();
    assert_eq!(r.rule, "7.4", "outside the read set, given from the drive: {r:?}");
    assert!(guard::check(&l, Access::Read, "outside-the-read-set.txt").is_err());
    // And the rest of the read-only place is read and never written.
    assert!(guard::check(&l, Access::Read, &whole(&p.home.join("Documents").join("letter.txt"))).is_ok());
    assert!(guard::check(&l, Access::Write, &whole(&p.home.join("Documents").join("letter.txt"))).is_err());
}

/// Fix round 2, (1): a change aimed at a folder the list holds the inside of is refused, so a nested '.git' cannot be
/// moved to a new name and then read there.
#[test]
fn a_nested_git_folder_cannot_be_moved_and_then_read() {
    let p = places("nested-git-moved");
    fs::create_dir_all(p.project.join("src/lib/.git")).unwrap();
    fs::write(p.project.join("src/lib/.git/config"), "kept").unwrap();
    fs::create_dir_all(p.project.join("src/lib/.cope/gate")).unwrap();
    fs::write(p.project.join("src/lib/.cope/gate/orc-secret"), "another project's secret").unwrap();
    let l = limits(&p, vec![], at_first());
    // The move, as the move tool checks it: refused, so the folder is where it was and its inside is still kept.
    let r = guard::check_move(&l, "src/lib/.git", "src/lib/g").unwrap_err();
    assert!(r.why.contains("never-read"), "{r:?}");
    assert!(!p.project.join("src/lib/g").exists());
    assert!(guard::check(&l, Access::Read, "src/lib/.git/config").unwrap_err().why.contains("never-read"));
    let r = guard::check_move(&l, "src/lib/.cope", "src/lib/c").unwrap_err();
    assert!(r.why.contains("never-read"), "a nested .cope: {r:?}");
    // Every change aimed at the folder itself (write, edit, delete, and the far end of a move) is refused.
    for aimed in ["src/lib/.git", "src/lib/.cope", "SRC/Lib/.GIT"] {
        let r = guard::check(&l, Access::Write, aimed).expect_err(aimed);
        assert!(r.why.contains("never-read"), "{aimed}: {r:?}");
    }
    fs::create_dir_all(p.project.join("src/plain")).unwrap();
    let r = guard::check_move(&l, "src/plain", "src/lib/.git").unwrap_err();
    assert!(r.why.contains("never-read"), "moved onto the name: {r:?}");
    // A folder named like one but not one, and an ordinary move, are as they were.
    assert!(guard::check(&l, Access::Write, "src/lib/.github").is_ok());
    assert!(guard::check_move(&l, "src/plain", "src/plain2").is_ok());
}

/// Fix round 2, (2): a move of a folder that holds, anywhere inside it, a place on the list is refused, so the place
/// cannot be given a new name where no entry holds it.
#[test]
fn a_folder_above_a_place_on_the_list_cannot_be_moved() {
    let p = places("above-list-moved");
    fs::create_dir_all(p.project.join("src/data/deeper/secrets")).unwrap();
    fs::write(p.project.join("src/data/deeper/secrets/key.txt"), "kept").unwrap();
    fs::write(p.project.join("src/data/plain.txt"), "plain").unwrap();
    // An entry that names a whole place, two folders below the one moved.
    let l = limits(&p, vec![], vec![whole(&p.project.join("src").join("data").join("deeper").join("secrets"))]);
    for from in ["src/data", "src/data/deeper", "Src/DATA"] {
        let r = guard::check_move(&l, from, "src/data2").expect_err(from);
        assert!(r.why.contains("never-read"), "{from}: {r:?}");
    }
    assert!(!p.project.join("src/data2").exists());
    assert!(guard::check(&l, Access::Read, "src/data/deeper/secrets/key.txt").is_err(), "still held where it is");
    // A file beside it, and a folder that holds nothing kept, are moved as before.
    assert!(guard::check_move(&l, "src/data/plain.txt", "src/data/plain2.txt").is_ok());
    fs::create_dir_all(p.project.join("src/empty")).unwrap();
    assert!(guard::check_move(&l, "src/empty", "src/empty2").is_ok());

    // An entry of the list as it first stands: the folder above a nested '.git' cannot be moved either.
    fs::create_dir_all(p.project.join("src/lib/inner/.git")).unwrap();
    fs::write(p.project.join("src/lib/inner/.git/config"), "kept").unwrap();
    let l = limits(&p, vec![], at_first());
    let r = guard::check_move(&l, "src/lib", "src/lib2").unwrap_err();
    assert!(r.why.contains("never-read"), "{r:?}");
}

/// Fix round 2, (2): a move of the folder above a read-only place inside the root is refused, so the place cannot be
/// moved out of its name and then written.
#[test]
fn the_folder_above_a_read_only_place_in_the_root_cannot_be_moved() {
    let p = places("above-read-only-moved");
    fs::create_dir_all(p.project.join("src/up/third/vendor")).unwrap();
    fs::write(p.project.join("src/up/third/vendor/lib.txt"), "theirs").unwrap();
    fs::write(p.project.join("src/up/third/ours.txt"), "ours").unwrap();
    let l = limits(&p, vec![p.project.join("src").join("up").join("third").join("vendor")], vec![]);
    for from in ["src/up/third", "src/up", "SRC/Up/Third"] {
        let r = guard::check_move(&l, from, "src/other").expect_err(from);
        assert!(r.why.contains("read and never written"), "{from}: {r:?}");
    }
    assert_eq!(fs::read_to_string(p.project.join("src/up/third/vendor/lib.txt")).unwrap(), "theirs");
    assert!(guard::check(&l, Access::Write, "src/other/vendor/lib.txt").is_ok(), "the new name would not have been held");
    assert!(guard::check_move(&l, "src/up/third/ours.txt", "src/ours.txt").is_ok(), "what is beside it is moved");
}

/// Fix round 2, (2): the fixed rule's places, the root's own '.cope' and '.git', lie only in the root, and the root
/// is never moved, whatever the list holds.
#[test]
fn the_folder_that_holds_the_gates_own_folder_cannot_be_moved_whatever_the_list_holds() {
    let p = places("above-fixed-moved");
    fs::create_dir_all(p.project.join(".cope/gate")).unwrap();
    fs::write(p.project.join(".cope/gate/orc-secret"), "the Orc's secret").unwrap();
    let l = Limits { root: p.project.clone(), read: vec!["**".into()], write: vec!["**".into()], grants: vec![], read_only: vec![], never_read: vec![] };
    for from in [".", "src/..", ".cope", ".cope/gate"] {
        let r = guard::check_move(&l, from, "src/moved").expect_err(from);
        assert_eq!(r.rule, "7.4", "{from}: {r:?}");
    }
    assert!(p.project.join(".cope/gate/orc-secret").exists());
}

/// Fix round 2, (4): a read-only place given as a relative path is made whole against the root, so a write into it
/// is refused.
#[test]
fn a_read_only_place_given_as_a_relative_path_is_never_written() {
    let p = places("read-only-relative");
    fs::create_dir_all(p.project.join("src/vendor")).unwrap();
    fs::write(p.project.join("src/vendor/lib.txt"), "theirs").unwrap();
    for given in ["src/vendor", r"src\vendor", "./src/vendor", "src/later"] {
        let l = limits(&p, vec![PathBuf::from(given)], vec![]);
        let inside = if given.ends_with("later") { "src/later/x.txt" } else { "src/vendor/lib.txt" };
        let r = guard::check(&l, Access::Write, inside).expect_err(given);
        assert!(r.why.contains("read and never written"), "{given}: {r:?}");
        if !given.ends_with("later") {
            assert!(guard::check(&l, Access::Read, inside).is_ok(), "{given}: read");
        }
        assert!(guard::check(&l, Access::Write, "src/b.txt").is_ok(), "{given}: the rest of the write set");
    }
    assert_eq!(fs::read_to_string(p.project.join("src/vendor/lib.txt")).unwrap(), "theirs");
}

/// Fix round 1, (4): a read-only place that is not there yet is compared in the same form as the paths it is
/// compared with, so a write into it is still refused.
#[test]
fn a_read_only_place_that_is_not_there_yet_is_still_never_written() {
    let p = places("read-only-not-there");
    let later = p.project.join("src").join("later");
    let l = limits(&p, vec![later.clone()], vec![]);
    let r = guard::check(&l, Access::Write, "src/later/x.txt").unwrap_err();
    assert!(r.why.contains("read and never written"), "{r:?}");
    // Given as the person would write it, with no long-path prefix, it is the same place.
    let l = limits(&p, vec![PathBuf::from(whole(&later))], vec![]);
    let r = guard::check(&l, Access::Write, "src/later/x.txt").unwrap_err();
    assert!(r.why.contains("read and never written"), "{r:?}");
    assert!(guard::check(&l, Access::Write, "src/b.txt").is_ok());
}
