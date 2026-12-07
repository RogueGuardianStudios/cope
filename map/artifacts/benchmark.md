---
type: Artifact
title: "Benchmark"
description: "A saved task that can be run again, with the outcome of the original run and the best outcome since."
state: sketched
part_of: /cope.md
produced_by: [/runner.md, /gate.md]
read_by: [/library.md, /gate.md, /orc.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Give a change to guidance, settings, model or effort level something real to be measured against, and show what a model can do.

# What it is

Three things:

| Part | Holds |
|---|---|
| The task | Its start state: the commit, the map as it stood, the versions of the guidance and tools; the scoped task as it was; the checks that say it is done |
| The original outcome | What happened the first time: whether the checks were met, the fix rounds, the token cost and the time, and the model, effort level and guidance it ran with |
| The best outcome | The best since, in the same values |

Every run is compared with the original and with the best. A run that beats the best replaces it. Better means, in this order: it meets the checks, then it cost fewer tokens, then it took fewer fix rounds, then it took less time. Only the original and the best are kept, and the original is never replaced.

Only tasks with checks that can be run and a clean start state are kept. A task that failed because its spec had a gap is not a benchmark of anything.

# Produced by

A [Runner](/runner.md) running the Retro picks out a task worth saving from the [Record](/artifacts/record.md); that is automatic. It is an artifact of the improvement stream. The [Library](/library.md) keeps it, in a collection apart from a project's cards. The [Gate](/gate.md) compares each run and updates the best outcome after a run.

# Read by

The [Gate](/gate.md), to set up and compare a run. The [Orc](/orc.md), to tell the user how a run compared. A run is started only by the user.
