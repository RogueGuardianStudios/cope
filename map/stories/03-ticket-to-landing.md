---
type: Story
title: "A ticket to landing"
description: "One ready ticket is claimed, built, checked and landed on the integration branch."
level: macro
owned_by: /cope.md
starts_with: [Ticket, Spec, Map, Binding, Setting, Verdict]
ends_with: [Changeset, Binding, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Advances the frontier and claims a ready ticket | Ticket |  | C10 | code | Tracker | tracker:advances-and-claims |
| 2 | Library | Returns the execution path, LawBook rows and WorkBooks that match this ticket's facts | Verdict, Guidance unit |  | C8 | code |  | librarian:selects-guidance-by-facts, librarian:selects-lawbook-rows |
| 3 | Gate | Assembles the scoped task from what was already decided, and starts a Runner in the building role its PlayBook lays down, in its own worktree with only the Gate's tools | Ticket, Binding, Setting, Guidance unit | Scoped task | C6, C11, C12 | code | Dispatcher | dispatcher:assembles-the-task, dispatcher:starts-the-playbooks-runners |
| 4 | Runner | Builds the ticket against the tests that say it is done, which it cannot change, writing its own further tests first, through the tools it is served | Scoped task | Changeset, Demonstration | C7 | judgement | Task, Guidance, Agent profile | task:cannot-change-what-done-is, guidance:method, profile:only-its-tools, profile:where-it-writes, limits:applied-to-every-call |
| 5 | Gate | Carries out each tool call inside the ticket's paths, refuses any outside them, and records each raw result | Tool | Verdict | C12, C13 | code | Guard | guard:checks-then-carries-out |
| 6 | Runner | Decides to hand its work in, reports, and asks for it to land |  | Report | C7 | judgement | Task, Return | task:decides-when-to-hand-in, return:shape-is-checked |
| 7 | Gate | Starts the Runner the PlayBook names for the checking role, at the lowest tier, to run the ticket's checks and report | Ticket, Guidance unit | Scoped task | C6, C11 | code | Dispatcher | dispatcher:assembles-the-task, dispatcher:starts-the-playbooks-runners |
| 8 | Runner | Runs the done checks and the WorkBook checks, and reports what they showed | Scoped task | Report | C7 | judgement | Task, Starting state | task:done-is-runnable-checks, starting-state:anothers-worktree, return:account-not-result |
| 9 | Gate | Captures the raw result of each check as it runs | Tool | Verdict | C5, C12, C13 | code | Tool runner | tool-runner:runs-it, tool-runner:captures-raw-result |
| 10 | Gate | Compares the raw results with the spec's condition, the changeset with its paths, and the report with the raw results. All met: takes the merge slot and lands the changeset on the integration branch | Verdict, Spec, Changeset, Report |  | C10, C12 | code | Landing | landing:raw-results-decide, landing:slot-and-record, landing:report-does-not-count, landing:checks-and-review |
| 11 | Gate | Closes the ticket, releases the slot, and runs the binding tool on what changed | Changeset, Tool | Ticket, Binding, Event | C10, C5, C4 | code | Landing, Tracker, Tool runner | landing:slot-and-record, landing:marks-verified, tool-runner:runs-it, tracker:closes-what-landed |
| 12 | Gate | Records every step |  | Record |  | code | Every part | ledger:keeps-every-entry |

If anything at step 10 is not met, the Gate refuses and the story continues as [Checks fail](/stories/04-checks-fail.md). If the tip of the integration branch moved, the building Runner merges it in and steps 6 to 10 repeat.

# Opens into lower stories

- Step 4, inside the Runner: building one ticket test-first.
- Steps 5 and 9, inside the Gate: serving a tool call and capturing a result.
- Step 1, inside the Gate: the frontier and the Beads adapter.

# Findings

- The Runner is the agent and the Gate is the code around it. The Runner decides it is finished; the Gate lets the work land only if the recorded raw results meet what was agreed.
- Who builds and who runs the checks is laid down by the ticket's Runner PlayBook, not fixed in the Gate. Here it names two roles, so the author is not the checker. The checker's report sits beside the raw results the Gate captured and never replaces them.
- Bindings are refreshed after a landing, and the state of a realisation is kept on the Binding.
