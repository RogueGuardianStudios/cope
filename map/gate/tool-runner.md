---
type: Node
title: "Tool runner"
description: "Running a tool and capturing what it produced: fetched at its pinned version, run, and the raw result kept."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
uses: [/gate/ledger.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Running a tool and capturing what it produced: fetched at its pinned version, run, and the raw result kept.

# Behaviours

- Fetches the tool to run from the Library at the version the project pins. `tool-runner:fetches-pinned`
- Runs it, or has the project's own build and tests run. `tool-runner:runs-it`
- Captures the raw result the moment it runs. That result is the one that counts. `tool-runner:captures-raw-result`
- Fetches from an outside source through a tool, with credentials no agent sees. `tool-runner:fetches-outside`

# What it may use

The Tool runner uses the Ledger, to keep what a program produced. It knows nothing of who asked or why. This is settled, and `tools/code-graph/build.mjs` fails when the code says otherwise. A part may always use the ground of the Gate it is part of.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
