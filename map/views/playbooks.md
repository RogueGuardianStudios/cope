---
type: View
title: "PlayBooks"
description: "Each PlayBook's agent patterns drawn as nets, with the work that is moving through them."
state: sketched
part_of: /cope.md
produced_by: [/frontend.md]
read_by: [user]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

Show how work is arranged, and where each piece of work is in that arrangement now. The other graphs show how the system is shaped. This one shows what is happening in it.

# What it is

For a PlayBook: its [Agent patterns](/artifacts/agent-pattern.md), each drawn as a net. A place is where work waits, a transition is a slot doing its job or the Gate routing, and a counted way back is a place holding as many tokens as rounds are left.

On each pattern:

- What reading it as a net found: that it is sound, how many states it has, how it can end, and the most moves a piece of work can take. Or what is wrong with it.
- The hash it is known by, so that a pattern that has changed can be told from the one a step is running under.
- Each slot's role, and under it the [Agent profile](/artifacts/agent-profile.md), the guidance and what it returns.
- The work in it now: one [Token](/artifacts/token.md) for each step under way, at the place it has reached. A step that has ended shows its trail.

It is drawn from the PlayBook's own cards and from the tokens in the [Record](/artifacts/record.md), each time it is asked for.

# Why it was added

Asked for by the user on 2026-11-20, once PlayBooks had become nets that the Gate carries out. Until then how Runners were arranged was prose, and there was nothing to draw.

# Produced by

The [Frontend](/frontend.md), from cards and the record the [Gate](/gate.md) reads.

# Read by

The user.

# Standing

Built on 2026-11-20, as a tab of the page. It draws each pattern of the project's PlayBook as a net, says what reading it found and the hash it is known by, shows the role and agent profile in a slot when the slot is selected, and lists every step there has been. A step under way is a dot on the slot it has reached. A step that is selected has its moves laid over the net and its tokens listed as a trail.

Not yet:

- The agent profile is read from the role's own file, since profiles are not yet kept apart from guidance.
- A step that was under way when the Gate was started again is shown as not held, because the Gate does not yet read such a step back. A token is written before its move is carried out, so it does not name the Runner that move started; reading a step back will need that tie.
- A step that ran under another form of the pattern is listed with its trail, and its moves are not laid over the net, which is always the pattern as it is now.
- A PlayBook's own steps and the ways back between them, which are not decided.
