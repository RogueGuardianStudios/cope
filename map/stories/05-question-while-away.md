---
type: Story
title: "A question while away"
description: "A Runner asks the Orc something only the user can decide, while the CLI is open and the user is not answering. The step parks, other work carries on, and it resumes on the answer."
level: macro
owned_by: /cope.md
starts_with: [Ticket, Scoped task, Setting, Map, Goal]
ends_with: [Answer, Scoped task, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Runner | Cannot settle something and asks the Orc, stating the kind of question and the answer it would recommend |  | Question | C7 | judgement | Guidance, Return | guidance:asks-when-stuck, return:question-has-a-shape |
| 2 | Gate | Checks that the question says its kind and a recommended answer, and passes it to the Orc | Question | Event | C3 | code | Dispatcher |  |
| 3 | Orc | Finds nothing already decided that answers it, so it is the user's to decide, and asks them | Question, Map, Goal |  | C3, C1 | judgement |  |  |
| 4 | Gate | The user has not answered within the wait the settings allow: sets a human gate on the ticket, and asks the Runner for a parting note before it is parked | Question, Setting | Ticket | C10, C6 | code | Tracker, Dispatcher |  |
| 5 | Runner | Leaves a parting note: what it was about to do, why, and what it had not yet checked |  |  | C7 | judgement | Starting state, Return | starting-state:parting-note-asked-for, starting-state:parting-note |
| 6 | Gate | Checks the note's shape, saves it with the Runner's worktree, ends its session and frees its slot |  | Event | C11, C12 | code | Dispatcher |  |
| 7 | Gate | Carries on along the frontier with unrelated tickets, until a budget is reached or the CLI closes | Ticket, Setting |  | C10 | code | Tracker |  |
| 8 | Orc | When the user is back, reads the inbox and gives one digest of what is waiting on them | Inbox, Question |  | C3, C1 | judgement |  |  |
| 9 | User | Answers |  | Answer | C1 | judgement |  |  |
| 10 | Orc | Passes the user's words on unchanged | Answer |  | C2 | judgement |  |  |
| 11 | Gate | Records the answer and closes the gate | Answer | Record, Ticket | C10 | code | Tracker |  |
| 12 | Gate | Makes a handoff from its record: the question and its answer, what the last Runner wrote, ran and was shown, and its parting note, set apart as that Runner's own account. Assembles a scoped task to resume, and starts a fresh Runner | Answer, Ticket | Scoped task, Handoff | C6, C11 | code | Dispatcher |  |
| 13 | Runner | Calls for its handoff before anything else, as its memory tells every Runner to, and reads it | Handoff |  | C7 | judgement | Starting state, Guidance | guidance:tells-of-the-handoff, starting-state:handoff-read-first, starting-state:handoff-from-the-record, starting-state:handoff-file |
| 14 | Gate | Hands the handoff over and records that it was read. Any other call made before this one would have been refused | Handoff | Record | C6 | code | Guard |  |
| 15 | Runner | Carries on from where the handoff leaves it, with the answer, and does not do again what it records as done | Scoped task, Handoff |  | C7 | judgement | Starting state, Limits | starting-state:carry-on-fresh, starting-state:carries-on-from-the-handoff |

Where what is already decided does answer the question, the Orc replies at step 3, naming the decision it rests on, and the Gate passes the reply straight back to the Runner. Nothing parks. An answer that fills a gap in the spec first goes through [Deciding a node](/stories/01-deciding-a-node.md), so the map holds the decision and not only the record. An answer that grants a command or widens scope is a Setting change, confirmed as in [Loosening a safety setting](/stories/08-loosening-a-setting.md).

# Opens into lower stories

- Steps 4 and 6, inside the Gate: what is saved when a Runner parks.
- Step 7, inside the Gate: budgets and when to stop starting work.

# Findings

- A Runner asks the Orc, not the user. The Orc answers when a decision already made answers it, and takes anything new to the user.
- A lookup is not a question. A Runner reads the map and the record through tools the Gate serves, so only a gap in the spec or a request for more room reaches the user.
- Working out what kind of question it is takes judgement, so the Runner states it. The Gate acts on the kind it was given.
- An answer to a gap in the spec becomes a map change.
- A fresh Runner begins from a handoff the Gate makes from its record, and reads it before anything else. The last Runner's parting note is in it as that Runner's own account, and not as fact. Settled with the user on 2026-11-22.
