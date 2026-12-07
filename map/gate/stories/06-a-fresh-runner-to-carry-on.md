---
type: Story
title: "A fresh Runner to carry on"
description: "Work stopped part way: a question was answered, COPE crashed, or the fix rounds were used up. A fresh Runner is started with what was saved, and without the last Runner's context."
level: gate
owned_by: /gate.md
opens: [05-12, 15-11, 04-4]
starts_with: [Answer, Ticket, Setting, Changeset, Verdict]
ends_with: [Scoped task, Handoff]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By |
|---|---|---|---|---|---|---|
| 1 | Dispatcher | Is asked to carry a ticket on, and asks for where it stands | Ticket |  |  | code |
| 2 | Tracker | Returns the ticket and its state: parked on a question, set back to ready, or failed a round | Ticket |  | C10a | code |
| 3 | Ledger | Returns what was saved: the last Runner's parting note where it left one, the question and its answer, what that Runner wrote, ran and was shown, and for a failure the raw results of each round | Answer, Verdict |  |  | code |
| 4 | Dispatcher | Looks in the ticket's worktree for work saved there | Changeset |  | C12a | code |
| 5 | Rules | Returns the budget left, and for a failure whether a tier up is allowed. Where the budget is gone, the story stops here | Setting |  |  | code |
| 6 | Dispatcher | Asks the Library for the guidance, as for the first Runner | Guidance unit |  | C8 | code |
| 7 | Dispatcher | Assembles the scoped task: the ticket as before, then what is new. The answer, in the user's words. Or what was tried and the raw results of each round, and not the last Runner's account of why it failed | Ticket, Answer, Verdict, Changeset, Setting, Guidance unit | Scoped task |  | code |
| 8 | Dispatcher | Makes the handoff from what the Ledger returned, with the parting note set apart as the last Runner's own account, and keeps it as a file named for the new Runner alone | Answer, Verdict | Handoff |  | code |
| 9 | Guard | Takes the same paths and grants as before | Scoped task |  |  | code |
| 10 | Dispatcher | Starts a session on the agent host with only the Gate's tools, at that model and effort level | Scoped task |  | C11 | code |
| 11 | Dispatcher | Hands the Runner its scoped task | Scoped task |  | C6a | code |
| 12 | Guard | Refuses every call from the Runner until it has called for its handoff, hands it over, and records that it was read | Handoff |  | C6b | code |
| 13 | Runner | Reads its handoff first, then carries on from the saved work, or starts again where there is none | Scoped task, Handoff |  | C7a | judgement |

# Findings

- Whether work is carried on in a fresh session or an earlier one resumed is laid down by the PlayBook. This story walks the fresh one, which gets only what was saved and none of the last Runner's context.
- After a failure it is given raw results and not the last Runner's explanation, so it does not inherit a wrong idea of what went wrong.
- A tier up happens only where the Rules allow it. The Dispatcher does not decide it.
