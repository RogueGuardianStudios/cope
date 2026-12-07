---
type: View
title: "Plan"
description: "The record of one piece of work's tickets in Beads and their current state."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/orc.md, /frontend.md, /runner.md]
sources: [{ id: ticket, resource: /artifacts/ticket.md }]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Show a piece of work as a whole without creating a second source of truth. The tickets in Beads are the plan; this is the view of them.

# What it is

The tickets of one piece of work, what blocks what, and each one's state: proposed, ready, running, parked, failed, landed. It is derived from Beads on demand and never edited directly. Recorded at the moments that matter, such as approval and close, it is also how the plan "as it stood" is kept.

There is no separate plan document before the tickets exist. A Runner's proposed slices are written to Beads at once as proposed tickets, held behind one approval gate. They are checked there, and approving the plan closes the gate.

# Produced by

The [Gate](/gate.md), from Beads.

# Read by

The [Orc](/orc.md), to approve it and to report on it. The [Frontend](/frontend.md), as the task graph. The [Gate](/gate.md), by running a tool, to check it.
