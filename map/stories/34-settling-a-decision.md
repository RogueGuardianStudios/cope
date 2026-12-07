---
type: Story
title: "Settling a decision"
description: "One open decision is taken up, settled by the user, and put into the map. What it makes clear becomes new tickets; what it rules out is written down."
level: macro
owned_by: /cope.md
starts_with: [Chart, Decision ticket, Map]
ends_with: [Map, Chart, Decision ticket, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Orc | Asks which decisions can be taken now |  |  | C2 | judgement |  |  |
| 2 | Gate | Returns the tickets that are open, blocked by nothing and not claimed, by name | Decision ticket |  | C10, C3 | code | Tracker |  |
| 3 | Orc | Takes the one the user names, or chooses the next | Chart |  | C3, C1 | judgement |  |  |
| 4 | Gate | Claims it, so nothing else takes it up | Decision ticket | Decision ticket | C10 | code | Tracker |  |
| 5 | Orc | Settles it with the user by a grilling, as the Grilling PlayBook lays down, calling out any vague word and offering a measurable case | Decision ticket, Map |  | C1 | judgement |  |  |
| 6 | User | Gives the decision |  | Answer | C1 | judgement |  |  |
| 7 | Orc | Puts the decision through as a map change, with a ticket for each question the answer has made sharp, and a line for anything it rules out of scope | Answer | Map change, Decision ticket, Chart | C2 | judgement |  |  |
| 8 | Gate | Runs the validation tool on the changes | Map change, Decision ticket, Chart, Tool | Verdict | C5 | code | Tool runner |  |
| 9 | Library | Applies the map change and updates the chart: one line under decisions so far, and what became a ticket taken out of not yet specified | Map change, Chart, Verdict | Map, Chart | C4 | code |  |  |
| 10 | Gate | Closes the ticket with its answer and writes the new ones | Answer, Decision ticket | Decision ticket | C10 | code | Tracker |  |
| 11 | Gate | Records the question, the answer in the user's words, and what followed from it | Answer | Record |  | code | Every part |  |

A prototype ticket goes through [Prototyping to decide](/stories/35-prototyping-to-decide.md) between steps 4 and 6. When no ticket is open and nothing is left under not yet specified, the destination is reached, and the spec is written and put to the user, or for a change to something standing, [Changing something agreed](/stories/18-changing-something-agreed.md).

# Opens into lower stories

- Step 5, carried out by the Orc with the user: the conversation that settles one decision.

# Findings

- The Orc never answers for the user. A decision is settled only by the user's own word.
- A decision lives in one place. The chart holds a line that points at it and never restates it.
- Something found to lie beyond the destination is closed and written under out of scope with the reason. It is not a step on the way.
- A decision that undoes an earlier ticket has that ticket changed or closed in the same step.
- A decision ticket need not be taken up before it is closed. Any open one may be closed with the user's words, so steps 4 and 10 are the usual order and not a rule. Settled in the grilling kept at /grillings/2026-11-22-open-decisions-of-the-decision-tickets-spec.md.
