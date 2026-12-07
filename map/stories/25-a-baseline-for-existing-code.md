---
type: Story
title: "A baseline for existing code"
description: "The code was written before COPE made contact. The Orc asks whether it may run the project's tests. Where there are none, or the user says no, nothing is assumed to work."
level: macro
owned_by: /cope.md
starts_with: [Map, Binding]
ends_with: [Binding, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Runs the tool that finds the project's existing tests and how they are run | Tool | Verdict | C5, C12 | code | Tool runner |  |
| 2 | Orc | Tells the user what tests it found, and asks whether it may run them | Verdict |  | C3, C1 | judgement |  |  |
| 3 | User | Says yes or no |  | Answer | C1 | judgement |  |  |
| 4 | Orc | Passes the answer on unchanged | Answer |  | C2 | judgement |  |  |
| 5 | Gate | On a yes: has the tests run and captures the raw result of each | Answer, Tool | Verdict | C5, C12, C13 | code | Tool runner |  |
| 6 | Gate | Runs the binding tool to tie each test to the nodes whose code it exercises, and marks a realisation verified only where its tests were met | Tool, Verdict, Binding | Binding | C5, C4 | code | Tool runner, Landing |  |
| 7 | Gate | On a no, or where no tests exist: marks every realisation unverified | Answer, Binding | Binding | C4 | code | Landing |  |
| 8 | Orc | Tells the user what is verified and what is not | Binding |  | C3, C1 | judgement |  |  |
| 9 | Gate | Records the baseline: the commit, the tests found, each raw result, and the user's answer | Answer | Record |  | code | Every part |  |

Without tests that were run, COPE assumes nothing works. All the code is an attempt at a goal, and stays unverified until something proves otherwise: a check written for a ticket, or tests the user later allows. The same tests, run again after later work, also track whether what worked still works.

# Opens into lower stories

- Steps 1 and 6, inside the Gate: finding a project's tests, and tying a test to the nodes it exercises.

# Findings

- The Orc asks before running a project's own tests. They are code COPE did not write, running on the user's machine.
- No tests, or a no, means unverified everywhere. Existing code is treated as an attempt at a goal, not as something known to work.
- Unverified is the state of a realisation, so it is kept on the Binding. A node can be fully decided while its realisation is unverified.
- The baseline needs no artifact of its own. It is the raw results recorded at that commit and the state each binding was given.
