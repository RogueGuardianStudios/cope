---
type: Story
title: "Charting open decisions"
description: "Something is too big to settle in one conversation: a fresh project, a new feature, or a large change. The destination is agreed, the open decisions are written down as tickets, and research starts."
level: macro
owned_by: /cope.md
starts_with: [Goal, Map, Setting]
ends_with: [Chart, Decision ticket, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Brings something too big to settle in one conversation |  |  | C1 | judgement |  |  |
| 2 | Orc | Agrees the destination with the user: what will be settled when this is done. For a new project or a feature, the destination is its agreed spec | Goal, Map |  | C1 | judgement |  |  |
| 3 | Orc | Goes wide with the user, not deep: every decision that will be needed, which can be asked sharply now, which are still too vague, and what lies beyond the destination | Map |  | C1 | judgement |  |  |
| 4 | Orc | Proposes the chart and a decision ticket for each sharp question, with its type and what it waits on |  | Chart, Decision ticket | C2 | judgement |  |  |
| 5 | Gate | Runs the validation tool: each ticket asks one question, has a type, and nothing waits on itself | Chart, Decision ticket, Tool | Verdict | C5 | code | Tool runner |  |
| 6 | Library | Keeps the chart | Chart, Verdict | Chart | C4 | code |  |  |
| 7 | Gate | Writes the decision tickets to Beads with what blocks what | Decision ticket, Verdict | Decision ticket | C10 | code | Tracker |  |
| 8 | Gate | For each research ticket nothing blocks, assembles a read-only scoped task and starts a Runner | Decision ticket, Guidance unit, Setting | Scoped task | C6, C11 | code | Dispatcher |  |
| 9 | Runner | Finds the fact the decision waits on, and says where it came from | Scoped task | Report | C7 | judgement | Task, Context | task:own-words, context:pointed-cards-and-one-link |
| 10 | Gate | Closes the research ticket with the report as its answer, and stores an event for the Orc | Report, Decision ticket | Decision ticket, Event | C10 | code | Tracker, Ledger |  |
| 11 | Gate | Records the destination, the chart and each ticket written |  | Record |  | code | Every part |  |

Charting is the frame and settles nothing itself; each decision is settled by a grilling, in [Settling a decision](/stories/34-settling-a-decision.md). Where going wide finds nothing open, no chart is needed and the Orc says so. For a fresh project this follows the goal being pinned in [Starting COPE](/stories/11-starting-cope.md).

# Opens into lower stories

- Step 3, carried out by the Orc with the user: the Charting PlayBook.
- Step 7, inside the Gate: decision tickets in Beads beside build tickets.

# Findings

- A decision was only ever held in a conversation. Now an open one is a ticket, with what it waits on.
- The test for a ticket is whether the question can be stated sharply now, not whether it can be answered now.
- Research needs nobody present, so it runs while the user and the Orc talk.
- Taken from the wayfinder skill. Its 'map' is called a chart here.
