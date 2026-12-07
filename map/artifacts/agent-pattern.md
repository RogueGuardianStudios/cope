---
type: Artifact
title: "Agent pattern"
description: "How one or more Runners are put together for a kind of work: the slots, the cycle between them, the outcomes it can end in, and who judges each."
state: sketched
part_of: /cope.md
produced_by: [/library.md]
read_by: [/gate.md, /orc.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

The user's name for it. An agent pattern says how agents are put together; an [Agent profile](/artifacts/agent-profile.md) says what one agent may be.

Make the way agents work together into data. Planning with a critic, finding something out, and building with a checker and a reviewer are agent patterns. Before this, the one that existed was written into the Gate's code, which knew three roles by name, and into instructions to the Orc.

# What it holds

- **Slots.** Each is a [Agent profile](/artifacts/agent-profile.md), guidance, what it must return, and what it is deliberately not given, such as a builder's account of its own work.
- **The cycle.** For each outcome a slot can return, which slot comes next. A way back is named, and counted against a setting.
- **Outcomes.** Every way it can end, each a value: agreed, not agreed with both handed over, landed, failed with its class.
- **Who judges** each outcome: the Gate by a condition, the Orc, or the user.

# It is a net

An agent pattern is a Petri net of the kind used for workflows. A place is where work waits. A transition is one slot doing its job, or the Gate routing on what a slot returned. A way back that may be taken twice is a place holding two [Tokens](/artifacts/token.md). An agent pattern sits inside one step of a PlayBook, which is a net of the same kind one level up.

# Who runs it

The Gate, always. Agents fill the slots and make every judgement inside them; code moves the work from slot to slot. Decided by the user on 2026-11-20. There are two kinds of agent pattern, chosen by the kind of work:

- **Fixed.** Every slot is known in advance. Plan, find out and build are fixed.
- **With a lead.** One slot is marked as a lead and given a count of helpers it may ask for, and the profiles they may have. The lead asks the Gate to start one, saying what for. The Gate starts it as it starts any Runner, confined and recorded, and the lead is given what it returned. This is for work that cannot be laid out in advance, such as a port or a large change.

In both, no agent starts another itself, and no agent approves work on the strength of its maker's own account. A lead's helpers' work still goes to a checker and a reviewer who were given nobody's account of it. The count of helpers is a counted place like any other, so an agent pattern with a lead can be checked as a fixed one can.

# Produced by

People: the user, or an author elsewhere, as part of a PlayBook kept in the [Library](/library.md). A Retro may propose a change to one, and the user decides.

# Read by

The [Gate](/gate.md), which carries it out, and the [Orc](/orc.md), which chooses a step's agent pattern where the PlayBook leaves a choice.
