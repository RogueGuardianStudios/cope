---
type: Story
title: "A hand edit"
description: "A map file is changed outside COPE, by a person or a git merge. It is treated as a proposal, not as truth."
level: macro
owned_by: /cope.md
starts_with: [Map]
ends_with: [Map, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Library | Finds a node whose file differs from its last agreed version, and reports the difference as a change | Map | Map change | C4 | code |  |  |
| 2 | Gate | Runs the validation tool on it and records the raw result | Map change, Map, Tool | Verdict | C5 | code | Tool runner |  |
| 3 | Gate | Files an event with the change and the raw result | Map change, Verdict | Event |  | code | Ledger |  |
| 4 | Orc | Shows the user what changed and whether it met the rules | Event, Verdict |  | C3, C1 | judgement |  |  |
| 5 | User | Accepts it or has it put back |  | Answer | C1 | judgement |  |  |
| 6 | Orc | Passes the decision on unchanged | Answer |  | C2 | judgement |  |  |
| 7 | Library | Accepted: makes the edited file the agreed version. Refused: restores the last agreed version | Map change, Answer | Map | C4 | code |  |  |
| 8 | Gate | Records the edit and the decision |  | Record |  | code | Every part |  |

Until step 7, everything else reads the last agreed version, not the edited file.

# Opens into lower stories

- Steps 1 and 7, inside the Library: how the agreed version is known and kept.

# Findings

- The Library knows the last agreed version of every node and serves it while an edit is undecided.
- Accepting or refusing the edit is the user's decision.
