---
type: Story
title: "Going down a level"
description: "The Input ontology says where input comes from and how it should reach the player. The user and the Orc flesh it out until it can be specified, and its spec is written and agreed."
level: macro
owned_by: /cope.md
starts_with: [Map, Story, Goal]
ends_with: [Map, Story, Spec, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Picks a node to flesh out, such as Input |  |  | C1 | judgement |  |  |
| 2 | Orc | Shows what the node already has one level down, from its ontology or from nothing, and what is still abstract | Map, Story |  | C3, C1 | judgement |  |  |
| 3 | User | Decides this project's specifics: which devices, which actions, how input reaches the player |  | Answer | C1 | judgement |  |  |
| 4 | Orc | Names vague words and gets values; proposes the node's parts and its connections made more exact | Answer, Map | Map change | C2 | judgement |  |  |
| 5 | Gate | Runs the validation tool: each part states which part of its parent's purpose it serves, and each connection sits at the level where both ends exist | Map change, Map, Goal, Tool | Verdict | C5 | code | Tool runner |  |
| 6 | Library | Applies the changes | Map change, Verdict | Map | C4 | code |  |  |
| 7 | Orc | Writes or adapts the stories for this level with the user | Map, Story | Story | C1, C2 | judgement |  |  |
| 8 | Gate | Runs the story-walking tool, which also checks that a lower story begins and ends with the artifacts of the step it opens from | Story, Map, Tool | Verdict | C5 | code | Tool runner |  |
| 9 | Orc | Brings the gaps to the user; each correction is a map change | Verdict |  | C3, C1 | judgement |  |  |
| 10 | Gate | Runs the readiness tool: every behaviour has a value, every story walks | Map, Story, Tool | Verdict | C5 | code | Tool runner |  |
| 11 | Gate | Assembles a read-only scoped task to write the spec from the node and its stories, and starts a Runner | Map, Story | Scoped task | C6, C11 | code | Dispatcher |  |
| 12 | Runner | Writes the spec | Scoped task | Spec, Report | C7 | judgement | Context, Guidance, Return | context:pointed-cards-and-one-link, guidance:method, return:shape-is-checked |
| 13 | Orc | Puts the spec to the user, who agrees what done looks like | Spec | Answer | C3, C1 | judgement |  |  |
| 14 | Gate | Records the level reached, the stories that walk and the agreed spec | Spec, Answer | Record |  | code | Every part |  |

This is done as needed, for the node about to be worked on. The whole map is never fleshed out first: the whole story is rarely known beforehand, and things change. Tickets are then created from the spec, as in [Cutting tickets](/stories/02-cutting-tickets.md).

# Opens into lower stories

- Steps 5, 8 and 10, inside the Gate: the rules, the story walk and the readiness test, each a tool.
- Step 12, inside the Runner: writing a spec.

# Findings

- Walking stories is the test of a level. The Orc asks; the Gate runs the tool and records the raw result.
- A spec is an artifact in its own right, used to create tickets. Agreeing it is where the user agrees what done looks like.
- Whether a part's purpose truly serves its parent's is a judgement for the user and the Orc. The tool only checks that each part says which piece of its parent's purpose it serves.
