---
type: Story
title: "Looking in the frontend"
description: "The user opens the page to see the map, the plan, the record or the settings. No agent is involved."
level: macro
owned_by: /cope.md
starts_with: [Map, Binding, Story, Setting, Ticket, Event]
ends_with: []
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Opens the frontend, or selects something on it |  |  | C16 | judgement |  |  |
| 2 | Frontend | Asks the Gate for what the page shows |  |  | C9 | code |  |  |
| 3 | Gate | Reads the cards from the Library, the tickets from Beads and produces the plan, and reads the settings, the record and the inbox from its own store | Map, Binding, Story, Ticket, Setting | Plan, Inbox | C4, C10 | code | Desk, Librarian |  |
| 4 | Frontend | Shows the cards as a wiki and as three graphs, each PlayBook as nets, the tickets as a graph with each one's state, and each setting with the value in force and the layer it comes from | Map, Plan, Setting, Inbox | Wiki, Code graph, Ontology graph, Knowledge graph | C9, C16 | code |  |  |
| 5 | Frontend | Shows a change as it happens, when the Gate sends one | Event |  | C9 | code |  |  |

# Opens into lower stories

- Step 3, inside the Gate: reading for the page without running anything.

# Findings

- Looking at what is already kept needs no agent and no judgement. It is the one kind of step with no agent in it at all.
- The frontend holds nothing itself. Everything it shows is read at that moment.
