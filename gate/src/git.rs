//! Running git. The Gate has no other way into a repository.
//!
//! Every call is one program with a list of arguments, no shell, in the plain form of a folder, with nothing to
//! read from and no pager.

use crate::paths;
use std::path::Path;
use std::process::{Command, Stdio};

/// What git printed, whole. `before` goes ahead of the command, for settings that hold for this one call.
pub fn output(dir: &Path, before: &[&str], args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(["--no-pager"])
        .args(before)
        .args(args)
        .current_dir(paths::plain(dir))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git could not be run: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string())
    }
}

/// A git command the Gate makes on its own account, such as a commit or a merge. What it commits is in COPE's
/// name, whatever the machine's own settings say.
pub fn run(dir: &Path, args: &[&str]) -> Result<String, String> {
    output(dir, &["-c", "user.name=COPE", "-c", "user.email=cope@localhost", "-c", "commit.gpgsign=false"], args).map(|s| s.trim().to_string())
}

/// Whether a branch, a commit or anything else git can name is there.
pub fn has(dir: &Path, name: &str) -> bool {
    run(dir, &["rev-parse", "--verify", "--quiet", name]).is_ok()
}
