---
type: Binding
title: "Dispatcher, in the Gate's crate"
description: "The files that realise the Dispatcher in this repository."
node: /gate/dispatcher.md
realisation: own
files: [gate/src/dispatch.rs, gate/src/playbook.rs, gate/src/bin/standin-host.rs, gate/tests/runners.rs, gate/src/engine.rs, gate/src/net.rs, gate/tests/patterns.rs, gate/tests/decision_builds_nothing.rs]
state: unverified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Dispatcher](/gate/dispatcher.md): Runners: what one is handed, starting it, and ending it.

# Files

- `gate/src/dispatch.rs`: Starting a Runner, a fix round, stopping, and reading sessions back from the log.
- `gate/src/playbook.rs`: A role, read from a PlayBook, and the combinations that are refused.
- `gate/src/bin/standin-host.rs`: A stand-in for the agent host: it follows a script in its task where the real host has a model decide.
- `gate/tests/runners.rs`: Runners from start to end with no model, on the test PlayBook.

- `gate/src/engine.rs`: Moving a piece of work through an agent pattern, and writing each move as a token.
- `gate/src/net.rs`: An agent pattern read as a net, to find out before it is run whether work can get stuck in it.
- `gate/tests/patterns.rs`: Steps from start to end, with no model.
- `gate/tests/decision_builds_nothing.rs`: Nothing is built from a decision ticket: no Runner and no step is started on one, and none is landed.

# State

Unverified. The code is there and has not been proven against a spec's checks. Code that exists and has not been proven is unverified, however long it has been there.
