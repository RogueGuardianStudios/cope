---
type: Story
title: "Closing COPE"
description: "The CLI closes. Nothing new starts, running Runners finish or are parked, and COPE shuts down."
level: macro
owned_by: /cope.md
starts_with: [Project, Ticket, Setting]
ends_with: [Record, Event]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Closes the CLI, or tells the Orc to stop |  |  | C1 | judgement |  |  |
| 2 | Gate | Sees its connection to the agent host drop |  |  | C18 | code | Session |  |
| 3 | Gate | Stops advancing the frontier. No new ticket is claimed | Ticket |  | C10 | code | Tracker |  |
| 4 | Gate | Where a Runner is still working when COPE closes, lets it carry on until the time limit the settings give, and takes what it hands in | Setting | Changeset, Report | C7 | code | Dispatcher |  |
| 5 | Gate | Has the finished work's checks run and captures their raw results, then lands what meets its condition, as in [A ticket to landing](/stories/03-ticket-to-landing.md) | Tool, Changeset | Verdict, Ticket | C5, C10, C12 | code | Tool runner, Landing |  |
| 6 | Gate | At the limit, saves the state of any Runner still working and ends its session |  | Event | C11, C12 | code | Dispatcher |  |
| 7 | Gate | Files an event for each ticket landed or parked, for the next start's digest | Report | Event |  | code | Ledger |  |
| 8 | Gate | Records the close, releases the project and stops. The frontend shows that COPE has closed |  | Record | C9 | code | Session |  |

The final merge to main never happens in this story. It needs the user's approval, so it waits for the next session.

# Opens into lower stories

- Steps 3 to 8, inside the Gate: an orderly shutdown.

# Findings

- The Gate lives exactly as long as the session, so there is no background process to find, join or take over.
- Seeing the close needs no hook: the connection from the agent host drops.
- "Finish" has a time limit, which is a setting, or a stuck Runner would hold COPE open.
- Letting a Runner finish is the Gate's step, and happens only where COPE closes while work is being done. The Runner does nothing new: it carries on with the step it was already taking. Settled by the user on 2026-11-22.
