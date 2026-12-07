---
type: Story
title: "Stopping a Runner"
description: "The user sees a Runner going wrong and stops it. Its work is kept, and the user decides what happens next."
level: macro
owned_by: /cope.md
starts_with: [Ticket, Scoped task]
ends_with: [Ticket, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Tells the Orc to stop a Runner, or presses stop on it in the frontend |  | Answer | C1, C16 | judgement |  |  |
| 2 | Gate | Receives the instruction, passed on unchanged by the Orc or as an event from the frontend | Answer |  | C2, C9 | code | Desk |  |
| 3 | Gate | Ends the Runner's session at once, keeping its worktree and everything it had done | Scoped task |  | C11, C12 | code | Dispatcher |  |
| 4 | Gate | Marks the ticket as stopped by the user, which is not a failure, and holds it. Tickets that depend on it wait; the rest carry on | Ticket | Ticket, Event | C10 | code | Tracker |  |
| 5 | Orc | Asks the user what next: carry on from the saved work with a fresh Runner, start the ticket again, change the spec, or abandon | Inbox |  | C3, C1 | judgement |  |  |
| 6 | User | Decides |  | Answer | C1 | judgement |  |  |
| 7 | Orc | Passes the decision on unchanged | Answer |  | C2 | judgement |  |  |
| 8 | Gate | Records the stop, who asked for it and what was decided | Answer | Record |  | code | Every part |  |

Carrying on resumes the ticket as in [A question while away](/stories/05-question-while-away.md), steps 12 to 15. Changing the spec and abandoning have no stories yet.

# Opens into lower stories

- Step 3, inside the Gate: ending a session without losing its work.

# Findings

- Stopping is the user's decision, so the Gate acts on it at once without waiting for the Orc. A stop pressed in the frontend works even while the Orc is mid-reply. Added to the Gate and the Frontend.
- Stopped by the user is not a failure. It does not count against the ticket and does not start the fix ladder.
- Two of the four ways forward, changing the spec and abandoning, still have no story.
