---
type: Node
title: "Guard"
description: "Confinement: every call a Runner makes is checked before it is carried out."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
uses: [/gate/ledger.md, /gate/tool-runner.md, /gate/librarian.md]
status: draft
generated: { by: cope-gate/0.1.0, at: 2026-11-20T04:38:15Z }
---

# Purpose

Confinement: every call a Runner makes is checked before it is carried out.

# Behaviours

- Carries out each tool call a Runner makes, after checking it against the task's paths and grants. `guard:checks-then-carries-out`
- Confines a Runner at the project's level. At the default it has no shell. `guard:no-shell-by-default`
- Keeps credentials out of a Runner's environment. `guard:no-credentials`
- Refuses any write to a reference folder. `guard:reference-folders-read-only`
- Refuses and asks an agent when no rule covers the case. `guard:refuses-where-no-rule`
- Refuses a path with an empty name in it, such as two slashes together. `guard:refuses-empty-names`

# What it may use

The Guard uses the Ledger, since a call is recorded before it is carried out; the Tool runner, for a granted command and for reading history; and the Librarian, since every card a Runner reads goes through it. It uses nothing above it: not the Session, the Dispatcher, the Desk, the Tracker or Landing. This is settled, and `tools/code-graph/build.mjs` fails when the code says otherwise. A part may always use the ground of the Gate it is part of.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
