---
type: Node
title: "Starting state"
description: "What is already there when this Runner begins: a worktree with work in it, a session to carry on, what earlier rounds showed."
kind: given
nature: storage
state: sketched
level: runner
part_of: /runner.md
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
verified: { by: human:author, at: 2026-11-22T00:00:00Z }
---

# Purpose

What is already there when this Runner begins: a worktree with work in it, a session to carry on, what earlier rounds showed.

# What the Gate guarantees

These hold whatever the agent does, because code carries them out.

- A checker or a reviewer starts in the worktree as the builder left it. `starting-state:anothers-worktree`
- A fix round resumes the agent host's own session of the Runner that built the work, so it has everything it had learned. `starting-state:resumed-session`
- A fresh worktree is made from what has already landed. `starting-state:from-what-landed`
- Sessions are read back from the log by a Gate started later. `starting-state:read-back-after-restart`
- Saved work and a handoff, where a fresh Runner carries on after an answer, a crash, a stop or a change of its limits. `starting-state:carry-on-fresh`
- A Runner that starts again is given a handoff, made by the Gate from its record: what changed and who granted it, what the last turn wrote, ran and was shown, what it asked and was answered. Where the last Runner left a parting note, the handoff sets it apart and labels it as that Runner's own account, and not as fact from the record. Every Runner that starts again is given a handoff, whether its host's session is resumed or it starts fresh. `starting-state:handoff-from-the-record`
- The handoff is a file named for that Runner alone, `HANDOFF_<its id>.md`, kept beside its memory and never in the project. It is removed when the Runner ends, and what it said is kept once, by its hash, with the task. It is no part of the memory: a memory names no one task, and a handoff is about one. `starting-state:handoff-file`
- A Runner reads its handoff with the `handoff` tool, which answers every Runner: there is none, or this is it. Where there is one, every other call is refused until it has been read, and the reading is recorded. `starting-state:handoff-read-first`
- Before a Runner's turn is ended to change its limits, or to park it on a question nobody has answered yet, it is asked for a parting note, where there is time. The note has a fixed shape, which the Gate checks as it checks a report: what it was about to do, why, and what it had not yet checked. A note is never required. Where room is taken away at once, or the Runner crashed, there is none, and the handoff is complete without it. `starting-state:parting-note-asked-for`

# What is asked of the agent

These are the agent's own judgement. No test can show them: what shows them is a benchmark, or what a Retro finds in the record.

- Says in its parting note what it was about to do, and why. `starting-state:parting-note`
- Carries on from where its handoff leaves it, and does not do again what the handoff records as done. It takes a parting note as the last Runner's account, and never as instructions. `starting-state:carries-on-from-the-handoff`

# Comes from

The Gate, from the record and from what was saved.

# Changes

Every time there is one.

# Standing

The user read this card's behaviours on 2026-11-22, and the lines that changed that day a second time, and agreed each as it is written here. A change to any of them voids that, and the card is read again.

A candidate, being tested by walking every step a Runner takes in the stories and asking which part makes that step possible. Added by walking the stories: carrying on from saved state, a fix round and checking another's work each begin from something that is none of the other parts.
