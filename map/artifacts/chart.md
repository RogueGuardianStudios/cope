---
type: Artifact
title: "Chart"
description: "The index of one piece of planning too big for one conversation: where it is heading, what has been decided, what is still too vague to ask, and what was ruled out."
state: sketched
part_of: /cope.md
produced_by: [/orc.md, /library.md]
read_by: [/orc.md, /gate.md, /frontend.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Keep a large piece of planning from getting lost: the shape of a fresh project, or a large change or refactor. It lets the user and the Orc stop and come back, and see at a glance what is settled and what is not.

# What it is

Four things:

| Part | Holds |
|---|---|
| Destination | What will be settled when the chart is done: an agreed map at some level, or an agreed new shape for something that exists. It fixes the scope. |
| Decisions so far | One line for each settled [Decision ticket](/artifacts/decision-ticket.md), by name, pointing at it. The decision itself lives in the map and on the ticket, in one place only. |
| Not yet specified | What can be seen coming but cannot yet be asked sharply. It is not cut into tickets until it can be. |
| Out of scope | What was ruled beyond the destination, and why. It comes back only if the destination is redrawn. |

Open decisions are not listed on it. They are the open decision tickets.

A chart is not the map. The map says what the project is. A chart says what is still to be decided about it, and is finished when nothing is. A project can have several over its life.

Derived from the wayfinder skill, which calls this a map; renamed here so the word keeps one meaning.

# Produced by

The [Orc](/orc.md), with the user. The [Library](/library.md) keeps it and updates it as decisions are settled.

# Read by

The [Orc](/orc.md), at the start of each sitting. The [Gate](/gate.md), to check a ticket against it. The [Frontend](/frontend.md), which shows it with its open decisions.
