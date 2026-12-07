---
type: Story
title: "Changing something agreed"
description: "The user decides a feature or a process is not running as intended, or not as they now want it. Where the change conflicts with a standing plan, a spec or the map, they work out the new shape with the Orc, the artifacts are updated, and a new plan is made."
level: macro
owned_by: /cope.md
starts_with: [Map, Spec, Ticket, Plan, Story]
ends_with: [Map, Ticket, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Says something is not as intended, or not as they now want it |  |  | C1 | judgement |  |  |
| 2 | Orc | Works out with the user what the change is, and asks what it conflicts with | Map |  | C1, C2 | judgement |  |  |
| 3 | Gate | Runs the impact tool: the nodes, connections, specs and tickets the change touches, and which of those tickets are proposed, running or landed | Map, Spec, Ticket, Tool | Verdict | C5, C4, C10 | code | Tracker, Tool runner |  |
| 4 | Orc | Shows the user the conflicts, and they work out the new shape together | Verdict |  | C3, C1 | judgement |  |  |
| 5 | User | Agrees the change, and what happens to the work in flight |  | Answer | C1 | judgement |  |  |
| 6 | Orc | Proposes the map changes and passes the user's word on unchanged | Answer, Map | Map change | C2 | judgement |  |  |
| 7 | Gate | Ends the Runners on tickets the change overtakes, keeping their work, and marks those tickets and the old spec as superseded | Answer, Ticket, Spec | Ticket, Event | C11, C12, C10 | code | Dispatcher, Tracker |  |
| 8 | Gate | Runs the validation tool on the changes and passes the valid ones to the Library | Map change, Tool | Verdict | C5, C4 | code | Tool runner, Librarian |  |
| 9 | Library | Applies the changes | Map change, Verdict | Map | C4 | code |  |  |
| 10 | Gate | Runs the story-walking tool over the stories of every level the change touched | Story, Map, Tool | Verdict | C5 | code | Tool runner |  |
| 11 | Gate | Records the change, what it superseded and the user's words | Answer | Record |  | code | Every part |  |

A new spec is then written and agreed as in [Going down a level](/stories/14-going-down-a-level.md), and a new plan cut as in [Cutting tickets](/stories/02-cutting-tickets.md). Abandoning is this story with nothing put in its place: the tickets are superseded and no new spec is written. Work that has already landed is not undone here; taking it out is new work with its own spec.

# Opens into lower stories

- Step 3, inside the Gate: working out what a change touches.
- Step 7, inside the Gate: superseding tickets and a spec.

# Findings

- One story covers replacing a spec, changing something with tickets in flight, and abandoning. They are the same thing with different amounts put back.
- A spec is never edited. The old one is superseded and a new one is written, so every ticket still answers to the spec it was cut from.
- Nothing here undoes landed work. That needs deciding as its own piece of work.
