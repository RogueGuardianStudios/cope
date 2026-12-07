---
type: Journey
title: "Starting from a design written elsewhere"
description: "The user starts a new project for a Unity game. All the details are already written down in Confluence or another wiki."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Runs /cope and picks an empty folder | The Orc, the frontend, and an empty map | [Starting COPE](/stories/11-starting-cope.md) |
| 2 | Says it will be a Unity game, and picks the Unity preset | What the preset sets, anything it needs that is not installed, and the settings to confirm before they lock | [Setting up a new project](/stories/24-setting-up-a-new-project.md) |
| 3 | Gives the link to the design in the wiki, and allows COPE to read it | The pages listed as sources | [Reading an outside source](/stories/26-reading-an-outside-source.md) |
| 4 | Is walked through the map proposed from the documents | The goal, the systems and what each is for, each citing its page; where pages contradict each other; every vague word with a measurable case offered | [A map from documents](/stories/27-a-map-from-documents.md) |
| 5 | Settles the contradictions, agrees values, and agrees the goal | The goal pinned, and the nodes turning from taken-from-a-document to decided | [A map from documents](/stories/27-a-map-from-documents.md), [Deciding a node](/stories/01-deciding-a-node.md) |
| 6 | Has the standard Input and Inventory ontologies placed | Those sections on the map, with their stories | [Placing a Domain ontology](/stories/13-placing-a-domain-ontology.md) |
| 7 | Fleshes out the first system and agrees its spec | Its parts, its values, its stories that walk, its spec | [Going down a level](/stories/14-going-down-a-level.md) |
| 8 | Has the work planned and run | A plan whose first ticket creates the Unity project itself, then tickets moving across the graph | [Cutting tickets](/stories/02-cutting-tickets.md), [A ticket to landing](/stories/03-ticket-to-landing.md) |
| 9 | Runs the demonstration and judges what could not be given a value: how it looks and feels | The game running, then the merge to main | [The final merge](/stories/06-final-merge.md) |
| 10 | Is told, some weeks on, that a wiki page was edited | Which page, what changed, and which nodes cite it | [A source changes](/stories/28-a-source-changes.md) |

# Findings

1. **COPE could not read anything outside itself.** Added: an outside source as a party, a connection from the Gate to it, a Source artifact, and a tool that fetches with credentials no agent sees. Reaching the network is a grant, so the user confirms it.
2. **A design in writing is a third way to get a map,** beside deciding it in conversation and extracting it from code. It is the only one of the three that can supply purpose without asking, because design documents usually state it.
3. **The cards are the source of truth.** Settled. The wiki outside COPE is a source the cards cite. When a page changes, the user is told and decides; the cards do not follow it.
4. **An empty folder tells a tool nothing.** That the project is a Unity game is a fact the user supplies. The setup story now takes it from them.
5. **Nothing checked that Unity was installed.** A preset now says what its kind of project needs, and the Gate checks the machine for it at setup.
6. **Most of a game is not code.** Scenes, prefabs and assets need a Unity pack so they can be bound to nodes. It is not built and not tried.
7. **A game has more "done" that will not reduce to values than most software.** Expect more of step 9 than on other projects. That is the proper use of the user's approval, not a failure of the method.
