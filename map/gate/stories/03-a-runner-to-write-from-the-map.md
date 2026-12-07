---
type: Story
title: "A Runner to write from the map"
description: "Something has to be written from cards that already exist: a spec from a node, slices from a spec, a map from code or documents, cases that pin a behaviour. A read-only Runner is started with what to write and the shape it must come back in."
level: gate
owned_by: /gate.md
opens: [02-5, 14-11, 16-9, 10-6, 27-3, 31-2, 32-3]
starts_with: [Spec, Map, Binding, Setting, Story, Answer, Source, Goal, Reference case]
ends_with: [Scoped task]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By |
|---|---|---|---|---|---|---|
| 1 | Desk | Takes the Orc's request: what is to be written, and from what | Answer |  | C2 | code |
| 2 | Dispatcher | Asks the Library for the PlayBook path for this kind of writing | Guidance unit |  | C8 | code |
| 3 | Librarian | Reads the cards named in the request: the node and its stories, the spec, the bindings, the sources, the reference cases | Map, Story, Spec, Binding, Source, Reference case |  | C4 | code |
| 4 | Tool runner | Where the PlayBook requires it, runs the readiness tool, so nothing is written from a node that is not ready | Tool, Map | Verdict | C5 | code |
| 5 | Rules | Returns the settings in force: the confinement level and the budget | Setting |  |  | code |
| 6 | Dispatcher | Assembles a read-only scoped task: what to write, the shape it must come back in, the exactness the goal asks for, and the cards as pointers. Text that is kept nowhere, such as a fetched source, is put in whole | Map, Setting, Guidance unit, Verdict, Goal | Scoped task |  | code |
| 7 | Dispatcher | Sets the model and effort level by rule: the default for writing from the map is the highest tier, since everything built later rests on it | Setting |  |  | code |
| 8 | Guard | Takes the task's paths: all may be read, none written | Scoped task |  |  | code |
| 9 | Dispatcher | Starts a session on the agent host with only the Gate's tools, at that model and effort level | Scoped task |  | C11 | code |
| 10 | Dispatcher | Hands the Runner its scoped task | Scoped task |  | C6a | code |
| 11 | Runner | Writes it in the shape asked for, and hands it back as a report | Scoped task | Report | C7b | judgement |

No worktree is made: a Runner that writes nothing to the workspace needs none. What it wrote reaches the Library only after a tool has validated it.

# Findings

- Seven different macro steps open into this one story. A planner, a spec writer and a mapper are the same start with a different PlayBook path.
- The shape the answer must come back in is part of the task. That is what lets code check the report before anything uses it.
- Fetched source text is the one thing put into a task whole, because it is kept nowhere to point at.
