---
type: Node
title: "Session"
description: "The life of one run of COPE: starting, opening a project, closing, and putting right what a crash left."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
intends_to_use: [/gate/ledger.md, /gate/guard.md, /gate/desk.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

The life of one run of COPE: starting, opening a project, closing, and putting right what a crash left.

# Behaviours

- Is started by the agent host on /cope and lives as long as that session.
- Checks the machine, and what a preset says its kind of project needs.
- Opens a project or creates one, and refuses one another session has open.
- Seats the Orc again when /cope is run while it is already running.
- At a start, finds a session that never recorded a close.

# What it is meant to use

The Ledger, the Guard, the Desk. This is intent and not yet a rule: the taxonomy tool reports where the code crosses it and does not fail. It becomes a rule when this part has an agreed spec, since a part with a spec has a settled shape.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
