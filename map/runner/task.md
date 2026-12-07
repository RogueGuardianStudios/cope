---
type: Node
title: "Task"
description: "What this Runner is to do, and what says it is done."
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

What this Runner is to do, and what says it is done.

# What the Gate guarantees

These hold whatever the agent does, because code carries them out.

- What to do is in the words of the ticket or the question it came from. What the Orc adds is a note beside them, and never takes their place. `task:own-words`
- What says it is done is the ticket's checks, each a program that is on this machine and a list of arguments. `task:done-is-runnable-checks`
- It names the ticket or the question it is for. A Runner that writes is not started without a ticket that can be built. `task:names-what-it-is-for`
- The tests that say a ticket is done are written from the spec the user agreed, before building starts, by a Runner other than the one that will build it. The ticket names the files they are in, and they are approved with the plan. `task:done-is-written-by-another`
- What says its task is done cannot be changed by the Runner that is judged by it. The files the ticket names are outside a builder's write set from the start, so a write to one is refused like any other call outside its limits. A builder's own further tests are its own, and it writes them freely. `task:cannot-change-what-done-is`
- Changing what done is counts as a decision that cannot be undone. It is the user's alone: it is asked for openly and never made quietly, and the asking, the user's answer and what changed are recorded. Nothing an agent decides stands in for the user's word. `task:changing-done-is-the-users`

# What is asked of the agent

These are the agent's own judgement. No test can show them: what shows them is a benchmark, or what a Retro finds in the record.

- Decides when to hand its work in, and says so in its report. Whether the work is done is decided by its checks, and not by the Runner. `task:decides-when-to-hand-in`
- Does not get round its checks another way, such as by weakening something a check calls. `task:leaves-its-checks-alone`

# Comes from

A ticket, or a question the Orc asks. The Gate copies it; no agent rewrites it.

# Changes

Every time. No two Runners have the same task.

# Standing

The user read this card's behaviours on 2026-11-22, and the lines that changed that day a second time, and agreed each as it is written here. A change to any of them voids that, and the card is read again.

A candidate, being tested by walking every step a Runner takes in the stories and asking which part makes that step possible. From the user's own split of a Runner into a task, an agent profile and guidance.
