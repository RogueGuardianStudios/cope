//! A stand-in for any program a test needs on a made-up machine. A test copies it under the name of the program it
//! is to stand in for; this file holds no such name.
//!
//! Each call appends its arguments, as one line holding a JSON list, to a record file beside the program:
//! `<the program's name>.calls`.
//!
//! Where the variable COPE_STANDIN_RECORDS names a folder, the record file and the answers file are kept there and
//! not beside the program. A stand-in put inside a folder that a test compares before and after a run then leaves
//! that folder as it was.
//!
//! It answers as a file beside it tells it, `<the program's name>.answers`: a JSON list of rules, each
//!   {"begin": ["plugin", "list"], "answers": [{"stdout": "...", "stderr": "...", "code": 0}, ...]}
//! The first rule whose `begin` the call's arguments begin with is the one followed. Its first answer is for the
//! first call whose arguments begin so, its second for the second, and its last for every call after that. An
//! answer is printed as it stands, with nothing added, and the program ends with its code. An answer that holds
//! "wait_ms" is given only after that many thousandths of a second: the call is recorded first, then it waits.
//!
//! An answer may hold two more things, for a test of a program that is started, spoken to and closed. With "hears"
//! true, the stand-in first reads one line from its standard input and appends one line to `<the program's
//! name>.heard`, kept where the record of calls is: a JSON object holding that line ("line"), the folder the
//! stand-in was started in ("folder"), the names of what that folder held ("holds"), and USERPROFILE and HOME as it
//! was handed them. With "writes" a name, it
//! writes a file of that name into the folder it was started in. Both are done before it waits and answers.
//!
//! An answer that holds "goes_on" true is for a test of a program that never stops printing: after its answer is
//! printed the stand-in prints it again and again, with nothing between, and ends only when it is stopped or its
//! standard output is closed.
//!
//! An answer that holds "shows_settings" true is for a test of what a program is started with: after the answer's
//! own words, the stand-in prints its settings (every variable it was started with, by name) as one line holding a
//! JSON object, and appends the same line to `<the program's name>.settings`, kept where the record of calls is.
//!
//! An answer that holds "starts_a_child" true is for a test of a command that starts another program: before it
//! waits and answers, the stand-in starts a copy of itself that is no call and answers nothing, and only waits for
//! ever, as below, keeping its mark in `<the program's name>.child.alive`. An answer that holds "waits_for_ever"
//! true is for a test of a command that never ends: after its answer is printed the stand-in waits for ever, and
//! keeps its mark in `<the program's name>.alive`. Each mark is kept where the record of calls is, and is a number
//! written again every tenth of a second, one more each time, so that a test can see whether its writer is still
//! there. The child shares the stand-in's output, so with "starts_a_child" and no "waits_for_ever" the stand-in ends
//! at once and leaves its child holding that output open. Both end, with nothing printed, only when they are stopped or when a file `<the program's name>.end`
//! appears where the record is kept, so that a test can leave nothing running.
//!
//! Told nothing for a call's arguments, it prints nothing on standard output and ends with a code that is not 0.

use serde_json::Value;
use std::io::Write;

fn begins(args: &[String], begin: &[Value]) -> bool {
    begin.len() <= args.len() && begin.iter().zip(args).all(|(b, a)| b.as_str() == Some(a))
}

/// The variable that tells a copy of the stand-in it is the child another one started.
const CHILD: &str = "COPE_STANDIN_CHILD";

/// Wait for ever, writing a mark in `alive` every tenth of a second, until a file `end` appears.
fn wait_for_ever(alive: &std::path::Path, end: &std::path::Path) -> ! {
    let mut n: u64 = 0;
    loop {
        if end.exists() {
            std::process::exit(0);
        }
        n += 1;
        let _ = std::fs::write(alive, n.to_string());
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

fn main() {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let me = std::env::current_exe().expect("the stand-in knows where it is");
    let file = me.file_name().expect("the stand-in has a name").to_string_lossy().into_owned();
    let name = file.strip_suffix(std::env::consts::EXE_SUFFIX).unwrap_or(&file).to_string();
    let kept = std::env::var_os("COPE_STANDIN_RECORDS").filter(|folder| !folder.is_empty()).map(std::path::PathBuf::from);
    let beside = |ending: &str| match &kept {
        Some(folder) => folder.join(format!("{name}.{ending}")),
        None => me.with_file_name(format!("{name}.{ending}")),
    };

    if std::env::var_os(CHILD).is_some() {
        wait_for_ever(&beside("child.alive"), &beside("end"));
    }

    let earlier: Vec<Vec<String>> = std::fs::read_to_string(beside("calls")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let mut record = std::fs::OpenOptions::new().create(true).append(true).open(beside("calls")).expect("the record of calls can be opened");
    writeln!(record, "{}", serde_json::json!(args)).expect("the call can be recorded");

    let rules: Vec<Value> = std::fs::read_to_string(beside("answers")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let told = rules.iter().find_map(|rule| {
        let begin = rule["begin"].as_array()?;
        let answers = rule["answers"].as_array()?;
        if !begins(&args, begin) || answers.is_empty() {
            return None;
        }
        let before = earlier.iter().filter(|call| begins(call, begin)).count();
        Some(answers[before.min(answers.len() - 1)].clone())
    });
    let Some(answer) = told else {
        eprintln!("the stand-in was told no answer for these arguments");
        std::process::exit(1);
    };
    if answer["hears"] == true {
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
        let handed = |name: &str| std::env::var_os(name).map(|value| value.to_string_lossy().into_owned());
        let folder = std::env::current_dir().ok().map(|folder| folder.to_string_lossy().into_owned());
        let holds: Vec<String> = std::fs::read_dir(".").into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
        let mut heard = std::fs::OpenOptions::new().create(true).append(true).open(beside("heard")).expect("the record of what was heard can be opened");
        writeln!(heard, "{}", serde_json::json!({ "line": line.trim_end(), "folder": folder, "holds": holds, "USERPROFILE": handed("USERPROFILE"), "HOME": handed("HOME") })).expect("what was heard can be recorded");
    }
    if let Some(name) = answer["writes"].as_str() {
        std::fs::write(name, "written by the stand-in, made up\n").expect("the stand-in can write into the folder it was started in");
    }
    if answer["starts_a_child"] == true {
        std::process::Command::new(&me).env(CHILD, "1").stdin(std::process::Stdio::null()).spawn().expect("the stand-in can start a copy of itself");
    }
    std::thread::sleep(std::time::Duration::from_millis(answer["wait_ms"].as_u64().unwrap_or(0)));
    print!("{}", answer["stdout"].as_str().unwrap_or(""));
    eprint!("{}", answer["stderr"].as_str().unwrap_or(""));
    if answer["shows_settings"] == true {
        let settings: serde_json::Map<String, Value> = std::env::vars_os().map(|(k, v)| (k.to_string_lossy().into_owned(), Value::from(v.to_string_lossy().into_owned()))).collect();
        let line = Value::Object(settings).to_string();
        println!("{line}");
        let mut kept = std::fs::OpenOptions::new().create(true).append(true).open(beside("settings")).expect("the record of settings can be opened");
        writeln!(kept, "{line}").expect("the settings can be recorded");
    }
    let _ = std::io::stdout().flush();
    if answer["waits_for_ever"] == true {
        wait_for_ever(&beside("alive"), &beside("end"));
    }
    if answer["goes_on"] == true {
        let again = answer["stdout"].as_str().unwrap_or("").as_bytes();
        let mut out = std::io::stdout();
        while !again.is_empty() && out.write_all(again).and_then(|_| out.flush()).is_ok() {}
    }
    std::process::exit(answer["code"].as_i64().unwrap_or(0) as i32);
}
