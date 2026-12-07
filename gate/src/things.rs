//! What the code declares: the types a project's files name, and what each says it is a kind of.
//!
//! This is a fact about the code, read from the text of each file with no build and no agent. How a type is
//! declared depends on the kind of work, so a WorkBook says how in its index: `finds_things: cpp-types` for C and
//! C++, `finds_things: python-classes` for Python. Those two ways are built. Where a WorkBook names none, the
//! file is not read for what it declares.
//!
//! It is a reading of the text and not a compiler's. It sees a class, a struct, a union or an enum where one is
//! declared with its body, and the types it names as its bases. It does not see a function, what calls what, or a
//! type made by a macro or a template alias.

use crate::guidance::Unit;
use std::fs;
use std::path::Path;

pub struct Thing {
    pub file: String,
    pub line: usize,
    /// class, struct, union or enum.
    pub what: String,
    pub name: String,
    /// The types it says it is a kind of: its bases.
    pub is_a: Vec<String>,
}

/// The way a file's declarations are read, by the first WorkBook the project stands on that applies to the file
/// and names one.
fn way<'a>(on: &'a [(&Unit, String)], file: &str) -> Option<&'a str> {
    let fits = |patterns: &[String]| patterns.iter().any(|p| crate::guard::glob(&p.to_lowercase(), &file.to_lowercase()));
    on.iter().map(|(u, _)| *u).find(|u| !u.finds_things.is_empty() && (fits(&u.applies_to) || fits(&u.applies_to_too))).map(|u| u.finds_things.as_str())
}

fn is_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_') && !s.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// A name as a base is written: with no `public`, no `virtual`, no namespace and nothing in angle brackets.
fn base(text: &str) -> Option<String> {
    let text = text.split('<').next().unwrap_or("");
    let word = text.split_whitespace().filter(|w| !matches!(*w, "public" | "protected" | "private" | "virtual")).last()?;
    let word = word.rsplit("::").next().unwrap_or(word);
    is_name(word).then(|| word.to_string())
}

/// The types a C or C++ file declares with a body.
fn cpp(file: &str, text: &str) -> Vec<Thing> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        let line = raw.split("//").next().unwrap_or("").trim();
        let line = line.strip_prefix("typedef ").unwrap_or(line).trim();
        let (what, rest) = if let Some(r) = line.strip_prefix("enum class ") {
            ("enum", r)
        } else if let Some(r) = ["class ", "struct ", "union ", "enum "].iter().find_map(|k| line.strip_prefix(k).map(|r| (k.trim(), r))) {
            r
        } else {
            continue;
        };
        // What is before the body or the bases: the name, perhaps after a word in capitals that marks an export.
        let head_end = rest.find([':', '{', ';', '(', '=', ',', '>', ')', '*', '&']).unwrap_or(rest.len());
        let head = &rest[..head_end];
        let words: Vec<&str> = head.split_whitespace().filter(|w| *w != "final").collect();
        let Some(name) = words.last().copied().filter(|n| is_name(n)) else { continue };
        if words.len() > 2 || (words.len() == 2 && words[0].chars().any(|c| c.is_ascii_lowercase())) {
            continue;
        }
        // The rest of the declaration, up to its body. One that ends before a body opens declares nothing here.
        let mut tail = rest[head_end..].to_string();
        let mut next = i + 1;
        while !tail.contains('{') && !tail.contains(';') && next < lines.len() && next <= i + 6 {
            tail.push(' ');
            tail.push_str(lines[next].split("//").next().unwrap_or("").trim());
            next += 1;
        }
        let Some(open) = tail.find('{') else { continue };
        if tail.find(';').is_some_and(|semi| semi < open) || tail.starts_with(['(', '=', ',', '>', ')', '*', '&']) {
            continue;
        }
        let is_a = match tail[..open].trim().strip_prefix(':') {
            Some(bases) if what != "enum" && !bases.starts_with(':') => bases.split(',').filter_map(base).collect(),
            _ => Vec::new(),
        };
        out.push(Thing { file: file.to_string(), line: i + 1, what: what.to_string(), name: name.to_string(), is_a });
    }
    out
}

/// The classes a Python file declares.
fn python(file: &str, text: &str) -> Vec<Thing> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let Some(rest) = raw.trim_start().strip_prefix("class ") else { continue };
        let end = rest.find(['(', ':']).unwrap_or(rest.len());
        let name = rest[..end].trim();
        if !is_name(name) || !rest.contains(':') {
            continue;
        }
        let is_a = match rest[end..].strip_prefix('(').and_then(|r| r.split_once(')')) {
            Some((bases, _)) => bases.split(',').map(str::trim).filter(|b| !b.contains('=')).filter_map(|b| b.rsplit('.').next()).filter(|b| is_name(b) && *b != "object").map(String::from).collect(),
            None => Vec::new(),
        };
        out.push(Thing { file: file.to_string(), line: i + 1, what: "class".to_string(), name: name.to_string(), is_a });
    }
    out
}

// carries out: librarian:reads-what-is-declared
/// Read every file of a project's work for the types it declares. `root` is where the work is kept, `files` are
/// its files as paths from there, and `on` are the WorkBooks the project stands on.
pub fn of(root: &Path, files: &[String], on: &[(&Unit, String)]) -> Vec<Thing> {
    let mut out = Vec::new();
    let mut sorted: Vec<&String> = files.iter().collect();
    sorted.sort();
    for file in sorted {
        let Some(way) = way(on, file) else { continue };
        let Ok(bytes) = fs::read(root.join(file)) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        match way {
            "cpp-types" => out.extend(cpp(file, &text)),
            "python-classes" => out.extend(python(file, &text)),
            _ => {}
        }
    }
    out
}

/// The families among what is declared: each type that others say they are a kind of, with those others. A base
/// the project does not declare itself is still a family, and is marked as from outside by not being in `things`.
pub fn families(things: &[Thing]) -> Vec<(String, Vec<String>)> {
    let mut by_base: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = std::collections::BTreeMap::new();
    for t in things {
        for b in &t.is_a {
            by_base.entry(b.clone()).or_default().insert(t.name.clone());
        }
    }
    by_base.into_iter().map(|(b, kinds)| (b, kinds.into_iter().collect())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // shows: librarian:reads-what-is-declared
    #[test]
    fn the_types_a_file_declares_are_read_with_what_each_is_a_kind_of_and_a_mention_is_not_a_declaration() {
        let text = "class b2Body;\nstruct B2_API b2Vec2\n{\n  float x;\n};\n\n/// A circle.\nclass B2_API b2CircleShape : public b2Shape\n{\npublic:\n  b2Shape* Clone() const;\n};\nclass Both final : public A, private ns::B<int> {\n};\nenum class Kind { one, two };\nenum b2BodyType\n{\n  b2_staticBody = 0\n};\n  friend class b2World;\nstruct b2Body* Make(struct b2World* world);\ntypedef struct GLFWwindow GLFWwindow;\ntypedef struct _GLFWlibrary\n{\n  int x;\n} _GLFWlibrary;\n// class NotOne : public Nothing {\ntemplate <class T> void f(T t) { }\n";
        let found = cpp("a.h", text);
        let said: Vec<String> = found.iter().map(|t| format!("{} {} {}{}", t.line, t.what, t.name, if t.is_a.is_empty() { String::new() } else { format!(" is a {}", t.is_a.join(" and ")) })).collect();
        assert_eq!(said, ["2 struct b2Vec2", "8 class b2CircleShape is a b2Shape", "13 class Both is a A and B", "15 enum Kind", "16 enum b2BodyType", "23 struct _GLFWlibrary"]);
        let py = python("m.py", "class Animal:\n    pass\n\nclass Dog(Animal, metaclass=Meta):\n    class Inner(base.Thing): pass\nclassic = 1\n");
        let said: Vec<String> = py.iter().map(|t| format!("{} {}{}", t.line, t.name, if t.is_a.is_empty() { String::new() } else { format!(" is a {}", t.is_a.join(" and ")) })).collect();
        assert_eq!(said, ["1 Animal", "4 Dog is a Animal", "5 Inner is a Thing"]);
        // The families: each base with the kinds of it.
        assert_eq!(families(&found), [("A".to_string(), vec!["Both".to_string()]), ("B".to_string(), vec!["Both".to_string()]), ("b2Shape".to_string(), vec!["b2CircleShape".to_string()])]);
    }
}
