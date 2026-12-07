---
type: Binding
title: "Tracker, in the Gate's crate"
description: "The files that realise the Tracker in this repository."
node: /gate/tracker.md
realisation: own
files: [gate/src/tracker.rs, gate/src/plan.rs, gate/src/decisions.rs, gate/tests/decision_store.rs, gate/tests/decision_write.rs, gate/tests/decision_take_and_close.rs, gate/tests/decision_review_fixes.rs]
state: unverified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Tracker](/gate/tracker.md): Tickets in Beads, and a plan of them.

# Files

- `gate/src/tracker.rs`: Tickets, what blocks what, and their state, over Beads.
- `gate/src/plan.rs`: A spec kept, a plan checked and proposed, a plan approved.
- `gate/src/decisions.rs`: The Tracker's acts on decision tickets: writing one, reading one whole, saying which can be taken now, taking one up, putting one down, and closing one with the answer.
- `gate/tests/decision_store.rs`: The ticket store keeps a decision ticket beside the tickets that build, shown on the in-memory stand-in.
- `gate/tests/decision_write.rs`: A decision ticket is written and read back whole, by the Tracker and through the Orc's tools, shown on a Gate whose store is the in-memory stand-in.
- `gate/tests/decision_take_and_close.rs`: The Tracker says which decision tickets can be taken now, and one is taken up, put down, and closed with the answer, by the Tracker and through the Orc's tools, shown on a Gate whose store is the in-memory stand-in.
- `gate/tests/decision_review_fixes.rs`: An act on a decision ticket that has taken its step comes back as done, a call of the wrong shape is refused, the ticket store's own record is told what a decision ticket waits on, and a listing names what still holds one apart from what it was written as waiting on, shown on a Gate whose store is the in-memory stand-in.

# State

Unverified. The code is there and has not been proven against a spec's checks. Code that exists and has not been proven is unverified, however long it has been there.
