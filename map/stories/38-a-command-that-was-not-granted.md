---
type: Story
title: "A command that was not granted"
description: "A Runner needs to run a command it was not granted. Nothing runs until the user allows it, for this ticket or from now on."
level: macro
owned_by: /cope.md
starts_with: [Scoped task, Setting, Ticket]
ends_with: [Setting, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Runner | Asks to run a command, such as the project's build | Scoped task |  | C7 | judgement | Limits | limits:applied-to-every-call |
| 2 | Gate | Compares the command with the grants in force for this task. It is not granted: refuses, runs nothing, and says so | Scoped task, Setting |  | C6 | code | Guard |  |
| 3 | Runner | Asks for it, saying exactly what it would run and why the task needs it |  | Question | C7 | judgement | Limits, Guidance, Return | guidance:asks-when-stuck, limits:shown-to-the-runner, return:question-has-a-shape |
| 4 | Gate | Checks that the question says its kind and a recommended answer, and passes it to the Orc | Question | Event | C3 | code | Dispatcher |  |
| 5 | Orc | Puts it to the user: the exact command, what it allows, and the choice of no, yes for this ticket, or yes from now on | Event, Question |  | C3, C1 | judgement |  |  |
| 6 | User | Chooses |  | Answer | C1 | judgement |  |  |
| 7 | Orc | Passes the choice on unchanged | Answer |  | C2 | judgement |  |  |
| 8 | Gate | On a yes, applies the grant at the layer chosen: the ticket's, which lapses when the ticket closes, or the project's | Answer, Setting | Setting |  | code | Rules |  |
| 9 | Gate | Asks the Runner for a parting note, since it is only waiting and there is time |  |  | C6 | code | Dispatcher |  |
| 10 | Runner | Leaves a parting note: what it would run next, why, and what it had not yet checked |  |  | C7 | judgement | Starting state, Return | starting-state:parting-note-asked-for, starting-state:parting-note |
| 11 | Gate | Ends the Runner's turn, so that its limits never change under a session that is running. Makes a handoff from its record: the grant and who gave it, what the turn wrote, ran and was shown, and the parting note, set apart as the Runner's own account | Answer, Setting | Handoff | C11 | code | Dispatcher |  |
| 12 | Gate | Starts the Runner again with the new grant in its limits: its host's own session resumed where the host can do that, and a fresh Runner where it cannot | Setting, Handoff | Scoped task | C6, C11 | code | Dispatcher |  |
| 13 | Runner | Calls for its handoff before anything else, as its memory tells every Runner to, and reads it | Handoff |  | C7 | judgement | Starting state, Guidance | guidance:tells-of-the-handoff, starting-state:handoff-read-first, starting-state:handoff-from-the-record, starting-state:handoff-file |
| 14 | Gate | Hands the handoff over and records that it was read. Any other call made before this one would have been refused | Handoff | Record | C6 | code | Guard |  |
| 15 | Runner | Asks to run the command again |  |  | C7 | judgement | Limits | limits:change-ends-the-turn, limits:applied-to-every-call |
| 16 | Gate | Compares it with the grants again, and finds it granted | Setting |  |  | code | Guard |  |
| 17 | Gate | Runs it as a direct program call with the arguments that were granted, never through a shell, and captures the raw result |  | Verdict | C13 | code | Tool runner |  |
| 18 | Gate | Records the request, the user's choice, the grant, the handoff and the run | Answer | Record |  | code | Every part |  |

On a no, the Gate gives the Runner the answer after step 7 and its turn goes on. Nothing about its limits has changed, so nothing is ended and no handoff is made. A command the settings refuse outright, such as one that runs arbitrary code in the Unity Editor, is refused at step 2 and cannot be asked for. Each use of a grant is recorded, which is what later answers how a grant has been used.

# Opens into lower stories

- Step 2, inside the Gate: comparing a command with a grant.
- Step 17, inside the Gate: running a command without a shell.

# Findings

- A grant is for one exact command, and the command is run as a program call. A grant for the build cannot be used to run something else through it.
- A grant for one ticket lapses when the ticket closes. A grant from now on is a setting at the project's layer.
- Checking a command and running it are two different jobs inside the Gate.
- A grant does not reach a Runner while it runs. Its turn is ended, and it starts again with the grant in its limits and a handoff that says what changed. Settled with the user on 2026-11-22.
