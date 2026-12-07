---
type: Artifact
title: "Spec"
description: "What a specified node must do, written down for implementation. Tickets are created from it."
state: sketched
part_of: /cope.md
produced_by: [/runner.md]
read_by: [/orc.md, /gate.md, /runner.md]
sources: [{ id: map, resource: /artifacts/map.md }, { id: story, resource: /artifacts/story.md }]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Turn a fleshed-out node into something work can be cut from: one fixed statement of what is to be built and what done looks like, which every ticket for that piece of work answers to.

# What it is

Derived from a node whose behaviours have values and whose stories walk: the behaviours to deliver, the connections it must honour, the checks that say it is done, and the decisions made along the way. It is fixed for the piece of work it starts. If the node changes, a new spec is written; an old one is never edited to fit.

# Produced by

A [Runner](/runner.md), from the node and its stories. The user agrees it, and that is where "done" is agreed.

# Read by

The [Orc](/orc.md), to put it to the user. The [Gate](/gate.md), which hands it to the Runner under the [Runner](/runner.md) that cuts it into tickets. The [Gate](/gate.md), by running a tool, to check the tickets cover it.
