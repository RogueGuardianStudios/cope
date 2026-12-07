---
type: Story
title: "A Runner to build a ticket"
description: "A ready ticket has been claimed. A Runner is started to build it, knowing exactly what to build, where it may work, and what will show it is done."
level: gate
owned_by: /gate.md
opens: [03-3]
starts_with: [Ticket, Binding, Setting, Spec, Capability]
ends_with: [Scoped task]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By |
|---|---|---|---|---|---|---|
| 1 | Dispatcher | Takes the ticket the Tracker has claimed, and asks for what it rests on | Ticket |  |  | code |
| 2 | Tracker | Returns the ticket: the nodes it touches, the checks that say it is done, and the tickets it waited on | Ticket |  | C10a | code |
| 3 | Librarian | Reads the spec the ticket was cut from and the bindings of the nodes it touches. The bindings give the task's paths | Spec, Binding |  | C4 | code |
| 4 | Rules | Returns the settings in force for this project and this ticket: the confinement level, the grants, the budget and the fix rounds allowed | Setting |  |  | code |
| 5 | Librarian | Reads the capability evidence for tasks of this kind | Capability |  | C4 | code |
| 6 | Tool runner | Runs the tool that measures the ticket's size, from the nodes and files its paths cover | Tool, Binding | Verdict | C5 | code |
| 7 | Dispatcher | Sets the model and effort level by rule, for a task of this kind and size: the cheapest the evidence shows can manage it, or the default where there is no evidence yet | Capability, Setting, Verdict |  |  | code |
| 8 | Dispatcher | Asks the Library for the guidance that fits: the building role's part of the Runner PlayBook, and the WorkBooks for the workspace's languages | Guidance unit |  | C8 | code |
| 9 | Dispatcher | Assembles the scoped task: what to build, the checks that say it is done, the paths, the grants, the model and effort level, the guidance, and pointers to the spec and the nodes, not copies | Ticket, Binding, Setting, Guidance unit | Scoped task |  | code |
| 10 | Dispatcher | Makes a worktree for the ticket, on its own branch |  |  | C12a | code |
| 11 | Guard | Takes the task's paths and grants, to check each of this Runner's calls against | Scoped task |  |  | code |
| 12 | Dispatcher | Starts a session on the agent host with only the Gate's tools, at that model and effort level | Scoped task |  | C11 | code |
| 13 | Dispatcher | Hands the Runner its scoped task | Scoped task |  | C6a | code |
| 14 | Runner | Reads the task, and fetches what its pointers lead to as it needs it | Scoped task |  | C7a | judgement |

# Findings

- The context for one Runner comes from four parts: the Tracker, the Librarian, the Rules and the Dispatcher. At the level above this was one step by one part.
- The Guard is given the paths and grants before the session starts, so there is no moment when a Runner exists unchecked.
- The model and effort level come from evidence where there is some, and from a default for the kind of task where there is none. No agent chooses them. Until Retros and benchmarks have built up evidence, every task runs on the defaults.
- The task holds pointers. A Runner reads the spec through the Gate when it needs it, so the task stays small.
