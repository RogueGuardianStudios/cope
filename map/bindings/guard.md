---
type: Binding
title: "Guard, in the Gate's crate"
description: "The files that realise the Guard in this repository."
node: /gate/guard.md
realisation: own
files: [gate/src/guard.rs, gate/src/runner.rs, gate/src/tools.rs, gate/src/files.rs, gate/src/history.rs]
state: verified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Guard](/gate/guard.md): Every call a Runner makes, checked before it is carried out.

# Files

- `gate/src/guard.rs`: Making a path exact, the read and write sets, and grants.
- `gate/src/runner.rs`: A Runner's call: recorded, checked, carried out, settled.
- `gate/src/tools.rs`: The tools a Runner is offered.
- `gate/src/files.rs`: The tools that read and change files.
- `gate/src/history.rs`: The history tool.

# State

The checks of spec 01 for the Guard, D1 to D15 and the escape trial, are tests in `gate/src/guard.rs` and are met.
