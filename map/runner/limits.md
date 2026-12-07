---
type: Node
title: "Limits"
description: "Exactly what this Runner may touch: its root, what it may read, what it may write, and which commands it may run."
kind: given
nature: storage
state: sketched
level: runner
part_of: /runner.md
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
verified: { by: human:author, at: 2026-11-22T00:00:00Z }
---

# Purpose

Exactly what this Runner may touch: its root, what it may read, what it may write, and which commands it may run.

# What the Gate guarantees

These hold whatever the agent does, because code carries them out.

- The root, the read set, the write set and the grants are worked out by the Gate by rule, from the ticket, the profile and the settings. Working them out takes no judgement, and no agent sets them. The judgement was made earlier: by whoever wrote the ticket's paths and checks, and by the user who approved them. `limits:worked-out-by-the-gate`
- They are applied to every call before it is carried out. A call outside them is refused, recorded and counted. `limits:applied-to-every-call`
- A refusal shows the Runner its read set, its write set and its grants, so that it does not waste calls. `limits:shown-to-the-runner`
- They never change under a session that is running. A change ends the Runner's turn, and it is started again with the new limits and a handoff that says what changed, as its [Starting state](/runner/starting-state.md) lays down. `limits:change-ends-the-turn`

# Comes from

The Gate. No agent sets them, and the Runner cannot change its own.

# Changes

Every time.

# Standing

The user read this card's behaviours on 2026-11-22, and the lines that changed that day a second time, and agreed each as it is written here. A change to any of them voids that, and the card is read again.

A candidate, being tested by walking every step a Runner takes in the stories and asking which part makes that step possible. Added beside the user's three. It is neither the task's words nor the profile, and it is the one part that code enforces.
