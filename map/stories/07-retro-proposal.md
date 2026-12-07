---
type: Story
title: "A Retro proposal"
description: "After a plan closes, a Runner reads the record and proposes a check, and the user adopts it."
level: macro
owned_by: /cope.md
starts_with: [Record, Plan, Verdict, Guidance unit]
ends_with: [Proposal, Benchmark, Tool, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Library | Returns the Retro PlayBook's path | Verdict, Guidance unit |  | C8 | code |  |  |
| 2 | Gate | Assembles a read-only scoped task for a Retro, which reads the record through a tool of its own, and starts a Runner | Record, Plan, Guidance unit | Scoped task | C6, C11 | code | Dispatcher |  |
| 3 | Runner | Reads the record, and proposes checks, WorkBook entries, changes to a PlayBook and setting changes, each with the entries of the record that show the need and with how widely it is true. Picks out tasks worth saving as benchmarks | Scoped task | Proposal, Benchmark, Report | C7 | judgement | Context, Guidance, Return | context:handed-text, guidance:method, return:shape-is-checked |
| 4 | Gate | Runs the benchmark-checking tool: runnable checks and a clean start state | Benchmark, Tool | Verdict | C5 | code | Tool runner |  |
| 5 | Gate | Keeps each proposal whose evidence is in the record and whose change is put where it belongs, and the benchmarks that met the check. Counts a proposal made again, and holds back one seen only once. Sends the Retro back with what did not hold | Proposal, Benchmark, Verdict | Event |  | code | Unplaced |  |
| 6 | Orc | Puts the proposals to the user, most recurring first, each with its evidence | Event, Proposal |  | C3, C1 | judgement |  |  |
| 7 | User | Adopts one: a new check for this project | Proposal | Answer | C1 | judgement |  |  |
| 8 | Orc | Passes the decision on unchanged | Answer |  | C2 | judgement |  |  |
| 9 | Library | Adds the adopted check to the project's own layer as a tool, with its tests | Proposal, Answer | Tool | C8 | code |  |  |
| 10 | Gate | Records the proposal, the decision and the new version |  | Record |  | code | Every part |  |

An adopted guidance change goes into the project's layer of that unit instead, unless the user says in so many words that it is for a studio or for everyone who uses the unit. A unit that is pinned is never edited in place. An adopted setting change is applied by the Gate. Running a benchmark is started only by the user.

# Opens into lower stories

- Step 3, inside the Runner: the Retro's sections.
- Step 9, inside the Library: layering a project's additions over what it pins.

# Findings

- What to propose is the Runner's judgement; what to adopt is the user's. The Gate keeps and counts.
- An adopted check is a tool, kept in the Library. If code can do it, it is a tool.
- Said by the user on 2026-11-22: the Retro is one of the main selling points of COPE, and is not to be left out.
- Built that day as far as this: the Retro is an agent pattern of the Runner PlayBook, with one role. The Gate keeps, counts and holds back proposals, and puts them to the user through the Orc. A WorkBook entry is the one kind of change the Gate makes itself on adoption, into the project's own layer or, on the user's word, into what COPE ships. A role change, a setting and a check are recorded as adopted and made by hand. Benchmarks are not built.
- Corrected by the user on 2026-11-22: there is no standard set of roles. A role is part of the PlayBook that defines it, and anyone may write a PlayBook with roles of their own. So a change to a role is a change to a PlayBook: it names the PlayBook and the card, and it is kept as the project's own unless the user says it is for more. What is true of one kind of work is an entry in that work's WorkBook.
- Put right the same day: the Gate makes an adopted change to the PlayBook itself. It writes the changed card into the project's own layer, where it stands in place of the PlayBook's card for this project alone, and changes the PlayBook itself only on the user's word and never where it is pinned. A setting and a check are still recorded as adopted and made by hand.
- Found by a run on 2026-11-22: a mapper put every header of a C++ project in one part, so every part used that one and the map did not show which part uses which. What mends it is an entry of the kind mapping in the C++ WorkBook. It was written by hand, because no Retro is built. A Retro has to be able to propose such an entry from the record of such a run, and it is not to be written into a role.
