---
type: Story
title: "Running a benchmark"
description: "The user has a saved task run again to try something: a model, an effort level, a change to guidance or a setting. The outcome is compared with the original and with the best so far."
level: macro
owned_by: /cope.md
starts_with: [Benchmark, Setting, Guidance unit]
ends_with: [Benchmark, Capability, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Asks for a benchmark to be run, and says what is being tried |  | Answer | C1 | judgement |  |  |
| 2 | Orc | Passes the request on unchanged | Answer |  | C2 | judgement |  |  |
| 3 | Gate | Reads the benchmark from the Library and sets up its saved start state in a worktree of its own, where nothing can land or merge | Benchmark |  | C4, C12 | code | Librarian, Dispatcher |  |
| 4 | Gate | Assembles the scoped task as the original was, changed only in what is being tried, and starts a Runner | Benchmark, Answer, Setting, Guidance unit | Scoped task | C6, C11 | code | Dispatcher |  |
| 5 | Runner | Does the task | Scoped task | Changeset, Report | C7 | judgement | Task, Agent profile, Guidance | task:own-words, profile:usual-tier, guidance:named-by-hash |
| 6 | Gate | Has the benchmark's checks run and captures the raw results, with the cost, the time and the fix rounds it took | Tool, Changeset | Verdict | C5, C12, C13 | code | Tool runner |  |
| 7 | Gate | Compares the outcome with the original outcome and with the best so far. Better than the best: it becomes the best. Only the original and the best are kept | Verdict, Benchmark | Benchmark |  | code | Unplaced |  |
| 8 | Gate | Where the model met the checks, saves that as evidence of what that model can do at that effort level, with the date | Verdict | Capability |  | code | Unplaced |  |
| 9 | Gate | Throws the worktree away and records the run |  | Record |  | code | Dispatcher |  |
| 10 | Orc | Tells the user how it compared with the original and with the best | Benchmark, Verdict |  | C3, C1 | judgement |  |  |

One run proves little, so steps 3 to 9 are repeated as many times as the user asked for.

# Opens into lower stories

- Steps 3 and 9, inside the Gate: a worktree nothing can land from.
- Step 7, inside the Gate: what makes one outcome better than another.

# Findings

- Only the user starts a benchmark run. Finding and saving benchmarks is automatic; running one never is.
- A benchmark keeps two outcomes: the original and the best. A better one replaces the best and the original is never lost.
- A model meeting a benchmark is saved as evidence of what that model can do. That is what the rule for choosing a model and effort level is corrected from.
- 'Better' is an order in values, agreed: meets the checks first, then lower token cost, then fewer fix rounds, then less time.
