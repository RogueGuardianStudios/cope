//! What uses what: for each file of a project's work, the other files of the project it depends on.
//!
//! This is a fact read from the code, and no agent's reading of it. How a file says what it uses differs by kind
//! of work, so a WorkBook says how in its index: `finds_uses: c-include` for a file that names what it uses with
//! `#include`, `finds_uses: python-import` for one that uses Python's `import`, and `finds_uses: es-import` for a
//! TypeScript or JavaScript file, which names a module in `import`, `export ... from` or `require`. A file no
//! WorkBook covers is not read, and is said. What a file names that is not in the project, such as a system
//! header or an installed package, is counted and not followed.
//!
//! The reading is of the text and not of a build, so it is the same on any machine and needs nothing installed.
//! It does not see what is decided only when the code runs: a name built from a string, or a file found through
//! configuration. Those are not edges here, and nothing may be called unused on the strength of this alone.

use crate::guidance::Unit;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::Path;

/// What reading a project's files for their uses found.
#[derive(Default)]
pub struct Found {
    /// Each pair is a file and a file of the project it uses, as paths from the root of the work.
    pub edges: Vec<(String, String)>,
    /// What files name that is not in the project, each with how many times it was named.
    pub outside: BTreeMap<String, usize>,
    /// How many files were read.
    pub read: usize,
    /// Files no WorkBook says how to read.
    pub not_read: Vec<String>,
}

fn fits(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|p| crate::guard::glob(&p.to_lowercase(), &path.to_lowercase()))
}

/// How a file says what it uses: from the first WorkBook that covers it and says how.
fn way<'a>(on: &'a [(&Unit, String)], file: &str) -> Option<&'a str> {
    on.iter()
        .map(|(u, _)| *u)
        .find(|u| !u.finds_uses.is_empty() && (fits(&u.applies_to, file) || fits(&u.applies_to_too, file) || u.kinds.iter().any(|(p, _)| fits(std::slice::from_ref(p), file))))
        .map(|u| u.finds_uses.as_str())
}

/// Whether a file is one that is read for what it uses: code, of a kind of work some WorkBook says how to read.
pub fn is_read(on: &[(&Unit, String)], file: &str) -> bool {
    way(on, file).is_some()
}

/// A path with its `.` and `..` worked out. Nothing where it would leave the root.
fn tidy(path: &str) -> Option<String> {
    let mut out: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                out.pop()?;
            }
            p => out.push(p),
        }
    }
    Some(out.join("/"))
}

fn folder(file: &str) -> &str {
    file.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
}

/// The names a C or C++ file includes.
fn includes(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let rest = line.trim_start().strip_prefix('#')?.trim_start().strip_prefix("include")?.trim_start();
            let close = match rest.chars().next()? {
                '"' => '"',
                '<' => '>',
                _ => return None,
            };
            let rest = &rest[1..];
            Some(rest[..rest.find(close)?].trim().replace('\\', "/"))
        })
        .filter(|n| !n.is_empty())
        .collect()
}

/// The file of the project an included name means: one beside the file that includes it, or else the one whose
/// path ends with that name. Where several do, the shortest path is taken, so the answer is the same every time.
fn included<'a>(all: &'a BTreeSet<String>, lower: &BTreeMap<String, &'a String>, from: &str, name: &str) -> Option<&'a String> {
    let beside = tidy(&format!("{}/{name}", folder(from)));
    if let Some(f) = beside.as_deref().and_then(|b| lower.get(&b.to_lowercase())) {
        return Some(f);
    }
    let name = tidy(name)?.to_lowercase();
    let end = format!("/{name}");
    all.iter().filter(|f| f.to_lowercase() == name || f.to_lowercase().ends_with(&end)).min_by_key(|f| (f.len(), f.as_str()))
}

/// The modules a Python file imports, each as its dots before the name (for an import from the file's own
/// package) and the dotted name.
fn imports(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let split = |name: &str| {
        let name = name.trim();
        let dots = name.chars().take_while(|c| *c == '.').count();
        (dots, name[dots..].to_string())
    };
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("import ") {
            for name in rest.split(',') {
                let name = name.split(" as ").next().unwrap_or("").trim();
                if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.') {
                    out.push(split(name));
                }
            }
        } else if let Some(rest) = line.strip_prefix("from ") {
            let Some((module, names)) = rest.split_once(" import ") else { continue };
            let (dots, module) = split(module);
            if !module.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.') {
                continue;
            }
            out.push((dots, module.clone()));
            // What is imported from a package may be a module of it.
            for name in names.trim_matches(|c| c == '(' || c == ')').split(',') {
                let name = name.split(" as ").next().unwrap_or("").trim();
                if !name.is_empty() && name != "*" && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    out.push((dots, if module.is_empty() { name.to_string() } else { format!("{module}.{name}") }));
                }
            }
        }
    }
    out
}

/// The file of the project a Python module name means, looked for from the root of the work, from `src`, and for
/// an import from the file's own package, from that package.
fn imported<'a>(all: &'a BTreeSet<String>, from: &str, dots: usize, name: &str) -> Option<&'a String> {
    let path = name.replace('.', "/");
    let mut bases: Vec<String> = Vec::new();
    if dots > 0 {
        let mut base = folder(from).to_string();
        for _ in 1..dots {
            base = folder(&base).to_string();
        }
        bases.push(base);
    } else {
        bases.extend([String::new(), "src".to_string(), folder(from).to_string()]);
    }
    for base in bases {
        let at = |tail: &str| tidy(&format!("{base}/{tail}")).unwrap_or_default();
        let found = if path.is_empty() { all.get(&at("__init__.py")) } else { all.get(&at(&format!("{path}.py"))).or_else(|| all.get(&at(&format!("{path}/__init__.py")))) };
        if found.is_some() {
            return found;
        }
    }
    None
}

/// One piece of a TypeScript or JavaScript file's text, with its comments and the insides of its strings left out.
enum Piece {
    Word(String),
    /// A string literal in single or double quotes, closed on its own line.
    Text(String),
    Mark(char),
}

/// The pieces of a TypeScript or JavaScript file. What stands in a `//` comment or a `/* */` comment is no piece,
/// and a template is one mark, whatever it holds.
fn pieces(text: &str) -> Vec<Piece> {
    let c: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
            }
            quote @ ('"' | '\'') => {
                let mut said = String::new();
                let mut closed = false;
                i += 1;
                while i < c.len() && c[i] != '\n' {
                    if c[i] == quote {
                        closed = true;
                        i += 1;
                        break;
                    }
                    if c[i] == '\\' {
                        i += 1;
                    }
                    if let Some(ch) = c.get(i) {
                        said.push(*ch);
                    }
                    i += 1;
                }
                out.push(if closed { Piece::Text(said) } else { Piece::Mark(quote) });
            }
            '`' => {
                i += 1;
                while i < c.len() && c[i] != '`' {
                    i += if c[i] == '\\' { 2 } else { 1 };
                }
                i += 1;
                out.push(Piece::Mark('`'));
            }
            ch if ch.is_alphanumeric() || ch == '_' || ch == '$' => {
                let from = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '$') {
                    i += 1;
                }
                out.push(Piece::Word(c[from..i].iter().collect()));
            }
            ch if ch.is_whitespace() => i += 1,
            ch => {
                out.push(Piece::Mark(ch));
                i += 1;
            }
        }
    }
    out
}

/// The module names a TypeScript or JavaScript file gives as string literals: after `from` in an `import` or an
/// `export`, straight after `import`, and in `require("x")` and `import("x")`.
fn modules(text: &str) -> Vec<String> {
    let p = pieces(text);
    let word = |k: usize, w: &str| matches!(p.get(k), Some(Piece::Word(x)) if x == w);
    let mark = |k: usize, m: char| matches!(p.get(k), Some(Piece::Mark(x)) if *x == m);
    let said = |k: usize| match p.get(k) {
        Some(Piece::Text(s)) => Some(s.clone()),
        _ => None,
    };
    // The name after the `from` that ends the statement begun before `k`, where it has one.
    let from = |mut k: usize| -> Option<String> {
        let mut depth = 0usize;
        while k < p.len() {
            if mark(k, '{') {
                depth += 1;
            } else if mark(k, '}') {
                depth = depth.checked_sub(1)?;
            } else if mark(k, ';') || mark(k, '=') || mark(k, '(') || word(k, "import") || word(k, "export") {
                return None;
            } else if depth == 0 && word(k, "from") && said(k + 1).is_some() {
                return said(k + 1);
            }
            k += 1;
        }
        None
    };
    let mut out = Vec::new();
    for k in 0..p.len() {
        if k > 0 && mark(k - 1, '.') {
            continue;
        }
        let called = || if mark(k + 1, '(') && mark(k + 3, ')') { said(k + 2) } else { None };
        let name = if word(k, "require") {
            called()
        } else if word(k, "import") {
            if mark(k + 1, '.') { None } else { said(k + 1).or_else(called).or_else(|| from(k + 1)) }
        } else if word(k, "export") {
            let at = if word(k + 1, "type") { k + 2 } else { k + 1 };
            if mark(at, '*') || mark(at, '{') { from(at) } else { None }
        } else {
            None
        };
        out.extend(name.filter(|n| !n.is_empty()));
    }
    out
}

/// The endings a module's file may have that its name leaves out, in the order they are tried.
const MODULE_ENDINGS: [&str; 9] = [".ts", ".tsx", ".mts", ".cts", ".d.ts", ".js", ".jsx", ".mjs", ".cjs"];

/// The file of the project a relative module name means, looked for from the folder of the file that names it:
/// the path as written; the path with an ending added; where it is written with a JavaScript ending, the same
/// path with a TypeScript one; the path as a folder holding an `index`. Nothing where the path would leave the
/// root of the work.
fn module_file<'a>(all: &'a BTreeSet<String>, from: &str, name: &str) -> Option<&'a String> {
    let path = tidy(&format!("{}/{name}", folder(from)))?;
    if let Some(found) = all.get(&path) {
        return Some(found);
    }
    if let Some(found) = MODULE_ENDINGS.iter().find_map(|e| all.get(&format!("{path}{e}"))) {
        return Some(found);
    }
    if let Some(stem) = [".js", ".jsx", ".mjs", ".cjs"].iter().find_map(|e| path.strip_suffix(e)) {
        if let Some(found) = [".ts", ".tsx", ".mts", ".cts", ".d.ts"].iter().find_map(|e| all.get(&format!("{stem}{e}"))) {
            return Some(found);
        }
    }
    MODULE_ENDINGS.iter().find_map(|e| all.get(&tidy(&format!("{path}/index{e}"))?))
}

/// The package a module name that is not relative is counted under: the text before its first `/`, or before
/// its second where it begins with `@`. A name with a scheme, such as `node:fs`, is so kept whole.
fn package(name: &str) -> String {
    let parts = if name.starts_with('@') { 2 } else { 1 };
    name.split('/').take(parts).collect::<Vec<_>>().join("/")
}

// carries out: librarian:reads-what-uses-what
/// Read every file of a project's work for what it uses. `root` is where the work is kept, `files` are its files
/// as paths from there, and `on` are the WorkBooks the project stands on.
pub fn of(root: &Path, files: &[String], on: &[(&Unit, String)]) -> Found {
    let all: BTreeSet<String> = files.iter().cloned().collect();
    let lower: BTreeMap<String, &String> = all.iter().map(|f| (f.to_lowercase(), f)).collect();
    let mut found = Found::default();
    let mut edges: BTreeSet<(String, String)> = BTreeSet::new();
    for file in &all {
        let Some(way) = way(on, file) else {
            found.not_read.push(file.clone());
            continue;
        };
        let Ok(bytes) = fs::read(root.join(file)) else {
            found.not_read.push(file.clone());
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        found.read += 1;
        let mut seen = HashSet::new();
        match way {
            "c-include" => {
                for name in includes(&text) {
                    match included(&all, &lower, file, &name) {
                        Some(to) if to != file => {
                            edges.insert((file.clone(), to.clone()));
                        }
                        Some(_) => {}
                        None => {
                            if seen.insert(name.clone()) {
                                *found.outside.entry(name).or_default() += 1;
                            }
                        }
                    }
                }
            }
            "python-import" => {
                let named = imports(&text);
                // A name is outside the project only if neither it nor the package it is in is found there.
                for (dots, name) in &named {
                    match imported(&all, file, *dots, name) {
                        Some(to) if to != file => {
                            edges.insert((file.clone(), to.clone()));
                        }
                        Some(_) => {}
                        None => {
                            let top = name.split('.').next().unwrap_or("").to_string();
                            let package_found = named.iter().any(|(d, n)| d == dots && n != name && name.starts_with(&format!("{n}.")) && imported(&all, file, *d, n).is_some());
                            if *dots == 0 && !top.is_empty() && !package_found && imported(&all, file, 0, &top).is_none() && seen.insert(top.clone()) {
                                *found.outside.entry(top).or_default() += 1;
                            }
                        }
                    }
                }
            }
            "es-import" => {
                for name in modules(&text) {
                    if name == "." || name == ".." || name.starts_with("./") || name.starts_with("../") {
                        // A relative name means a file of the project, or nothing: it is never outside.
                        if let Some(to) = module_file(&all, file, &name).filter(|to| *to != file) {
                            edges.insert((file.clone(), to.clone()));
                        }
                    } else {
                        let package = package(&name);
                        if !package.is_empty() && seen.insert(package.clone()) {
                            *found.outside.entry(package).or_default() += 1;
                        }
                    }
                }
            }
            _ => found.not_read.push(file.clone()),
        }
    }
    found.edges = edges.into_iter().collect();
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn unit(name: &str, applies_to: &[&str], way: &str) -> Unit {
        Unit {
            name: name.into(), kind: "workbook".into(), version: "1".into(), subject: String::new(), applies_to: applies_to.iter().map(|s| s.to_string()).collect(), applies_to_too: Vec::new(),
            kinds: Vec::new(), finds_uses: way.into(), finds_things: String::new(), dir: PathBuf::new(), index: String::new(), entries: Vec::new(), when_writing: Vec::new(), when_a_command_fails: Vec::new(),
            sets_aside: Vec::new(), layer: "shipped".into(), source: "a test".into(), taken_from: serde_json::Value::Null, unit_hash: String::new(),
        }
    }
    fn work(name: &str, files: &[(&str, &str)]) -> (PathBuf, Vec<String>) {
        let root = std::env::temp_dir().join(format!("cope-uses-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let at = root.join(path);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        }
        (root, files.iter().map(|(p, _)| p.to_string()).collect())
    }
    fn pairs(found: &Found) -> Vec<(&str, &str)> {
        found.edges.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect()
    }

    // shows: librarian:reads-what-uses-what
    #[test]
    fn a_c_file_uses_the_project_files_it_includes_and_what_is_outside_is_counted() {
        let (root, files) = work("c", &[
            ("include/box2d/b2_body.h", "#include \"b2_math.h\"\n#include <cstdint>\n"),
            ("include/box2d/b2_math.h", "#pragma once\n"),
            ("src/dynamics/b2_body.cpp", "#include \"box2d/b2_body.h\"\n  #  include \"b2_island.h\"\n#include <new>\n// not an include: \"box2d/b2_math.h\"\n#include <box2d/b2_math.h>\n"),
            ("src/dynamics/b2_island.h", "#include \"../common/b2_timer.h\"\n#include \"gone.h\"\n"),
            ("src/common/b2_timer.h", ""),
            ("README.md", "#include \"src/common/b2_timer.h\"\n"),
        ]);
        let cpp = unit("cpp", &["**/*.cpp", "**/*.h"], "c-include");
        let found = of(&root, &files, &[(&cpp, String::new())]);
        assert_eq!(pairs(&found), [
            ("include/box2d/b2_body.h", "include/box2d/b2_math.h"),
            ("src/dynamics/b2_body.cpp", "include/box2d/b2_body.h"),
            ("src/dynamics/b2_body.cpp", "include/box2d/b2_math.h"),
            ("src/dynamics/b2_body.cpp", "src/dynamics/b2_island.h"),
            ("src/dynamics/b2_island.h", "src/common/b2_timer.h"),
        ]);
        assert_eq!(found.outside, BTreeMap::from([("cstdint".to_string(), 1), ("gone.h".to_string(), 1), ("new".to_string(), 1)]));
        assert_eq!(found.read, 5);
        assert_eq!(found.not_read, ["README.md"], "no WorkBook says how a file of that kind names what it uses");
        let _ = fs::remove_dir_all(&root);
    }

    // shows: librarian:reads-what-uses-what
    #[test]
    fn a_python_file_uses_the_project_modules_it_imports() {
        let (root, files) = work("py", &[
            ("todo.py", "import json, sys\nimport store\nfrom tasks.rules import next_number\nfrom tasks import rules as r, missing\n"),
            ("store.py", "import os.path\n"),
            ("tasks/__init__.py", ""),
            ("tasks/rules.py", "from . import helpers\nfrom .helpers import pad\nfrom ..store import load\n"),
            ("tasks/helpers.py", "def pad(): pass\n"),
            ("tests/test_todo.py", "import unittest\nimport todo\n"),
        ]);
        let python = unit("python", &["**/*.py"], "python-import");
        let found = of(&root, &files, &[(&python, String::new())]);
        assert_eq!(pairs(&found), [
            ("tasks/rules.py", "store.py"),
            ("tasks/rules.py", "tasks/__init__.py"),
            ("tasks/rules.py", "tasks/helpers.py"),
            ("tests/test_todo.py", "todo.py"),
            ("todo.py", "store.py"),
            ("todo.py", "tasks/__init__.py"),
            ("todo.py", "tasks/rules.py"),
        ]);
        assert_eq!(found.outside.keys().collect::<Vec<_>>(), ["json", "os", "sys", "unittest"]);
        let _ = fs::remove_dir_all(&root);
    }

    /// A made-up project of TypeScript and JavaScript files, read the `es-import` way.
    fn es(name: &str, files: &[(&str, &str)]) -> Found {
        let (root, files) = work(&format!("es-{name}"), files);
        let book = unit("typescript", &["**/*.ts", "**/*.tsx", "**/*.mts", "**/*.cts", "**/*.js", "**/*.jsx", "**/*.mjs", "**/*.cjs", "**/*.json"], "es-import");
        let found = of(&root, &files, &[(&book, String::new())]);
        let _ = fs::remove_dir_all(&root);
        found
    }
    /// What one file with this text names that is outside the project.
    fn names(name: &str, text: &str) -> Vec<String> {
        let found = es(name, &[("src/a.ts", text)]);
        assert_eq!((found.read, found.not_read.len()), (1, 0), "the file is read");
        assert_eq!(found.edges, [], "nothing of the project is named");
        found.outside.keys().cloned().collect()
    }

    // T1: each of the six forms.
    #[test]
    fn es_uses_import_from_with_either_quote() {
        assert_eq!(names("from", "import one from \"pkg-one\";\nimport { two, three as four } from 'pkg-two'\nimport * as five from \"pkg-five\";\nimport six, { seven } from 'pkg-six';\n"), ["pkg-five", "pkg-one", "pkg-six", "pkg-two"]);
    }
    #[test]
    fn es_uses_import_of_a_bare_string() {
        assert_eq!(names("bare", "import \"pkg-side\";\nimport 'pkg-effect'\n"), ["pkg-effect", "pkg-side"]);
    }
    #[test]
    fn es_uses_export_from_and_export_star_from() {
        assert_eq!(names("export", "export { a, b as c } from \"pkg-named\";\nexport * from 'pkg-star';\nexport * as all from \"pkg-space\";\nexport type { T } from 'pkg-types';\nexport const from = \"pkg-not-this\";\nexport function f() { return \"pkg-nor-this\"; }\n"), ["pkg-named", "pkg-space", "pkg-star", "pkg-types"]);
    }
    #[test]
    fn es_uses_import_equals_require() {
        assert_eq!(names("import-require", "import fs = require(\"pkg-old\");\n"), ["pkg-old"]);
    }
    #[test]
    fn es_uses_require() {
        assert_eq!(names("require", "const a = require('pkg-a');\nconst { b } = require(\"pkg-b\");\n"), ["pkg-a", "pkg-b"]);
    }
    #[test]
    fn es_uses_import_called_with_a_string() {
        assert_eq!(names("dynamic", "const a = await import(\"pkg-lazy\");\nimport('pkg-then').then(run);\n"), ["pkg-lazy", "pkg-then"]);
    }
    #[test]
    fn es_uses_a_from_on_a_later_line_than_its_import() {
        assert_eq!(names("later", "import {\n  a,\n  b,\n}\n  from \"pkg-later\";\nexport {\n  c,\n} from\n  'pkg-later-still';\n"), ["pkg-later", "pkg-later-still"]);
    }
    #[test]
    fn es_uses_import_type() {
        assert_eq!(names("type", "import type { T } from \"pkg-type\";\nimport type U from 'pkg-default-type';\nimport { type V } from \"pkg-inline-type\";\n"), ["pkg-default-type", "pkg-inline-type", "pkg-type"]);
    }
    #[test]
    fn es_uses_nothing_named_only_in_a_line_comment() {
        assert_eq!(names("line-comment", "// import a from \"pkg-commented\";\nimport b from \"pkg-real\"; // require(\"pkg-trailing\")\n  // import(\"pkg-lazy\")\n"), ["pkg-real"]);
    }
    #[test]
    fn es_uses_nothing_named_only_in_a_block_comment() {
        assert_eq!(names("block-comment", "/* import a from \"pkg-commented\"; */\n/**\n * import \"pkg-doc\";\n * require('pkg-doc-two')\n */\nimport b /* from \"pkg-inside\" */ from \"pkg-real\";\n"), ["pkg-real"]);
    }
    #[test]
    fn es_uses_does_not_read_a_template_or_a_variable() {
        assert_eq!(names("built", "const a = require(name);\nconst b = import(`pkg-${name}`);\nconst c = import(`pkg-template`);\nconst d = require(\"pkg-\" + name);\nconst e = \"import x from 'pkg-in-a-string'\";\n"), [] as [&str; 0]);
    }

    /// The edges of a made-up project whose `src/a.ts` holds this text beside these other files, and what it
    /// counted as outside.
    fn edges(name: &str, text: &str, others: &[&str]) -> (Vec<(String, String)>, Vec<String>) {
        let mut files = vec![("src/a.ts", text)];
        files.extend(others.iter().map(|o| (*o, "")));
        let found = es(name, &files);
        (found.edges.clone(), found.outside.keys().cloned().collect())
    }
    fn to(name: &str, text: &str, others: &[&str]) -> Vec<String> {
        let (edges, outside) = edges(name, text, others);
        assert_eq!(outside, [] as [&str; 0], "a relative name is never counted as outside");
        edges.into_iter().map(|(from, to)| { assert_eq!(from, "src/a.ts"); to }).collect()
    }

    // T2: the order a relative name is looked for in.
    #[test]
    fn es_uses_a_relative_name_from_the_folder_of_the_file_that_names_it() {
        let found = es("folder", &[("src/app/main.ts", "import { a } from \"./a\";\nimport { b } from '../lib/b';\n"), ("src/app/a.ts", ""), ("src/lib/b.ts", ""), ("a.ts", ""), ("src/a.ts", ""), ("lib/b.ts", "")]);
        assert_eq!(pairs(&found), [("src/app/main.ts", "src/app/a.ts"), ("src/app/main.ts", "src/lib/b.ts")]);
    }
    #[test]
    fn es_uses_the_path_as_written_before_the_path_with_an_ending_added() {
        assert_eq!(to("written", "import data from \"./data.json\";\nimport \"./b.js\";\n", &["src/data.json", "src/data.json.ts", "src/b.js", "src/b.js.ts", "src/b.ts"]), ["src/b.js", "src/data.json"]);
    }
    #[test]
    fn es_uses_the_path_with_each_ending_added() {
        for ending in [".ts", ".tsx", ".mts", ".cts", ".d.ts", ".js", ".jsx", ".mjs", ".cjs"] {
            let other = format!("src/b{ending}");
            assert_eq!(to("each-ending", "import b from \"./b\";\n", &[&other]), [other.clone()]);
        }
    }
    #[test]
    fn es_uses_the_endings_in_their_order_where_two_would_fit() {
        let order = [".ts", ".tsx", ".mts", ".cts", ".d.ts", ".js", ".jsx", ".mjs", ".cjs"];
        for pair in order.windows(2) {
            let (first, second) = (format!("src/b{}", pair[0]), format!("src/b{}", pair[1]));
            assert_eq!(to("ending-order", "import b from \"./b\";\n", &[&second, &first]), [first.clone()]);
        }
    }
    #[test]
    fn es_uses_an_added_ending_before_a_folder_with_an_index() {
        assert_eq!(to("ending-before-index", "import b from \"./b\";\n", &["src/b/index.ts", "src/b.cjs"]), ["src/b.cjs"]);
    }
    #[test]
    fn es_uses_the_typescript_file_a_javascript_ending_stands_for() {
        assert_eq!(to("js-ts", "import \"./b.js\";\n", &["src/b.ts"]), ["src/b.ts"]);
        assert_eq!(to("js-tsx", "import \"./b.js\";\n", &["src/b.tsx"]), ["src/b.tsx"]);
        assert_eq!(to("js-dts", "import \"./b.js\";\n", &["src/b.d.ts"]), ["src/b.d.ts"]);
        assert_eq!(to("jsx-tsx", "import \"./b.jsx\";\n", &["src/b.tsx"]), ["src/b.tsx"]);
        assert_eq!(to("mjs-mts", "import \"./b.mjs\";\n", &["src/b.mts"]), ["src/b.mts"]);
        assert_eq!(to("cjs-cts", "import \"./b.cjs\";\n", &["src/b.cts"]), ["src/b.cts"]);
        assert_eq!(to("js-order", "import \"./b.js\";\n", &["src/b.d.ts", "src/b.cts", "src/b.ts"]), ["src/b.ts"]);
        assert_eq!(to("not-js", "import \"./b.css\";\n", &["src/b.ts"]), [] as [&str; 0], "only a JavaScript ending stands for a TypeScript one");
    }
    #[test]
    fn es_uses_an_added_ending_before_the_typescript_file_a_javascript_ending_stands_for() {
        assert_eq!(to("added-before-swapped", "import \"./b.js\";\n", &["src/b.ts", "src/b.js.ts"]), ["src/b.js.ts"]);
    }
    #[test]
    fn es_uses_the_typescript_file_before_a_folder_with_an_index() {
        assert_eq!(to("swapped-before-index", "import \"./b.js\";\n", &["src/b.js/index.ts", "src/b.ts"]), ["src/b.ts"]);
    }
    #[test]
    fn es_uses_a_folder_by_its_index() {
        assert_eq!(to("index", "import b from \"./b\";\nimport c from '../c';\n", &["src/b/index.tsx", "c/index.js"]), ["c/index.js", "src/b/index.tsx"]);
        assert_eq!(to("index-order", "import b from \"./b\";\n", &["src/b/index.js", "src/b/index.ts"]), ["src/b/index.ts"]);
        assert_eq!(to("index-dot", "import here from \".\";\n", &["src/index.ts", "index.ts"]), ["src/index.ts"], "a bare dot is the file's own folder");
    }
    #[test]
    fn es_uses_no_file_by_itself() {
        assert_eq!(to("self", "import { a } from \"./a\";\nimport \"./a.ts\";\nimport \"./a.js\";\n", &[]), [] as [&str; 0]);
    }
    #[test]
    fn es_uses_one_edge_for_a_pair_named_twice() {
        assert_eq!(to("twice", "import { b } from \"./b\";\nimport type { B } from './b.js';\nexport * from \"./b.ts\";\nconst again = require('./b');\n", &["src/b.ts"]), ["src/b.ts"]);
    }
    #[test]
    fn es_uses_no_edge_and_nothing_outside_for_a_relative_name_found_nowhere() {
        assert_eq!(edges("nowhere", "import gone from \"./gone\";\nimport \"../also/gone.js\";\n", &["src/b.ts"]), (vec![], vec![]));
    }
    #[test]
    fn es_uses_no_edge_for_a_path_that_would_leave_the_root() {
        assert_eq!(edges("leaves", "import b from \"../../src/b\";\nimport c from '../../c';\n", &["src/b.ts", "c.ts"]), (vec![], vec![]));
        assert_eq!(to("stays", "import c from '../c';\n", &["src/b.ts", "c.ts"]), ["c.ts"], "the same file is found by a path that stays inside");
    }

    // T3: any other name is outside the project, counted under its package.
    #[test]
    fn es_uses_counts_a_bare_name_under_the_text_before_the_first_slash() {
        assert_eq!(names("bare-name", "import React from \"react\";\nimport fp from 'lodash/fp/get';\n"), ["lodash", "react"]);
    }
    #[test]
    fn es_uses_counts_a_scoped_name_under_its_scope_and_package() {
        assert_eq!(names("scoped", "import { x } from \"@scope/pkg/sub/deep\";\nimport y from '@other/thing';\n"), ["@other/thing", "@scope/pkg"]);
    }
    #[test]
    fn es_uses_keeps_a_name_with_a_scheme_whole_up_to_the_first_slash() {
        assert_eq!(names("scheme", "import fs from \"node:fs\";\nimport { readFile } from 'node:fs/promises';\nimport path from \"node:path\";\n"), ["node:fs", "node:path"]);
    }
    #[test]
    fn es_uses_counts_a_name_through_a_path_alias_as_outside() {
        assert_eq!(names("alias", "import { Button } from \"@/components/button\";\nimport util from '~/util';\n"), ["@/components", "~"]);
    }
    #[test]
    fn es_uses_counts_a_package_once_for_each_file_that_names_it() {
        let found = es("once", &[
            ("src/a.ts", "import React from \"react\";\nimport { jsx } from 'react/jsx-runtime';\nconst again = require(\"react\");\nimport fs from 'node:fs';\n"),
            ("src/b.tsx", "import React from 'react';\nimport \"./a\";\n"),
            ("src/c.js", "export * from \"node:fs/promises\";\n"),
        ]);
        assert_eq!(found.outside, BTreeMap::from([("node:fs".to_string(), 2), ("react".to_string(), 2)]));
        assert_eq!(pairs(&found), [("src/b.tsx", "src/a.ts")]);
    }
}
