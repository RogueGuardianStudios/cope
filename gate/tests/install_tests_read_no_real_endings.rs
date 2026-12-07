// The older install tests read no list of endings of the real machine. A call of `install::look_on` or
// `install::look_on_within` reads the list of the machine running the tests; a test hands the made-up machine's list
// to `install::look_on_with` instead. This file reads the text of the two older test files and fails while either
// still makes such a call. A name in a comment, or in a piece of text, is not a call.

use std::path::Path;

/// The files whose calls are read.
const FILES: [&str; 2] = ["tests/install_command.rs", "tests/install_plugin.rs"];

/// The calls that read the real machine's list of endings.
const CALLS: [&str; 2] = ["look_on", "look_on_within"];

/// The text of the code with every comment, piece of text and character taken out: what is left is what the code
/// calls.
fn code_only(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied();
        if c[i] == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if c[i] == '/' && next == Some('*') {
            let mut depth = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            out.push(' ');
        } else if c[i] == 'r' && (next == Some('"') || next == Some('#')) && (i == 0 || !is_name(c[i - 1])) {
            let mut j = i + 1;
            let mut hashes = 0;
            while c.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if c.get(j) != Some(&'"') {
                out.push(c[i]);
                i += 1;
                continue;
            }
            j += 1;
            loop {
                if j >= c.len() {
                    break;
                }
                if c[j] == '"' && (1..=hashes).all(|k| c.get(j + k) == Some(&'#')) {
                    j += 1 + hashes;
                    break;
                }
                j += 1;
            }
            i = j;
            out.push_str("\"\"");
        } else if c[i] == '"' {
            i += 1;
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            out.push_str("\"\"");
        } else if c[i] == '\'' && next == Some('\\') {
            i += 2;
            while i < c.len() && c[i] != '\'' {
                i += 1;
            }
            i += 1;
            out.push_str("' '");
        } else if c[i] == '\'' && c.get(i + 2) == Some(&'\'') {
            i += 3;
            out.push_str("' '");
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

fn is_name(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

/// The calls of the given names the code of a text makes, each by its name, in the order they come.
fn calls_in(text: &str) -> Vec<String> {
    let code: Vec<char> = code_only(text).chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < code.len() {
        if is_name(code[i]) && (i == 0 || !is_name(code[i - 1])) {
            let start = i;
            while i < code.len() && is_name(code[i]) {
                i += 1;
            }
            let name: String = code[start..i].iter().collect();
            let mut j = i;
            while j < code.len() && code[j].is_whitespace() {
                j += 1;
            }
            if code.get(j) == Some(&'(') && CALLS.contains(&name.as_str()) {
                found.push(name);
            }
        } else {
            i += 1;
        }
    }
    found
}

#[test]
fn a_call_is_found_and_a_name_in_a_comment_or_a_piece_of_text_is_not() {
    let text = r##"
        // i::look_on(&m.cope, &on, i::LIMIT) in a line comment
        /* i::look_on_within(a, b, c, d) in a block comment /* nested look_on( */ */
        /// look_on( in a comment of the code's own
        let said = "look_on(";
        let raw = r#"look_on_within("#;
        let quote = '"';
        let a = i::look_on_with(&m.cope, &on, &endings(), i::LIMIT, i::HOST_LIMIT);
        let b = i::look_on (&m.cope, &on, i::LIMIT);
        let c = i::look_on_within(&m.cope, &on, i::LIMIT, i::HOST_LIMIT);
        let d = not_look_on(x);
    "##;
    assert_eq!(calls_in(text), vec!["look_on".to_string(), "look_on_within".to_string()]);
    assert_eq!(calls_in("// look_on(\nlet a = \"look_on_within(\";"), Vec::<String>::new());
}

#[test]
fn the_older_install_tests_call_neither_look_on_nor_look_on_within() {
    let gate = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in FILES {
        let text = std::fs::read_to_string(gate.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        let calls = calls_in(&text);
        assert!(
            calls.is_empty(),
            "{file} still calls {calls:?}, which read the real machine's list of endings: call install::look_on_with with common::machine::endings()"
        );
    }
}
