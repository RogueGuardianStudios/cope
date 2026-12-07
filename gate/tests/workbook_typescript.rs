//! The TypeScript WorkBook COPE ships, loaded from the repository's own `workbooks` folder the way the Gate finds
//! it for any project: beside the PlayBooks. A made-up project of TypeScript files is stood on it, its files are
//! read for what they use the way the facts and the code graph read them, and each of its kinds is given to an
//! example path.

use cope_gate::guidance::{self, Unit};
use cope_gate::{taxonomy, uses};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// A made-up project folder holding these files, and settings that name a PlayBook COPE ships, so that the Gate
/// finds the WorkBooks shipped beside it.
fn project(name: &str, files: &[(&str, &str)]) -> (PathBuf, Value) {
    let root = std::env::temp_dir().join(format!("cope-workbook-typescript-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in files {
        let at = root.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }
    let book = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("runner");
    (root, json!({ "playbook": book.to_string_lossy().replace('\\', "/") }))
}

fn typescript(units: &[Unit]) -> &Unit {
    units.iter().find(|u| u.name == "typescript").expect("COPE ships a WorkBook named typescript")
}

fn s(list: &[&str]) -> Vec<String> {
    list.iter().map(|x| x.to_string()).collect()
}

#[test]
fn the_typescript_workbook_loads_with_no_problem_said_and_says_how_its_files_are_read() {
    let (root, settings) = project("loads", &[("src/a.ts", "")]);
    let (units, said) = guidance::units(&root, &settings).expect("the WorkBooks COPE ships load");
    assert_eq!(said, Vec::<Value>::new(), "no problem is said");
    assert_eq!(units.iter().map(|u| u.name.as_str()).collect::<Vec<_>>(), ["cpp", "python", "repository", "typescript"], "it stands beside the others");
    let ts = typescript(&units);
    assert_eq!((ts.kind.as_str(), ts.layer.as_str()), ("workbook", "shipped"));
    assert_eq!(ts.finds_uses, "es-import");
    assert_eq!(ts.finds_things, "", "no way of reading the types TypeScript code declares is named");
    assert_eq!(ts.applies_to, s(&["**/*.ts", "**/*.tsx", "**/*.mts", "**/*.cts", "**/tsconfig*.json"]));
    assert_eq!(ts.applies_to_too, s(&["**/*.js", "**/*.jsx", "**/*.mjs", "**/*.cjs", "**/package.json", "**/package-lock.json"]));
    assert!(fs::read_to_string(ts.dir.join("WORKBOOK.md")).unwrap().lines().any(|l| l == "language: typescript"), "its index says its language");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_typescript_workbook_lists_its_five_entries_each_a_file_in_the_folder_of_its_kind() {
    let (root, settings) = project("entries", &[("src/a.ts", "")]);
    let (units, _) = guidance::units(&root, &settings).unwrap();
    let ts = typescript(&units);
    let listed: Vec<(&str, &str)> = ts.entries.iter().map(|e| (e.kind.as_str(), e.id.as_str())).collect();
    assert_eq!(listed, [("skills", "sk-run-the-checks"), ("standards", "std-tests"), ("standards", "std-the-type-check"), ("gotchas", "g-watch-mode"), ("gotchas", "g-install-writes-the-lock-file")]);
    for e in &ts.entries {
        assert_eq!(e.file, ts.dir.join("entries").join(&e.kind).join(format!("{}.md", e.id)), "each entry is its own file in the folder of its kind");
        let text = fs::read_to_string(&e.file).unwrap();
        assert_eq!(text.lines().next().unwrap(), format!("# {}", e.title), "the entry's heading is the title its index gives it");
        let when = e.use_when.as_deref().expect("the index says when the entry is for use");
        assert!(text.contains(&format!("Use when: {when}.")), "{} says when it is for use, as its index does", e.id);
    }
    // Every file under `entries` is one the index lists: none is left out of it.
    let files = guidance::files_under(&ts.dir.join("entries"));
    assert_eq!(files.len(), 5, "{files:?}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_project_of_typescript_files_stands_on_it_and_its_files_are_read_for_what_they_use() {
    let (root, settings) = project("uses", &[
        ("package.json", "{ \"name\": \"made-up\", \"type\": \"module\", \"exports\": { \"import\": \"./dist/main.js\", \"require\": \"./dist/main.cjs\" } }\n"),
        ("tsconfig.json", "{ \"compilerOptions\": { \"strict\": true } }\n"),
        ("vite.config.ts", "import { defineConfig } from \"vite\";\nexport default defineConfig({});\n"),
        ("src/main.ts", "import { Board } from \"./board.js\";\nimport type { Cell } from './types';\nimport { draw } from \"./ui\";\nimport * as three from 'three';\n// import \"./never\";\n"),
        ("src/board.ts", "import {\n  Piece,\n} from \"./piece\";\nexport * from './piece';\nimport { readFile } from \"node:fs/promises\";\n"),
        ("src/piece.ts", "export class Piece {}\n"),
        ("src/types.d.ts", "export type Cell = number;\n"),
        ("src/ui/index.tsx", "import { Board } from \"../board\";\nimport React from 'react';\nconst lazy = import(\"./panel\");\n"),
        ("src/ui/panel.tsx", "import { jsx } from \"react/jsx-runtime\";\nimport { cn } from '@scope/kit/cn';\n"),
        ("src/board.test.ts", "import { test } from \"vitest\";\nimport { Board } from './board';\nimport gone from \"./gone\";\n"),
        ("scripts/build.cjs", "const fs = require(\"node:fs\");\nconst main = require('../src/main');\n"),
        ("README.md", "import \"./src/main\";\n"),
    ]);
    // The same public way the facts and the code graph use: the units, the files, what the project stands on.
    let (units, _) = guidance::units(&root, &settings).unwrap();
    let files = taxonomy::files(&root, &settings);
    let on = taxonomy::stands_on(&units, &settings, &files);
    assert!(on.iter().any(|(u, why)| u.name == "typescript" && why == "the project holds src/board.test.ts"), "{:?}", on.iter().map(|(u, why)| (&u.name, why)).collect::<Vec<_>>());
    let found = uses::of(&taxonomy::work_root(&root), &files, &on);
    assert_eq!(found.edges.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>(), [
        ("scripts/build.cjs", "src/main.ts"),
        ("src/board.test.ts", "src/board.ts"),
        ("src/board.ts", "src/piece.ts"),
        ("src/main.ts", "src/board.ts"),
        ("src/main.ts", "src/types.d.ts"),
        ("src/main.ts", "src/ui/index.tsx"),
        ("src/ui/index.tsx", "src/board.ts"),
        ("src/ui/index.tsx", "src/ui/panel.tsx"),
    ]);
    assert_eq!(found.outside, BTreeMap::from([("@scope/kit".to_string(), 1), ("node:fs".to_string(), 2), ("react".to_string(), 2), ("three".to_string(), 1), ("vite".to_string(), 1), ("vitest".to_string(), 1)]));
    assert_eq!(found.not_read, ["README.md"], "every file the WorkBook covers is read");
    assert_eq!(found.read, 11);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn each_kind_is_given_to_an_example_path_and_the_more_particular_wins() {
    let (root, settings) = project("kinds", &[("src/a.ts", "")]);
    let (units, _) = guidance::units(&root, &settings).unwrap();
    let files = taxonomy::files(&root, &settings);
    let on: Vec<(&Unit, String)> = taxonomy::stands_on(&units, &settings, &files).into_iter().filter(|(u, _)| u.name == "typescript").collect();
    assert_eq!(on.len(), 1, "the project stands on the TypeScript WorkBook");
    let kinds = taxonomy::kinds(&root, &settings, &on);
    let kind = |path: &str| taxonomy::kind_of(&kinds, path).map(|k| k.kind.clone()).unwrap_or_else(|| format!("no kind for {path}"));
    for (path, expected) in [
        // A test, however else it could be read: by its name, or by the folder it is under.
        ("src/a.test.ts", "Test"),
        ("src/a.spec.tsx", "Test"),
        ("src/deep/b.test.js", "Test"),
        ("tests/helpers.ts", "Test"),
        ("test/setup.mjs", "Test"),
        ("src/__tests__/a.ts", "Test"),
        ("packages/one/tests/types.d.ts", "Test"),
        ("src/types.d.ts", "Type declarations"),
        ("global.d.ts", "Type declarations"),
        ("vite.config.ts", "Build file"),
        ("packages/one/vitest.config.mts", "Build file"),
        ("eslint.config.js", "Build file"),
        ("tsconfig.json", "Build file"),
        ("packages/one/tsconfig.build.json", "Build file"),
        ("package.json", "Build file"),
        ("packages/one/package.json", "Build file"),
        ("package-lock.json", "Build file"),
        ("src/a.ts", "Module"),
        ("src/a.tsx", "Module"),
        ("src/a.mts", "Module"),
        ("src/a.cts", "Module"),
        ("src/a.js", "Module"),
        ("src/a.jsx", "Module"),
        ("src/a.mjs", "Module"),
        ("src/a.cjs", "Module"),
    ] {
        assert_eq!(kind(path), expected, "{path}");
    }
    assert!(taxonomy::kind_of(&kinds, "src/data.json").is_none() && taxonomy::kind_of(&kinds, "README.md").is_none(), "what is not TypeScript's is of no kind of its");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_readme_of_the_workbooks_names_the_three_ways_and_says_path_aliases_are_not_read() {
    let readme = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("workbooks").join("README.md")).unwrap();
    for way in ["`finds_uses: c-include`", "`finds_uses: python-import`", "`finds_uses: es-import`"] {
        assert!(readme.contains(way), "the README names {way}");
    }
    assert!(readme.contains("Those three ways are built.") && !readme.contains("Those two ways are built."));
    assert!(readme.contains("Path aliases set in a `tsconfig` are not read: a name through one is counted as outside."));
}
