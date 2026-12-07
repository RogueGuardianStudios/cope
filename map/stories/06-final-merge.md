---
type: Story
title: "The final merge"
description: "Every ticket of a plan has landed. The work is reviewed, shown to the user, approved and merged to main."
level: macro
owned_by: /cope.md
starts_with: [Plan, Ticket, Changeset, Demonstration, Setting]
ends_with: [Answer, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Sees the plan's last ticket close and starts a Runner to review the whole integration branch with fresh eyes | Plan, Ticket | Scoped task | C10, C6, C11 | code | Tracker, Dispatcher |  |
| 2 | Runner | Reviews the branch and reports what it found | Scoped task, Changeset | Report | C7 | judgement | Guidance, Starting state | guidance:method, starting-state:anothers-worktree |
| 3 | Gate | Findings: writes a fix ticket from the report, which runs as [A ticket to landing](/stories/03-ticket-to-landing.md) | Report | Ticket | C10 | code | Tracker |  |
| 4 | Gate | Has the checks at the level above the tickets run, and captures their raw results | Tool | Verdict | C5, C13 | code | Tool runner |  |
| 5 | Gate | Compares against the rule for a delegated merge: every condition met, nothing built on an assumption, no behaviour left without a value | Verdict, Report, Setting | Event |  | code | Landing |  |
| 6 | Orc | Where the rule is not met or nothing was delegated, shows the user what is to be merged and how to see it working | Event, Demonstration, Verdict |  | C3, C1 | judgement |  |  |
| 7 | User | Runs the demonstration and approves | Demonstration | Answer | C1 | judgement |  |  |
| 8 | Orc | Passes the approval on unchanged | Answer |  | C2 | judgement |  |  |
| 9 | Gate | Compares the approval with what was shown. The same: merges the integration branch to main | Answer, Changeset |  | C12 | code | Landing |  |
| 10 | Gate | Closes the plan and records the review, the approval and the merge | Report | Record, Event | C10 | code | Tracker |  |

The plan closing starts [A Retro proposal](/stories/07-retro-proposal.md).

# Opens into lower stories

- Steps 5 and 9, inside the Gate: permissions, and how an approval is bound to what was shown.
- Step 2, inside the Runner: a review.

# Findings

- Whether to merge is the user's decision. The Gate only compares the approval with what was shown.
- A delegated merge is the user's decision made in advance, with conditions. The Gate compares against those conditions and asks if any is not met.
- "Done is something you can watch" is an artifact, Demonstration.
