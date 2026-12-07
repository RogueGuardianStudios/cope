---
type: Artifact
title: "Ticket"
description: "One behaviour to deliver end to end, with the nodes it touches, its \"done\" checks and what blocks it."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/runner.md, /frontend.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Be the only way a workspace changes: a vertical slice that leaves the integration branch working when it lands.

A ticket builds something. An open question is a different thing, a [Decision ticket](/artifacts/decision-ticket.md), kept beside it in Beads.

# Produced by

The [Gate](/gate.md) writes it to Beads from a Runner's slices, as a proposed ticket behind an approval gate. It becomes ready only when the checks have passed and the Orc has approved the [Plan](/views/plan.md). Its content is derived from an agreed [Spec](/artifacts/spec.md); the Gate does not decide the slicing.

# Read by

The [Runner](/runner.md), through a [Scoped task](/artifacts/scoped-task.md). The [Frontend](/frontend.md), as a graph.
