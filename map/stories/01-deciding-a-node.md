---
type: Story
title: "Deciding a node"
description: "The user and the Orc agree something about a node, and it reaches the map as a validated change."
level: macro
owned_by: /cope.md
starts_with: [Map]
ends_with: [Map, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Says what a part is for or how it should behave |  |  | C1 | judgement |  |  |
| 2 | Orc | Names a vague word and offers a measurable case with its basis | Map |  | C1 | judgement |  |  |
| 3 | User | Agrees a value, in their own words |  | Answer | C1 | judgement |  |  |
| 4 | Orc | Proposes one structured change carrying the user's words, and asks for it to be checked | Map, Answer | Map change | C2 | judgement |  |  |
| 5 | Gate | Runs the validation tool on the change and the nodes it touches, and records the raw result | Map change, Map, Tool | Verdict | C5, C4 | code | Tool runner |  |
| 6 | Gate | Passes a change that met the rules to the Library; returns the raw result for one that did not | Verdict, Map change |  | C4, C3 | code | Tool runner, Librarian |  |
| 7 | Library | Applies the validated change | Map change | Map | C4 | code |  |  |
| 8 | Gate | Records the change, the raw result and the user's words |  | Record |  | code | Every part |  |
| 9 | Orc | Tells the user what changed, or what failed and why | Verdict |  | C3, C1 | judgement |  |  |

# Opens into lower stories

- Step 5, inside the Gate: fetching a tool, running it and capturing its result.
- Step 7, inside the Library: writing a node and its history.

# Findings

- A change is validated before the Library sees it. The Orc asks for the check; the Gate carries it out and records the raw result.
- The user's words are an artifact, Answer, and a Map change carries the Answer it came from.
