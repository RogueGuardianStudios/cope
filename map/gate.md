---
type: Node
title: "Gate"
description: "The hub. Code, not an agent. It starts and confines the agents, carries out and records what they ask for, and lets nothing through that does not meet what was agreed."
kind: service
nature: code
state: sketched
level: macro
part_of: /cope.md
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Keep agents on task and keep a record that can be audited. Everything that must be exact or remembered happens here, so no agent has to be trusted to do it.

The Gate never decides. A decision is made by an agent or by the user and recorded. The Gate enforces it: it compares a result with a condition somebody already agreed, and allows or refuses. Where no rule covers a case, it refuses and hands the question to an agent.

# Parts

Ten candidate parts, being tested. Nine were proposed from the Gate's behaviours; the Librarian was added when resolving the stories found steps none of the nine took. Every step the Gate takes in a macro story is tagged with the part that takes it. A step that needs two parts is really two steps, and a step that fits none means a part is missing. The build tool reports both.

| Part | What it does |
|---|---|
| [Desk](/gate/desk.md) | Everything the Orc and the frontend see of the Gate: its tools, its replies, and what the page reads. |
| [Tracker](/gate/tracker.md) | The tickets and decision tickets in Beads: writing them, what blocks what, which are ready, and their state. |
| [Session](/gate/session.md) | The life of one run of COPE: starting, opening a project, closing, and putting right what a crash left. |
| [Ledger](/gate/ledger.md) | The record: one ordered log, added to and never changed, and what is true now worked out from it. |
| [Rules](/gate/rules.md) | What is allowed: settings in their layers, setting changes, presets, locks, grants and budgets. |
| [Dispatcher](/gate/dispatcher.md) | Runners: assembling what one is handed, starting it, passing its questions, checking its report, and ending it. |
| [Tool runner](/gate/tool-runner.md) | Running a tool and capturing what it produced: fetched at its pinned version, run, and the raw result kept. |
| [Landing](/gate/landing.md) | Whether work may land: the condition, the merge slot, the landing itself, and the final merge. |
| [Guard](/gate/guard.md) | Confinement: every call a Runner makes is checked before it is carried out. |
| [Librarian](/gate/librarian.md) | The Gate's dealings with the Library over cards: passing it validated changes, giving it bindings, and reading cards for whoever needs them. |

# Stories

The Gate has stories of its own, one level down, in `/gate/stories`. Their actors are the Gate's parts. Each opens one or more steps of the macro stories, and the build tool checks that it starts with what those steps read and ends with what they produce.

The first six are ways a Runner is started, since what a Runner is handed differs by what it is for. They are examples of roles the first Runner PlayBook will hold. The Gate itself has no list of what a Runner can be for: a role says what it asks, the settings cap it, and the Gate refuses combinations that are barred.

| Story | What the Runner is for |
|---|---|
| G01 A Runner to build a ticket | Building, in a worktree, inside a ticket's paths |
| G02 A Runner to check, not build | Running the checks, without the builder's account |
| G03 A Runner to write from the map | A spec, slices, a map, cases: read-only, with the shape to return |
| G04 A Runner to find something out | One question and pointers: read-only, at a low tier |
| G05 A Runner where nothing can land | A prototype or a benchmark run |
| G06 A fresh Runner to carry on | After an answer, a crash or a failed round, from what was saved |

# Specs

| Spec | Covers | State |
|---|---|---|
| [Starting a confined Runner](/gate/specs/01-starting-a-confined-runner.md) | The Dispatcher, the Guard and the Ledger, for one Runner from start to end. 47 checks, 15 of them the first set for the trial in Rust | Agreed with the user; nothing built or tried |

# How sessions reach it

The Gate is one process. It is started by the agent host as the tool server of the Orc's session when the user runs /cope, and it lives as long as that session. Every Runner's session reaches that same process over HTTP on the local machine, with a secret made for that session alone, on the listener that also serves the frontend. No session has a tool server of its own.

# Connections made exact

At the level above, a connection is loose on purpose. Here each one that crosses the Gate's edge is made exact: it ends on one part. Where a connection carried several different things, it is split into one for each, since one name covering different kinds of thing is really several connections.

Three are kept whole for a reason of purpose, not of kind. Everything said to the Orc goes through the Desk, because that is where replies are kept small and rules are attached. Every card goes through the Librarian, so nothing reaches the Library unvalidated. A part that needs either hands off to the owner.

| Id | Of | Carries | Part |
|---|---|---|---|
| C2 | C2 | Everything the Orc asks of the Gate | Desk |
| C3 | C3 | Everything the Gate tells the Orc: replies to its calls, and what is in its inbox | Desk |
| C9 | C9 | The page's reads, and its edits and clicks | Desk |
| C4 | C4 | Cards: changes to apply, bindings and cards to keep, and reads | Librarian |
| C5 | C5 | Fetching the tool to run, at its pinned version | Tool runner |
| C8 | C8 | Guidance that fits the facts, with versions | Dispatcher |
| C6a | C6 | The scoped task, and later the answers to a Runner's questions | Dispatcher |
| C6b | C6 | The reply to each tool call a Runner makes, including a refusal | Guard |
| C7a | C7 | A Runner's tool calls | Guard |
| C7b | C7 | A Runner's report, question, or request to land | Dispatcher |
| C10a | C10 | Tickets and decision tickets: writing them, their graph, claims and gates | Tracker |
| C10b | C10 | The merge slot | Landing |
| C11 | C11 | Starting and ending a Runner's session | Dispatcher |
| C12a | C12 | Making and removing worktrees | Dispatcher |
| C12b | C12 | Carrying out a Runner's file reads, edits and searches | Guard |
| C12c | C12 | Running a tool on the workspace's files | Tool runner |
| C12d | C12 | Landing a changeset on the integration branch, and the final merge | Landing |
| C13 | C13 | Running the project's own build and tests, and granted commands | Tool runner |
| C18 | C18 | Being started, carrying every agent's tool calls, and the drop that says the CLI closed | Session |
| C19 | C19 | Fetching pages from an outside source | Tool runner |

# Behaviours

- Every part records what it does, as it does it. Recording is a role each part plays, not the work of one part. The Ledger is where the entries go.

The session:

- Is started by the agent host when the user runs /cope, and lives exactly as long as that session.
- Checks the machine before anything else, and reports what the host cannot guarantee.
- Runs with no project open; opens a project, or creates one for a folder; refuses a project another session has open.
- When the CLI closes: claims nothing new, lets running Runners finish within a time limit, saves the state of any still working, records the close and stops.
- Serves the frontend on the local machine only.
- At every start, looks for a session that never recorded a close, and puts right what it left: tickets claimed and never closed, a landing cut short, a merge slot still held, work saved in a worktree.

The Orc:

- Offers the Orc its tools and refuses anything outside them.
- Keeps every event in its store until it is handled, and produces the inbox as a view of that store. Nothing separate is kept between sessions, so the same events are there after a close or a crash.
- Marks an event as needing the user when its kind is one only the user can settle, and otherwise leaves that to the Orc.
- Answers a repeated request from its stored answer, never by running it twice.

Runners:

- Assembles each scoped task from what has already been decided: the ticket, the bindings of the nodes it touches, the settings in force, the guidance the Library returned, and the model and effort its measured size calls for.
- Starts the Runners a task's PlayBook lays down, each in its role and on demand, in its own worktree, with only the tools the Gate serves. No host-specific hooks are used.
- Assembles a hierarchy of Runners when a PlayBook lays one down for a goal. A Runner never starts another agent itself.
- Passes a Runner's question to the Orc, and the Orc's reply back.
- Carries out every tool call a Runner makes and checks it first against the task's paths and grants. A call outside them is refused.
- Confines a Runner at the project's level. At the default level it has no shell at all.
- Runs a granted command as a direct program call.
- Keeps credentials out of a Runner's environment.
- Fetches from an outside source only through a tool, only once the user has allowed it, and with credentials no agent sees. Serves the text it fetched to a Runner whose task is to read it, and discards it when that use is done.
- Notices when an outside source has changed since it was read, and stores an event naming the nodes that cite it.
- Serves a Runner's reads of the map and the record as tools, so a lookup is never a question.
- Checks a Runner's report against the shape it was asked for before anything uses it.
- Sets a human gate on the ticket when a Runner's question needs the user and they have not answered within the wait the settings allow, saves its worktree and notes, and ends its session.
- Ends a Runner that stops making progress or reaches its time limit. A Runner has no limit on spend; what it spent is recorded when it ends.
- Ends a Runner at once on the user's word, from the CLI or the frontend, without waiting for the Orc, and keeps its work. Stopped by the user is not a failure.
- Starts a fresh Runner one tier up when the fix rounds the settings allow are used up or a round did not improve on the last.

Tools and results:

- Fetches the tool to run from the Library, at the version the project pins, and hands it everything it needs.
- Captures the raw result of every tool the moment it runs, and records it. An agent's report of a result is kept beside it and never replaces it.
- Runs a check the Orc asks for during a conversation the same way.
- Reports a disagreement between a report and a raw result as a finding.

Enforcing what was agreed:

- Has every map change validated before it reaches the Library.
- Lets a ticket land only when the recorded raw results meet the condition in its spec, the changeset stays inside its paths, and the checks that define "done" were not edited.
- Takes the merge slot before landing, and releases it after.
- Records that a landing is starting before it happens and that it finished after, so one cut short can be told from one that never began.
- For a bug, lets the fix land only when the new check fails on the code as it was and is met on the code as fixed.
- After a landing, runs the binding tool on what changed.
- Marks a realisation verified only where checks were run and met. Existing code with no tests run against it is unverified, and nothing is assumed to work.
- Has the whole of a plan's work reviewed by a second Runner before the final merge.
- Merges to main only when the user's approval matches exactly what was shown, or the rule for a delegated merge is met.
- Holds permissions: each guarded action is allowed, refused, or waits for the user.
- Holds a loosening of a safety setting as pending until the user confirms it in the CLI.
- Stops starting work when a budget is reached.
- Refuses and asks an agent when no rule covers the case. It never improvises.

Tickets and the plan:

- Writes a planning Runner's slices to Beads as proposed tickets behind one approval gate, and closes the gate only when the plan's checks have been met and the Orc has approved.
- Produces the plan as a record of the tickets in Beads and their state, never as a separate document.
- Advances the frontier of ready tickets through Beads without the Orc.

The Library:

- Has the Library return the guidance that fits the facts, and records which units and versions were returned.
- Places a Domain ontology by copying its nodes, connections and stories into map changes, each marked with where it came from.
- Has a workspace change that did not come from a ticket detected, and stores it as an event for the Orc.
- Works out, by running a tool, what a proposed change to the map touches: the nodes, connections, specs and tickets, and which tickets are proposed, running or landed.
- Supersedes a spec and the tickets cut from it when the user's change overtakes them, ending their Runners and keeping their work.

Settings and the record:

- Keeps the artifacts only it uses in a folder of its own, apart from the Library: the record, settings, events, proposals, benchmarks and the saved state of parked Runners. These are not OKF, which is why they are not cards.
- Holds settings in five layers and records the settings in force on every step.
- Keeps one folder of its own, which only it uses. In it: the record, as one ordered log that is added to and never changed; the presets; and the files of raw output that record entries point to.
- Works out what is true now, such as the settings in force and the events not yet handled, from the log, and rebuilds that at every start.
- Changes a setting only through a setting change: compared with the looser direction and with whether the setting is locked, then applied, held for the user's confirmation, or refused.
- Keeps presets in its store. A preset is at the level of a project and is not part of one.
- Applies a preset when a new project is set up, and has the user confirm each irreversible setting before it is locked in.
- Checks the machine for what a preset says its kind of project needs, and reports anything missing.
- Refuses any change to a locked setting.
- Writes decision tickets to Beads beside build tickets, with what blocks what, and says which can be taken now: open, blocked by nothing, not claimed.
- Starts a read-only Runner on a research decision as soon as nothing blocks it, without waiting for the user.
- Builds a prototype only in a worktree nothing can land or merge from, and passes it to the Library to keep as evidence for the decision it settled.
- Keeps its replies to the Orc small: a summary and pointers, with the detail fetched only when asked for. The size limit is a setting.
- Gives the Orc a rule in the reply to the call it applies to, since its replies are the only way COPE reaches the Orc.
- Answers "where am I" with the initial COPE context, then any handoff, then the inbox, within a fixed size.
- Counts what it has sent the Orc since its context was last cleared, and says a handoff is due when that passes a setting.
- Stores a handoff where the inbox shows it first, and marks it taken up when a fresh context has read it.
- When /cope is run in a session where it is already running, does not start again or ask for a project. It seats the Orc again on the same project.
- Lets a project name a reference: a folder of original code that is read from and never written to. Refuses any write to it.
- Has the original run to capture what it produces, only on this machine or in a test environment the user named.
- Whether a port matches is not for an agent to say. A tool compares the outputs and a tool works out the verdict: proven, partly proven or not proven.
- Counts a run in which nothing executed, or everything was skipped, as not proven.
- Marks a ported realisation verified only on a proven verdict. Only the user accepts a difference, with a reason.
- Records every call, result, refusal and decision, in order.
- Keeps proposals, and holds back one the Retro has reported only once. Benchmarks and capability evidence it passes to the Library to keep.
- Runs a benchmark only when the user asks, in a worktree of its own that nothing can land or merge from.
- Compares each benchmark run with the original outcome and the best so far, keeps only those two, and replaces the best when it is beaten.
- Saves a model meeting a benchmark as evidence of what it can do: the model, the effort level and the token cost. Reads that evidence when it assembles a scoped task.
- Marks a disagreement between a report and a raw result for the next Retro.

# Artifacts

- Produces: [Record](/artifacts/record.md), [Ticket](/artifacts/ticket.md), [Plan](/views/plan.md), [Scoped task](/artifacts/scoped-task.md), [Setting](/artifacts/setting.md), [Event](/artifacts/event.md), [Inbox](/views/inbox.md), [Project](/artifacts/project.md), [Capability](/artifacts/capability.md), and by running a tool: [Verdict](/artifacts/verdict.md), [Binding](/artifacts/binding.md), [Verdict](/artifacts/verdict.md).
- Reads: [Map](/artifacts/map.md), [Map change](/artifacts/map-change.md), [Story](/artifacts/story.md), [Spec](/artifacts/spec.md), [Goal](/artifacts/goal.md), [Binding](/artifacts/binding.md), [Tool](/artifacts/tool.md), [Report](/artifacts/report.md), [Question](/artifacts/question.md), [Changeset](/artifacts/changeset.md), [Answer](/artifacts/answer.md), [Event](/artifacts/event.md), [Guidance unit](/artifacts/guidance-unit.md), [Proposal](/artifacts/proposal.md), [Benchmark](/artifacts/benchmark.md).

# Uses connections

Every connection in [COPE](/cope.md) except C1, C15 and C16.

# Walked by stories

Every [macro story](/stories/index.md).
