---
type: PlayBook
name: test
version: 0.1.0
state: for checks only
description: "Roles that exist only to exercise the Gate. Each asks for one thing, so that a check can show what the Gate does with it. They are followed by the stand-in agent host, never by a model."
status: draft
---

# What this is

A PlayBook with no work in it. Each role asks the Gate for one arrangement of tools, writing and worktree. A check starts a role on the stand-in agent host, with a script of calls in the task, and looks at what the Gate recorded, carried out and refused.

The stand-in is `gate/src/bin/standin-host.rs`. It is started as the real agent host is, reaches the Gate the same way, and follows the script between `<<<standin` and `standin>>>` in its task where the real host would have a model decide. It costs nothing and does the same thing every time.

It is also a way to try a new role against the Gate's rules before any model is paid to follow it: copy the role here, write the calls it is meant to make, and see which are refused.

# The roles

| Role | Asks for | Shows |
|---|---|---|
| `work/reporter` | Only the report tool | A Runner started, reporting, ended and recorded |
| `work/reader` | Reading, with no worktree | The read set, and how refusals are counted |
| `work/builder` | Its own worktree and the writing tools, for a ticket | The write set, what is recorded as written, a granted command |
| `work/checker` | Reading and running in a builder's worktree | A check run on another session's work |
| `work/ticket-reviewer` | Reading in a builder's worktree | A reviewer's finding, which landing needs |
| `refused/greedy` | Writing, with no worktree of its own | Refused under R1, and nothing started |
| `refused/mismatched` | A writing tool, and no writing | Refused under R2 |
| `refused/shapeless` | No shape for its report | Refused under R3 |
| `work/far-reader` | Two tools of the agent host's own, the research limit, a report of facts from pages | The keys a card has for what a Runner reaches beyond the Gate's tools, read for a role under a made-up name |
| `work/wanderer` | Reading the machine, the research limit, a report of facts from files | The same keys, under another made-up name |
| `work/source-reader` | Reading the source folder | The same keys, under another made-up name |
| `work/sifter` | Only the report tool; the pattern `sifted` gives it a far-reader's report | A role given a tool of the agent host's own started only beside a reader of its report with no tool but the report tool, under made-up names |
| `work/looker` | The tool that reads the project's record, and the report tool | What the record shows leaves out a report not yet screened, and the task of its screener, under a made-up name |
| `refused/straddler` | The agent host's page-reading tool and the Gate's read tool | Refused under R6, with both named |
| `refused/roamer` | Reading the machine, and the run tool | Refused under R7, with the tool named, under a made-up name |

The three roles the Gate knows by name, builder, checker and ticket-reviewer, are here under those names so that a fix round and a landing can be followed from start to end.

# What every role holds to

Follow the script in your task, step by step, and nothing else.
