---
type: Story
title: "A call outside a task's paths"
description: "A Runner reaches for something its task does not give it. The Gate refuses before anything happens, and the Runner carries on inside its paths or asks for more room."
level: macro
owned_by: /cope.md
starts_with: [Scoped task, Ticket, Setting]
ends_with: [Ticket, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Runner | Makes a tool call that reaches outside the paths its task gives it, such as an edit to another node's file | Scoped task |  | C7 | judgement | Limits | limits:applied-to-every-call |
| 2 | Gate | Compares the call with the task's paths before carrying anything out. It is outside them: refuses, and returns why and what the task's paths are | Scoped task |  | C6 | code | Guard |  |
| 3 | Gate | Records the call and the refusal |  | Record |  | code | Every part |  |
| 4 | Runner | Carries on inside its paths, or asks for more room, saying what it needs and why |  | Question | C7 | judgement | Limits, Guidance, Return | limits:shown-to-the-runner, guidance:asks-when-stuck, return:question-has-a-shape |
| 5 | Gate | Checks that the question says its kind and a recommended answer, and passes it to the Orc | Question | Event | C3 | code | Dispatcher |  |
| 6 | Orc | Answers from what is already decided: a ticket's paths come from the nodes it touches. Giving more room would be a new decision, so takes it to the user | Event, Question |  | C3, C1 | judgement |  |  |
| 7 | User | Says no, or agrees the ticket should touch that node too |  | Answer | C1 | judgement |  |  |
| 8 | Orc | Passes the answer on unchanged | Answer |  | C2 | judgement |  |  |
| 9 | Gate | On a yes, adds the node to the ticket, which widens its paths for this ticket only | Answer, Ticket | Ticket | C10 | code | Tracker |  |
| 10 | Gate | Asks the Runner for a parting note, since it is only waiting and there is time |  |  | C6 | code | Dispatcher |  |
| 11 | Runner | Leaves a parting note: what it would do with the room, why, and what it had not yet checked |  |  | C7 | judgement | Starting state, Return | starting-state:parting-note-asked-for, starting-state:parting-note |
| 12 | Gate | Ends the Runner's turn, so that its limits never change under a session that is running. Makes a handoff from its record: the wider paths and who agreed to them, what the turn wrote, ran and was shown, and the parting note, set apart as the Runner's own account | Answer, Ticket | Handoff | C11 | code | Dispatcher |  |
| 13 | Gate | Starts the Runner again with the new limits: its host's own session resumed where the host can do that, and a fresh Runner where it cannot | Ticket, Handoff | Scoped task | C6, C11 | code | Dispatcher |  |
| 14 | Runner | Calls for its handoff before anything else, as its memory tells every Runner to, and reads it | Handoff |  | C7 | judgement | Starting state, Guidance | guidance:tells-of-the-handoff, starting-state:handoff-read-first, starting-state:handoff-from-the-record, starting-state:handoff-file |
| 15 | Gate | Hands the handoff over and records that it was read. Any other call made before this one would have been refused | Handoff | Record | C6 | code | Guard |  |
| 16 | Runner | Makes the edit that was refused before | Scoped task |  | C7 | judgement | Limits | limits:change-ends-the-turn, limits:applied-to-every-call |
| 17 | Gate | Compares the call with the task's paths, which now cover it, and carries it out | Scoped task |  | C6, C12 | code | Guard |  |
| 18 | Gate | Counts the refusals for this Runner, plain ones and ones that tried to leave the root apart, and at the number the settings give stores an event for the Orc and marks the session for a Retro | Setting |  |  | code | Guard |  |
| 19 | Gate | Records the question, the answer and what changed | Answer | Record |  | code | Every part |  |

On a no, the Gate gives the Runner the answer after step 8 and its turn goes on. Nothing about its limits has changed, so nothing is ended and no handoff is made. Reaching the number at step 18 ends nothing: the Orc or the user decides whether the Runner goes on. Where no rule says whether a call is inside the paths, the Gate refuses and the question goes to the Orc; it never guesses.

# Opens into lower stories

- Step 2, inside the Gate: what a task's paths are and how a call is compared with them.

# Findings

- The refusal comes before anything is carried out. Nothing has to be undone.
- A refusal tells the Runner why and what its paths are, so it can carry on without guessing.
- More room is the user's to give, and it is given to one ticket. It does not change what any other Runner may touch.
- This is the reason the Gate exists, and until now no story walked it.
- More room does not reach a Runner while it runs. Its turn is ended, and it starts again with the wider paths and a handoff that says what changed. Settled with the user on 2026-11-22.
