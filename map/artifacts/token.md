---
type: Artifact
title: "Token"
description: "One piece of work at one point in a PlayBook: where it is, what came of the last slot, and where in the record its state is."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/gate.md, /runner.md, /orc.md, /frontend.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

Say where a piece of work stands, in a form code can move on and a Retro can audit. A PlayBook is a net; work moves through it as tokens. Each time a slot finishes, the Gate writes a new token.

# What the Gate routes on

Two things, and nothing else in the token:

- **The outcome** the slot returned, which is one value from the list that slot may return.
- **A count** of the rounds left on the way back it would take.

Keeping to these two is what lets a tool prove things about a PlayBook before it is used.

# The state it carries

For audit, and for carrying on:

- The task, and the place in the PlayBook it is at.
- The slot that made it, and the token or tokens it came from. A fork gives two tokens with one parent; a join names both.
- A place in the record: an entry's number, and the value of the log's chain there. The log is already a chain, so this fixes everything the Gate recorded up to that point, and nothing more needs hashing.
- Which entries are this task's own.
- The files a Runner wrote, each with the hash it had when it was written.
- The commit the work started from.
- What each slot was filled with: profile, guidance and model, each by its version.

# What it does not hold

No copy of anything, and no hash of a worktree as a whole. The state is what the agents did, and that can be rebuilt: the commit the work started from, and the writes in the log played again in order. What a command left behind in a worktree is not in a token. It is not the agents' work, does not land, and is not state anyone audits. This was decided by the user with a Unity project in mind, where a worktree may hold gigabytes that no agent wrote.

# Produced by

The [Gate](/gate.md), at each firing, as an entry in the [Record](/artifacts/record.md). No agent writes one, and one is never changed.

# Read by

The [Gate](/gate.md), to know what may fire next, and to carry on after a stop or a crash. A [Runner](/runner.md) in a Retro, which reads a task's trail of tokens and not the whole record. The [Orc](/orc.md) and the [Frontend](/frontend.md), to say and show where work stands. A benchmark is the same task again from one token, with one slot filled differently.
