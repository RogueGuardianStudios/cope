//! The programs the Gate is built as: each answers `version` with `<version> <stamp>`.

use std::process::Command;

fn run(exe: &str, envs: &[(&str, &str)]) -> (bool, String) {
    let mut c = Command::new(exe);
    c.arg("version").env_remove("COPE_VERSION_OVERRIDE").env_remove("COPE_STAMP_OVERRIDE");
    for (k, v) in envs {
        c.env(k, v);
    }
    let o = c.output().expect("the program should start");
    (o.status.success(), String::from_utf8_lossy(&o.stdout).trim_end().to_string())
}

fn each() -> [(&'static str, &'static str); 3] {
    [("cope-gate", env!("CARGO_BIN_EXE_cope-gate")), ("cope-relay", env!("CARGO_BIN_EXE_cope-relay")), ("standin-host", env!("CARGO_BIN_EXE_standin-host"))]
}

#[test]
fn each_program_prints_version_and_stamp() {
    for (name, exe) in each() {
        let (ok, out) = run(exe, &[]);
        assert!(ok, "{name} failed");
        let parts: Vec<&str> = out.split(' ').collect();
        assert_eq!(parts.len(), 2, "{name}: {out:?}");
        assert_eq!(parts[0], env!("CARGO_PKG_VERSION"), "{name}");
        assert!(!parts[1].is_empty() && parts[1].chars().all(|c| c.is_ascii_alphanumeric()), "{name}: {out:?}");
    }
}

#[test]
fn the_overrides_tell_two_builds_apart() {
    for (name, exe) in each() {
        let (ok, out) = run(exe, &[("COPE_VERSION_OVERRIDE", "9.9.9"), ("COPE_STAMP_OVERRIDE", "abc123")]);
        assert!(ok, "{name} failed");
        assert_eq!(out, "9.9.9 abc123", "{name}");
    }
}

#[test]
fn the_programs_share_one_stamp() {
    let stamps: Vec<String> = each().iter().map(|(_, e)| run(e, &[]).1).collect();
    assert!(stamps.iter().all(|s| *s == stamps[0]), "{stamps:?}");
}

#[test]
fn identity_in_the_library_honours_the_overrides() {
    let (v, s) = cope_gate::identity_with(Some("1.2.3".into()), Some("zz".into()));
    assert_eq!((v.as_str(), s.as_str()), ("1.2.3", "zz"));
}
