---
type: Binding
title: "Gate, in the Gate's crate"
description: "The files that realise the Gate in this repository."
node: /gate.md
realisation: own
files: [gate/src/main.rs, gate/src/lib.rs, gate/src/gate.rs, gate/src/names.rs, gate/src/clock.rs, gate/src/paths.rs, gate/src/secret.rs, gate/build.rs, gate/Cargo.toml, gate/tests/common/mod.rs, gate/tests/common/world.rs, gate/tests/common/book.rs, gate/tests/targets.rs, gate/tests/faults.rs]
state: unverified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Gate](/gate.md): What the Gate is while it runs, how it is started, and the ground every part stands on.

# Files

- `gate/src/main.rs`: The program: its commands, and the one way a Gate is started.
- `gate/src/lib.rs`: The list of the crate's modules, and its version and build stamp.
- `gate/src/gate.rs`: The Gate as it is held: its sessions, the seat, the log, the project and the settings.
- `gate/src/names.rs`: The names things go by in the log and the PlayBook, each written once.
- `gate/src/clock.rs`: The time, read in one place.
- `gate/src/paths.rs`: The plain form of a path.
- `gate/src/secret.rs`: Making a secret.
- `gate/build.rs`: The build stamp.
- `gate/Cargo.toml`: The crate and what it depends on.
- `gate/tests/common/mod.rs`: Helpers for tests that need a real Gate.
- `gate/tests/targets.rs`: The programs the crate builds, and its version.
- `gate/tests/faults.rs`: Faults found by review, each shown against a real Gate.

- `gate/tests/common/world.rs`: A project, a Gate, the test PlayBook and the stand-in agent host, for tests of Runners.
- `gate/tests/common/book.rs`: A stand-in for a PlayBook the Orc works by, kept beside a copy of the test PlayBook, and the Orc's tools sent one message at a time.

# State

Unverified. The code is there and has not been proven against a spec's checks. Code that exists and has not been proven is unverified, however long it has been there.
