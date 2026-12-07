//! The stand-in program and the made-up machine that the tests of the install run on: what the stand-in records and
//! answers, and what the made-up machine gives a test.

mod common;

use common::machine::{answer, listing, machine};

/// Run one stand-in of the made-up machine and return (its ending code, its standard output, its standard error).
fn run(m: &common::machine::Machine, name: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let out = m.command(m.standin(name)).args(args).output().unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
}

#[test]
fn a_standin_copied_under_two_names_records_each_calls_arguments_in_order() {
    let m = machine("records", &["zorp", "a tool"]);
    run(&m, "zorp", &["--version"]);
    run(&m, "a tool", &["one", "two words", ""]);
    run(&m, "zorp", &["plugin", "list", "--json"]);
    run(&m, "zorp", &[]);
    assert_eq!(m.calls("zorp"), vec![vec!["--version".to_string()], vec!["plugin".to_string(), "list".to_string(), "--json".to_string()], vec![]]);
    assert_eq!(m.calls("a tool"), vec![vec!["one".to_string(), "two words".to_string(), "".to_string()]]);
}

#[test]
fn told_nothing_it_ends_with_a_code_that_is_not_0() {
    let m = machine("told-nothing", &["zorp"]);
    let (code, out, _) = run(&m, "zorp", &["--version"]);
    assert!(code.is_some() && code != Some(0), "{code:?}");
    assert_eq!(out, "");
}

#[test]
fn it_prints_and_ends_as_told_for_arguments_that_begin_so() {
    let m = machine("as-told", &["tool.v2", "other"]);
    m.tell("tool.v2", &["plugin", "list"], answer("[{\"id\": \"x\"}]\n", "a warning\n", 0));
    m.tell("tool.v2", &["--version"], answer("9.9.9 (Made Up)", "", 7));
    assert_eq!(run(&m, "tool.v2", &["plugin", "list", "--json"]), (Some(0), "[{\"id\": \"x\"}]\n".to_string(), "a warning\n".to_string()));
    assert_eq!(run(&m, "tool.v2", &["plugin", "list"]), (Some(0), "[{\"id\": \"x\"}]\n".to_string(), "a warning\n".to_string()));
    assert_eq!(run(&m, "tool.v2", &["--version"]), (Some(7), "9.9.9 (Made Up)".to_string(), "".to_string()));
    // Arguments that do not begin so are told nothing, and so is a stand-in of another name.
    for (name, args) in [("tool.v2", vec!["plugin", "install"]), ("tool.v2", vec!["list", "plugin"]), ("tool.v2", vec!["plugin"]), ("other", vec!["plugin", "list"])] {
        let (code, out, _) = run(&m, name, &args);
        assert!(code.is_some() && code != Some(0), "{name} {args:?}: {code:?}");
        assert_eq!(out, "", "{name} {args:?}");
    }
    assert_eq!(m.calls("tool.v2").len(), 6, "a call is recorded whatever it is answered");
}

#[test]
fn told_two_answers_it_gives_the_first_to_the_first_call_and_the_second_to_every_call_after() {
    let m = machine("in-turn", &["zorp"]);
    m.tell_in_turn("zorp", &["plugin", "list"], &[answer("first\n", "", 3), answer("second\n", "late\n", 0)]);
    m.tell("zorp", &["--version"], answer("1.0\n", "", 0));
    assert_eq!(run(&m, "zorp", &["plugin", "list", "--json"]), (Some(3), "first\n".to_string(), "".to_string()));
    // A call whose arguments begin otherwise does not count as one of the calls in turn.
    assert_eq!(run(&m, "zorp", &["--version"]), (Some(0), "1.0\n".to_string(), "".to_string()));
    for _ in 0..3 {
        assert_eq!(run(&m, "zorp", &["plugin", "list", "--json"]), (Some(0), "second\n".to_string(), "late\n".to_string()));
    }
}

#[test]
fn the_made_up_home_and_cope_folder_names_each_hold_a_space_and_are_under_the_temp_folder() {
    let m = machine("folders", &["zorp"]);
    for folder in [&m.home, &m.cope] {
        assert!(folder.file_name().unwrap().to_str().unwrap().contains(' '), "{folder:?}");
        assert!(folder.is_dir(), "{folder:?}");
    }
    for folder in [&m.home, &m.cope, &m.path] {
        assert!(folder.starts_with(std::env::temp_dir()), "{folder:?}");
    }
    assert_ne!(m.home, m.cope);
    assert!(m.standin("zorp").starts_with(&m.path) && m.standin("zorp").is_file());
    // Two machines made by one test run are apart, and a machine's folders go when it does.
    let other = machine("folders-other", &[]);
    assert_ne!(other.home, m.home);
    let home = other.home.clone();
    drop(other);
    assert!(!home.exists());
}

#[test]
fn two_listings_of_an_unchanged_tree_are_equal_and_differ_after_one_byte_changes() {
    let m = machine("listing", &[]);
    std::fs::create_dir_all(m.home.join(".made up").join("deep")).unwrap();
    std::fs::create_dir_all(m.home.join("empty")).unwrap();
    std::fs::write(m.home.join(".made up").join("deep").join("a.json"), b"{\"a\": 1}").unwrap();
    std::fs::write(m.home.join("b.bin"), [0u8, 159, 146, 150]).unwrap();
    let before = listing(&m.home);
    let expected: Vec<(&str, Option<&[u8]>)> = vec![(".made up/", None), (".made up/deep/", None), (".made up/deep/a.json", Some(b"{\"a\": 1}")), ("b.bin", Some(&[0, 159, 146, 150])), ("empty/", None)];
    assert_eq!(before.iter().map(|(k, v)| (k.as_str(), v.as_deref())).collect::<Vec<_>>(), expected);
    assert_eq!(listing(&m.home), before);

    std::fs::write(m.home.join(".made up").join("deep").join("a.json"), b"{\"a\": 2}").unwrap();
    let after = listing(&m.home);
    assert_ne!(after, before);
    assert_eq!(after[".made up/deep/a.json"].as_deref(), Some(&b"{\"a\": 2}"[..]));
    // A folder that is not there lists as nothing.
    assert!(listing(&m.home.join("not there")).is_empty());
}

#[test]
fn any_one_standin_can_be_taken_away_and_a_file_that_is_not_a_program_put_under_a_programs_name() {
    let m = machine("taken-away", &["zorp", "other", "third"]);
    m.tell("other", &[], answer("here\n", "", 0));
    m.take_away("zorp");
    assert!(!m.standin("zorp").exists());
    assert!(m.command(m.standin("zorp")).output().is_err(), "a stand-in taken away cannot be run");
    assert_eq!(run(&m, "other", &["x"]), (Some(0), "here\n".to_string(), "".to_string()), "the others are still there");

    m.put_not_a_program("third");
    assert!(m.standin("third").is_file(), "a file is there under the program's name");
    let ran = m.command(m.standin("third")).output();
    assert!(!ran.map(|out| out.status.success()).unwrap_or(false), "a file that is not a program cannot be run");
    assert_eq!(m.calls("third"), Vec::<Vec<String>>::new());

    m.put_standin("zorp");
    let (code, _, _) = run(&m, "zorp", &[]);
    assert!(code.is_some() && code != Some(0), "put back, it runs again: {code:?}");
}

#[test]
fn the_command_points_the_home_at_the_made_up_home_and_path_at_the_made_up_path_folder_alone() {
    let m = machine("command", &["zorp"]);
    let c = m.command(m.standin("zorp"));
    let set = |name: &str| c.get_envs().find(|(k, _)| *k == std::ffi::OsStr::new(name)).and_then(|(_, v)| v).map(|v| v.to_os_string());
    assert_eq!(set("USERPROFILE"), Some(m.home.clone().into_os_string()));
    assert_eq!(set("HOME"), Some(m.home.clone().into_os_string()));
    assert_eq!(set("PATH"), Some(m.path.clone().into_os_string()));
    assert_eq!(c.get_program(), m.standin("zorp").as_os_str());
}

#[test]
fn told_to_show_its_settings_it_prints_them_and_keeps_them_beside_its_calls() {
    let m = machine("shows-settings", &["zorp"]);
    // Told in the form the stand-in reads: an answer with "shows_settings" true.
    std::fs::write(m.path.join("zorp.answers"), serde_json::json!([{ "begin": ["show"], "answers": [{ "stdout": "before\n", "code": 0, "shows_settings": true }] }]).to_string()).unwrap();
    let out = m.command(m.standin("zorp")).arg("show").env("COPE_MADE_UP_SETTING", "a made-up value").env_remove("COPE_MADE_UP_ABSENT").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let printed = String::from_utf8(out.stdout).unwrap();
    let (before, shown) = printed.split_once('\n').unwrap();
    assert_eq!(before, "before", "the answer's own words come first, as they stand");
    let shown: serde_json::Value = serde_json::from_str(shown.trim_end()).unwrap();
    assert_eq!(shown["COPE_MADE_UP_SETTING"], "a made-up value");
    assert!(shown.get("COPE_MADE_UP_ABSENT").is_none());
    assert_eq!(setting(&shown, "PATH"), Some(&serde_json::Value::from(m.path.to_string_lossy().as_ref())));
    // The same is kept, one line for each call, where the record of calls is kept.
    let kept: Vec<serde_json::Value> = std::fs::read_to_string(m.path.join("zorp.settings")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(kept, vec![shown]);
    // Not told to, it shows nothing and keeps nothing.
    m.tell("zorp", &["quiet"], answer("only this\n", "", 0));
    assert_eq!(run(&m, "zorp", &["quiet"]), (Some(0), "only this\n".to_string(), "".to_string()));
    assert_eq!(std::fs::read_to_string(m.path.join("zorp.settings")).unwrap().lines().count(), 1);
}

/// The value of a setting in what a program printed of its settings, its name matched whatever its letter case, as
/// Windows matches it. A name held twice, in two letter cases, is a failure.
fn setting<'a>(shown: &'a serde_json::Value, name: &str) -> Option<&'a serde_json::Value> {
    let found: Vec<&serde_json::Value> = shown.as_object().unwrap().iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v).collect();
    assert!(found.len() <= 1, "{name} is held {} times: {shown}", found.len());
    found.first().copied()
}

#[test]
fn started_with_path_and_systemroot_named_in_mixed_case_it_shows_the_settings_it_was_given() {
    let m = machine("mixed-case", &["zorp"]);
    std::fs::write(m.path.join("zorp.answers"), serde_json::json!([{ "begin": [], "answers": [{ "stdout": "", "code": 0, "shows_settings": true }] }]).to_string()).unwrap();
    // Only these settings, named as PowerShell names the first two: not in capitals.
    let out = m
        .command(m.standin("zorp"))
        .env_clear()
        .env("Path", &m.path)
        .env("SystemRoot", "C:\\a made-up windows")
        .env("COPE_STANDIN_RECORDS", &m.path)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let shown: serde_json::Value = serde_json::from_str(String::from_utf8(out.stdout).unwrap().trim_end()).unwrap();
    assert_eq!(setting(&shown, "PATH"), Some(&serde_json::Value::from(m.path.to_string_lossy().as_ref())));
    assert_eq!(setting(&shown, "SYSTEMROOT"), Some(&serde_json::Value::from("C:\\a made-up windows")));
    assert_eq!(setting(&shown, "path"), setting(&shown, "Path"), "looked up in any letter case it is the one setting");
    assert!(setting(&shown, "USERPROFILE").is_none(), "nothing else was given");
}

#[test]
fn the_standin_program_holds_no_name_of_a_program_it_stands_in_for() {
    let source = include_str!("../src/bin/standin-program.rs").to_lowercase();
    for name in ["claude", "git", "bd", "beads", "python", "node"] {
        assert!(!source.contains(name), "the stand-in's source names '{name}'");
    }
}

/// The number a stand-in that waits for ever last wrote in one of its marks that it is still there, if any yet.
fn mark(m: &common::machine::Machine, file: &str) -> Option<u64> {
    std::fs::read_to_string(m.path.join(file)).ok().and_then(|t| t.trim().parse().ok())
}

/// Wait until a mark has been written and then moves on, which shows the one writing it is still there.
fn still_there(m: &common::machine::Machine, file: &str) -> bool {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let first = loop {
        if let Some(n) = mark(m, file) {
            break n;
        }
        if std::time::Instant::now() > end {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    while std::time::Instant::now() < end {
        if mark(m, file).is_some_and(|n| n > first) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}

#[test]
fn told_to_start_a_child_and_wait_for_ever_it_prints_its_answer_and_it_and_its_child_stay_until_told_to_end() {
    use std::io::BufRead;
    let m = machine("waits-for-ever", &["zorp"]);
    // Told in the form the stand-in reads: an answer with "starts_a_child" and "waits_for_ever" true.
    std::fs::write(m.path.join("zorp.answers"), serde_json::json!([{ "begin": ["hang"], "answers": [{ "stdout": "before the wait\n", "code": 0, "starts_a_child": true, "waits_for_ever": true }] }]).to_string()).unwrap();
    let mut running = m.command(m.standin("zorp")).arg("hang").stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().unwrap();
    let mut first = String::new();
    std::io::BufReader::new(running.stdout.take().unwrap()).read_line(&mut first).unwrap();
    assert_eq!(first, "before the wait\n", "its answer is printed before it waits");
    // It and the child it started each keep a mark, where the record of calls is, that moves on while it is there.
    assert!(still_there(&m, "zorp.alive"), "the stand-in waits and is still there");
    assert!(still_there(&m, "zorp.child.alive"), "the child it started waits and is still there");
    assert_eq!(running.try_wait().unwrap(), None, "it has not ended of itself");
    assert_eq!(m.calls("zorp"), vec![vec!["hang".to_string()]], "the child is not recorded as a call");

    // A file `<name>.end` where the record is kept tells both to end, so that a test leaves nothing running.
    std::fs::write(m.path.join("zorp.end"), "").unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while running.try_wait().unwrap().is_none() {
        assert!(std::time::Instant::now() < end, "it did not end when told to");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let child_at = mark(&m, "zorp.child.alive");
    std::thread::sleep(std::time::Duration::from_millis(600));
    assert_eq!(mark(&m, "zorp.child.alive"), child_at, "the child ended too");
}

#[test]
fn told_to_start_a_child_and_not_to_wait_it_ends_at_once_and_leaves_the_child_holding_its_output() {
    use std::io::Read;
    let m = machine("leaves-a-child", &["zorp"]);
    // "starts_a_child" true and no "waits_for_ever": the child shares its output, waits for ever, and it ends at once.
    std::fs::write(m.path.join("zorp.answers"), serde_json::json!([{ "begin": ["leave"], "answers": [{ "stdout": "left a child\n", "code": 0, "starts_a_child": true }] }]).to_string()).unwrap();
    let mut running = m.command(m.standin("zorp")).arg("leave").stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().unwrap();
    let mut out = running.stdout.take().unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let code = loop {
        if let Some(status) = running.try_wait().unwrap() {
            break status.code();
        }
        assert!(std::time::Instant::now() < end, "it did not end at once");
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert_eq!(code, Some(0));
    assert!(still_there(&m, "zorp.child.alive"), "the child it started is still there after it ended");
    // The child holds the output open: reading it to its end waits until the child is told to end.
    let reader = std::thread::spawn(move || {
        let mut all = String::new();
        let _ = out.read_to_string(&mut all);
        all
    });
    std::thread::sleep(std::time::Duration::from_millis(800));
    assert!(!reader.is_finished(), "the output is still open while the child is there");
    std::fs::write(m.path.join("zorp.end"), "").unwrap();
    assert_eq!(reader.join().unwrap(), "left a child\n");
}
