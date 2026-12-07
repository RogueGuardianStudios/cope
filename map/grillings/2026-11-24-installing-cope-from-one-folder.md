---
type: Note
title: "Grilling: installing COPE from one folder"
description: "The record of what the user asked for on 2026-11-24, that COPE be handed over as one folder which Claude opens and installs onto a person's machine, with the user's answers to the first round, what was found on this machine, and what Claude Code's own documentation says. Kept by hand until the Gate can record a grilling itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-24T00:00:00Z }
---

# What this is

The record of one grilling, kept by hand. It is not closed: the spec was agreed in round 4, and it is not yet planned or built. It holds three kinds of thing, kept apart: what the user said and decided; facts found by looking; and a journey drafted by the agent, which the user agreed in round 2.

# What called for it

On 2026-11-24, while walking COPE on a real repository, the user asked: "can COPE be packaged up into 1 zip file right now and everything work on a diffrent computer?" The answer, from looking at this machine, was no (see "What was found on this machine"). The user then said:

> ok assume the Six other programs are on the other computer, or that the user will read the README and install them. I want the folder to be open by cluade and install COPE on to the person PC

So what is wanted: one folder, handed over as a zip and unpacked, that a person opens with Claude Code, and from which Claude installs COPE onto their machine. The six programs COPE needs are the person's to have, from a README.

# Round 1 (2026-11-24)

Seven questions were put, each worded so that "yes" takes the recommended answer. The user answered each in their own words.

| # | Asked | Recommended | The user's words |
|---|---|---|---|
| 1 | Is the install done by a program in the folder, which Claude runs and reports on, with Claude not doing the steps one by one from written instructions? Other option: Claude follows a written checklist, which is quicker to make and different on every run. | Yes | "Q1: yes." |
| 2 | Is a built Gate for Windows shipped in the folder, so the person does not need Rust? Gives up: the zip then works on Windows only until a Gate is built for other systems. | Yes | "Q2: yes." |
| 3 | Is COPE copied into the person's own folder (beside their defaults file), so the unpacked folder can be moved or deleted afterwards? Other option: it runs from wherever it was unpacked; that is simpler, and it breaks if they move the folder. | Yes, copied | "Q3: it runs from wherever it was unpacked. That is simpler, and it breaks if they move the folder." |
| 4 | Is the first version for Windows only, with Mac and Linux later? | Yes | "Q4: yes." |
| 5 | Are the two bugs that stopped the user's walk (the plan's critic not starting on a large plan; the Gate picking the wrong `npm`) fixed before this is built? | Yes | "Q5: what? no." |
| 6 | Is it proven by installing from the zip on a machine or Windows account that has never had COPE, and running `/cope` there through to a set-up project? | Yes | "Q6: yes." |
| 7 | Does this go the way charting did: these answers onto a record card, a spec the user agrees, then a plan and a build? | Yes | "Q7: yes." |

# What is decided

- **A program in the folder does the installing.** Claude runs it and reports what it did. Claude does not do the steps one by one from written instructions.
- **A built Gate for Windows is in the folder.** The person does not need Rust.
- **COPE runs from wherever it was unpacked.** It is not copied elsewhere. The user accepts that it breaks if the folder is moved afterwards. (Not the answer recommended.)
- **Windows only, at first.**
- **The installer is not held back for the walk's two bugs.** (Not the answer recommended.) A COPE installed this way has them until they are fixed.
- **The six programs are the person's to have:** Claude Code, git, Beads (the program `bd`), Python with its YAML library, Node, and, since a built Gate is shipped, no Rust. A README says so. The user: "assume the Six other programs are on the other computer, or that the user will read the README and install them".
- **It is proven on a machine or a Windows account that has never had COPE,** by installing from the zip and running `/cope` there through to a set-up project.
- **It goes through the process:** a spec the user agrees, then a plan and a build.

# What was found on this machine (2026-11-24, by looking; nothing was changed)

Four things tie COPE to the machine it was made on.

- **The plugin names the Gate by an exact path.** `plugin/.mcp.json` declares one server, `cope`, whose command is `the author's repository/gate/target/debug/cope-gate.exe` with the argument `orc`. It is the only file under `plugin`, `gate/src`, `gate/tests`, `tools`, `playbooks` and `workbooks` that holds a path of this machine.
- **The `/cope` command is not in COPE.** It is a file in the user's own Claude folder, `~/.claude/commands/cope.md`, which tells the session to read `the author's repository/plugin/commands/cope.md` and follow it.
- **The user's defaults file is not in COPE.** It is `~/.cope/defaults.json`. It holds, by exact path: `playbook` (the Runner PlayBook's folder); `host.program` (the Claude program); under `map_checks`, Python and `tools/okf/check.py`; under `after_map_change`, Node and `tools/okf/index.mjs`. It also holds settings that name no path: `cards` (`map`), `tiers` (a model and an effort for low, middle and high), `grants` (an empty list), `command_environment` (nine names of environment variables), `refusals`, `user`, `fix_rounds`, `plan_rounds`. Every project COPE sets up takes its settings from this file.
- **The Gate program is a build, not a file of the repository.** It is a debug build for 64-bit Windows under `gate/target`, which git ignores.

No installer was found, and no step that writes the defaults file for a new machine. Not every file was read.

The plugin's own manifest is `plugin/.claude-plugin/plugin.json`: name `cope`, version `0.1.0`. How the plugin comes to be loaded on this machine today was not found: it is not among the installed plugins that Claude Code lists in its own files.

# What Claude Code's documentation says (looked up 2026-11-24 by an agent, from the pages named; where it says "not documented", nothing was found)

- **A plugin in a local folder is made available in every project by adding the folder as a marketplace and installing from it,** and a program can do it with no person at a menu. From the shell: `claude plugin validate <folder>`, `claude plugin marketplace add <folder> --scope user`, `claude plugin install cope@<marketplace name> --scope user`, `claude plugin list`. The folder needs `<folder>/.claude-plugin/marketplace.json` holding a `name`, an `owner`, and a `plugins` list whose entries each have a `name` (the same as the plugin's own) and a `source`, a path from the folder that starts with `./` and holds no `..`. So the unpacked folder can be the marketplace, with the source `./plugin`. (Pages: plugins/create-marketplace, plugins/cli-reference, plugins/marketplace-reference, plugins/loading.)
- **Such a plugin is used in place and not copied.** "Relative-path plugins in a marketplace you added from a local path: the plugin loads in place from its path inside the marketplace folder." Other plugins are copied into a cache. What happens when the folder is moved afterwards is not documented. (plugins/loading.)
- **A plugin's server can name the plugin's own folder.** `${CLAUDE_PLUGIN_ROOT}` is "Absolute path of the plugin's installed version", and for a stdio server it is put in for `command`, `args` and `env`. For a plugin used in place it is the plugin's own folder. Whether a `command` may climb out of that folder with `..` is not documented. For a copied plugin, "Files outside the plugin directory aren't copied". `${CLAUDE_PLUGIN_DATA}` names a folder kept for a plugin across updates. (plugins/manifest-reference, plugins/loading.)
- **A plugin's command is called by the plugin's name and the file's name.** A plugin `cope` with `commands/cope.md` gives `/cope:cope`. A plain `/cope` from a plugin is not documented. A plain `/cope` can be a user's own command, a file in `~/.claude/commands/`, "available in all your projects on this machine". (plugins/components, claude-directory.)
- **What Claude reads when a folder is opened:** `CLAUDE.md` in that folder and those above it, at launch. `AGENTS.md` only where there is no `CLAUDE.md`. Hooks in a folder's own `.claude/settings.json` are used even before the person has trusted the folder. (memory, permissions.)
- **How a program checks its own work:** `claude --version` prints a version; `claude plugin list --json` prints one entry for each installed plugin with `id`, `version`, `scope`, `enabled` and `installPath`. The documented place of the Claude program on Windows, for the usual way of installing it, is `%USERPROFILE%\.local\bin\claude.exe`; for other ways of installing it the place is not documented. (setup, plugins/cli-reference.)
- **Not documented, to be found by trying:** whether a server's `command` may point outside the plugin's folder; anything about starting an `.exe` as a plugin's server on Windows; what a moved marketplace folder does.

# The journey, agreed by the user in round 2

The user's order is journeys first. No journey on the map covered a person installing COPE. This was drafted by the agent and put to the user in round 2 as question 10, by its seven steps: unpack; read the README; open the folder in Claude; say yes; mend anything missing; be told the install was tried; run `/cope` in another folder. The user: "yes to all 9". It is to go on the map as a journey card.

| # | The person | And sees |
|---|---|---|
| 1 | Is given COPE as one zip, and unpacks it where they mean to keep it | A folder with a README at its top |
| 2 | Reads the README and makes sure the programs it names are on their machine | The list: Claude Code, git, Beads, Python with its YAML library, Node |
| 3 | Opens the folder in Claude Code | Claude saying this is COPE, that it is not yet installed on this machine, and asking whether to install it |
| 4 | Says yes | Claude running the folder's install program, and then what it did: which programs it found and where, anything missing and how to get it, where it wrote the person's defaults, and that the `/cope` command and the plugin are in place |
| 5 | Where something was missing, installs it and asks again | The same report, now with nothing missing |
| 6 | Is told the install was tried | That the Gate was started once in an empty folder and answered as it should |
| 7 | Opens another folder in a new session and runs `/cope` | The Orc saying which of the three the folder is |

# Round 2 (2026-11-24)

A spec-writer started by hand in the Runner PlayBook's spec-writer role wrote a draft from this card and reported `not ready`, with ten decisions the card did not hold. They were put to the user in one round, each worded so that "yes" takes the recommended answer. The user's words to the round: "yes to all 9. Q7: include COPES own map and the ablity to rebuild the Gate from the Zip". So questions 1 to 6 and 8 to 10 are answered yes, and question 7 is answered in the user's own words.

| # | Asked | Recommended | The user's words |
|---|---|---|---|
| 1 | Is the install program a command of the built Gate that ships in the folder, and not a script in another language? Gives up: changing the installer means a new build of the Gate. | Yes | "yes to all 9" |
| 2 | Does Claude ask the person for one yes before it runs the install program, having first said whether COPE is already installed? | Yes | "yes to all 9" |
| 3 | When one of the programs is missing, does the install program write nothing at all, so that the person gets it and runs the install again? Gives up: a person missing only Beads or Node cannot yet look around. | Yes | "yes to all 9" |
| 4 | On a machine that already has COPE installed from another folder, does the install program stop, change nothing and say what it found, and install over it only when asked to replace, keeping a copy of each file it replaces? | Yes | "yes to all 9" |
| 5 | When the install is run again, does it keep every setting the person has changed in their defaults file and rewrite only the four that name paths? Gives up: a second run does not put a damaged defaults file right. | Yes | "yes to all 9" |
| 6 | Does the install end by starting the Gate once in an empty folder made for the purpose, and report whether it answered as it should? | Yes | "yes to all 9" |
| 7 | Does the zip hold only what a running COPE needs (the README, the note for Claude, the plugin, the built Gate, the Runner, Charting and Grilling PlayBooks, the WorkBooks, the two map tools and the defaults template), and leave out the Gate's source, COPE's own map, the test PlayBook, the other tools and the working folders? Gives up: the person cannot read COPE's own map or rebuild the Gate from the zip. | Yes | "Q7: include COPES own map and the ablity to rebuild the Gate from the Zip" |
| 8 | Is the 'user' setting left out of the defaults the install writes, so that a spec a person agrees is marked as agreed by 'human:user' until they set their own name? | Yes | "yes to all 9" |
| 9 | Is taking COPE off a machine left out of this first version, with the README and the install's report naming the three places it wrote so that it can be undone by hand? | Yes | "yes to all 9" |
| 10 | Is the journey drafted on this card the journey the spec serves, to be put on the map as a journey card? | Yes | "yes to all 9" |

**What round 2 settles.** The install program is a command of the shipped Gate. Claude asks for one yes first. With anything missing, nothing is written. On a machine that has COPE from another folder it stops, and replaces only when asked, keeping copies. A second run keeps the person's own settings and rewrites only the four paths. The install ends by starting the Gate once. No 'user' setting is written. Taking COPE off a machine is left out. The journey below is agreed.

**On what the zip holds (question 7), in the user's words:** "include COPES own map and the ablity to rebuild the Gate from the Zip". So the zip holds COPE's own map, and what is needed to build the Gate again from the zip, as well as what a running COPE needs. The built Gate is still shipped (round 1, question 2), so a person who only wants to run COPE still needs no Rust; Rust is needed only by a person who chooses to rebuild. What "the ability to rebuild" takes with it beyond the Gate's source and its build files (the Gate's tests, the test PlayBook those tests use, the tools the map's checks use) was not said by the user.

# Round 3 (2026-11-24)

The spec-writer's second report was `written`, with no decision open. It was put to the user in plain words with three questions: is the spec agreed; do three readings taken from the answer to question 7 stand (the Gate's tests and the test PlayBook come along; the whole tools folder comes along; the map ships whole and unchanged), and does the map ship with the user's name and the path of the user's repository in it (eleven cards carry the mark `verified: { by: human:author, ... }`, five specs name "the author" in their text, and two record cards quote the path of the author's repository); and may it be committed. The user's words:

> Ok COPE needs to fully function like it does today on the orther PC from the one Zip file that a Claude will interact with. My name and any hard coded floders need to be cleaned up.

**What that settles.** COPE installed from the zip does on the other machine everything it does on the author's today. The author's name and every folder written into a file are cleaned up: neither ships. So the reading "the map ships whole and unchanged" does not stand as it was put: the map ships whole, with the author's name and the author's paths taken out.

**What it does not say,** and how it is taken until the user says otherwise (each to be put to the user when the spec is put for agreement):

- *Where the cleaning is done.* Taken as: in the repository itself, once, so that what ships is a plain copy and the repository and the zip do not differ; and the pack step refuses to make a zip while any file that ships holds the author's name, the author's home folder or the path of the author's repository. The other way would be to leave the repository as it is and have the pack step rewrite a copy.
- *What stands in place of the name.* The mark on a card is the record of who agreed it, and the Gate writes it from the `user` setting. Taken as: `human:author` in place of the author's name after `human:`, and "the author" where a card's own words name the user.
- *What stands in place of a path quoted as history.* Taken as: words that say what the path was a path to ("the author's repository", "the author's home folder") in place of the path.
- *A name that is not the user's.* Two PlayBook files name Matt Pocock in a notice of the licence of work the PlayBooks draw on. That is another person, and a licence notice. Taken as: it stays.
- *The spec was not said to be agreed.* The user's words change it, so it is written again and put to the user again.

The two other readings (the Gate's tests with the test PlayBook; the whole tools folder) were not spoken to and are taken to stand, since they are part of COPE working as it does today.

# Round 4 (2026-11-24): the spec agreed

The spec-writer's third report was `written`, with no decision open. It was put to the user in plain words with three questions: (1) is the spec agreed; (2) do six readings stand: the cleaning is done in the repository itself and not on a copy at pack time; `human:author` stands in place of the user's name in a card's mark, and "the author" in a card's words; a quoted path becomes words such as "the author's repository"; the licence notice naming another person stays; the repository folder's own name counts as a hard-coded folder and is cleaned too; the Gate's tests, the test PlayBook and the whole tools folder ship; (3) may the spec, the journey card and this record be committed to `main`. The user's words: "yes to all 3".

The spec is [Installing COPE from one folder](/gate/specs/06-installing-cope-from-one-folder.md). The journey is [Installing COPE on a machine](/journeys/10-installing-cope-on-a-machine.md).

# Still open

Nothing. The plan is next.
