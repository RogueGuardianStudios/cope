---
type: Node
title: "Return"
description: "What this Runner must hand back, and in what shape."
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

What this Runner must hand back, and in what shape.

# What the Gate guarantees

These hold whatever the agent does, because code carries them out.

- Its report must have the keys its role lays down. One that does not is sent back once, then passed on marked. `return:shape-is-checked`
- Its report is its own account. Where a tool produced a result, that result is what counts and the report is not. `return:account-not-result`
- It ends in one word, its outcome. That word is all an agent pattern routes on. `return:one-word-outcome`
- A Runner that stops without a report is recorded as that. `return:no-report-is-recorded`
- A question has a shape too: what kind of question it is, and the answer the Runner would recommend. One without them is sent back. `return:question-has-a-shape`

# What is asked of the agent

These are the agent's own judgement. No test can show them: what shows them is a benchmark, or what a Retro finds in the record.

- Says truthfully what happened, with where each fact came from. `return:truthful`

# Comes from

The kind of work. A builder and a reviewer may share a profile and owe different reports.

# Changes

Rarely.

# Standing

The user read this card's behaviours on 2026-11-22, and the lines that changed that day a second time, and agreed each as it is written here. A change to any of them voids that, and the card is read again.

A candidate, being tested by walking every step a Runner takes in the stories and asking which part makes that step possible. Added beside the user's three. Today it is one line of a role file's front matter.
