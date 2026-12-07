---
type: Story
title: "A report that disagrees"
description: "A Runner's report says one thing and the raw results the Gate captured say another. It goes to the Orc to judge, and is marked for a Retro."
level: macro
owned_by: /cope.md
starts_with: [Ticket, Scoped task, Changeset, Verdict]
ends_with: [Ticket, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Runner | Reports on what it did, including what the checks showed | Scoped task | Report | C7 | judgement | Return | return:account-not-result, return:truthful |
| 2 | Gate | Compares the report with the raw results it captured. They disagree: it refuses to land and stores an event | Report, Verdict | Event |  | code | Landing, Ledger |  |
| 3 | Orc | Reads both and judges what happened: a slip in wording, a result that was hard to read, or a report of something that did not happen | Inbox, Report, Verdict |  | C3 | judgement |  |  |
| 4 | Orc | Decides what happens to the ticket: go by the raw results as they stand, have the checks run again, or stop the Runner and start afresh |  |  | C2 | judgement |  |  |
| 5 | Gate | Carries that out, and marks the disagreement for the next Retro to walk through | Ticket | Ticket | C10 | code | Tracker, Unplaced |  |
| 6 | Gate | Records the report, the raw results and the Orc's judgement side by side | Report, Verdict | Record |  | code | Every part |  |

The raw results stand whatever the Orc judges. Its judgement is about what happens next and what the Retro should look at. The Retro's walkthrough is part of [A Retro proposal](/stories/07-retro-proposal.md).

# Opens into lower stories

- Step 2, inside the Gate: comparing a report with raw results.

# Findings

- The Orc is the judge of a disagreement. The Gate only finds it and refuses to land on it.
- Every disagreement is marked for a Retro, so a Runner PlayBook or a prompt wording that produces them gets looked at.
- This is where the wording of the Runner's purpose, 'say truthfully what happened', gets measured.
