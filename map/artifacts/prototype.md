---
type: Artifact
title: "Prototype"
description: "Something rough and throwaway, built to answer one question by letting the user drive it or look at it."
state: sketched
part_of: /cope.md
produced_by: [/runner.md]
read_by: [/library.md, /gate.md, /frontend.md, /orc.md, user]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Turn a feel into a decision before the spec is written, where being wrong is cheap. Some things cannot be given a value until they have been seen.

# What it is

Throwaway work that answers one question, stated at its top. Two shapes:

| Question | Shape |
|---|---|
| Does this behave right? | Something the user can drive through the node's stories, a step at a time, with the full state shown after every action, in the user's words and not the code's |
| What should this look like? | Several versions that differ in structure, not in colour, to pick from or take parts of |

It has no checks, and it never lands: it is built where nothing can merge from. The decision it settles goes into the map and the spec, and the real thing is then built through a ticket with checks. The prototype itself is kept as evidence for that decision.

Derived from the prototype skill.

# Produced by

A [Runner](/runner.md), following the Prototype PlayBook.

# Read by

It is an artifact like any other: the [Library](/library.md) keeps it as a card, marked as throwaway, with the decision it settled. The [Gate](/gate.md) builds it where nothing can land from. The [Frontend](/frontend.md) shows it, or says how to run it. The [Orc](/orc.md) takes the user's reaction to it.
