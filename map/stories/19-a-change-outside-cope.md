---
type: Story
title: "A change outside COPE"
description: "The workspace was changed without a ticket: by hand, by a pull, by another tool. If it could affect what COPE holds, every journey is walked again, and then the lower levels it touches are found."
level: macro
owned_by: /cope.md
starts_with: [Map, Binding, Story, Ticket]
ends_with: [Binding, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | At a start, or before a landing, runs the tool that finds changes in the workspace no ticket made | Tool | Verdict | C5, C12 | code | Tool runner |  |
| 2 | Gate | Stores an event saying what changed | Verdict | Event |  | code | Ledger |  |
| 3 | Orc | Reads it and judges whether the change could affect what COPE holds about the project | Inbox |  | C3 | judgement |  |  |
| 4 | Orc | Asks for every journey to be walked again |  |  | C2 | judgement |  |  |
| 5 | Gate | Runs the binding tool on what changed, then the story-walking tool over every journey and the stories they open into | Tool, Story, Map | Binding, Verdict | C5, C12, C4 | code | Tool runner |  |
| 6 | Orc | Reads the raw results: whether the logic still holds from the top down | Verdict |  | C3 | judgement |  |  |
| 7 | Orc | Asks which lower levels are affected |  |  | C2 | judgement |  |  |
| 8 | Gate | Runs the drift tool: the nodes whose realisation no longer matches, and the specs and tickets that rest on them | Tool, Binding, Map, Ticket | Verdict | C5, C10 | code | Tracker, Tool runner |  |
| 9 | Orc | Tells the user what changed, what still holds and what is affected | Verdict |  | C3, C1 | judgement |  |  |
| 10 | User | Decides what to do about what is affected |  | Answer | C1 | judgement |  |  |
| 11 | Orc | Passes the decision on unchanged | Answer |  | C2 | judgement |  |  |
| 12 | Gate | Records the change, the walk and the decision | Answer | Record |  | code | Every part |  |

A change the Orc judges cannot affect anything COPE holds is recorded at step 3 and goes no further. Otherwise the user's decision continues as [Changing something agreed](/stories/18-changing-something-agreed.md) or [A bug](/stories/16-a-bug.md).

# Opens into lower stories

- Steps 1, 5 and 8, inside the Gate: finding an outside change, and what it reaches.

# Findings

- The check runs top down: the journeys first, to see the logic is still sound, then the lower levels the change could reach.
- Whether a change matters is the Orc's judgement. Finding it, and finding what it touches, are tools.
- This is the same story-walking tool that tests the map before anything is built, used again after something changed underneath it.
