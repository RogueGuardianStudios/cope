---
type: Artifact
title: "Map change"
description: "One structured change to the map, proposed in conversation and applied by code."
state: sketched
part_of: /cope.md
produced_by: [/orc.md]
read_by: [/gate.md, /runner.md, /library.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Make sure the map only ever contains what the user agreed to, in the form they agreed to it.

# Produced by

The [Orc](/orc.md), from the conversation with the user, carrying the [Answer](/artifacts/answer.md) it came from. A Runner proposes them when mapping existing code. A file edited by hand is reported as one by the Library.

# Read by

The [Gate](/gate.md) receives it, the [Gate](/gate.md), by running a tool validate it, and the [Library](/library.md) applies it.
