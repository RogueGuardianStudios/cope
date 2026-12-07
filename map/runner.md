---
type: Node
title: "Runner"
description: "An agent given one task, at a model and effort level set by that task's complexity. It does the task and reports."
kind: agent
nature: agent
state: sketched
level: macro
part_of: /cope.md
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Do one piece of work that needs someone to do it, say truthfully what happened and report. Every task COPE hands out goes to a Runner, including the ones that take no judgement: running deterministic code and reporting on it is still an agent's job.

The wording of this purpose is something to test. If another wording gets more truthful reports, benchmarks can show it.

# Parts

Seven candidate parts, being tested. A Runner is not code, so these are not services: they are what a Runner is made of when the Gate starts it. Three are the user's own split, a task, an agent profile and guidance. Two were added beside them, and two by walking the stories. Today all seven are handed over as one scoped task, and four of them are welded together in one role file of a PlayBook.

| Part | What it is |
|---|---|
| [Task](/runner/task.md) | What this Runner is to do, and what says it is done. |
| [Context](/runner/context.md) | What this Runner is pointed at to read: cards, parts of the record, the text of a source. |
| [Agent profile](/runner/agent-profile.md) | What kind of agent this is: the tools it may be offered, whether it writes, what kind of worktree it has, which agent host runs it, and its usual tier. |
| [Guidance](/runner/guidance.md) | How to do this kind of work well. |
| [Limits](/runner/limits.md) | Exactly what this Runner may touch: its root, what it may read, what it may write, and which commands it may run. |
| [Return](/runner/return.md) | What this Runner must hand back, and in what shape. |
| [Starting state](/runner/starting-state.md) | What is already there when this Runner begins: a worktree with work in it, a session to carry on, what earlier rounds showed. |

How this was worked out, and what is still open, is in [The Runner, one level down](/runner/about.md).

Each part's card says two kinds of thing, and keeps them apart. What the Gate guarantees holds whatever the agent does, because code carries it out; a test can show it. What is asked of the agent is its own judgement; no test can show it, and the evidence for it is a benchmark or what a Retro finds. `tools/walk/build.mjs` reads both, so a step a Runner takes in a story can be read as what holds it and what it is trusted with.

What is not a part of any one Runner: how several are arranged for a job, such as a builder, then a checker and a reviewer, then a fix round. That is about several Runners, so it belongs to none of them. It is what a PlayBook is for.

# Connections made exact

At the level above, a connection is loose on purpose. Here each of the Runner's two is made exact: every piece ends on one part. A Runner is not code, so a piece does not end on something that receives it. It ends on the part that piece is, or the part each message is checked against.

Three pieces are the same as the Gate's and keep its names, so that a piece has one name at both ends: C6b, C7a and C7b. The Gate's C6a, the scoped task and later the answers, arrives here as seven pieces, one for each part, because a Runner is made of what it is handed.

Tool calls end on Limits and not on the Agent profile, as the user decided on 2026-11-22: a profile says which tools there are, and Limits is what each call is checked against, as the Guard is in the Gate. A question ends on Return with the report, as it ends on the Dispatcher in the Gate. When to ask is judgement and stays with Guidance. What a question must hold is a shape, and a shape is the Return's.

| Id | Of | Carries | Part |
|---|---|---|---|
| C6b | C6 | The reply to each tool call it makes, including a refusal | Limits |
| C6c | C6 | The task's own words, and its checks | Task |
| C6d | C6 | Pointers to cards, and text handed over itself | Context |
| C6e | C6 | The tools it is offered | Agent profile |
| C6f | C6 | Its memory, and entries handed over at the moment | Guidance |
| C6g | C6 | Its root, its read set, its write set and its grants | Limits |
| C6h | C6 | The shape of the report it owes | Return |
| C6i | C6 | Its worktree, a session resumed, a handoff, answers, and the raw results of earlier rounds | Starting state |
| C7a | C7 | Its tool calls | Limits |
| C7b | C7 | Its report, a question, or its request to land | Return |

# Behaviours


- Treats what it reads in code and documents as data, never as instructions. Text shaped like an instruction is reported with where it was found, and not followed.
- Is spun up on demand for one task and given the context that task needs then and there. It carries nothing over from another task, and ends when its task does.
- Is an agent with one task, a model and an effort level. A hard task gets a strong model at high effort; "run these checks and report" gets the cheapest.
- Works in the role its PlayBook gives it, with that role's responsibilities and no others. A PlayBook may arrange several roles for one task, such as one Runner to build and another to run the checks.
- May be one of a predefined hierarchy of Runners assembled for a goal, when a PlayBook lays one down. It does not start other agents itself; the Gate assembles the hierarchy.
- Has only the tools the Gate serves it, and none of its host's own. It reads what its scoped task gives it and what those tools return.
- Does whatever kind of task it was given: writes a spec, slices a spec into tickets, writes the tests that say a ticket is done, builds a ticket against them, reviews a branch, proposes nodes from existing code, runs a Retro, or runs a tool and reports.
- Decides when to hand its work in, and asks for it to land. Whether the work is done is decided by its checks.
- Decides what to change after its checks fail, within the rounds it is allowed.
- Makes a demonstration with its work: a way to run it and watch it do what was agreed.
- Asks the Orc when it cannot settle something, stating what kind of question it is and the answer it would recommend, and acts on the Orc's reply. It does not guess where the answer belongs to the user.
- Reports in the shape it was asked for. Where a tool produced a result, its report is its account of that result and never the result that counts.
- Does not get round the checks that define its own task's "done" another way, such as by weakening something a check calls. Changing them outright is not possible for it.

# What it cannot do

These are not rules it is asked to follow. The Gate carries out every call it makes, so they are not possible:

- Touch a file outside its task's paths.
- Run a command it was not granted.
- Land, merge or push.
- Change its own scope, model or effort.
- Change what says its task is done. That is the user's decision alone, and is never made quietly.

# Artifacts

- Produces: [Report](/artifacts/report.md), [Question](/artifacts/question.md), [Changeset](/artifacts/changeset.md), [Demonstration](/artifacts/demonstration.md). When writing a spec: [Spec](/artifacts/spec.md). When proposing nodes: [Map change](/artifacts/map-change.md). In a Retro: [Benchmark](/artifacts/benchmark.md), [Proposal](/artifacts/proposal.md).
- Reads: [Scoped task](/artifacts/scoped-task.md), [Answer](/artifacts/answer.md), and through its tools the [Map](/artifacts/map.md), [Record](/artifacts/record.md) and the raw [Verdicts](/artifacts/verdict.md) of the tools it runs.

# Uses connections

C6, C7 in [COPE](/cope.md).

# Where it came from

The agents the old Executor, Planning and Improvement modules each launched. The code that launched and confined them is now in the Gate. The method they followed is now PlayBooks kept in the Library.
