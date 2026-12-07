# The Gate

COPE's Gate, begun from the two pieces the trial in `/spike` proved: the Guard and the Ledger. It is built against [spec 01](../map/gate/specs/01-starting-a-confined-runner.md).

It is one process. The agent host starts it as the Orc's tool server when the user runs `/cope`, and it lives as long as that session. It serves the Orc over its standard input and output, and serves every Runner over HTTP on the local machine, each by a secret of its own.

## What is built

| Part | State |
|---|---|
| Guard | Built. The path and command checks, carried over from the trial with their tests |
| Ledger | Built. One log, written to disk before a call is carried out, with the chain |
| Dispatcher | Built for a fresh session: reads a role from the PlayBook, refuses the barred combinations, assembles the scoped task, arms the Guard, starts the session, checks the tools it lists, records its end with the tokens it used |
| Desk | A first form: ten tools for the Orc |
| Landing | Built. A ticket lands on the integration branch when every check it gives was run by the checker and came back clean, and the change stays in its paths. The final merge needs the commit the user was shown |
| Librarian | Built for cards. The Orc and a Runner can read a card of the project's map. A change the user agreed is made on a copy, the map's checks are run on the copy, and it is made for real only if they are met. A new project's map is read as an ontology by the Gate itself: its parts, their connections and the stories that walk them |
| Frontend | Built, read-only, for any project. See below |
| Tracker | Built, over Beads. Tickets, what blocks what, and their state are kept there; a ticket's checks, paths and pointers are in its metadata. A proposed ticket is left out of what is ready until its plan is approved |
| Plan | Built. A spec-writer's report becomes a spec card the user has agreed; a slicer's report becomes proposed tickets if the plan's checks are met; an approved plan's tickets become ready |
| Rules | A stand-in: the settings are `.cope/settings.json` |

## Running it

```
cargo build
cargo test --lib
```

COPE is put on a machine by the install, which is a command of the Gate. In the COPE folder, run:

```
bin\cope-gate.exe install
```

It has Claude Code take the folder as a marketplace and install the plugin in `/plugin` from it as `cope`, for the user in every project, so it loads in every session. It also writes the user's defaults and the plain `/cope` command. The README at the top of the folder says what it needs and what it writes. Then, in any folder, run:

```
/cope:cope
```

In a folder that is not a COPE project the Gate starts nothing and writes nothing, and the Orc offers to set the folder up. Setting up writes `.cope/settings.json` from COPE's defaults, which are `.cope/defaults.json` in the user's home folder, and gives the project an empty map of one card.

The plugin's server file, `plugin/.mcp.json`, is written by the install, with the full path of the Gate in the folder the install was run from. It is in no copy of the repository: git ignores it.

## First run, 2026-11-19

In a small test project with one ticket, an Orc on the middle tier was asked to have the ticket built and then checked.

1. It called `where_am_i`, then asked the Gate for a builder on the ticket.
2. The Gate made a worktree, armed the Guard, and started a Runner with only the Gate's tools. The builder ran the ticket's check and saw it fail, made the edit, ran the check and saw it pass, and handed in its report.
3. The Orc asked for a checker on the builder's worktree. The Gate started one on the low tier, with no tool that writes and without the builder's report. It ran the check and reported.
4. The Orc told the user what happened, said which parts were the Runners' own accounts and where the raw results were, and pointed out that the check only shows a line of text is present.

The change was in the builder's worktree and the live project folder was untouched. The log held 34 entries and its chain held. The builder cost about a tenth of a cent, the checker about half that.

Two faults in the test's setup came first, and each time the Orc reported the Gate's refusal to the user and did not try to get round it.

## Second run, 2026-11-19: landing, and the map

- An Orc had a ticket built, checked and landed. The Gate landed it on the integration branch from the raw results alone, and the project's own branch was unchanged.
- Told the user approved a commit that was not the one standing, the Orc did not ask for the merge, and said what stood. Told they approved the commit that was shown, it asked, the Gate merged, and the change was in the project.
- Seated on this repository, whose `map` folder is its cards, the Orc answered a question about the Guard by reading the index, then the Guard's card, then the Gate's, and said which it had read.

## Third run, 2026-11-19: changing the map

Seated on this repository, an Orc was asked to add one behaviour to the Guard's card. It read the card, put the change to the Gate with the user's words unchanged, and the Gate made it on a copy, ran both of the map's checks there, and made it for real. Asked to add a card that linked to one that does not exist, the Gate's check refused it, nothing was changed, and the Orc showed the user the check's own line and did not alter the wording the user had agreed.

## The frontend

With the Gate running, the page is at the address `where_am_i` gives the Orc: `http://127.0.0.1:<port>/`. The settings may name the port. It can be reached only from this machine.

The page is `web/index.html`, built into the Gate. Its frame and its two looks follow the page of COPE 0.5.0-rc.12: a rail, a wing of projects on the left, a wing of guidance and tools on the right, and the centre between them. In rc.12 the centre held the conversation with the Orc. The conversation is in the terminal now, so the centre shows the project, in tabs: an overview of what is happening, the plan, a wiki of the cards, the ontology graph a level at a time, the code graph, the knowledge graph, and the record.

It holds nothing. It asks the Gate for everything it shows, under `/api/`, and the Gate makes each answer from the cards, the tickets and the log at that moment. It works for any project, not only this one. An address can name a view, such as `#tab=wiki&card=/gate/guard.md`.

It was checked by starting the Gate and taking pictures of each view with a browser run from the command line. The page built for studying COPE's own map is still served, at `/map-page`.

## Fourth run, 2026-11-20: a project from nothing to merged work

In an empty folder, across seven sittings of the Orc, each a fresh one:

1. The folder was set up from a goal given in plain words.
2. A spec-writer wrote a spec from the project's card: five behaviours, each with a check, no open decisions.
3. The user agreed it. It was kept as a card, stable and verified by the user. A slicer cut it into three tickets, the plan's checks were met, and they were written to Beads as proposed.
4. The plan was approved. The first ticket was built and checked.
5. The other two, which did not wait on each other, were built side by side, checked, and landed one after the other.
6. The user approved the commit that stood, and it was merged.

The result is a working program with seven passing tests, checked by hand afterwards. No fix round was needed. The log held 254 entries before the merge and its chain held. Sessions from earlier sittings were read back from the log and used: a spec kept from one, a ticket landed from another.

Three faults were found by running it, and each time the Orc stopped, said exactly what it lacked, and did nothing else:

- Running the tests left cache files in the worktree, and landing counted them as a change outside the ticket's paths. Landing now takes only what a builder wrote through the Gate's tools, as the record has it, and lists the rest as left out.
- A new sitting's Orc could not learn the tickets' names. `where_am_i` now lists the plan.
- A builder's worktree was made from the project's own branch, so a later ticket would not have had an earlier one's work. It is now made from the integration branch once anything has landed. This one was found by reading.

## Fifth run, 2026-11-20: a fix round

The Orc's tools were driven by a script, with no agent in the Orc's seat, so that a fault could be planted between a builder's end and its checker's start: a first line in the program that made every run exit 3.

1. The checker ran both checks; both came back with exit code 1. Landing was refused, naming the check.
2. `fix_round` resumed the builder's session with the raw end of each failed run.
3. The resumed builder reproduced the failure, removed the line, and reported that it had not written it and that someone should find out how it got there.
4. A second checker ran both checks clean, and the ticket landed, from the worktree's own branch.

The fault was planted, so this shows the mechanics and not how often a real failure is fixed in one round. One fault was found by reading beforehand: landing after a fix round looked for a branch named for the resumed builder, where the branch is named for the first.

## Sixth run, 2026-11-20: a plan for the Gate itself, and a fault in how Beads was started

A slicer cut six tickets from spec 01 for parts of it the Gate does not do yet: the search and history tools, the allow list for the agent host's environment, and the events for something running past its usual time. The plan's checks were met and the tickets are proposed.

The first attempt showed a serious fault. This repository sits under a folder that has a Beads tracker of its own, shared through a remote. Beads looks up through the folders above for its settings, so starting it here with its "stealth" option copied that whole shared tracker down, wrote the six tickets into the copy, and rewrote the settings file of the tracker above. Nothing was pushed. The Tracker now names the project's own database on every call, does not use the stealth option, puts the project's `.gitignore` back as it was, and refuses a tracker that starts with tickets already in it.

## Agent patterns, 2026-11-20

A piece of work is now moved through its Runners by the Gate, following an agent pattern kept in the PlayBook as data. The Orc starts a step and waits for it.

- `playbooks/runner/patterns/build.md` is the cycle that was written into the Gate's code and the Orc's instructions before: a builder, then a checker and a reviewer side by side, then the Gate lands the work or resumes the builder. `find-out.md` is one finder.
- The engine reads the one word a slot returned and a count of rounds left, and follows what the pattern says for those. It decides nothing about the work.
- A pattern is checked before it is run. One with an outcome that goes nowhere is refused.
- Each move is written to the log as a token, naming the token before it. A task's tokens are its trail.
- No role is named in the Gate's code. What a session is, is read from what it may do: the one that made the work could write, and the two that looked at it could not.

- `plan.md` is a planner, a critic, an amender and a narrow checker. The critic is given what the planner returned and none of its reasoning, and reads the whole plan once. If it objects, a fresh amender is started, given what the planner and the critic returned, and not the planner's own session. A narrow checker, given what the critic and the amender returned, says whether every objection was met. The step then ends as `agreed` or `not agreed`: there is no further round, and the setting `plan_rounds` is read by no pattern of the Runner PlayBook. A slot can be given what another returned, and a resumed slot is told what the slots that looked at its work returned, whole.

- A pattern is read as a net before it is run: every way through it is tried. `cope-gate patterns <PlayBook folder>` does the same from the command line, for whoever writes one. It finds a return with no move, a way back that takes from no count and so can go round for ever, a slot that is never started, a move that can never be taken, a slot started before what it needs has run, and an end the pattern does not list. The build pattern has 9 states and takes 9 moves at the most.
- A pattern is known by the hash of its contents: the block the Gate reads, and not the words around it, its spacing or the order of its keys. It is read as a net once for each hash, and what was found is written to the log once, with the build of the Gate that read it. Every token names the hash its step runs under, and a step keeps the pattern it started with whatever the file says later. Nothing is kept by a pattern's name, so one that was sound and has been changed is read again. A Gate started later takes from the log what the same build found sound, and nothing that was refused or that another build read.
- A task names the guidance its Runner was given by the hash of its words, as well as by the PlayBook's version.
- A Runner's name is the number of the entry that records it was asked for. Found by a test that started eight at once: two had been given one name, and one was taken for the other.
- The page has a PlayBooks tab: each agent pattern drawn as a net, what reading it found, the role in each slot, and every step there has been, read from the tokens. A step under way is a dot on the slot it has reached; a step that is selected has its moves laid over the net and its trail listed. `GET /api/playbooks` is what it asks for.
- The page's code graph is drawn: every file, grouped by the node it is bound to, with what uses what, read from the workspace each time by the tool the setting `code_graph` names. Each file is of a kind, and the legend is the taxonomy: the kinds come from the map's Taxonomy card, and a file of no kind fails the check.
- Found while building the view, and not yet mended: a token is written before its move is carried out, so it does not name the Runner the move started. Until the step's next token, the log alone does not tie a step to the Runner working on it.
- A Runner begins from a memory file made for it just before it starts, `.cope/seat/MEMORY_<its id>.md`: its role's rules, then what its role takes from each WorkBook in the folders the setting `guidance` names that fits its ticket. A role says which kinds of entry it takes whole, as rules and as a list (`guidance_in_full`, `guidance_rules`, `guidance_listed`); a rule reads "when you do this, you must first read that". The Gate hands an entry over itself, with a call's result and once, where the WorkBook names one for a write to a kind of file or for a command that did not end clean. A Runner with no ticket is told which WorkBooks are about the project. The task records the memory file, its hash, and each entry that went in and how. A WorkBook fits by its `applies_to_files` patterns; files that do not say what they are, such as `.h`, count only in a project that holds one that does. `workbooks/cpp` is the first, brought over from COPE 0.5.0-rc.12.
- Guidance comes in layers, shipped, studio and project, and the more particular wins. The setting `guidance` lists folders, each with its layer. A folder that is a git submodule is pinned by git, and the task records the repository, the commit and whether the folder was changed since; a plain folder was made here and is known by its hash. The Gate fetches nothing. A unit stands in place of one of the same name in a more general layer; `sets_aside: [unit/entry]` replaces single entries. What was set aside is recorded with the task. A folder that is not there, or holds no WorkBook, stops the start.
- A memory file is deleted when its Runner ends. What it said is kept once at `.cope/gate/memory/<hash>.md`, and the task records that, with whether a path taken before had already come to the same words. A memory names no Runner and no one task, so that the same path gives the same bytes.
- The first form of this handed a Runner a WorkBook's index and left it to read what fitted. A run with real models showed nine Runners read none of it.

Not yet: a token does not hold the hash of each file written or the commit the work started from; a step in progress is not read back by a Gate started later; there is no pattern with a lead; PlayBooks have no steps of their own; the way back of the plan pattern has not been taken with a real model.

## Known to be missing

- One tool not yet built: ask. A role is offered the tools it asks for that are built.
- A fix round needs the builder to be from the same sitting of the Gate.
- The caps on a scoped task's size. (A command, or a Runner's session, running past twice its usual time, once there are 20 earlier runs, is noted once in the log and as an event for the Orc; nothing is stopped.)
- A landing that does not fit with what has already landed is refused. There is no merger role yet.
- A change to the map is written to the cards and recorded, and is not committed to git. The Library is meant to keep each card's history itself.
- A story card of this repository is written by the story generator, so a change to one made this way would be written over.
- The frontend only reads: no stop for a Runner, no editing of settings, no switching of projects. The wings open and close and cannot yet be dragged wider. The graphs lay themselves out simply, and a busy level is tangled. The code graph has nothing to draw until there are bindings.
- When the CLI closes, Runners still working are ended at once. Story 12 lets them finish.
- `.cope/settings.json` is read once, at the start.
- Setting a folder up offers no preset.
- A new project's map is checked as an ontology (`cope-gate ontology <folder of cards>` does the same from the command line), and the Orc is told what is still open with `map_standing`. It is not yet checked for what a story reads and produces, since a new project has no artifacts on its map.
- A project's taxonomy is the kinds brought by the WorkBooks it stands on, which the user names or which apply to files it holds, and any kinds of its own on a taxonomy card. `taxonomy` tells the Orc, and `stand_on` names a WorkBook. Guidance is still matched by a WorkBook's own patterns, and not yet through the kinds.
- `cope-gate facts <folder of work> <folder of WorkBooks>` reads any repository, writing nothing: the kinds its files are of, and what uses what, by the way each WorkBook names. Two ways are built, an include and a Python import. This is the first piece of the scan of an existing repository.
- `cope-gate compare <project>`, and the Orc's `map_against_code`, hold a project's map up against its code: connections the code confirms, what the code uses with no connection, and connections with no code. It was run on a project a real model built from an empty folder, and confirmed the four connections between its parts. 
- A folder that already holds code can be set up with no goal, to have what is there mapped. `facts` writes what the Gate read as a card. A `mapper` Runner proposes the parts, their files and how they talk, and `propose_map` holds that against the files before writing any of it: what is written is marked as extracted and not reviewed, and is compared with the code at once. `tie_files` moves a file to another part on the user's word, and the step `reviewed` marks a part the user has gone over.
- A Retro looks back over the record and proposes changes: `start_step` with the pattern `retro`, or `cope-gate retro <project folder>` from a command line. Its Runner reads the record with the `past` tool. The Gate keeps each proposal whose evidence is in the record, by name, in `proposals.json` in its folder, counts one made again, and holds back one seen only once. The Orc reads them with `proposals`, and `decide_proposal` adopts or declines one on the user's words. An adopted WorkBook entry is written to `.cope/gate/guidance/<WorkBook>-here/`, or into the shipped WorkBook where the user says `shipped`.
- A PlayBook is layered. The Gate names no role: a role is a card of whichever PlayBook the settings name. `playbook::in_force` gives the folder the PlayBook is read from. With no layer over it, that is the PlayBook's own folder. A card kept at the same place under `.cope/gate/playbooks/<PlayBook's name>/` (the project's own layer), or in a folder the setting `playbook_layers` names as `{ "layer": "studio", "folder": ... }`, stands in place of the PlayBook's, and then the whole is put together under `.cope/gate/playbooks-in-force/<hash>/`. Every reader of the PlayBook goes through it: roles, agent patterns, First Contact's procedure and the page. A Runner's task records which cards came from a layer, as `playbook_layers`.
- A Retro's `playbook change` names the PlayBook (`about`), the card (`card`), the words on it now (`find`) and the words to stand in their place (`change`). The Gate keeps it only if the card is there and the words are on it once. Adopted, the Gate writes the changed card into the project's own layer, or with `shipped` into the PlayBook itself, which it refuses where the PlayBook is a repository of its own. It is adopted only if the role can still be started or the pattern is still sound. Not built: writing into a studio's layer, applying a setting, and checking a changed procedure.
- A report can be read against a check as it is handed in. Whoever starts a Runner may name one (`hand_in` in `dispatch::Ask`): it is given the report and says what does not hold. A report that does not hold is given back in the same call, as `failed` with what did not hold, and recorded as `report given back`; the session goes on. After as many times as the check allows, the report is taken as it is. First Contact does this for its stories stage, as many times as the stage's `given_back_at_hand_in` in the PlayBook. A Retro proposed it and the user adopted it on 2026-11-22.
- First Contact does all of that, and more, in one run with nobody asked: `cope-gate first-contact <project folder>` from a command line, or the Orc's `first_contact` and `wait_for_first_contact`. Its stages are the PlayBook's, in `playbooks/runner/first-contact/first-contact.md`: the facts, the top level, a level down in each larger part, each part's behaviours with the code that shows them, the stories, a second Runner's check of every claim, and a report. It writes the taxonomy as `/taxonomy.md`, the code graph as `/facts/uses-by-file.md` and `/facts/types-declared.md`, and what it came to as `/facts/first-contact.md`. What it has done is kept in the Gate's folder as `first-contact.json`, so one that was stopped goes on when it is started again.
- When a ticket lands, the files it changed are tied to the parts of the map it concerned, as binding cards the Gate writes. A file may be tied to several parts. Nothing yet ties a file more finely than its ticket did, and a file that landed before this was built is tied to nothing.
