---
type: Artifact
title: "Story"
description: "A test case for the map: a walk through its parts, artifacts and connections that must hold if the logic is sound."
state: sketched
part_of: /cope.md
produced_by: [/orc.md]
read_by: [/runner.md, /library.md, /frontend.md, /gate.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Ensure the map's logic works before any code is written, and say what the record of a real run should look like afterwards.

# What it is

Steps, each naming who acts, what is read and produced, and which connection carries the hand-off. Stories exist at every level of a map. A journey is the top level, told from the user's side. A step may open into a lower story, which must begin and end with the artifacts of the step it opens from.

# Produced by

The [Orc](/orc.md), with the user, for each level as it is fleshed out. A Domain ontology brings its own stories when it is placed.

# Read by

The [Gate](/gate.md), by running a tool walk it against the map and report every gap. The [Library](/library.md) keeps it with the map. The [Frontend](/frontend.md) shows it on the graph. Later, the [Gate](/gate.md) can compare the record of a real run against it.
