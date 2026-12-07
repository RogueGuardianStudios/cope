---
type: Node
title: "Agent profile"
description: "What kind of agent this is: the tools it may be offered, whether it writes, what kind of worktree it has, which agent host runs it, and its usual tier."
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

What kind of agent this is: the tools it may be offered, whether it writes, what kind of worktree it has, which agent host runs it, and its usual tier.

# What the Gate guarantees

These hold whatever the agent does, because code carries them out.

- Is offered the tools its profile asks for, of those the Gate has built, and no others. A session that does not list exactly those is ended at once. `profile:only-its-tools`
- It has no tool to land, merge or push, whatever its profile asks for. None is built for a Runner, and a Runner's secret does not reach the Orc's tools. `profile:no-tool-to-land`
- Whether it writes, and where: in a worktree of its own, in another session's, or nowhere. A profile that asks for what must not go together is not started. `profile:where-it-writes`
- Its usual tier. The Gate may start it one tier up. `profile:usual-tier`
- It names the agent host that runs it, so that a profile can be for a host other than Claude Code. A profile that names no host is not started: no host is taken as given. `profile:names-its-host`
- It holds only these fields: tools, writing, worktree, host and tier. A profile with anything else is not started. So it has no room to say how any kind of work is done, and one profile serves many kinds of work. `profile:apart-from-guidance`

# Comes from

The Library. An agent profile is written once and used by every PlayBook that needs that kind of agent.

# Changes

Rarely. Adding one is a decision about what an agent may be.

# Standing

The user read this card's behaviours on 2026-11-22, and the lines that changed that day a second time, and agreed each as it is written here. A change to any of them voids that, and the card is read again.

A candidate, being tested by walking every step a Runner takes in the stories and asking which part makes that step possible. From the user's split. Today it is the front matter of a role file, welded to that role's guidance.
