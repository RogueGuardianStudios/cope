---
type: Artifact
title: "Scoped task"
description: "What one Runner is handed for one task: what to do, the role it plays, its paths and grants, its model and effort level, its confinement level, the guidance that applies and anything it must read."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/runner.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Put everything that limits and guides a Runner in one place, so the limits are applied by code and not left to a prompt. The model and effort level follow the task's complexity: the cheapest for running a tool and reporting, the strongest for the hardest work.

A task's kind is what the Runner is for and its measured size. The model and effort level are set in this order: what the user or a PlayBook set for this task; then capability evidence for tasks of its kind; then the default for its kind. No agent chooses them.

# Its parts

A scoped task is seven things handed over as one: the [Task](/runner/task.md), [Context](/runner/context.md), [Agent profile](/runner/agent-profile.md), [Guidance](/runner/guidance.md), [Limits](/runner/limits.md), [Return](/runner/return.md) and [Starting state](/runner/starting-state.md). See [the Runner](/runner.md).

# Produced by

The [Gate](/gate.md) assembles it from what was already decided: a [Ticket](/artifacts/ticket.md), [Bindings](/artifacts/binding.md), [Settings](/artifacts/setting.md) and the selected parts of [Guidance units](/artifacts/guidance-unit.md).

# Read by

The [Runner](/runner.md).
