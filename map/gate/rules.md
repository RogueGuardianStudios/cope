---
type: Node
title: "Rules"
description: "What is allowed: settings in their layers, setting changes, presets, locks, grants and budgets."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
intends_to_use: [/gate/ledger.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

What is allowed: settings in their layers, setting changes, presets, locks, grants and budgets.

# Behaviours

- Holds settings in five layers and says which value is in force.
- Applies a setting change, holds a loosening for the user's confirmation, or refuses a change to a locked setting.
- Keeps presets and applies one at project setup.
- Holds grants, and a project's budget, which stops new work being started and never cuts off a Runner that is working.
- Holds a soft cap and a hard cap on the size of a scoped task for each kind of task. The soft cap is that kind's average; the hard cap comes down from 1,000,000 tokens to twice the soft cap.
- Caps what a PlayBook role asks for at what the settings allow. A role never gives a Runner more than the settings permit.
- Holds the combinations of asks that are refused. Some are built in. A Retro may propose another, and once the user agrees it is refused from then on.
- Holds the default tier and effort level for each kind of task, and which model each tier means. Returns the default where there is no capability evidence for that kind of task.

# Default model and effort level

Until benchmarks have shown what a model can do, a task falls back on a default. The defaults are settings, so they can be changed at any layer and are shown in the frontend.

A task's kind is two things: what the Runner is for, and its measured size. Size is measured by a tool from the nodes and files the task's paths cover, against thresholds that are settings.

A tier is a name, not a model: low, middle or high. Which model each tier means is a setting too, so another agent provider only has to fill in three names.

| The Runner is for | Tier | Effort |
|---|---|---|
| Checking: running checks and saying what they showed | Low | Low |
| Finding something out from what COPE holds | Low | Low |
| Finding something out from outside sources | Middle | Medium |
| Building a ticket measured small or medium | Middle | Medium |
| Building a ticket measured large | High | Medium |
| A prototype | Middle | Medium |
| Writing from the map: a spec, slices, a map, cases that pin a behaviour | High | High |
| Reviewing a whole plan's work before the final merge | High | High |
| Carrying on after fix rounds are used up | One tier above the last | As the last |
| A benchmark run | As the original ran, or as is being tried | The same |

These are starting values, proposed and not yet proven. The order of what decides a task's tier:

1. What the user or a PlayBook set for this task, if anything.
2. Capability evidence: the cheapest tier and effort a benchmark has shown to manage a task of this kind.
3. The default in this table.

A default changes only through a setting change the user agrees to. The Retro proposes one when the record shows a default is too high, because tasks pass first time well inside budget, or too low, because they need a tier up.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
