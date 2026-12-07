---
type: Story
title: "An outside tool the project needs"
description: "The project needs an outside tool to run. The user has a link to it and does not know how it works. It is read up on, put on the map, explained, and the user decides what becomes of it."
level: macro
owned_by: /cope.md
starts_with: [Source, Map, Binding]
ends_with: [Map, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Orc | Asks for the tool's pages to be read against how the repo uses it |  |  | C2 | judgement |  |  |
| 2 | Gate | Assembles a read-only scoped task holding the text of the sources and the bindings of the code that calls the tool, and starts a Runner | Source, Binding, Guidance unit | Scoped task | C6, C11 | code | Dispatcher |  |
| 3 | Runner | Reports what the tool does, what the repo sends it and gets back, and whether it can be used from the target language | Scoped task | Map change, Report | C7 | judgement | Context, Return | context:handed-text, return:truthful |
| 4 | Gate | Runs the validation tool on the change | Map change, Tool | Verdict | C5 | code | Tool runner |  |
| 5 | Library | Puts the tool on the project's map as an outside party, with its connections, citing its source | Map change, Verdict | Map | C4 | code |  |  |
| 6 | Orc | Explains the tool to the user in plain words and recommends one of three: keep it and call it from the new language, replace it with an equivalent, or rebuild what it does | Map, Report |  | C3, C1 | judgement |  |  |
| 7 | User | Decides which, for this tool |  | Answer | C1 | judgement |  |  |
| 8 | Orc | Puts the decision through as a map change | Answer | Map change | C2 | judgement |  |  |
| 9 | Gate | Runs the validation tool on it and passes it to the Library | Map change, Tool | Verdict | C5, C4 | code | Tool runner, Librarian |  |
| 10 | Library | Applies it | Map change, Verdict | Map | C4 | code |  |  |
| 11 | Gate | Records what was found, what was recommended and what the user decided | Answer | Record |  | code | Every part |  |

Running the tool is more than a Runner's defaults allow, so it is a grant the user confirms, as in [Loosening a safety setting](/stories/08-loosening-a-setting.md). The tool is run and used; COPE does not install it.

# Opens into lower stories

- Step 3, inside the Runner: reading a tool's pages against the code that calls it.

# Findings

- An outside tool is a dependency, not a document. Its pages are sources; the tool itself is an outside party on the project's map.
- The user decides, and here cannot decide without help. The Orc explains and recommends, and the recommendation is recorded beside the decision.
- This is not only for ports. Any project that leans on a tool nobody present understands goes through it.
