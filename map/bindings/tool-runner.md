---
type: Binding
title: "Tool runner, in the Gate's crate"
description: "The files that realise the Tool runner in this repository."
node: /gate/tool-runner.md
realisation: own
files: [gate/src/command.rs, gate/src/git.rs, gate/src/usual.rs, gate/src/overrun.rs]
state: unverified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Tool runner](/gate/tool-runner.md): Running a program and keeping what it produced.

# Files

- `gate/src/command.rs`: A program's allowed environment, and ending a program with everything it started.
- `gate/src/git.rs`: Running git.
- `gate/src/usual.rs`: How long a command or a kind of task usually takes, from the log.
- `gate/src/overrun.rs`: Noting what has run past its usual time.

# State

Unverified. The code is there and has not been proven against a spec's checks. Code that exists and has not been proven is unverified, however long it has been there.
