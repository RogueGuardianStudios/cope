---
type: Journey
title: "A large change or refactor"
description: "The user wants a change too big to settle in one conversation. The open decisions are charted, settled one at a time, and only then planned and built."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Says they want a large change or a refactor, and roughly what | The Orc asking where it should end up, not how to build it | [Charting open decisions](/stories/33-charting-open-decisions.md) |
| 2 | Agrees the destination, and goes wide with the Orc over everything that would have to be decided | A chart: the destination, the open decisions by name with what waits on what, what is still too vague to ask, and what is out of scope | [Charting open decisions](/stories/33-charting-open-decisions.md) |
| 3 | Carries on talking while research runs | Findings arriving on the research decisions, each saying where it came from | [Charting open decisions](/stories/33-charting-open-decisions.md) |
| 4 | Takes the open decisions one at a time, in any order nothing blocks | Each one settled going into the map, and one line added to the chart | [Settling a decision](/stories/34-settling-a-decision.md) |
| 5 | Drives a prototype where the question is how something should behave or look | Something rough to click through or choose between, then thrown away | [Prototyping to decide](/stories/35-prototyping-to-decide.md) |
| 6 | Sees a vague area become sharp enough to ask, and rules something out | New decisions on the chart, and a line under out of scope with the reason | [Settling a decision](/stories/34-settling-a-decision.md) |
| 7 | Closes COPE and comes back days later | The chart as they left it: what is settled, what is open, what can be taken now | [Starting COPE](/stories/11-starting-cope.md), [Settling a decision](/stories/34-settling-a-decision.md) |
| 8 | Reaches the destination: nothing is left to decide | The new shape on the map, and what it conflicts with in the standing specs and tickets | [Changing something agreed](/stories/18-changing-something-agreed.md) |
| 9 | For a refactor, allows the existing tests to be run first | What is verified today, so a later failure is not ambiguous | [A baseline for existing code](/stories/25-a-baseline-for-existing-code.md) |
| 10 | Has the work specified, planned and run | Specs, a plan, tickets moving across the graph | [Going down a level](/stories/14-going-down-a-level.md), [Cutting tickets](/stories/02-cutting-tickets.md), [A ticket to landing](/stories/03-ticket-to-landing.md) |
| 11 | Watches it work and approves | The merge to main | [The final merge](/stories/06-final-merge.md) |

# Findings

1. **A decision was never tracked.** It existed only inside a conversation. A decision ticket holds an open question, what it waits on, and its answer.
2. **The same steps serve a fresh project.** Working out a new project's shape is charting with the destination "the top level of the map is agreed". Steps 1 to 7 are then the middle of [A new project to its first merged work](/journeys/01-new-project-to-first-merge.md).
3. **Plan, don't do.** Charting produces decisions, not work. The pull to start building is the sign the destination has been reached and it is time to write specs.
4. **Not charting what cannot yet be seen** is the rule already agreed for nodes, applied to questions.
5. **Out of scope is written down with its reason,** so the same thing is not argued again.
6. **A prototype moves a judgement of feel to before the spec.** Until now the only place for one was the demonstration at the end.
7. **For a refactor, "done" is that behaviour did not change.** The pinning and proving written for ports apply to it unchanged: the code before is the reference.
8. **Keeping the Orc sharp.** The wayfinder skill settles one decision per sitting because a full context reasons worse. Here that is a handoff: [Handing off to a fresh context](/stories/36-handing-off-to-a-fresh-context.md). The Charting PlayBook can call for one after each settled decision.
