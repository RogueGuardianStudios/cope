---
type: Story
title: "Recovering from a crash"
description: "COPE died without closing: the CLI was killed or the machine restarted. At the next start nothing is lost, nothing is half-landed, and the user is told what was interrupted."
level: macro
owned_by: /cope.md
starts_with: [Project, Record, Ticket, Map]
ends_with: [Ticket, Event, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Opening the project, finds in its store that the last session never recorded a close | Project, Record |  |  | code | Session |  |
| 2 | Gate | Reads from Beads which tickets were claimed and never closed, and takes back each one whose Runner's lease has lapsed | Ticket | Ticket | C10 | code | Tracker |  |
| 3 | Gate | Compares the integration branch with the record: a landing recorded as started and never as finished is either on the branch, and is marked landed, or not, and its ticket is set back to ready | Record, Ticket | Ticket | C12, C10 | code | Landing |  |
| 4 | Gate | Releases the merge slot if the session that held it is gone |  |  | C10 | code | Landing |  |
| 5 | Library | Finds any node file left half-written and restores its last agreed version | Map | Map | C4 | code |  |  |
| 6 | Gate | Looks in each interrupted ticket's worktree for work that was saved | Ticket |  | C12 | code | Dispatcher |  |
| 7 | Gate | Stores an event for each ticket: landed after all, set back to ready, or left with unfinished work | Ticket | Event |  | code | Ledger |  |
| 8 | Orc | Reads the inbox and tells the user what the crash interrupted and where each piece stands | Inbox |  | C3, C1 | judgement |  |  |
| 9 | User | For a ticket with unfinished work, decides: carry on from it, or start that ticket fresh |  | Answer | C1 | judgement |  |  |
| 10 | Orc | Passes the decision on unchanged | Answer |  | C2 | judgement |  |  |
| 11 | Gate | Assembles a scoped task, with the saved work or without it, and starts a Runner. The frontier advances again | Answer, Ticket | Scoped task | C6, C11 | code | Dispatcher |  |
| 12 | Gate | Records what was found and what was done about it |  | Record |  | code | Every part |  |

Nothing here needs a clean close. The same steps run after any start, and find nothing to do when the last session closed properly.

# Opens into lower stories

- Steps 1 to 7, inside the Gate: what is written before and after each thing that must not be left half-done.

# Findings

- A landing must be recorded as starting before it happens and as finished after, or a half-finished one cannot be told from one that never began. Added to the Gate.
- A Runner whose Gate has died can do nothing: every tool it has is one the Gate serves. So a crash cannot leave a Runner changing the workspace on its own. This follows from using no hooks.
- Taking back a ticket whose Runner died relies on Beads' leases. That is one of the things to prove by trial.
- Whether to carry on from unfinished work is the user's decision here. It could become a setting once use shows which answer is usual.
