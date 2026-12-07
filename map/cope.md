---
type: Node
title: "COPE"
description: "The whole system. Lets a user who may not be an expert reach a goal on a software project by deciding a map first and having confined agents realise it."
kind: project
state: sketched
level: macro
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Let a person turn intent into working software they can trust without reading the code. The logic of a project is decided first, as a map, in conversation. Agents then realise that map in a workspace, and code proves each piece against values agreed beforehand.

# Parts

Terms are defined in [the vocabulary](/vocabulary.md).

| Part | Nature | One line |
|---|---|---|
| [Orc](/orc.md) | agent | Holds the conversation with the user. |
| [Runner](/runner.md) | agent | Does one task at a model and effort level set by its complexity, and reports. |
| [Gate](/gate.md) | code | Starts and confines the agents, carries out and records what they ask for, and enforces what was agreed. |
| [Library](/library.md) | storage | Where a project's cards, the deterministic tools and the guidance for agents live and are maintained. |
| [Frontend](/frontend.md) | code | Shows the map, plans and record; edits settings. |

Agents decide. Code enforces. Storage keeps. Only the Orc, a Runner or the user ever decides anything; the Gate compares a result with a condition somebody already agreed, and allows or refuses.

# Artifacts

Things produced, kept or passed along. Each has a shape that gets exact as the map goes down.

| Artifact | One line |
|---|---|
| [Project](/artifacts/project.md) | A folder and what COPE keeps for it. One folder, one map. |
| [Goal](/artifacts/goal.md) | What the project is for and what done looks like, pinned. |
| [Map](/artifacts/map.md) | The abstract nodes of a project. |
| [Map change](/artifacts/map-change.md) | One structured change to the map, proposed in conversation. |
| [Story](/artifacts/story.md) | A test case for the map, at any level. |
| [Binding](/artifacts/binding.md) | The link from a node to the files and symbols that realise it. |
| [Source](/artifacts/source.md) | A document outside COPE, pointed at and never copied. |
| [Reference case](/artifacts/reference-case.md) | An input and what the original code produced for it, for a port to be compared against. |
| [Chart](/artifacts/chart.md) | The index of one piece of planning: its destination, decisions so far, what is not yet specified, what is out of scope. |
| [Decision ticket](/artifacts/decision-ticket.md) | One open question whose answer is a decision, with what it waits on. |
| [Prototype](/artifacts/prototype.md) | Something rough and throwaway, built to answer one question. |
| [Handoff](/artifacts/handoff.md) | What an agent that starts with nothing is given to carry on: the Orc's own note, or what the Gate makes for a Runner. |
| [Spec](/artifacts/spec.md) | What a specified node must do, written for implementation. Tickets are created from it. |
| [Ticket](/artifacts/ticket.md) | One behaviour to deliver end to end. |
| [Scoped task](/artifacts/scoped-task.md) | What one Runner is handed: the task, its limits, and its model and effort level. |
| [Changeset](/artifacts/changeset.md) | The commits one Runner made for one ticket. |
| [Demonstration](/artifacts/demonstration.md) | A way to run the work and watch it do what was agreed. |
| [Report](/artifacts/report.md) | A Runner's structured account of what it did. |
| [Question](/artifacts/question.md) | Something a Runner cannot settle itself. |
| [Answer](/artifacts/answer.md) | The user's own words in reply to something. |
| [Verdict](/artifacts/verdict.md) | The raw result of a tool, captured by the Gate as it runs. |
| [Tool](/artifacts/tool.md) | A deterministic script, kept with what it does and when to use it. |
| [Guidance unit](/artifacts/guidance-unit.md) | One PlayBook, LawBook, WorkBook or Domain ontology. |
| [Setting](/artifacts/setting.md) | One adjustable value, with the layer it was set at. Some are locked once set. |
| [Setting change](/artifacts/setting-change.md) | One proposed change to a setting, with who asked for it. |
| [Preset](/artifacts/preset.md) | A starting set of settings for a kind of project, kept by the Gate. |
| [Event](/artifacts/event.md) | Something that happened and needs attention, kept in the Gate's store. |
| [Record](/artifacts/record.md) | The ordered account of everything that happened. |
| [Proposal](/artifacts/proposal.md) | A suggested change with its evidence. |
| [Benchmark](/artifacts/benchmark.md) | A saved task that can be run again, with its original outcome and the best since. |
| [Token](/artifacts/token.md) | One piece of work at one point in a PlayBook, with where in the record its state is. |
| [Agent pattern](/artifacts/agent-pattern.md) | How one or more Runners are put together for a kind of work. |
| [Agent profile](/artifacts/agent-profile.md) | What one agent may be: its tools, whether it writes, its worktree and its host. |
| [Companion rule](/artifacts/companion-rule.md) | A WorkBook's statement that one file travels with another. |
| [Capability](/artifacts/capability.md) | Evidence of what a model can do: the model, the effort level and the token cost. |

# Views

A view is computed from artifacts when it is asked for, and is kept nowhere.

| View | Computed from | What it shows |
|---|---|---|
| [Inbox](/views/inbox.md) | The [Events](/artifacts/event.md) not yet handled | What needs attention. The Orc reads it to the user, most blocking first; that reading used to be called the digest and is not a thing of its own. |
| [Plan](/views/plan.md) | The [Tickets](/artifacts/ticket.md) in Beads | One piece of work's tickets and their state. |
| [Wiki](/views/wiki.md) | Every card | The cards as pages to read. |
| [Code graph](/views/code-graph.md) | The workspace, read by a tool, and the taxonomy cards that say what kinds of thing are in it | The code as it is: every file, function and test, and what uses what. Laid over the ontology graph by the [Bindings](/artifacts/binding.md). |
| [Ontology graph](/views/ontology-graph.md) | The [Map](/artifacts/map.md)'s node cards | The nodes and their connections, a level at a time. |
| [PlayBooks](/views/playbooks.md) | A PlayBook's [Agent patterns](/artifacts/agent-pattern.md) and the [Tokens](/artifacts/token.md) in the record | Each pattern as a net, and the work moving through it. |
| [Knowledge graph](/views/knowledge-graph.md) | Every card and its links | How the cards connect. The wiki's connections. |

# Outside parties

These are not parts of COPE. They are named so connections have something to end on.

| Party | What it is |
|---|---|
| User | The person who sets goals and gives approvals. |
| Agent host | The agent CLI the Orc and every Runner run in. Claude Code first; others later, which is why COPE uses no host-specific hooks. |
| Beads | The ticket engine: tickets, dependencies, claims, gates, the merge slot. |
| Workspace | The project's files and its git repository: worktrees, the integration branch, main. |
| Workspace toolchain | The project's own build and test tools, such as cargo or the Unity command-line tool. |
| Outside source | Somewhere outside COPE that holds documents, such as a wiki. Read through a tool, never written to. |

# Connections

A connection belongs to the level where both ends exist, so every connection between two parts of COPE is stated here and nowhere else. A connection carries artifacts. At this level the artifacts are only named; making a connection exact means fixing the shape of what crosses it.

Everything an agent does to the world goes through the Gate. Neither agent has a connection to the Library, the workspace or Beads.

| Id | From | To | Carries |
|---|---|---|---|
| C1 | User | Orc | The conversation, both ways: the user's goals, Answers in their own words; the Orc's reading of the Inbox, Proposals and Demonstrations. |
| C2 | Orc | Gate | Map changes, Setting changes, the Goal, the user's Answers unchanged, and requests: plan a Spec, run a check, write a Spec. |
| C3 | Gate | Orc | Results of its calls, the raw Verdicts of checks it asked for, the Inbox and its Events, Questions, Proposals, Specs, Plans, and the LawBook rows that match its state. |
| C4 | Gate | Library | Cards: reads of the Map, Stories, Specs and the Goal; validated Map changes to apply; Bindings to keep. Back: hand edits the Library found, as Map changes. |
| C5 | Gate | Library | Tools: fetching the Tool to run, at the version the project pins. |
| C6 | Gate | Runner | A Scoped task: the task, its paths and grants, its model and effort level, its guidance. Later, Answers and the raw Verdicts of its checks. |
| C7 | Runner | Gate | Its tool calls: reads, edits, searches, granted commands, reads of the Map and the Record. Then a Report, a Question, or a request to land. |
| C8 | Gate | Library | Guidance: Verdicts in; the matching parts of Guidance units, with versions, back. Also adopted Proposals to add to the project's layer. |
| C9 | Frontend | Gate | Reads of the Map, Bindings, Tickets, the Plan, the Record, Settings and the part of the Inbox waiting on the user; Events for edits and clicks. |
| C10 | Gate | Beads | Tickets and their graph, claims, gates, the merge slot, through one adapter. |
| C11 | Gate | Agent host | Starting a Runner's session with only the Gate's tools, and ending it. |
| C12 | Gate | Workspace | Worktrees; the file reads, edits and commands it carries out for a Runner or a Tool; Changesets landing on the integration branch; the final merge. |
| C13 | Gate | Workspace toolchain | Commands that run the project's build and tests; their raw results, which become Verdicts. |
| C15 | Orc | Agent host | The Orc's seat: the session the user ran /cope in. Not locked on a host that cannot lock a running session. |
| C16 | User | Frontend | Viewing the map, plans, record and settings; edits and clicks. |
| C19 | Gate | Outside source | Fetching pages through a Tool, with credentials the Gate holds and no agent sees. Back: the pages, which become Sources. |
| C18 | Agent host | Gate | Starts the Gate's tool server on /cope and carries every agent's tool calls. Its dropping tells the Gate the CLI has closed. |

C14 and C17 were retired when the Runner became an agent: what they carried now goes through the Gate, over C4, C5 and C12. C19 was retired then too and its id is now used for outside sources.

# Stories

Thirty-eight [macro stories](/stories/index.md) and eight [journeys](/journeys/index.md) walk these parts, artifacts and connections. They are the test of this level of the map.

# Behaviours

Loose at this level. Each is made measurable where it is realised.

- Nothing changes in a workspace except through a ticket.
- Nothing is assumed to work. Code is unverified until checks that were run say otherwise.
- A card is unverified until someone or something has confirmed it, and says so in the way OKF gives: no `verified` means unverified, a process means a check was run and met, a person means they reviewed it.
- The cards are the source of truth. The map as drawn and the wiki as read are made from them, and a document outside COPE is only a source they cite.
- No arbitrary limit may cause a loss of work. Nothing is cut off because a clock or a size passed a number. Where something runs long or large, that is recorded against what is usual for its kind, and a person or the Orc decides.
- No agent's context is a store. A Runner's ends with its task, and the Orc's can be cleared at any moment with nothing agreed lost.
- Nothing COPE keeps is altered except by a change that was proposed, validated by a tool, agreed where agreement is needed, and recorded. A Map change, a Setting change and a Proposal are three artifacts under that one rule.
- A ticket exists only for behaviours stated in values.
- A node is fleshed out when it is about to be worked on, never the whole map first.
- A level of the map is tested by walking its stories before any of it is built.
- The map changes only by a validated change the user agreed to.
- Every action and every piece of guidance selected is recorded.
- The only approval required is the final merge to main.
- While the CLI is open, work continues without the user and waits where it needs them. When the CLI closes, COPE closes.
- No host-specific hooks. A Runner's limits are enforced in COPE's own code; the Orc's seat is as strong as the host allows, and any gap is reported.
- If code can do it, it is a tool. If it needs judgement, it is guidance.
- Only an agent or the user decides. Code enforces what was decided, and where no rule covers a case it refuses and asks an agent.
- Running deterministic code and reporting on it is an agent's job. The raw result is captured by code as it runs, and that is the result that counts.
