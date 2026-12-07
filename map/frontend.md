---
type: Node
title: "Frontend"
description: "A local web page that shows the map, plans and record, and lets the user edit settings."
kind: web app
nature: code
state: sketched
level: macro
part_of: /cope.md
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Let the user see what COPE knows and what it is doing, in a form a conversation cannot give: the map as a graph, the task graph, the record.

# Behaviours

- Shows the map, each node with its state and, where realised, its bindings.
- Shows the cards as a wiki, with taxonomy cards related to the ontology cards they classify.
- Shows each PlayBook's agent patterns as nets, with the work moving through them: the [PlayBooks](/views/playbooks.md) view.
- Shows the cards as three graphs: the code graph, which is the code as it is, each thing of a kind the taxonomy names; the ontology graph, which is the map's nodes and connections a level at a time; and the knowledge graph, which is every card and its links.
- Shows tickets as a graph with what is running, parked, failed or landed.
- Lists the open decision tickets by name, each with what it waits on, and marks which can be taken now. They are at the top of the overview, under the project's goal and above what is happening now, so that what waits on the user is seen first; for now, until the page's layout is thought through again. From [the grilling of what the Grilling method leaves open](/grillings/2026-11-23-what-the-grilling-method-leaves-open.md), after the close. From [the grilling of its spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 2, Q13.
- Offers a stop on each running Runner, which reaches the Gate as an event and needs no reply from the Orc.
- Shows the record, and the part of the inbox that is waiting on the user.
- Shows every setting with the value in force, the layer it comes from, its default and its history, and whether it is locked.
- Shows the presets, and which one a project was set up with.
- Shows a chart: its destination, the open decisions as a graph with what waits on what, what is not yet specified and what is out of scope.
- Shows a prototype for the user to drive, or says how to run it, marked plainly as throwaway.
- Never drives an agent. An edit or click is an event to the Gate, validated and applied by code.
- Edits settings directly, except that loosening a safety setting is confirmed in the CLI.
- Holds no state of its own. The wiki and the drawn map are made from the cards each time.
- Lists the known projects and lets the user pick one, or pick a folder for a new one.
- Shows the project's goal above its map.
- Shows that COPE has closed when the session ends.

# Artifacts

- Produces: [Event](/artifacts/event.md).
- Reads: [Map](/artifacts/map.md), [Binding](/artifacts/binding.md), [Ticket](/artifacts/ticket.md), [Record](/artifacts/record.md), [Setting](/artifacts/setting.md).

# Uses connections

C9, C16 in [COPE](/cope.md).
