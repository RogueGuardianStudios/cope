---
type: Artifact
title: "Decision ticket"
description: "One open question whose answer is a decision, tracked with what it waits on."
state: sketched
part_of: /cope.md
produced_by: [/orc.md, /gate.md]
read_by: [/orc.md, /gate.md, /runner.md, /frontend.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Hold a decision that has not been made yet, so it is not lost between conversations, and so it is clear which decisions can be taken now and which wait on another.

# What it is

A question, stated sharply enough to be answered, kept in Beads beside the [Tickets](/artifacts/ticket.md) that build things. It builds nothing. It has one of four types:

| Type | Settled by |
|---|---|
| Conversation | The user, with the Orc. The usual case. |
| Research | A read-only Runner, which finds a fact the decision waits on. Needs nobody present. |
| Prototype | The user, reacting to something rough they can drive or look at. |
| Task | Work that has to happen before a decision can be made, such as getting access to something so it can be judged. |

The test for writing one is whether the question can be stated sharply now, not whether it can be answered now. A sharp question that is blocked is still a ticket. A vague one stays under Not yet specified on the [Chart](/artifacts/chart.md).

While it is being worked through, the Orc keeps notes on it: what has been ruled out, and which way the user is leaning. When it is settled, the answer is kept on it, and the decision goes into the map as a [Map change](/artifacts/map-change.md). Everywhere a person reads, it is called by its name, never by a bare id.

# What is built first

Settled in [the grilling of its spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 2, where the user said decision tickets are needed now and not after charting is built.

- They have a small spec of their own. No PlayBook holds it: a decision ticket is a kind of card that PlayBooks meet on.
- The first cut: write one with what it waits on; say which can be taken now; take one up so that nothing else does; close it with the answer in the user's words; list them in the Gate's answer to "where am I" and on the page.
- All are of the type Conversation. Research, Prototype and Task tickets, and the graph, come when charting is built.
- A ticket is written only for a question that can be stated sharply now. Until the [Chart](/artifacts/chart.md) is built, a question too vague for that stays on the record of the grilling that left it open.

Settled in [the grilling of the decision tickets spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-decision-tickets-spec.md), round 1:

- It may wait on other decision tickets, and on tickets that build, so that a decision can wait for something to be built. A ticket that builds waiting on a decision comes when charting is built.
- It is written only with the user's words agreeing to it, which the Gate keeps in the record. Without them the Gate refuses to write it.
- It holds the cards it came from, such as the record of the grilling that left it open. One given no cards is refused. Starting work from the ticket hands those cards back.
- No two open ones have the same name.
- One that was taken up and never settled stays listed as taken up. The Orc can put it down again, on the user's word, and it can then be taken up afresh. Work that is picked up again carries on with the ticket it had taken up.
- It need not be taken up before it is closed. Any open one may be closed with the user's words, whether it is waiting, taken up, or neither.

Settled in [the grilling of what the Grilling method leaves open](/grillings/2026-11-23-what-the-grilling-method-leaves-open.md), round 1, Q7: the ticket store's own record is told what each decision ticket waits on, as it is for a ticket that builds, and not only COPE's own fields on the ticket.

# Produced by

The [Orc](/orc.md) writes the question with the user. The [Gate](/gate.md) writes it to Beads with what blocks it, and closes it with its answer.

# Read by

The [Orc](/orc.md), to choose the next. The [Gate](/gate.md), to say which can be taken now. A [Runner](/runner.md), for a research or prototype ticket. The [Frontend](/frontend.md), as a graph.
