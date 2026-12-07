---
type: Story
title: "Extracting a map"
description: "First contact with existing code. The Gate runs First Contact to its end with nobody asked, and gives a taxonomy, a code graph and an ontology of what is there. Then the user corrects it."
level: macro
owned_by: /cope.md
starts_with: [Guidance unit, Setting]
ends_with: [Map, Binding, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Names a workspace to map |  |  | C1 | judgement |  |  |
| 2 | Orc | Starts First Contact on it |  |  | C2 | judgement |  |  |
| 3 | Gate | Runs the fact-detecting tool: the workspace's languages and build system | Tool | Verdict | C5, C12 | code | Tool runner |  |
| 4 | Library | Returns the First Contact path for those facts and the WorkBooks that fit them, each bringing the kinds it knows, or says it has none | Verdict, Guidance unit |  | C8 | code |  |  |
| 5 | Gate | Reads the kinds of file, what each file uses and the types the code declares, by the way each WorkBook names, and writes them as cards of facts: the taxonomy and the code graph | Tool | Binding | C5, C12, C4 | code | Tool runner, Librarian |  |
| 6 | Gate | For each stage of First Contact in turn, assembles read-only scoped tasks and starts Runners, several side by side: a mapper for the whole project and for each larger part, a reader for each part, a story-finder for each level | Binding, Guidance unit, Setting | Scoped task | C6, C11 | code | Dispatcher |  |
| 7 | Runner | Does its best to say what the parts are and how they connect, what each part does with the code that shows it, and the stories that walk the parts. It can ask nobody | Scoped task | Map change, Report | C7 | judgement | Context, Guidance | context:reads-as-data, guidance:method |
| 8 | Gate | Holds what each Runner hands in against the files and the map: a part's files must be there, a behaviour's quote must be in the file it names, and a story's hand-offs must follow the connections. A Runner whose report does not hold is asked again with what did not hold | Map change, Tool | Verdict | C5 | code | Tool runner |  |
| 9 | Library | Keeps what holds as cards marked as extracted and not yet reviewed, each part with its files tied to it | Map change, Verdict | Map | C4 | code |  |  |
| 10 | Gate | Puts every claim the map now makes to a second Runner, which is given the claim and not how it was come to, and has each verdict kept beside its claim | Map, Setting | Scoped task | C6, C11 | code | Unplaced |  |
| 11 | Gate | Writes a card that says what was made and how right it came out, by counts it makes itself | Map, Verdict | Map | C4 | code | Unplaced |  |
| 12 | Orc | Walks the user through the taxonomy and the ontology, holding a part up against a Domain ontology where one fits, and says plainly what it could not make sense of | Map, Binding |  | C3, C1 | judgement |  |  |
| 13 | User | Corrects it, says what each part is for, and leaves marked as not understood what nobody can explain |  | Answer | C1 | judgement |  |  |
| 14 | Gate | Records what was extracted and what the user decided |  | Record |  | code | Unplaced |  |

This is best effort. Each correction in step 13 continues as [Deciding a node](/stories/01-deciding-a-node.md). The goal can be pinned before or after, since extraction only finds what is there.

# Opens into lower stories

- Steps 3 and 5, inside the Gate: a language pack parsing one workspace.
- Step 7, inside the Runner: mapping structure into a taxonomy and an ontology.

# Findings

- First Contact produces three things: a taxonomy, the kinds of thing that are there; a code graph, what uses what; and an ontology, how the parts behave and connect. Purpose it cannot produce; that comes from the user.
- Said by the user on 2026-11-22: First Contact is to be adjustable, and not written into the Gate at all. As built, the Gate knows its seven stages by name and carries each out in its own code; the PlayBook sets their order, who fills them and their numbers.
- Set by the user on 2026-11-22: First Contact gives all of that with no user input, and is to come out at least 80% right. A Retro and a user's interview put right the rest.
- It is best effort. Code nobody can explain is left marked as not understood, and is not forced into a node.
- Comparing what exists with a Domain ontology is part of the Orc's help in step 10, not a separate process.
- If the Library has no path for the workspace's language, it says so and First Contact stops.
