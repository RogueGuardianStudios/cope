---
type: Story
title: "A Runner where nothing can land"
description: "A prototype is to be built, or a benchmark run. The Runner is started in a worktree that Landing will refuse, so nothing it makes can reach the project."
level: gate
owned_by: /gate.md
opens: [35-3, 22-4]
starts_with: [Decision ticket, Map, Story, Setting, Benchmark, Answer]
ends_with: [Scoped task]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By |
|---|---|---|---|---|---|---|
| 1 | Desk | Takes the Orc's request: a prototype for one question, or a run of a benchmark with what is being tried | Answer |  | C2 | code |
| 2 | Librarian | Reads the node and its stories for a prototype; or the benchmark's saved start state and its scoped task as it was | Map, Story, Benchmark |  | C4 | code |
| 3 | Rules | Returns the settings in force. For a benchmark, with the one thing being tried changed: a model, an effort level, a version of guidance, a setting | Setting, Answer |  |  | code |
| 4 | Dispatcher | Makes a worktree marked as one nothing may land or merge from. For a benchmark, at the saved start state | Benchmark |  | C12a | code |
| 5 | Landing | Takes the mark: any request to land from that worktree will be refused |  |  |  | code |
| 6 | Dispatcher | Asks the Library for the guidance: the branch of the Prototype PlayBook for the question, or the guidance the benchmark first ran with | Guidance unit |  | C8 | code |
| 7 | Dispatcher | Assembles the scoped task. For a benchmark: as the original was, changed only in what is being tried. For a prototype: the one question, the node's stories as its walkthroughs, and no checks | Decision ticket, Map, Story, Benchmark, Setting, Guidance unit | Scoped task |  | code |
| 8 | Guard | Takes the task's paths: that worktree and nothing else | Scoped task |  |  | code |
| 9 | Dispatcher | Starts a session on the agent host with only the Gate's tools, at that model and effort level | Scoped task |  | C11 | code |
| 10 | Dispatcher | Hands the Runner its scoped task | Scoped task |  | C6a | code |
| 11 | Runner | Does the task | Scoped task |  | C7a | judgement |

# Findings

- That nothing lands is enforced by Landing, which refuses the worktree. It does not rest on the Runner behaving.
- A benchmark's task is the original's, changed in one thing. That is what makes two runs comparable.
- A prototype is the only task assembled with no checks, on purpose.
