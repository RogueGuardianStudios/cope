---
type: Story
title: "A map from documents"
description: "The sources are read into a proposed map: the goal, the systems, how they talk and what each is for. The user is walked through it, contradictions and vague words first."
level: macro
owned_by: /cope.md
starts_with: [Source, Guidance unit, Setting, Map]
ends_with: [Map, Goal, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Orc | Asks for the sources to be read into a proposed map |  |  | C2 | judgement |  |  |
| 2 | Library | Returns the PlayBook path for mapping from documents, or says it has none | Guidance unit |  | C8 | code |  |  |
| 3 | Gate | Assembles a read-only scoped task holding the text of the sources, and starts a Runner | Source, Guidance unit, Setting | Scoped task | C6, C11 | code | Dispatcher |  |
| 4 | Runner | Proposes the goal, the systems, how they talk and what each is for, each with the page it came from. Lists where pages contradict each other | Scoped task | Map change, Report | C7 | judgement | Context, Guidance, Return | context:handed-text, guidance:method, return:shape-is-checked |
| 5 | Gate | Runs the validation tool on each change, and the tool that finds vague words | Map change, Tool | Verdict | C5 | code | Tool runner |  |
| 6 | Library | Applies the valid ones as sketched nodes marked as taken from a document, each citing its source | Map change, Verdict | Map | C4 | code |  |  |
| 7 | Orc | Walks the user through it: the contradictions first, then each vague word with a measurable case offered | Map, Report, Verdict |  | C3, C1 | judgement |  |  |
| 8 | User | Settles each contradiction, agrees values, and corrects what the documents got wrong |  | Answer | C1 | judgement |  |  |
| 9 | Orc | Pins the goal the user agreed, and passes their corrections on | Answer | Goal | C2 | judgement |  |  |
| 10 | Gate | Records what was proposed, from which sources, and what the user decided | Answer | Record |  | code | Every part |  |

Each correction continues as [Deciding a node](/stories/01-deciding-a-node.md). From here the map is what is agreed and the documents are sources it cites.

# Opens into lower stories

- Step 4, inside the Runner: reading documents into a map.

# Findings

- A design in writing is a third way to get a map, beside deciding it in conversation and extracting it from code. Unlike code, a document can state purpose.
- A node now has four possible origins: decided, extracted, placed from a Domain ontology, or taken from a document.
- Where two pages disagree, that is the user's to settle. A Runner lists the disagreement and does not pick a side.
- Design documents are full of vague words. Finding them is a tool; offering a measurable case for each is the Orc's.
