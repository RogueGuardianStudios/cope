---
type: Artifact
title: "Capability"
description: "Evidence of what a model can do: the benchmark it met, at which effort level, and what it cost in tokens."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/library.md, /gate.md, /orc.md]
sources: [{ id: benchmark, resource: /artifacts/benchmark.md }]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Choose a model and an effort level for a task from evidence, not from a guess about which model is good at what.

# What it is

One entry each time a model meets a benchmark. It holds:

| Field | Holds |
|---|---|
| Model | Which model ran |
| Effort | The effort level it ran at |
| Token cost | The tokens the run used |
| Benchmark | Which saved task it met |
| When | The date, because models change: what one could do says little about the next one released |

Model, effort and token cost together are what make two entries comparable. A stronger model at low effort and a cheaper model at high effort can both meet the same benchmark, and the token cost says which was the better buy.

It is an artifact of the improvement stream, kept by the [Library](/library.md) beside the benchmarks it comes from.

Until there is evidence for a kind of task, the Gate falls back on a default tier and effort level for it, held by its Rules. Evidence, once there is some, takes the place of the default for that kind of task.

# Produced by

The [Gate](/gate.md), when a benchmark run meets its checks.

# Read by

The [Gate](/gate.md), when it assembles a scoped task and needs the model and effort level shown to manage a task of that kind for the fewest tokens. The [Orc](/orc.md), to tell the user what a new model can now do.
