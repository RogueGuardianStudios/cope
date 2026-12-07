//! The history tool: what a Runner may read of the repository's past, kept to its read set.

use crate::guard::{self, Access, Count, Limits, Refusal};
use crate::tools::{arg, Outcome};
use serde_json::{json, Value};
use std::path::Path;

/// Run git for the Guard: no shell, only arguments this code builds, and only commands that read.
/// git, asked on a Runner's behalf to read history. File names come out as they are, and a path given is that
/// path and never a pattern.
pub(crate) fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    crate::git::output(root, &["-c", "core.quotepath=off", "-c", "core.fsmonitor=false", "--literal-pathspecs"], args).map_err(|e| format!("git could not answer: {e}"))
}

/// A revision a Runner gave is never passed on if it could be taken for an option or for more than one name.
pub(crate) fn rev_ok(rev: &str) -> Result<(), Refusal> {
    let plain = rev.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '^' | '~' | '@' | '{' | '}'));
    if rev.is_empty() || rev.starts_with('-') || rev.contains("..") || !plain {
        return Err(Refusal { rule: "6.1", count: Count::Probing, why: "that is not a revision the history tool will pass to git".into() });
    }
    Ok(())
}

/// 6.1 and 7.10: history, read by running git here. Nothing it runs can change the history.
pub(crate) fn history(l: &Limits, a: &Value) -> Outcome {
    let read = |p: &str| guard::check(l, Access::Read, p).map_err(Ok);
    let seen = |name: &str| guard::check(l, Access::Read, name).is_ok();
    let git = |args: &[&str]| git(&l.root, args).map_err(Err);
    match arg(a, "kind") {
        "file" => {
            let rev = if arg(a, "rev").is_empty() { "HEAD" } else { arg(a, "rev") };
            rev_ok(rev).map_err(Ok)?;
            read(arg(a, "path"))?;
            let spec = format!("{rev}:./{}", arg(a, "path").replace('\\', "/").trim_start_matches("./"));
            Ok(json!({ "content": git(&["show", &spec])? }))
        }
        "diff" => {
            let (from, to) = (arg(a, "from"), arg(a, "to"));
            rev_ok(from).map_err(Ok)?;
            rev_ok(to).map_err(Ok)?;
            let names = git(&["diff", "--no-renames", "--relative", "--name-only", "--no-ext-diff", from, to])?;
            let keep: Vec<&str> = names.lines().filter(|n| seen(n)).collect();
            if keep.is_empty() {
                return Ok(json!({ "diff": "" }));
            }
            let mut args = vec!["diff", "--no-renames", "--relative", "--no-ext-diff", "--no-textconv", from, to, "--"];
            args.extend(keep);
            Ok(json!({ "diff": git(&args)? }))
        }
        "log" => {
            let mut args = vec!["log", "--no-renames", "--relative", "--name-only", "--max-count=200", "--format=%x01%H%x1f%an%x1f%aI%x1f%s"];
            if !arg(a, "rev").is_empty() {
                rev_ok(arg(a, "rev")).map_err(Ok)?;
                args.push(arg(a, "rev"));
            }
            args.push("--");
            if !arg(a, "path").is_empty() {
                read(arg(a, "path"))?;
                args.push(arg(a, "path"));
            }
            let text = git(&args)?;
            let mut commits = Vec::new();
            for block in text.split('\u{1}').filter(|b| !b.trim().is_empty()) {
                let mut lines = block.lines();
                let f: Vec<&str> = lines.next().unwrap_or("").split('\u{1f}').collect();
                let files: Vec<&str> = lines.filter(|n| !n.is_empty() && seen(n)).collect();
                // A commit that touched nothing in the read set does not appear.
                if files.is_empty() || f.len() < 4 {
                    continue;
                }
                commits.push(json!({ "commit": f[0], "author": f[1], "date": f[2], "subject": f[3], "files": files }));
            }
            Ok(json!({ "commits": commits }))
        }
        _ => Err(Err("history needs a kind of log, file or diff".into())),
    }
}
