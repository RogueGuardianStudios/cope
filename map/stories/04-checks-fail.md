---
type: Story
title: "Checks fail"
description: "A ticket's raw results do not meet its condition, and it goes up the fix ladder: fix rounds, one tier up, then to the user."
level: macro
owned_by: /cope.md
starts_with: [Ticket, Scoped task, Changeset, Verdict, Setting]
ends_with: [Record, Event]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Refuses to land: the raw results do not meet the condition. Sorts the failure by rule and hands the raw results to the Runner that built it | Verdict |  | C6 | code | Landing, Dispatcher |  |
| 2 | Runner | Decides what to change, and fixes it | Verdict, Scoped task | Changeset, Report | C7 | judgement | Starting state, Return | starting-state:resumed-session, guidance:method, return:shape-is-checked |
| 3 | Gate | Has the checks run again as before, and compares the new raw results with the last round's | Tool | Verdict | C6, C5 | code | Tool runner, Landing |  |
| 4 | Gate | Not improving, or the rounds the settings allow are used up: checks the budget, then starts a fresh Runner one tier up with the ticket, the failed changeset and the raw results | Setting, Ticket, Changeset, Verdict | Scoped task | C6, C11 | code | Rules, Dispatcher |  |
| 5 | Runner | Builds again | Scoped task | Changeset, Report | C7 | judgement | Starting state, Agent profile | starting-state:resumed-session, profile:where-it-writes |
| 6 | Gate | Condition still not met: marks the ticket failed with its class and files an event | Verdict | Ticket, Event | C10 | code | Tracker, Ledger |  |
| 7 | Orc | Reads the event and proposes ways forward with a diagnosis | Event, Report, Verdict |  | C3, C1 | judgement |  |  |
| 8 | User | Decides: split the node, correct a check, or abandon |  | Answer | C1 | judgement |  |  |
| 9 | Orc | Passes the decision on unchanged | Answer |  | C2 | judgement |  |  |
| 10 | Gate | Records the rounds, tiers, cost and decision | Answer | Record |  | code | Every part |  |

A decision to split a node or correct a check continues as [Deciding a node](/stories/01-deciding-a-node.md). The failed changeset's branch is kept.

# Opens into lower stories

- Steps 1 to 4, inside the Gate: the ladder's rules and the budget.

# Findings

- What to change after a failure is the Runner's decision. When to stop trying is a rule in the settings, which the Gate enforces by comparing rounds.
- A failure class the Gate's rules do not cover goes to an agent. The Gate does not guess.
