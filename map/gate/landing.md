---
type: Node
title: "Landing"
description: "Whether work may land: the condition, the merge slot, the landing itself, and the final merge."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
intends_to_use: [/gate/ledger.md, /gate/tool-runner.md, /gate/guard.md, /gate/tracker.md, /gate/librarian.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Whether work may land: the condition, the merge slot, the landing itself, and the final merge.

# Behaviours

- Lets a ticket land only when the recorded raw results meet the condition in its spec. `landing:raw-results-decide`
- Takes the merge slot, records that a landing is starting, lands, records that it finished. `landing:slot-and-record`
- Judges on the raw results alone. What a checker says of its checks is kept beside them and never takes their place, so a report that disagrees with them changes nothing. `landing:report-does-not-count`
- Marks a realisation verified only where checks were run and met. `landing:marks-verified`
- Merges to main only when the user's answer matches exactly what was shown, or a delegated merge's rule is met. `landing:final-merge-as-shown`

# What the first runs added

- Lands only what a builder wrote through the Gate's tools, as the record has it. What a command left behind in the worktree, such as the output of a build or a test run, is not the builder's change: it is left out, and the landing says so. `landing:only-what-a-builder-wrote`
- A ticket is built on what has already landed. Its worktree is made from the integration branch once anything has landed there, since landed work is not in the project's own branch until the user approves the merge. `landing:built-on-what-landed`

# The reviewer's finding

- A ticket lands only when two things hold: every check the ticket gives was run by a checker and came back clean, and a ticket-reviewer found each thing the ticket delivers in the change, with a test that would fail without it. The reviewer is given the ticket and the change, and neither the builder's account nor the checker's. `landing:checks-and-review`
- The reviewer's finding is an agent's judgement. The rule that nothing lands without it is code. Found by a run: a ticket landed with none of its feature built, because its builder had written the tests that its check ran.

# What it is meant to use

The Ledger, the Tool runner, the Guard, the Tracker. This is intent and not yet a rule: the taxonomy tool reports where the code crosses it and does not fail. It becomes a rule when this part has an agreed spec, since a part with a spec has a settled shape. It also uses the Librarian, since 2026-11-22: when a ticket lands it hands the Librarian the files that changed, to be tied to the parts of the map the ticket concerned.

# Companions

- What lands is what a builder wrote and its companions, as the project's WorkBooks define them by a [Companion rule](/artifacts/companion-rule.md). A Unity asset's .meta file lands with the asset, though no agent wrote it. `landing:companions`
- Each file a Runner wrote is recorded with the hash it had when written. A file that no longer matches at landing was changed by something other than a Runner's own call, and is not landed as the Runner's. Decided on 2026-11-20 and not yet built. `landing:files-unchanged-since-written`

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
