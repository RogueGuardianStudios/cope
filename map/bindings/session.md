---
type: Binding
title: "Session, in the Gate's crate"
description: "The files that realise the Session in this repository."
node: /gate/session.md
realisation: own
files: [gate/src/http.rs, gate/src/seat.rs, gate/src/lock.rs, gate/src/bin/cope-relay.rs, gate/tests/seat.rs, gate/tests/serve_lock.rs]
state: unverified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Session](/gate/session.md): The life of one run: the listener, the seat, and one Gate for a project.

# Files

- `gate/src/http.rs`: The one listener and its routes.
- `gate/src/seat.rs`: The Orc's secret.
- `gate/src/lock.rs`: One Gate for a project, held by the operating system.
- `gate/src/bin/cope-relay.rs`: The relay a seat reaches the Gate through. A stub so far.
- `gate/tests/seat.rs`: A seat is one held connection, one at a time.
- `gate/tests/serve_lock.rs`: One Gate for a project, and a taken port refused.

# State

Unverified. The code is there and has not been proven against a spec's checks. Code that exists and has not been proven is unverified, however long it has been there.
