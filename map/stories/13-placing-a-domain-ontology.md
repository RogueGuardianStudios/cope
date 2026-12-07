---
type: Story
title: "Placing a Domain ontology"
description: "The goal is a game. Standard Domain ontologies exist for Input and Inventory, and they are placed on the map."
level: macro
owned_by: /cope.md
starts_with: [Goal, Map, Guidance unit]
ends_with: [Map, Story, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Orc | Asks which Domain ontologies there are |  |  | C2 | judgement |  |  |
| 2 | Library | Lists them, each with its subject and what it covers | Guidance unit |  | C8 | code |  |  |
| 3 | Orc | Chooses the ones that fit the goal, for a game Input and Inventory, and puts them to the user with what each would add | Goal, Guidance unit |  | C3, C1 | judgement |  |  |
| 4 | User | Chooses which to place |  | Answer | C1 | judgement |  |  |
| 5 | Orc | Passes the choice on unchanged | Answer |  | C2 | judgement |  |  |
| 6 | Gate | Copies each chosen ontology's nodes, connections and stories into map changes, each marked with the ontology and version it came from | Guidance unit, Answer | Map change, Story | C8 | code | Librarian |  |
| 7 | Gate | Runs the validation tool on the changes, and the story-walking tool on the ontology's own stories against this map | Map change, Map, Story, Tool | Verdict | C5 | code | Tool runner |  |
| 8 | Library | Applies them as sketched nodes whose origin is the ontology, with its stories beside them | Map change, Verdict | Map, Story | C4 | code |  |  |
| 9 | Orc | Asks how the placed sections connect to each other and to the rest of the project | Map |  | C1 | judgement |  |  |
| 10 | Gate | Records which ontologies were placed, at which versions, on whose word |  | Record |  | code | Every part |  |

Step 9 continues as [Deciding a node](/stories/01-deciding-a-node.md). After placing, the copy belongs to the project and can be changed freely; nothing upstream changes it.

# Opens into lower stories

- Step 6, inside the Gate: turning an ontology into map changes.

# Findings

- Which ontologies fit a goal is a judgement, so the Orc chooses from the Library's list. The Library does not match them itself.
- A Domain ontology is a section of map, several levels deep, with its own connections and stories.
- An ontology's stories are walked against this map when it is placed, to test that its logic still holds here.
