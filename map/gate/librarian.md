---
type: Node
title: "Librarian"
description: "The Gate's dealings with the Library over cards: passing it validated changes, giving it bindings, and reading cards for whoever needs them."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
intends_to_use: [/gate/ledger.md, /gate/guard.md, /gate/tool-runner.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

The Gate's dealings with the Library over cards: passing it validated changes, giving it bindings, and reading cards for whoever needs them.

# Behaviours

- Passes a change to the Library only once a tool has validated it.
- Gives the Library the bindings a tool found, and the cards a Runner produced: a spec, a prototype, a reference case.
- Reads cards from the Library for the page, for a scoped task and for a tool.
- Returns the WorkBooks that fit a task's facts, and any guidance unit a Runner asks for. `librarian:selects-guidance-by-facts`
- Returns the LawBook rows that match a task's facts. `librarian:selects-lawbook-rows`
- Copies a Domain ontology's nodes, connections and stories into map changes, each marked with where it came from.
- Reads a project's map as an ontology: its parts, their connections and the stories that walk them. It makes no change that would leave the map saying what cannot be so: a story that takes a step no connection allows, a connection between two things that are not its parts, a part of a part that is not there. `librarian:map-holds-together`
- Says what nobody has decided yet, apart from what is wrong: a part with no behaviours, a part connected to nothing, a level no story walks. That stops no change, and is what the Orc takes to the user next. `librarian:says-what-is-open`
- Settles which WorkBooks a project stands on before any kind is read from them: each one the user names, and each one that applies to a file the project already holds. So no WorkBook is chosen by a kind it defines itself. `librarian:workbooks-settled-first`
- Says what kind each file of a project's work is of: the first kind whose pattern its path fits, the project's own kinds before those its WorkBooks bring. A file of no kind is said, and is not guessed at. `librarian:says-what-kind-each-file-is`
- Reads what uses what from a project's files, by the way the WorkBook for each file's kind of work names: an include, an import. It is a fact about the code and no agent's reading of it. What a file names that is not in the project is counted and not followed, and a file no WorkBook says how to read is said. It reads the text and not a build, so nothing is called unused on the strength of it. `librarian:reads-what-uses-what`
- Writes the facts of a project's files as a card: the kinds of file, the folders, and what uses what between them. No agent's reading is in it, and it is what a proposed map is made from and checked against. No goal is asked for first: what is there does not depend on what anyone means to do with it. `librarian:writes-the-facts-as-a-card`
- Holds a map a Runner proposed from the code against the files there are, before any of it is written: a part's files must be there, no file may be given to two parts, and a connection must touch a part. What holds is written as cards marked as extracted from the code and not reviewed, with its files tied to each part, and is held up against the code at once. A part is marked as reviewed only on the user's word. `librarian:checks-a-proposed-map-against-the-facts`
- Reads the types a project's code declares, by the way the WorkBook for each file's kind of work names, with what each type says it is a kind of. It is a reading of the text and not a compiler's: it does not see a function, or what calls what. `librarian:reads-what-is-declared`
- Keeps a project's taxonomy as a card: the project's own kinds, the kinds its WorkBooks bring, how many files are of each, the families among the types its code declares, and the files of no kind. Everything on it but the project's own kinds is worked out from the files each time. `librarian:keeps-the-taxonomy-as-a-card`
- Keeps the code graph as cards: every use of one file by another, and every type the code declares. Both are facts read by the Gate, with no agent's reading in them. `librarian:keeps-the-code-graph-as-cards`
- Maps a level down: the parts of one part are proposed by a Runner, held against the files tied to that part and no others, and kept under it. `librarian:maps-a-level-down`
- Runs First Contact as the PlayBook writes it. The stages, their order, the role each uses, its rounds and its numbers are read from the PlayBook, and a stage the Gate does not know is refused before anything is started. `librarian:first-contact-is-the-playbooks`
- Knows no stage of First Contact by name. What a stage does is put together in the PlayBook from things the Gate can do for any PlayBook: read the facts, start one Runner for each of a list of cards, read a report against the files or the map as it is handed in, write what holds as cards, and count. Someone who writes a PlayBook of their own can add a stage, take one out, or write a different First Contact, and the Gate carries it out with no change to its code. Said by the user on 2026-11-22. `librarian:first-contact-is-wholly-the-playbooks`
- Reads a PlayBook's card from the most particular layer that holds it: the project's own, then a studio's, then the PlayBook itself. A card in a more particular layer stands in place of the one of its name, whole. What a Runner was started with says which layer each card came from. A PlayBook that is found by its name, and is not the one a project's settings name, has no studio's layer until more than one PlayBook in force in a project is settled: only the project's own version of a card stands in place of the PlayBook's. From [the grilling of the two plans' open decisions](/grillings/2026-11-23-open-decisions-of-the-two-plans.md), round 1, Q1. `librarian:playbook-cards-are-layered`
- Runs First Contact from where it stands to its end with nobody asked. No Runner in it can ask the Orc or the user. Every card it writes is marked as extracted and reviewed by nobody. A stage does only what is not yet done, so one that was stopped goes on when it is started again. `librarian:first-contact-runs-to-the-end-with-nobody-asked`
- Asks a Runner again, in its own session, with what did not hold, as many times as its stage allows. On the last, what holds is kept and the rest is left out. A Runner that hands in nothing is started once more, fresh. `librarian:first-contact-asks-again-with-what-did-not-hold`
- Keeps a behaviour read from code only with the code that shows it: a file of the project, and a quote the Gate finds in that file itself. The line it writes is the one it found the quote on. `librarian:a-behaviour-points-to-the-code-that-shows-it`
- Keeps a story found in code only where it walks the map: every step is taken by a part of the level or by something its connections reach, and every hand-off goes along a connection. Where the PlayBook's First Contact says how many times, a story-finder's report is read this way as it is handed in, and given back with what does not follow. `librarian:a-story-from-code-follows-the-connections`
- Where a story hands off between two parts that no connection joins, and both are connected to a third, says so and names the third: the hand-off may have gone through it, as a step of its own. `librarian:names-the-part-between`
- Puts every claim an extracted map makes to a second Runner, which is given the claim and not how it was come to: each purpose, behaviour, connection and story. Each verdict is written beside its claim. A behaviour that did not hold is taken out of the part's behaviours and kept apart, with why. `librarian:claims-checked-by-a-second-runner`
- Says how right First Contact came out, on a card, by counts it makes itself: the claims a second Runner upheld, the connections the code confirms, the files tied to a part, and the files of a kind. Where a count rests on a Runner's judgement, the card says so. `librarian:says-how-right-first-contact-was`
- Draws a project's code graph for the page itself, where the project names no tool of its own for it: every file with its kind and its lines, under the deepest part it is tied to, and every use of one file by another, with the files tied to no part and of no kind said plainly. So any project has a code graph, and not only one that brought a tool. `librarian:draws-the-code-graph-itself`
- Keeps what a Retro proposes, by its name. A proposal made again under the same name is counted and not kept twice, once for each Retro that made it. One that has been seen once, in one session's evidence, is held back until it is seen again. One seen twice waits for the user. `librarian:keeps-proposals-and-counts`
- Keeps a proposal only where it points to the record and says where its change belongs. Every entry it names as evidence must be there. A change to the PlayBook names the card it changes and the words on that card now, which must be there once. What is true of one kind of work is an entry for a WorkBook there is, and never a change to the PlayBook. `librarian:a-proposal-points-to-the-record`
- Adopts or declines a proposal only on the user's own words, once, and records the decision with them. An adopted WorkBook entry is written into the layer the user names: the project's own, kept in the Gate's folder, or what COPE ships, which changes it for every project. It is adopted only if the guidance still reads with it in. Any other kind of change is recorded as adopted and is not made by the Gate, which says so. `librarian:adopts-only-on-the-users-word`
- Makes an adopted change to a PlayBook itself. The proposal names the PlayBook, the card, the words that are there now and the words to stand in their place. The Gate writes the changed card into the project's own layer, where it stands in place of the PlayBook's for this project alone, and only if the PlayBook still reads with it in. It writes into a studio's layer or into the PlayBook itself only where the user says so in so many words. A PlayBook that is pinned is never edited in place: the change is kept as the project's own, and can be sent to its author. `librarian:a-playbook-change-is-an-override`
- Sees a use that goes through a file tied to no part, such as a file that only gathers others. A file that uses it is taken to use what it uses, and the comparison names the file it went through. `librarian:sees-uses-through-files-tied-to-no-part`
- Holds a project's map up against its code, a level at a time, from two facts: the files tied to each part, and what uses what. It names each connection the code confirms, each thing one part's code uses of another's with no connection joining them, and each connection no code shows. It decides nothing about which is right, and where two parts share their files or a part has none, it says the code cannot show how they talk. `librarian:holds-map-against-code`
- Ties the files a landed ticket changed to the parts of the map the ticket concerned, as a binding for each part, and takes a file the ticket removed out of every binding. No agent writes a binding and nobody is asked to agree one: it is a fact the Gate has. A ticket that concerned several parts ties each file to all of them, and says so. `librarian:ties-landed-files-to-parts`
- Keeps a connection as a row on the card of the part both its ends are in, and names it itself, so that a name is never used twice. `librarian:connections-as-rows`

# What it is meant to use

The Ledger, the Guard, the Tool runner. This is intent and not yet a rule: the taxonomy tool reports where the code crosses it and does not fail. It becomes a rule when this part has an agreed spec, since a part with a spec has a settled shape.

# Standing

A candidate, added because resolving the stories found eight steps no other part took, all of them card traffic with the Library. See [the Gate](/gate.md).
