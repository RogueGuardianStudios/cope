---
type: Artifact
title: "Handoff"
description: "What an agent that starts with nothing is given to pick up where the last one left off: a note the Orc writes for itself before clearing its context, or what the Gate makes from its record for a Runner that starts again."
state: sketched
part_of: /cope.md
produced_by: [/orc.md, /gate.md]
read_by: [/orc.md, /gate.md, /runner.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Keep the Orc sharp. An agent with a full context reasons worse than one with a small one. A handoff lets the Orc clear its context on purpose, at a point of its choosing, and lose nothing.

# What it is

A short note in two parts:

| Part | Holds |
|---|---|
| A pointer to the initial COPE context | The Orc's role and rules, the project and its pinned goal. The handoff does not repeat these; the Gate serves them fresh. |
| The rest | What was being done, what is half-settled and which way the user was leaning, what to do next, and pointers to the chart, tickets and nodes concerned |

It holds pointers, not copies. Anything already agreed is in the map, the record or a ticket, and the handoff only says where. What it adds is the part that lives nowhere else: the state of a conversation in progress.

It has a size limit, which is a setting. A handoff that needs to be long is a sign that something agreed was never put where it belongs.

# A Runner's handoff

Added on 2026-11-22. A Runner that starts again is given a handoff too, and it differs in who writes it. The Orc writes its own. A Runner's is made by the [Gate](/gate.md) from its record, so that it holds what happened and not one agent's account of it: what changed and who granted it, what the last turn wrote, ran and was shown, and what it asked and was answered. Where the last Runner left a parting note, the handoff sets it apart as that Runner's own account.

It is a file named for that Runner alone, `HANDOFF_<its id>.md`, beside its memory and no part of it. The Runner reads it through a tool before anything else. What the Gate guarantees about it is on the Runner's [Starting state](/runner/starting-state.md) card.

The two are one kind of thing, since each lets an agent with no memory carry on, and so they share a name. Whether that holds is the user's to say.

# Produced by

The [Orc](/orc.md), at a natural stopping point: after a decision is settled, when a PlayBook says to, when the Gate says one is due, or when the user asks.

# Read by

The [Gate](/gate.md) stores it, and the [Inbox](/views/inbox.md) shows it first. The [Orc](/orc.md) reads it on starting with an empty context, after the user has cleared it and run /cope again.
