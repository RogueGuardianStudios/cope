---
type: Node
title: "Library"
description: "Where everything COPE keeps lives and is maintained: a project's cards, the deterministic tools, and the guidance for agents."
kind: library
nature: storage
state: sketched
level: macro
part_of: /cope.md
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Keep what COPE knows and what COPE can use, each thing with an explanation of what it is and when it applies, so the right one can be found and trusted. It keeps; it does not run anything.

# Collections

| Collection | Holds | For |
|---|---|---|
| Cards | Every artifact saved in the OKF format that relates to a project, or to COPE overall: taxonomy cards, the map's nodes, stories, specs, the goal, bindings | The project, and COPE |
| Tools | Useful deterministic scripts, each with an explanation and its uses | Code. Some may later be ones an agent runs directly. |
| Guidance | PlayBooks, LawBooks, WorkBooks and Domain ontologies | Nondeterministic agents |
| Improvement | Benchmarks, and the capability evidence that comes from running them. Kept apart from a project's cards | The Retro, and choosing a model and effort level |

What decides whether something is a card is its format, not its subject: if it is saved as OKF and relates to the project or to COPE, it lives here. The record, settings and tickets are kept elsewhere because they are not OKF: the Gate keeps the first two, and Beads the tickets.

Tools and guidance are a pair. If code can do it, it is a tool. If it needs judgement, it is guidance.

The four kinds of guidance:

| Unit | Direction | What it is |
|---|---|---|
| PlayBook | Top-down, before work | A proven way of doing a kind of work, as a folder tree whose branches close off what does not apply. Planning, execution and the Retro are PlayBooks. A Runner PlayBook also lays down the roles a task needs, what each is responsible for, what each asks the Gate for, and how they are arranged: for example that the Runner who builds is not the Runner who runs the checks, or a lead with Runners under it assembled for one goal. |
| LawBook | Bottom-up, during work | Rows of rules that fire on an agent's current state. For any agent. |
| WorkBook | Sideways, on demand | Per technology: the judgement left once everything enforceable has become a tool. A WorkBook can point to the tools that enforce the rest. |
| Domain ontology | Copied at planning | The portable part of a map: a section several levels deep, with its nodes, connections and stories. |

# Behaviours

For every collection:

- Keeps each thing with what it is and when it applies.
- Keeps the history of each thing and can give it as it stood at an earlier point.
- Returns what matches the facts it is given, by the conditions each thing declares, and says so when nothing matches. It never falls back silently and never chooses between things.

Cards:

- Stores each node as one OKF file: kind, purpose, behaviours and, on a parent, the connections between its children.
- Stores bindings from a node to files and symbols apart from the node.
- Keeps a project's cards in the project's folder, or at COPE's base for a folder COPE may not add files to. One project, one folder, one map.
- Applies only changes that have been validated; never writes text an agent reworded.
- Detects a file edited by hand and reports it as a proposed change.
- Knows the last agreed version of every node, serves that version while an edit is undecided, and can restore it.
- Marks where each node came from: decided with the user, extracted from code and not yet reviewed, or placed from a Domain ontology at a stated version.
- Keeps stories with the map, at the level they belong to.
- Keeps a card for each outside source a project was built from: where it is, when it was read and a fingerprint of what was read. The document itself is never copied in.
- Marks a node taken from a document as such, with the source it cites.
- Where nobody can say what a part is for, keeps the purpose a Runner inferred, marked as inferred and confirmed by nobody.
- Keeps the reference cases of a port with the node they belong to. A large output is a file beside the card, which points to it.
- Keeps a prototype as a card, marked as throwaway, with the decision it settled.
- Keeps no fetched text of an outside source. What is wanted from it becomes cards; the rest is discarded.
- Keeps a project's charts, and updates one as its decisions are settled. A chart points at a decision and never restates it.
- Keeps a project's cards as one OKF bundle, version 0.2: one folder, every file in it a card with a type, and every link from its root. A PlayBook is a bundle of its own.
- Uses the names OKF gives. `status` says whether a card is a draft, stable or deprecated; a card with none counts as stable, so a card not yet reviewed says draft. `verified` says who confirmed it and when: a person, or a process that ran a check. `sources` says what it was drawn from.
- Writes every folder's index with a tool, from the cards' own titles and descriptions. No index is written by hand.
- Keeps taxonomy cards, which say what kinds of thing there are, and ontology cards, which say how things behave and connect, and the typed links between them. This comes from the OKF schema, not from anything added on top.
- Holds the source of truth: the cards. The wiki and the drawn map are made from them and kept nowhere.
- Keeps cards so they can be read as a wiki and drawn as a graph: a knowledge graph of cards and their links, and a code graph of nodes and their bindings.
- May serve retrieval over the cards for an agent that needs to find the relevant ones. Whether it does is not decided.
- When a node gains parts, has each connection that ended on it restated to end on one of its parts.

Improvement:

- Keeps benchmarks apart from a project's cards: each with its saved start state, its original outcome and the best since.
- Keeps capability evidence beside the benchmarks it comes from.

Tools:

- Keeps each tool as a script with an explanation of what it does, what it needs and when to use it.
- Accepts a new tool only with its own tests.
- Versions tools and pins them per project, as it does guidance.
- Keeps two kinds of tool. A tool the Gate cannot work without is built into COPE in Rust, so COPE starts with nothing else installed. A tool for one kind of work, such as a port, may be a script in another language.
- A script tool declares what it needs on the machine, such as Python. The Gate checks for that before the tool is first used and reports anything missing; the tool is refused until it is there.

Guidance:

- Every unit is a folder with a name and version, kept as a git repository and pinned per project.
- A unit declares the facts and tools it expects; one that expects something COPE does not have is refused.
- A project may layer its own rows, branches and checks over a pinned unit.
- A pin moves only on the user's decision, never during a plan.
- Every selection is recorded with the unit's version.
- A PlayBook section names who carries it out: the Orc with the user, a Runner, or the Gate running a tool.
- Applies an adopted change to the project's own layer, never to a pinned unit.
- Lists the Domain ontologies it holds, each with its subject and what it covers. Which of them fit a project's goal is the Orc's to choose.

# Artifacts

- Keeps: [Map](/artifacts/map.md), [Binding](/artifacts/binding.md), [Story](/artifacts/story.md), [Spec](/artifacts/spec.md), [Goal](/artifacts/goal.md), [Tool](/artifacts/tool.md), [Guidance unit](/artifacts/guidance-unit.md).
- Produces: the [Map](/artifacts/map.md), by applying changes; a [Map change](/artifacts/map-change.md), when it detects a hand edit.
- Reads: [Map change](/artifacts/map-change.md), and an adopted [Proposal](/artifacts/proposal.md).

# Uses connections

C4, C5, C8 in [COPE](/cope.md).

# Where it came from

The old Artifact module. The Store, Deterministic Tools' catalogue and Guidance were first drafted as three parts and merged, since all three keep things, describe them and let the right one be found.
