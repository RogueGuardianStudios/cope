---
type: Journey
title: "Coming back to a project"
description: "The user closed COPE with work in flight and returns later. They catch up, answer what was waiting, and carry on."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Runs /cope in a fresh session and picks the project | The Orc, the frontend, and the map as they left it | [Starting COPE](/stories/11-starting-cope.md) |
| 2 | Reads what happened since last time | One digest: what landed, what was parked and why, what failed, which proposals are waiting | [Starting COPE](/stories/11-starting-cope.md), fed by [Closing COPE](/stories/12-closing-cope.md) |
| 3 | Answers the questions that parked work | The parked tickets resuming | [A question while away](/stories/05-question-while-away.md) |
| 4 | Asks where things stand | The plan: each ticket's state, what is running, what is blocked and by what | [Asking about the project](/stories/21-asking-about-the-project.md) |
| 5 | Looks at a ticket that landed without them watching | What it changed, the raw results of its checks, and its demonstration | [Asking about the project](/stories/21-asking-about-the-project.md) |
| 6 | Finds the code was changed outside COPE while it was closed | The change reported, and what it does to the map's bindings | [A change outside COPE](/stories/19-a-change-outside-cope.md) |
| 7 | Changes their mind about something already agreed, with tickets cut from it | The tickets that depend on it named; on their word, those withdrawn and the node back to specified | [Changing something agreed](/stories/18-changing-something-agreed.md) |
| 8 | Asks for a new feature | The same walk as a new project, kept to the feature: a chart where several decisions are open, then its journeys, stories, behaviours and spec. Where nothing is open, no chart | [Charting open decisions](/stories/33-charting-open-decisions.md), [Settling a decision](/stories/34-settling-a-decision.md) |
| 9 | Lets the rest of the work run | Tickets moving across the graph | [A ticket to landing](/stories/03-ticket-to-landing.md) |
| 10 | Watches it work and approves | The merge to main | [The final merge](/stories/06-final-merge.md) |

# Findings

1. **Asking where things stand, and inspecting one landed ticket.** Written: [Asking about the project](/stories/21-asking-about-the-project.md). Looking needs context, so the Orc has a read-only Runner gather it where the plan and the inbox do not already answer.
2. **A change made outside COPE.** Written: [A change outside COPE](/stories/19-a-change-outside-cope.md). Every journey is walked again from the top, then the lower levels the change reaches are found.
3. **Changing a decision with work in flight.** Written: [Changing something agreed](/stories/18-changing-something-agreed.md). The tickets it overtakes and the old spec are superseded, and a new plan is made.
4. **The digest has to survive a close.** Settled: the inbox is a view of the Gate's own store, the events not yet handled. Nothing separate is kept between sessions, so the same events are there after a close or a crash. It is the Orc's, with a narrower view of what is waiting on the user.
