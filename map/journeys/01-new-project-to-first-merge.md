---
type: Journey
title: "A new project, from opening COPE to the first merged work"
description: "The user's own walkthrough: create a project, agree the goal and what done looks like, chart its journeys, parts and behaviours, agree its spec, then plan and run work."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

A journey is told from the user's side: what they do and what they see. Each step opens into one or more macro stories. A step with no story to open into is a finding.

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Runs /cope and picks a folder for a new project | The Orc in the CLI, the frontend, any gap this host has, and an empty map | [Starting COPE](/stories/11-starting-cope.md) |
| 2 | Says what kind of project it will be, and picks a preset or none | What the preset sets, anything it needs that is missing, and the settings to confirm before they lock | [Setting up a new project](/stories/24-setting-up-a-new-project.md) |
| 3 | Talks with the Orc about the goal of the project and what done looks like | The goal, pinned, with a value wherever "done" can be measured | [Starting COPE](/stories/11-starting-cope.md) |
| 4 | Agrees where charting ends: a spec for the whole project. Goes wide with the Orc over everything that would have to be decided | A chart: the destination, the open decisions by name, what is still too vague to ask, and what is out of scope | [Charting open decisions](/stories/33-charting-open-decisions.md) |
| 5 | Carries on talking while research runs | Findings arriving on the research decisions, each saying where it came from | [Charting open decisions](/stories/33-charting-open-decisions.md) |
| 6 | Walks the project from its own user's side, one journey at a time | Each journey on the map as it is agreed |  |
| 7 | Goes through the stories those journeys open into, deciding each part of the project as a story needs it | Each part appearing as a node with its connections, and one line added to the chart for each decision | [Settling a decision](/stories/34-settling-a-decision.md), [Deciding a node](/stories/01-deciding-a-node.md) |
| 8 | Is offered a Domain ontology where the parts being decided fit one, and settles each overlap | The placed section on the map, marked with where it came from and its version | [Placing a Domain ontology](/stories/13-placing-a-domain-ontology.md) |
| 9 | Drives a prototype where a decision is about how something should behave or look | Something rough to press through or choose between, then kept only as evidence | [Prototyping to decide](/stories/35-prototyping-to-decide.md) |
| 10 | Gives the behaviours of each part, with values | Each behaviour on its part, with the value that says it is met | [Deciding a node](/stories/01-deciding-a-node.md) |
| 11 | Looks at what has been decided so far | The same cards as a drawn map and as a wiki, each node marked sketched | [Looking in the frontend](/stories/23-looking-in-the-frontend.md) |
| 12 | Is asked to run /clear then /cope when the conversation has grown long | The Orc picking up where they left off, from its handoff | [Handing off to a fresh context](/stories/36-handing-off-to-a-fresh-context.md) |
| 13 | Reaches the destination, with nothing left to decide, and agrees the spec for the whole project | The spec: every behaviour naming its check, the WorkBooks chosen, and any kinds the project adds | [Going down a level](/stories/14-going-down-a-level.md) |
| 14 | Has one part given a spec of its own, only where the whole one is too coarse to cut tickets from | That part's spec | [Going down a level](/stories/14-going-down-a-level.md) |
| 15 | Asks for the work to be planned | A plan: slices, what blocks what, and the checks that passed | [Cutting tickets](/stories/02-cutting-tickets.md) |
| 16 | Lets the work run, and answers what is asked | Tickets moving across the graph: running, parked, failed, landed | [A ticket to landing](/stories/03-ticket-to-landing.md), [Checks fail](/stories/04-checks-fail.md), [A question while away](/stories/05-question-while-away.md) |
| 17 | Watches it work and approves | A demonstration to run, then the merge to main, and the map showing each behaviour as shown | [The final merge](/stories/06-final-merge.md) |
| 18 | Decides on what COPE suggests | Proposals with their evidence | [A Retro proposal](/stories/07-retro-proposal.md) |

# Findings

1. **The shape of a project is charted, not decided in one sitting.** Steps 4 to 10 replace a single step that had the user and the Orc break the goal into systems in one conversation. Open decisions are now tickets, research runs beside the conversation, and what is ruled out is written down.
2. **A small project needs no chart.** Where going wide at step 4 finds nothing open, the Orc says so and the journeys, parts and behaviours are decided directly, as in [Deciding a node](/stories/01-deciding-a-node.md).
3. **The whole project is specified before work is planned.** Journeys come first, the parts are decided as the stories need them, and behaviours come before the spec. A part is taken further only where the whole spec is too coarse.
4. **The first run of this journey found six gaps,** all since settled: starting COPE, placing a Domain ontology, going down a level, stories as artifacts, the spec as an artifact, and the order of fleshing out.
5. **Step 6 has no story to open into.** No story covers writing a journey of the project being made. Steps 13 and 14 open into [Going down a level](/stories/14-going-down-a-level.md), which was written for one part at a time; whether it needs changing now that a spec for the whole project comes first has not been checked.

Every step but step 6 opens into a story.
