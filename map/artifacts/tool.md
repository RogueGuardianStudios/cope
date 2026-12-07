---
type: Artifact
title: "Tool"
description: "A useful deterministic script, kept with an explanation of what it does and when to use it."
state: sketched
part_of: /cope.md
produced_by: [user]
read_by: [/library.md, /gate.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Do by plain code whatever plain code can do, so no agent has to redo it and its answer can be trusted: the same input always gives the same answer.

# What it is

A script with its explanation, what it needs, when to use it, and its own tests. Tools are the counterpart of guidance: if code can do it, it is a tool; if it needs judgement, it is guidance.

There are two kinds. A tool the Gate cannot work without, such as validating a map change, walking a story or reading a test runner's results, is built into COPE in Rust. A tool for one kind of work, such as comparing a port's outputs with the original's, may be a script in another language, and declares what it needs on the machine. Both kinds are explained, tested, versioned and pinned the same way.

# Produced by

People, and work done on COPE itself. A Retro may propose a tool for work it saw repeated; the user decides, and it arrives with tests.

# Read by

The [Library](/library.md) keeps it. The [Gate](/gate.md) fetches it and carries out the run, for the agent that asked.
