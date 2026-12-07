---
type: Journey
title: "Something goes wrong"
description: "Work fails, misbehaves, or COPE itself stops. The user finds out, understands why, and decides what happens next."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Is told a ticket has failed | Its failure class, the raw results, and what was already tried | [Checks fail](/stories/04-checks-fail.md) |
| 2 | Reads the Orc's diagnosis and the ways forward | Options: split the node, correct a check, abandon | [Checks fail](/stories/04-checks-fail.md) |
| 3 | Chooses to split the node | The node broken down further, a new spec, new tickets | [Going down a level](/stories/14-going-down-a-level.md), [Cutting tickets](/stories/02-cutting-tickets.md) |
| 4 | Chooses to correct a check that was wrong | A new spec replacing the old one, and the tickets cut from the old one superseded | [Changing something agreed](/stories/18-changing-something-agreed.md) |
| 5 | Chooses to abandon the work | Its tickets closed as abandoned, its branch kept, the node back where it was | [Changing something agreed](/stories/18-changing-something-agreed.md) |
| 6 | Sees a Runner going wrong and stops it | The Runner ended, its work so far kept, the ticket waiting on their word | [Stopping a Runner](/stories/17-stopping-a-runner.md) |
| 7 | Finds that something already merged does not do what was agreed | A bug: the check that should have caught it written first, then the fix | [A bug](/stories/16-a-bug.md) |
| 8 | Loses COPE mid-work: the CLI dies or the machine restarts | At the next /cope, what was in flight: finished, set back to ready, or left with unfinished work, and nothing half-landed | [Recovering from a crash](/stories/15-recovering-from-a-crash.md) |
| 9 | Finds a Runner's report said one thing and the raw results another | The disagreement, judged by the Orc and marked for a Retro | [A report that disagrees](/stories/20-a-report-that-disagrees.md) |
| 10 | Is asked whether a Runner may touch something outside its ticket | What it reached for, why it says it needs it, and that nothing was changed | [A call outside a task's paths](/stories/37-a-call-outside-a-tasks-paths.md) |

# Findings

1. **Replacing a spec, and abandoning.** Written as one story: [Changing something agreed](/stories/18-changing-something-agreed.md). They are the same thing with different amounts put back.
2. **Stopping a Runner.** Written: [Stopping a Runner](/stories/17-stopping-a-runner.md). The Gate acts on the user's word at once, without waiting for the Orc.
3. **A bug.** Written: [A bug](/stories/16-a-bug.md). The fix may land only if the new check fails on the code as it was and is met on the code as fixed.
4. **A crash.** Written: [Recovering from a crash](/stories/15-recovering-from-a-crash.md). A landing is recorded as starting before it happens, so one cut short can be told apart.
5. **A report that disagrees with the raw result.** Written: [A report that disagrees](/stories/20-a-report-that-disagrees.md). The Orc is the judge, and it is marked for a Retro.
6. **Every step of this journey now opens into a story.**
