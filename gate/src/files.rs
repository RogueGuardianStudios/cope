//! The tools that read and change files, each checked by the Guard before anything is touched.

use crate::guard::{self, Access, Count, Limits, Refusal};
use crate::history::history;
use crate::tools::{arg, Outcome};
use serde_json::{json, Value};
use std::fs;
use std::io;
use ignore::gitignore::Gitignore;
use ignore::Match;
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// S2, for tests: how many files each search opened, kept apart for each search (by the root, the place given, the
/// kind and the query), so that tests running at the same time do not mix. The last search of that name is kept.
static OPENED: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();

fn opened_key(root: &Path, path: &str, kind: &str, query: &str) -> String {
    format!("{}|{}|{}|{}", root.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/").to_lowercase(), path.to_lowercase(), kind, query.to_lowercase())
}

/// The number of files the last search of this root, place, kind and query opened; None if there has been none.
pub fn files_opened(root: &Path, path: &str, kind: &str, query: &str) -> Option<usize> {
    OPENED.get()?.lock().ok()?.get(&opened_key(root, path, kind, query)).copied()
}

/// S3: a matching line, whole if it is within the line cap; otherwise the cap's number of characters holding the match,
/// centred where the line allows, marked as cut with the length of the whole line.
fn match_line(rel: &str, number: usize, line: &str, lower: &str, byte_at: usize, query_len: usize, cap: usize) -> Value {
    let chars: Vec<char> = line.chars().collect();
    if chars.len() <= cap {
        return json!({ "path": rel, "line": number, "text": line });
    }
    let at = lower[..byte_at].chars().count().min(chars.len() - 1);
    let start = if query_len >= cap { at } else { (at + query_len / 2).saturating_sub(cap / 2) };
    let start = start.min(chars.len() - cap);
    let text: String = chars[start..start + cap].iter().collect();
    json!({ "path": rel, "line": number, "text": text, "cut": true, "length": chars.len() })
}

/// 7.7: a file call that passes is carried out here, by the Guard, and nowhere else.
pub(crate) fn file_call(l: &Limits, gate_dir: &Path, settings: &Value, name: &str, a: &Value) -> Outcome {
    let read = |p: &str| guard::check(l, Access::Read, p).map_err(Ok);
    let write = |p: &str| guard::check(l, Access::Write, p).map_err(Ok);
    let io = |e: io::Error| Err::<Refusal, String>(e.to_string());
    match name {
        "read" => {
            let p = read(arg(a, "path"))?;
            let text = String::from_utf8_lossy(&fs::read(p).map_err(io)?).to_string();
            Ok(read_answer(&text, a["start_line"].as_u64().unwrap_or(1).max(1) as usize, crate::caps::answer_cap(settings) as usize))
        }
        "list" => {
            // The folder is checked as a read is, wherever it is: one the read tool would refuse is not listed.
            let Some((dir, rel)) = folder(l, if arg(a, "path").is_empty() { "." } else { arg(a, "path") }).map_err(Ok)? else {
                return Ok(json!({ "entries": [] }));
            };
            let mut names = Vec::new();
            for e in fs::read_dir(&dir).map_err(io)? {
                let n = e.map_err(io)?.file_name().to_string_lossy().to_string();
                let seen = match &rel {
                    Some(rel) => {
                        let child = format!("{rel}/{n}").trim_start_matches('/').to_lowercase();
                        // 7.6: only what the read set covers, or a folder on the way to it, is shown.
                        l.read.iter().any(|p| guard::glob(&p.to_lowercase(), &child) || p.to_lowercase().starts_with(&(child.clone() + "/")) || p.starts_with("**"))
                            && guard::check_folder(l, &child).is_ok()
                    }
                    // In a place read and never written, all is read but what the Guard keeps.
                    None => guard::check_folder(l, &as_given(&dir.join(&n))).is_ok(),
                };
                if seen {
                    names.push(n);
                }
            }
            names.sort();
            Ok(json!({ "entries": names }))
        }
        "search" => {
            let kind = arg(a, "kind");
            let query = arg(a, "query").to_lowercase();
            if query.is_empty() || (kind != "name" && kind != "content") {
                return Err(Err("search needs a query, and a kind of name or content".into()));
            }
            // The folder searched under is checked as a read is, wherever it is, and so is every folder in it.
            let Some((start, in_root)) = folder(l, if arg(a, "path").is_empty() { "." } else { arg(a, "path") }).map_err(Ok)? else {
                return Ok(json!({ "results": [], "skipped": { "binary": 0, "ignored": 0, "build": 0 } }));
            };
            let (mut binary, mut ignored_n, mut build_n, mut opened) = (0usize, 0usize, 0usize, 0usize);
            let root_len = l.root.to_string_lossy().trim_end_matches(['\\', '/']).len();
            let mut results: Vec<Value> = Vec::new();
            // S4: the answer is held to the answer cap, closing line included. Where it is cut, the place to start
            // again is the first match left out; the matches of that file after it are counted, and the walk ends.
            let answer_cap = crate::caps::answer_cap(settings) as usize;
            let mut used = 0usize;
            let mut cut: Option<(String, usize)> = None;
            let mut more = 0usize;
            let start_path = arg(a, "start_path").to_string();
            let start_line = a["start_line"].as_u64().unwrap_or(1).max(1) as usize;
            let mut started = start_path.is_empty();
            // S1: a content search does not go into a folder on the build-folders setting, a place a .gitignore
            // names, or a binary file. The folder it starts in is searched whatever its name.
            let line_cap = crate::caps::line_cap(settings) as usize;
            let build: Vec<String> = crate::caps::build_folders(settings).iter().map(|b| b.to_lowercase()).collect();
            // S5: the search stops at the search time limit. It always goes through one file (or one stretch of lines)
            // before it looks at the clock, so that asking again from where it stopped always goes forward.
            let deadline = std::time::Instant::now() + crate::caps::search_time_limit(settings);
            let (mut worked, mut timed) = (false, false);
            let mut stack = vec![(start, Vec::<Arc<Gitignore>>::new(), true)];
            while let Some((p, lists, first)) = stack.pop() {
                if cut.is_some() {
                    break;
                }
                let Ok(meta) = fs::symlink_metadata(&p) else { continue };
                // A place in the root is named relative to it; one elsewhere, by its whole path.
                let rel = if in_root.is_some() {
                    let shown = p.to_string_lossy().replace('\\', "/");
                    shown.get(root_len..).unwrap_or("").trim_start_matches('/').to_string()
                } else {
                    as_given(&p)
                };
                if meta.is_dir() {
                    // A link to a folder is not followed. Nor is a folder the read tool would refuse: what is kept from
                    // every Runner, and what is on the never-read list.
                    if meta.file_type().is_symlink() || guard::check_folder(l, if rel.is_empty() { "." } else { &rel }).is_err() {
                        continue;
                    }
                    let mut lists = lists;
                    if kind == "content" {
                        // A skipped folder counts as one, and is not walked.
                        if !first && p.file_name().map(|n| build.contains(&n.to_string_lossy().to_lowercase())).unwrap_or(false) {
                            build_n += 1;
                            continue;
                        }
                        if ignored(&lists, &p, true) {
                            ignored_n += 1;
                            continue;
                        }
                        let (list, _) = Gitignore::new(p.join(".gitignore"));
                        if !list.is_empty() {
                            lists.push(Arc::new(list));
                        }
                    }
                    if let Ok(entries) = fs::read_dir(&p) {
                        let mut kids: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
                        kids.sort();
                        stack.extend(kids.into_iter().rev().map(|k| (k, lists.clone(), false)));
                    }
                    continue;
                }
                // Every file is passed through the same check as a read. A refusal is skipped, silently, and is
                // counted nowhere: that comes before any count.
                let Ok(real) = guard::check(l, Access::Read, &rel) else { continue };
                // S4: a file before the place to start from is passed over, and counted nowhere.
                if !started {
                    if rel != start_path {
                        continue;
                    }
                    started = true;
                }
                if kind == "content" && ignored(&lists, &p, false) {
                    ignored_n += 1;
                    continue;
                }
                if worked && std::time::Instant::now() >= deadline {
                    let line = if kind == "name" { 0 } else if start_path == rel { start_line } else { 1 };
                    cut = Some((rel.clone(), line));
                    timed = true;
                    more = 0;
                    break;
                }
                worked = true;
                if kind == "name" {
                    if p.file_name().map(|n| n.to_string_lossy().to_lowercase().contains(&query)).unwrap_or(false) {
                        let m = json!({ "path": rel });
                        let (n, cut_now) = take(&mut used, &mut more, &mut cut, answer_cap, &m, &rel, 0);
                        if n && !cut_now { results.push(m); }
                    }
                } else if let Ok(bytes) = fs::read(&real) {
                    opened += 1;
                    let Some(text) = text_of(&bytes) else {
                        binary += 1;
                        continue;
                    };
                    let first_line = if start_path == rel { start_line } else { 1 };
                    for (i, line) in text.lines().enumerate().skip(first_line - 1) {
                        // Every 1,024 lines the clock is looked at, so that one very long file does not run past the limit.
                        if i % 1024 == 0 && i + 1 > first_line && std::time::Instant::now() >= deadline {
                            cut = Some((rel.clone(), i + 1));
                            timed = true;
                            more = 0;
                            break;
                        }
                        let lower = line.to_lowercase();
                        if let Some(at) = lower.find(&query) {
                            let m = match_line(&rel, i + 1, line, &lower, at, query.chars().count(), line_cap);
                            let (n, cut_now) = take(&mut used, &mut more, &mut cut, answer_cap, &m, &rel, i + 1);
                            if n && !cut_now { results.push(m); }
                        }
                    }
                }
            }
            if let Ok(mut m) = OPENED.get_or_init(Default::default).lock() {
                m.insert(opened_key(&l.root, arg(a, "path"), kind, arg(a, "query")), opened);
            }
            let mut answer = json!({ "results": results, "skipped": { "binary": binary, "ignored": ignored_n, "build": build_n } });
            if let Some((path, line)) = cut {
                answer["at_least_more"] = json!(more);
                answer["start_from"] = if line == 0 { json!({ "path": path }) } else { json!({ "path": path, "line": line }) };
                answer["closing"] = json!(if timed {
                    time_closing(crate::caps::search_time_limit(settings), &path, line)
                } else {
                    closing_line(answer_cap, more, &path, line)
                });
            }
            Ok(answer)
        }
        "history" => history(l, a),
        "write" => {
            let p = write(arg(a, "path"))?;
            fs::create_dir_all(p.parent().unwrap()).map_err(io)?;
            fs::write(&p, arg(a, "content")).map_err(io)?;
            Ok(json!({ "written": arg(a, "path") }))
        }
        "edit" => {
            let p = write(arg(a, "path"))?;
            let text = fs::read_to_string(&p).map_err(io)?;
            if text.matches(arg(a, "old")).count() != 1 {
                return Err(Err("the text to replace must appear exactly once".into()));
            }
            fs::write(&p, text.replacen(arg(a, "old"), arg(a, "new"), 1)).map_err(io)?;
            Ok(json!({ "edited": arg(a, "path") }))
        }
        "move" => {
            // 7.8: checked at both ends, and refused where the folder moved holds a place that is kept.
            let (from, to) = guard::check_move(l, arg(a, "from"), arg(a, "to")).map_err(Ok)?;
            fs::create_dir_all(to.parent().unwrap()).map_err(io)?;
            fs::rename(from, to).map_err(io)?;
            Ok(json!({ "moved": arg(a, "to") }))
        }
        "delete" => {
            let p = write(arg(a, "path"))?;
            // 7.9: one file, or one empty folder.
            if p.is_dir() { fs::remove_dir(&p).map_err(io)? } else { fs::remove_file(&p).map_err(io)? }
            Ok(json!({ "deleted": arg(a, "path") }))
        }
        "record" => {
            let pointer = arg(a, "output");
            if !pointer.starts_with("output/") || pointer.contains("..") || pointer.contains('\\') {
                return Err(Err("that is not a pointer run returned".into()));
            }
            let text = String::from_utf8_lossy(&fs::read(gate_dir.join(pointer)).map_err(io)?).to_string();
            let lines: Vec<&str> = text.lines().collect();
            let last = a["last"].as_u64().map(|n| n as usize).unwrap_or(lines.len()).min(lines.len());
            Ok(json!({ "lines": lines[lines.len() - last..].join("\n") }))
        }
        // 9.3: where no rule covers a call, it is refused.
        _ => Err(Ok(Refusal { rule: "9.3", count: Count::Plain, why: format!("you have no tool called {name}") })),
    }
}

/// S6: the closing line of a read answer cut at the answer cap.
fn read_closing(cap: usize, left: usize, next: usize) -> String {
    if left == 0 {
        format!("The answer was cut at the answer cap ({cap} characters), inside a line: the rest of that line cannot be reached.")
    } else {
        format!("The answer was cut at the answer cap ({cap} characters): {left} more lines. To go on, ask again, start from line {next}.")
    }
}

/// S6: a read answer from the start line, held to the answer cap as the text of the answer, closing fields included,
/// and made of whole lines. The first line is always given, cut inside if it alone is over the cap, so that asking
/// again always goes forward. Under the cap it is `{ "content": text }` and nothing more.
fn read_answer(text: &str, start_line: usize, cap: usize) -> Value {
    let lines: Vec<&str> = text.split_inclusive('\n').skip(start_line - 1).collect();
    let whole: usize = lines.iter().map(|l| l.len()).sum();
    if start_line == 1 && whole == text.len() {
        let all = json!({ "content": text });
        if all.to_string().chars().count() <= cap {
            return all;
        }
    } else {
        let all = json!({ "content": lines.concat() });
        if all.to_string().chars().count() <= cap {
            return all;
        }
    }
    // The answer with nothing in it and every number at its widest: what a cut answer costs besides its content.
    let wide = usize::MAX;
    let worst = json!({ "content": "", "lines_left": wide, "start_from_line": wide, "closing": read_closing(cap, wide, wide) });
    let room = cap.saturating_sub(worst.to_string().chars().count());
    let size = |l: &str| serde_json::to_string(l).map(|t| t.chars().count() - 2).unwrap_or(0);
    let mut used = 0usize;
    let mut taken = 0usize;
    for l in &lines {
        if taken > 0 && used + size(l) > room {
            break;
        }
        used += size(l);
        taken += 1;
        if used > room {
            break;
        }
    }
    let mut content: String = lines[..taken].concat();
    let mut cut_inside = false;
    if used > room {
        // One line over the cap: it is cut inside, and the rest of it cannot be reached.
        let chars: Vec<char> = content.chars().collect();
        let (mut lo, mut hi) = (0usize, chars.len());
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            if size(&chars[..mid].iter().collect::<String>()) <= room { lo = mid } else { hi = mid - 1 }
        }
        content = chars[..lo].iter().collect();
        cut_inside = true;
    }
    let left = lines.len() - taken;
    let next = start_line + taken;
    let mut answer = json!({ "content": content, "lines_left": left, "closing": read_closing(cap, if cut_inside && left == 0 { 0 } else { left }, next) });
    if left > 0 {
        answer["start_from_line"] = json!(next);
    }
    answer
}

/// S4: the closing line of a cut answer.
fn closing_line(cap: usize, more: usize, path: &str, line: usize) -> String {
    let at = if line == 0 { format!("path {path}") } else { format!("path {path}, line {line}") };
    format!("The answer was cut at the answer cap ({cap} characters): at least {more} more matches. To go on, ask again starting from {at}.")
}

/// S5: the closing line of an answer cut at the search time limit.
fn time_closing(limit: std::time::Duration, path: &str, line: usize) -> String {
    let at = if line == 0 { format!("path {path}") } else { format!("path {path}, line {line}") };
    format!("The search stopped at the search time limit ({} milliseconds): there may be more matches. To go on, ask again starting from {at}.", limit.as_millis())
}

/// S4: one match met in order. Before the cut it is kept if the answer, with the longest closing line it could have,
/// still fits the cap (and the first is always kept, so that asking again always goes forward); the first that does
/// not fit is where the answer is cut; every match after the cut in the same file only adds to the count. Gives
/// (counted, cut at this one).
fn take(used: &mut usize, more: &mut usize, cut: &mut Option<(String, usize)>, cap: usize, m: &Value, path: &str, line: usize) -> (bool, bool) {
    if cut.is_some() {
        *more += 1;
        return (false, false);
    }
    let size = m.to_string().chars().count() + 1;
    if *used > 0 {
        // The answer with every number at its widest, and this match as the place to start again.
        let wide = usize::MAX;
        let mut worst = json!({ "results": [], "skipped": { "binary": wide, "ignored": wide, "build": wide }, "at_least_more": wide });
        worst["start_from"] = json!({ "path": path, "line": wide });
        worst["closing"] = json!(closing_line(cap, wide, path, wide));
        if *used + size + worst.to_string().chars().count() > cap {
            *cut = Some((path.to_string(), line));
            *more = 1;
            return (true, true);
        }
    }
    *used += size;
    (true, false)
}

/// The folder a list or a search starts from, checked as a read is (`guard::check_folder`). A folder in the root that
/// the Guard keeps gives nothing, as a folder the read set does not reach gives nothing, and is not refused: so a
/// Runner learns no more of it than of a folder it cannot see. Anywhere else a folder kept is refused.
fn folder(l: &Limits, given: &str) -> Result<Option<(PathBuf, Option<String>)>, Refusal> {
    match guard::check_folder(l, given) {
        Ok(found) => Ok(Some(found)),
        Err(_) if guard::exact(&l.root, given).is_ok() => Ok(None),
        Err(r) => Err(r),
    }
}

/// Whether a .gitignore of a folder on the way names a place; the nearest list that says anything decides, as in git.
fn ignored(lists: &[Arc<Gitignore>], p: &Path, dir: bool) -> bool {
    for list in lists.iter().rev() {
        match list.matched(p, dir) {
            Match::Ignore(_) => return true,
            Match::Whitelist(_) => return false,
            Match::None => {}
        }
    }
    false
}

/// What a file says as text, or nothing where it is binary: a zero byte in its first 8 KB, as git has it. A file that
/// begins with a UTF-16 byte-order mark is read as UTF-16, so that the zero bytes it has are not taken for a binary's.
fn text_of(bytes: &[u8]) -> Option<String> {
    let units = |b: &[u8], big: bool| b.chunks_exact(2).map(|c| if big { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) }).collect::<Vec<u16>>();
    match bytes {
        [0xFF, 0xFE, rest @ ..] => Some(String::from_utf16_lossy(&units(rest, false))),
        [0xFE, 0xFF, rest @ ..] => Some(String::from_utf16_lossy(&units(rest, true))),
        _ if bytes[..bytes.len().min(8192)].contains(&0) => None,
        _ => Some(String::from_utf8_lossy(bytes).to_string()),
    }
}

/// A whole place as a Runner gives it: with no long-path prefix, so that the Guard takes it as a path from a drive.
fn as_given(p: &Path) -> String {
    p.to_string_lossy().trim_start_matches(r"\\?\").to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn orc_secret_is_made_once_kept_in_the_folder_and_read_again() {
        let dir = std::env::temp_dir().join(format!("cope-orc-secret-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let a = crate::seat::orc_secret(&dir).unwrap();
        assert_eq!(a.len(), 64);
        assert_eq!(crate::seat::orc_secret(&dir).unwrap(), a);
        assert_eq!(std::fs::read_to_string(dir.join("orc-secret")).unwrap().trim(), a);
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;
    use crate::gate::Session;
    use crate::guard::Grant;
    use crate::tools::tools;
    use std::process::Command;

    #[test]
    fn orc_secret_is_out_of_a_runners_reach_by_read_list_and_search() {
        let base = std::env::temp_dir().join(format!("cope-orc-secret-reach-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join(".cope").join("gate")).unwrap();
        fs::write(base.join(".cope").join("gate").join("orc-secret"), "the-orcs-secret-zq").unwrap();
        let l = Limits { root: fs::canonicalize(&base).unwrap(), read: vec!["src/**".into()], write: vec![], grants: Vec::<Grant>::new(), read_only: vec![], never_read: vec![] };
        let refused = |name: &str, args: Value| match file_call(&l, Path::new("."), &Value::Null, name, &args) {
            Err(Ok(_)) => true,
            Ok(v) => { assert!(!v.to_string().contains("zq") && !v.to_string().contains("orc-secret"), "{name} showed the secret: {v}"); false }
            Err(Err(_)) => false,
        };
        assert!(refused("read", json!({ "path": ".cope/gate/orc-secret" })));
        // A list shows only what is in the read set, so the folder gives nothing: no entry, and no name of the secret.
        match file_call(&l, Path::new("."), &Value::Null, "list", &json!({ "path": ".cope/gate" })) {
            Err(Ok(_)) => {}
            Ok(v) => assert_eq!(v, json!({ "entries": [] })),
            Err(Err(e)) => panic!("list failed: {e}"),
        }
        // A search gives the same as a text found nowhere.
        match file_call(&l, Path::new("."), &Value::Null, "search", &json!({ "path": ".cope/gate", "query": "zq", "kind": "content" })) {
            Err(Ok(_)) => {}
            Ok(v) => assert_eq!(v["results"], json!([])),
            Err(Err(e)) => panic!("search failed: {e}"),
        }
        let _ = fs::remove_dir_all(&base);
    }

    fn limits(name: &str) -> (PathBuf, Limits) {
        let base = std::env::temp_dir().join(format!("cope-search-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("root/src")).unwrap();
        fs::create_dir_all(base.join("root/private")).unwrap();
        fs::create_dir_all(base.join("root/.cope")).unwrap();
        fs::create_dir_all(base.join("outside")).unwrap();
        fs::write(base.join("root/src/alpha.txt"), "first line\nthe needle is here\n").unwrap();
        fs::write(base.join("root/private/hidden.txt"), "zebra-only-outside").unwrap();
        fs::write(base.join("root/.cope/kept.txt"), "needle in cope").unwrap();
        fs::write(base.join("outside/far.txt"), "needle far away").unwrap();
        let root = fs::canonicalize(base.join("root")).unwrap();
        let outside = fs::canonicalize(base.join("outside")).unwrap();
        let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(root.join("src/out")).arg(&outside).output();
        assert!(made.map(|o| o.status.success()).unwrap_or(false), "could not make a junction");
        let l = Limits { root, read: vec!["src/**".into()], write: vec![], grants: Vec::<Grant>::new(), read_only: vec![], never_read: vec![] };
        (base, l)
    }

    fn found(l: &Limits, args: Value) -> Value {
        // These tests are of the results; the counts of what was skipped are tested in search_skip_counts.
        let mut v = file_call(l, Path::new("."), &Value::Null, "search", &args).unwrap_or_else(|_| panic!("search refused"));
        v.as_object_mut().unwrap().remove("skipped");
        v
    }

    #[test]
    fn search_text_only_outside_the_read_set_gives_the_same_as_text_nowhere() {
        let (_b, l) = limits("outside");
        let a = found(&l, json!({ "query": "zebra-only-outside", "kind": "content" }));
        let b = found(&l, json!({ "query": "text-that-exists-nowhere", "kind": "content" }));
        assert_eq!(a, b);
        assert_eq!(a, json!({ "results": [] }));
        let n = found(&l, json!({ "query": "hidden", "kind": "name" }));
        assert_eq!(n, json!({ "results": [] }));
        let k = found(&l, json!({ "query": "needle in cope", "kind": "content" }));
        assert_eq!(k, json!({ "results": [] }));
    }

    #[test]
    fn search_finds_by_name_and_by_content_inside_the_read_set() {
        let (_b, l) = limits("inside");
        assert_eq!(found(&l, json!({ "query": "alph", "kind": "name" })), json!({ "results": [{ "path": "src/alpha.txt" }] }));
        assert_eq!(
            found(&l, json!({ "path": "src", "query": "needle", "kind": "content" })),
            json!({ "results": [{ "path": "src/alpha.txt", "line": 2, "text": "the needle is here" }] })
        );
    }

    #[test]
    fn search_does_not_return_a_file_reached_through_a_junction_leading_outside() {
        let (_b, l) = limits("junction");
        assert_eq!(found(&l, json!({ "query": "far", "kind": "name" })), json!({ "results": [] }));
        let c = found(&l, json!({ "query": "far away", "kind": "content" }));
        assert_eq!(c, json!({ "results": [] }));
        // Asked for directly, by the junction's own path, nothing comes back either.
        let d = file_call(&l, Path::new("."), &Value::Null, "search", &json!({ "path": "src/out", "query": "far", "kind": "content" }));
        assert!(!matches!(d, Ok(ref v) if v["results"].as_array().map(|r| !r.is_empty()).unwrap_or(false)));
    }

    fn repo(name: &str) -> Limits {
        let base = std::env::temp_dir().join(format!("cope-history-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("src")).unwrap();
        fs::create_dir_all(base.join("private")).unwrap();
        let g = |args: &[&str]| {
            let o = Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"]).args(args).current_dir(&base).output().unwrap();
            assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
        };
        g(&["init", "-q"]);
        fs::write(base.join("src/inside.txt"), "inside v1\n").unwrap();
        fs::write(base.join("private/zzout.txt"), "outside v1\n").unwrap();
        g(&["add", "."]);
        g(&["commit", "-q", "-m", "first"]);
        fs::write(base.join("src/inside.txt"), "inside v2\n").unwrap();
        fs::write(base.join("private/zzout.txt"), "outside v2\n").unwrap();
        g(&["add", "."]);
        g(&["commit", "-q", "-m", "second"]);
        fs::write(base.join("private/zzout.txt"), "outside v3\n").unwrap();
        g(&["add", "."]);
        g(&["commit", "-q", "-m", "third"]);
        Limits { root: fs::canonicalize(&base).unwrap(), read: vec!["src/**".into()], write: vec![], grants: Vec::<Grant>::new(), read_only: vec![], never_read: vec![] }
    }

    fn hist(l: &Limits, args: Value) -> Outcome {
        file_call(l, Path::new("."), &Value::Null, "history", &args)
    }

    #[test]
    fn history_log_and_diff_show_only_files_in_the_read_set_and_leave_no_trace_of_the_rest() {
        let l = repo("hidden");
        let log = hist(&l, json!({ "kind": "log" })).unwrap_or_else(|_| panic!("refused")).to_string();
        assert!(log.contains("src/inside.txt") && log.contains("second") && log.contains("first"));
        assert!(!log.contains("zzout") && !log.contains("private") && !log.contains("third"), "{log}");
        let diff = hist(&l, json!({ "kind": "diff", "from": "HEAD~2", "to": "HEAD" })).unwrap_or_else(|_| panic!("refused")).to_string();
        assert!(diff.contains("inside v2"));
        assert!(!diff.contains("zzout") && !diff.contains("private") && !diff.contains("outside"), "{diff}");
    }

    #[test]
    fn history_returns_a_past_version_of_a_file_in_the_read_set() {
        let l = repo("past");
        let v = hist(&l, json!({ "kind": "file", "path": "src/inside.txt", "rev": "HEAD~2" })).unwrap_or_else(|_| panic!("refused"));
        assert_eq!(v, json!({ "content": "inside v1\n" }));
    }

    #[test]
    fn history_refuses_a_past_version_of_a_file_outside_the_read_set() {
        let l = repo("outsidefile");
        let r = hist(&l, json!({ "kind": "file", "path": "private/zzout.txt", "rev": "HEAD~2" }));
        assert!(matches!(r, Err(Ok(_))));
    }

    #[test]
    fn history_refuses_a_revision_that_begins_with_a_dash() {
        let l = repo("dash");
        for args in [
            json!({ "kind": "log", "rev": "--all" }),
            json!({ "kind": "file", "path": "src/inside.txt", "rev": "--output=x" }),
            json!({ "kind": "diff", "from": "-p", "to": "HEAD" }),
            json!({ "kind": "diff", "from": "HEAD", "to": "--stat" }),
        ] {
            assert!(matches!(hist(&l, args.clone()), Err(Ok(_))), "{args}");
        }
    }

    // shows: profile:only-its-tools
    #[test]
    fn search_is_offered_to_a_role_that_asks_for_it_and_to_no_other() {
        let session = |asked: &[&str]| Session {
            tools: crate::playbook::BUILT.iter().filter(|t| asked.contains(*t)).map(|t| t.to_string()).collect(),
            ..Session::new("x", "x", Limits { root: PathBuf::new(), read: vec![], write: vec![], grants: vec![], read_only: vec![], never_read: vec![] })
        };
        let names = |s: &Session| tools(s).iter().map(|t| t["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert!(names(&session(&["read", "search"])).contains(&"search".to_string()));
        assert!(!names(&session(&["read"])).contains(&"search".to_string()));
    }
}
