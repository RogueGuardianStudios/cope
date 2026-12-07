---
type: Story
title: "A Runner to find something out"
description: "A question needs someone to look: what a bug is, where the project stands, a fact a decision waits on, what an outside tool does, what a finished plan can teach. A read-only Runner is started with the one question and pointers to where the answer may be."
level: gate
owned_by: /gate.md
opens: [16-3, 21-4, 33-8, 30-2, 07-2]
starts_with: [Map, Binding, Ticket, Record, Decision ticket, Setting, Source, Plan]
ends_with: [Scoped task]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By |
|---|---|---|---|---|---|---|
| 1 | Desk | Takes the Orc's request to look into something |  |  | C2 | code |
| 2 | Dispatcher | Sets down the one question to be answered, unchanged from the request or the decision ticket | Decision ticket |  |  | code |
| 3 | Tracker | Returns the tickets concerned, by name | Ticket, Plan |  | C10a | code |
| 4 | Ledger | Returns pointers to the record entries concerned, not the entries | Record |  |  | code |
| 5 | Librarian | Returns pointers to the nodes, bindings and sources concerned | Map, Binding, Source |  | C4 | code |
| 6 | Rules | Returns the settings in force, and whether reaching an outside source is granted | Setting |  |  | code |
| 7 | Dispatcher | Asks the Library for the PlayBook path for this kind of looking | Guidance unit |  | C8 | code |
| 8 | Dispatcher | Assembles a read-only scoped task: the question, the pointers, and that every fact reported must say where it came from | Setting, Guidance unit | Scoped task |  | code |
| 9 | Dispatcher | Sets the tier by rule: the default for looking is low, or middle where outside sources are to be read. It keeps what is gathered out of the Orc's context | Setting |  |  | code |
| 10 | Guard | Takes the task's paths: all may be read, none written | Scoped task |  |  | code |
| 11 | Dispatcher | Starts a session on the agent host with only the Gate's tools, at that model and effort level | Scoped task |  | C11 | code |
| 12 | Dispatcher | Hands the Runner its scoped task | Scoped task |  | C6a | code |
| 13 | Runner | Reads what it was pointed at through the Gate, and reports what it found and where | Scoped task | Report | C7a, C7b | judgement |

A research decision that nothing blocks starts here without a request from the Orc: the Tracker reports it and the story begins at step 2.

# Findings

- The question reaches the Runner in the words it was asked in. Nothing in the Gate rewords it.
- This is the first story where the Ledger does work of its own: finding which entries bear on a question.
- Pointers, not copies. A Runner that is handed the whole record has no room left to think about it.
