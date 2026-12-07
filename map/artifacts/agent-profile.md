---
type: Artifact
title: "Agent profile"
description: "What one agent may be: the tools it is offered, whether it writes, what kind of worktree it has, and which agent host runs it."
state: sketched
part_of: /cope.md
produced_by: [/library.md]
read_by: [/gate.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

Keep what an agent is allowed to be apart from how any kind of work is done. A planner and its critic share an agent profile and differ in everything else. Before this, an agent profile was the front matter of a role file, welded to that role's guidance, so that fifteen kinds of work would have meant fifteen copies of about four profiles.

# What it holds

- The tools it asks the Gate for.
- Whether it writes, and in a worktree of its own, in another session's, in one nothing can land from, or in none.
- Which agent host runs it, so that an agent profile can be for a host other than Claude Code.
- A usual tier, and no model. The model and effort a Runner is started at are chosen for the task: what the user or the PlayBook set, then the evidence for tasks of its kind, then the usual tier. What was chosen is recorded. Decided by the user on 2026-11-20. So one profile serves a small task and a hard one, and "one tier up after failed rounds" needs no second profile.

# The four so far

Counted from the kinds of work in the eight journeys: reads only; reads and runs in another's worktree; writes in a worktree of its own; writes where nothing can land.

# Produced by

People, kept in the [Library](/library.md). Adding one is a decision about what an agent may be.

# Read by

The [Gate](/gate.md), which works a Runner's limits out from its profile and its task.
