---
type: Journey
title: "Bringing in existing code"
description: "The user points COPE at a folder that already holds a codebase, gets a map of it, corrects it, and starts changing it."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Runs /cope and picks a folder that already has code in it | The Orc saying this is code that is not yet a COPE project | [Starting COPE](/stories/11-starting-cope.md) |
| 2 | Lets it be mapped, and is asked nothing | Progress, then the map: the parts, the code graph and the kinds, every node marked as extracted | [Extracting a map](/stories/10-extracting-a-map.md) |
| 3 | Reads the map, and corrects what they wish to | A corrected node marked as decided. Nothing has to be corrected before work starts | [Extracting a map](/stories/10-extracting-a-map.md), [Deciding a node](/stories/01-deciding-a-node.md) |
| 4 | Leaves marked as not understood the code nobody can explain | That code flagged, and not forced into a node | [Extracting a map](/stories/10-extracting-a-map.md) |
| 5 | Asks how a part compares with a standard Domain ontology | What the ontology expects that is present, missing, or arranged differently | [Extracting a map](/stories/10-extracting-a-map.md) |
| 6 | Is asked whether COPE may run the project's own tests | Which parts are verified by tests that were met, and that everything else is unverified | [A baseline for existing code](/stories/25-a-baseline-for-existing-code.md) |
| 7 | Says what they want done in it: a feature, a refactor, a port | The goal, pinned | [Starting COPE](/stories/11-starting-cope.md) |
| 8 | Charts it as in a new project, kept to that goal | Journeys, stories and behaviours written only for what the goal touches, then its spec | [Charting open decisions](/stories/33-charting-open-decisions.md), [Settling a decision](/stories/34-settling-a-decision.md), [Going down a level](/stories/14-going-down-a-level.md) |
| 9 | Has the work planned and run | A plan, then tickets moving across the graph | [Cutting tickets](/stories/02-cutting-tickets.md), [A ticket to landing](/stories/03-ticket-to-landing.md) |
| 10 | Watches it work and approves | The merge to main | [The final merge](/stories/06-final-merge.md) |

# Findings

1. **The map comes first and the goal after.** First Contact finds what is there with nothing asked. The goal is what the user wants done in it.
2. **Code with no purpose.** Settled: First Contact is best effort. What nobody can explain is left marked as not understood.
3. **Comparing existing code with a Domain ontology.** Settled: it is part of the Orc's help when it walks the user through the extracted map, not a separate process.
4. **A baseline.** Written: [A baseline for existing code](/stories/25-a-baseline-for-existing-code.md). The Orc asks before running the project's tests. With no tests, or a no, nothing is assumed to work: all the code is an attempt at a goal, unverified until proven otherwise.
5. **Existing tests are tied to nodes** by the binding tool in that story, which is what lets a later ticket know which of them guard the code it touches.
