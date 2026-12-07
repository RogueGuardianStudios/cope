---
type: Taxonomy
title: "Taxonomy of the code"
description: "The kinds of thing this project's code is made of. The legend of the code graph."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

Say what kinds of thing there are in the workspace. Each thing in the [Code graph](/views/code-graph.md) is of one of these kinds. The kind says how it is drawn, and is what a rule about the code is written against.

# Kinds

A file is of the first kind in this table whose pattern its path fits. `*` stands for any run of characters. `tools/code-graph/build.mjs` reads this table and nothing else on this card, and fails when a file is of no kind.

| Kind | Path | Drawn as | What it is |
|---|---|---|---|
| Test | `*/tests/*` | diamond | Code that shows a behaviour holds. It is not part of what is delivered, and may set up whatever it needs. |
| Program | `*/src/bin/*` | square | Code with a start of its own, built into something that is run. |
| Program | `*/src/main.rs` | square | |
| Build file | `*/build.rs` | triangle | What says how the code is built. |
| Build file | `*.toml` | triangle | |
| Page | `*.html` | ring | A page the Gate serves. |
| Module | `*.rs` | circle | Code that is part of a program, used by other code. |

# Where a project's kinds come from

Settled with the user on 2026-11-22. Built that day as far as this: a WorkBook's index names its kinds, the Gate works out which WorkBooks a project stands on and which kind each of its files is of, and the Orc is told with a `taxonomy` tool and names WorkBooks with `stand_on`. Not built: an entry that says which kind it applies to, and guidance attached to a node. The table above is COPE's own, written by hand for one repository. For any project, the kinds come from the WorkBooks that fit it: each [Guidance unit](/artifacts/guidance-unit.md) that is a WorkBook brings the kinds it knows, with how to recognise each, and the project adds any of its own. Which WorkBooks fit is settled first, from the project's languages and build system, so that no WorkBook is chosen by a kind it defines itself.

A kind is then what guidance is written against as well as what a rule about the code is written against: an entry of a WorkBook says which kind it applies to.

# What is not here yet

- Things inside a file. A function and a test within a file are kinds the graph will need, to tie a behaviour on a card to the code that carries it out and the test that shows it. Today the graph stops at files.
- The kinds a PlayBook is made of: a role file, an agent pattern. The tool does not read PlayBooks yet.
- The kinds of another kind of project. A Unity project has scenes, prefabs and assets, and a rule that an asset's .meta file travels with it is a rule about a kind. Those come with the WorkBook for that kind of project.
