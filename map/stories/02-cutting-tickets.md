---
type: Story
title: "Cutting tickets"
description: "An agreed spec becomes tickets in Beads."
level: macro
owned_by: /cope.md
starts_with: [Spec, Map, Binding, Setting]
ends_with: [Ticket, Plan, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Orc | Asks for an agreed spec to be planned | Spec |  | C2 | judgement |  |  |
| 2 | Gate | Runs the readiness tool on the spec's node | Map, Spec, Tool | Verdict | C5, C4 | code | Tool runner |  |
| 3 | Gate | Runs the fact-detecting tool on the workspace | Tool | Verdict | C5, C12 | code | Tool runner |  |
| 4 | Library | Returns the planning PlayBook's path for those facts, or says it has none | Verdict, Guidance unit |  | C8 | code |  |  |
| 5 | Gate | Assembles a read-only scoped task for slicing and starts a Runner at the model and effort the task's measured size calls for | Spec, Map, Binding, Setting, Guidance unit | Scoped task | C6, C11 | code | Dispatcher |  |
| 6 | Runner | Slices the spec into tickets and reports them | Scoped task | Report | C7 | judgement | Guidance, Return | guidance:method, return:shape-is-checked, return:one-word-outcome |
| 7 | Gate | Checks the report's shape, writes the slices to Beads as proposed tickets behind one approval gate, and reads them back as the plan | Report | Ticket, Plan | C10 | code | Dispatcher, Tracker |  |
| 8 | Gate | Runs the plan-checking tools: the spec is covered, every check is runnable, paths resolve, each slice fits one Runner, what blocks what, no deadlock | Plan, Spec, Binding, Tool | Verdict | C5 | code | Tool runner |  |
| 9 | Gate | Writes the blocking edges and measured tiers onto the tickets | Verdict | Ticket, Plan | C10 | code | Tracker |  |
| 10 | Gate | Assembles a scoped task to write, from the spec, the tests that say each ticket is done, and starts a Runner that will build none of them | Spec, Ticket, Setting, Guidance unit | Scoped task | C6, C11 | code | Dispatcher |  |
| 11 | Runner | Writes those tests, in files of their own, and reports which files say which ticket is done | Scoped task | Changeset, Report | C7 | judgement | Task, Guidance, Return | task:done-is-written-by-another, guidance:method, return:shape-is-checked |
| 12 | Gate | Runs each test and captures that it fails, since nothing is built yet. Writes the files' names onto the tickets, where they are outside every builder's write set | Changeset, Report, Tool | Verdict, Ticket | C5, C10 | code | Tool runner, Tracker |  |
| 13 | Orc | Approves the plan, with the tests that say each ticket is done, reading the raw results | Plan, Verdict |  | C3, C2 | judgement |  |  |
| 14 | Gate | Closes the approval gate, so the tickets become ready as their blockers allow |  | Ticket | C10 | code | Tracker |  |
| 15 | Gate | Records the plan as approved | Plan | Record |  | code | Every part |  |

# Opens into lower stories

- Step 6, inside the Runner: how a spec is sliced.
- Step 8, inside the Gate: the plan checks, one tool at a time.

# Findings

- The slicing is a Runner's judgement. The Gate writes what the Runner reported and decides none of it.
- The tests that say a ticket is done are written here, before any building, by a Runner that builds nothing. Whoever is judged by a test does not write it, and cannot change it. Settled with the user on 2026-11-22.
- The plan is the record of the tickets in Beads and their state. Proposed slices go straight into Beads behind an approval gate. Whether Beads' gates behave this way is one of the things to prove by trial.
- Facts drive every selection of guidance. They are detected by a tool, not chosen.
