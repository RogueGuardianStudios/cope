---
type: Node
title: "Guidance"
description: "How to do this kind of work well."
kind: given
nature: storage
state: sketched
level: runner
part_of: /runner.md
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

How to do this kind of work well. It is a guidance artifact, handed to the Runner to help it in its task: the parts of [Guidance units](/artifacts/guidance-unit.md) that fit the task. A guidance unit is a PlayBook, a LawBook, a WorkBook or a Domain ontology.

The user set this down on 2026-11-20: when a Runner receives guidance, it receives a guidance artifact. It is not a separate thing made up for that Runner.

# What the Gate guarantees

These hold whatever the agent does, because code carries them out.

- It is what every role holds to, and then what this kind of work adds. The task names it by the hash of its words, so the record says exactly which words a Runner was given. `guidance:named-by-hash`
- A Runner begins with no memory, and is given one made for it just before it starts: a file named for that Runner alone, `MEMORY_<its id>.md`, kept where its host starts and never in the project. It holds its role's rules and what its role takes from each WorkBook that fits. It can read it again, and the reading is recorded. `guidance:memory-file`
- The memory file is there while the Runner works and is deleted when it ends. What it said is kept once, by its hash, and the task records the path that led to it: the role, each WorkBook that fitted and the file that made it fit, and each entry that went in and how. A memory names no Runner and no one task, so the same path comes to the same words, to the letter, and they are not kept a second time. `guidance:snapshot-kept-once`
- What every role holds to tells every Runner, as a rule and after its role's own rules, to call the `handoff` tool before its first action. The words are the same for every Runner, so a memory's hash does not depend on whether there is a handoff. `guidance:tells-of-the-handoff`
- What a WorkBook adds to a memory are rules and not offers. A kind of entry the role takes whole is given in full. A kind it takes as rules says: when you do this, you must first read that. Nothing asks the Runner to judge whether guidance would help. A role and a WorkBook never name each other; they meet on the kinds of entry. `guidance:rules-not-offers`
- Where the moment for an entry is one the Gate can see, such as the first write to a header or a command that did not end clean, the Gate hands the entry over itself, with the result of that call, once. `guidance:handed-over-at-the-moment`
- A Runner with no ticket has nothing for a WorkBook to fit. Its memory names the WorkBooks that are about the project, as a rule to read each before settling anything it is about. `guidance:planners-are-told-what-there-is`
- A Runner with no ticket takes what its role takes from each WorkBook the project stands on, the same way one with a ticket takes from those that fit. So what a kind of work says about mapping itself, such as where a C++ header belongs, is an entry of the kind `mapping` in that WorkBook and reaches a mapper through its memory. No role holds a rule for one language or one repository. `guidance:taken-from-what-the-project-stands-on`
- What COPE ships is found by the Gate itself, beside the PlayBooks it ships with, and no setting has to name it. So every project has it, one set up long ago and a new one alike. The task still records where it came from and what pins it. `guidance:shipped-is-found`
- Guidance comes in three layers: what COPE ships, the studio's, and the project's. Where two speak to one thing the more particular wins, the project's over the studio's and the studio's over what is shipped. A unit stands in place of one of the same name in a more general layer, and may set aside single entries of one. What was set aside, and by what, is recorded with the task. `guidance:layers`
- A guidance unit is kept in a repository of its own, at its own version, and is brought in as a git submodule, as it was in COPE 0.5.0-rc.12. Git holds the pin: the repository and the commit. Every Runner is given the same guidance until someone moves the submodule. A unit may also be made here, as a plain folder; nothing pins that one, and it is known by the hash of every word in it. The task records which it was, the commit, and whether a submodule's folder was changed since its commit. Guidance the settings name that is not there, or a folder that holds none, stops the Runner from being started: it is never quietly left out. `guidance:pinned-sources`
- A Runner with a ticket is given the WorkBooks that fit it: each one whose files the ticket's paths cover, or whose kind of file the ticket names. The task records each by name, version and hash, with the path that made it fit. `guidance:fits-the-tasks-facts`
- Once a project has its map, a Runner's guidance is gathered by walking it: from the ticket's node to the files bound to it, to the kinds those files are of, and up through the node's parents. It is given the entries for those kinds, and whatever a studio or a project has attached to those nodes. The task records the walk. `guidance:gathered-by-walking-the-map`
- A file that does not say on its own what kind of work it is, such as a `.h` header, which is C or C++, brings a WorkBook only where the project holds a file that does say. `guidance:tells-kinds-apart`
- A Runner whose profile has the `guidance` tool can ask what guidance units there are, and read any of them. One with no ticket to go by, such as a planner, gets its guidance this way. `guidance:can-be-asked-for`
- It grants nothing. A Runner told to do what its limits do not allow is refused all the same. `guidance:grants-nothing`

# What is asked of the agent

These are the agent's own judgement. No test can show them: what shows them is a benchmark, or what a Retro finds in the record.

- Works by the method it is given: sees the test fail first, says what it looked for and did not find, and does not weaken a check. `guidance:method`
- Asks the Orc when it cannot settle something, saying what kind of question it is and the answer it would recommend. It does not guess where the answer is the user's. `guidance:asks-when-stuck`

# Comes from

The [Library](/library.md), which keeps the guidance units and selects from them by the task's facts. The Gate passes on what was selected and adds nothing of its own. A Retro proposes changes to a guidance unit, and the user decides.

The user asked on 2026-11-20 whether a Runner told to build in C++ is given the C++ WorkBook. It was not, and now is. What is selected: what every role in the Runner PlayBook holds to, the role's own text, and the index of each WorkBook that fits the ticket. A WorkBook's entries are read when needed, with the `guidance` tool. The user also set down that a planner may ask for guidance artifacts: it has no ticket to go by, so it asks with the same tool.

A run with real models on 2026-11-20 gave the first form of this a plain answer. Nine Runners were told guidance was there to read when it fitted, and none read any. The user then described how they had done it before: the agent starts blank, and is pointed at a memory file made for it on demand, named `MEMORY_` and its id, holding hard rules of the form "when you do this, consult that". The file was named for the agent so that several could work at once on different tasks, was deleted when the agent was done, and the path that made it was logged so that the same path would use what was already made. That is what is built now.

The user set the order of the layers on 2026-11-20, project over studio over shipped, and recalled why PlayBooks and WorkBooks were each versioned in a repository of their own: so that a studio's practice has a version, and a project says which one it stands on. They were brought into COPE as git submodules, and the user asked that this be kept, with guidance made locally allowed beside it.

# What would be changed in what is built

Noted on 2026-11-20, after reading how COPE 0.5.0-rc.12 pinned its guidance. The user's word on it: WorkBooks and PlayBooks serve the same purpose in both, the two are different implementations, and this one is the better. So these are changes to this one, and not a return to that one.

- **Pin when a plan is approved.** Today a project's settings pin its sources, and a Runner is given whatever those hold when it starts. rc.12 pinned the guidance a plan would use when the plan was approved, and refused a step if a unit had changed since. A plan should not be built on guidance that changed after the user approved it. A unit is now known by the hash of every word in it, which is what such a check would compare.
- **A LawBook for what the Gate hands over itself.** An entry handed over at a write or a failed command is named in the WorkBook today. It is a different kind of thing: a WorkBook is read with judgement, and this is matched by code, on a condition, with no agent deciding. It belongs in a LawBook, which is not built.
- **Where a unit says it applies.** A WorkBook carries its own patterns for files. The taxonomy already says which files are of which kind, and the map says which node a ticket is for. A unit should name a kind or a node, and the map should be walked to the ticket's node to gather what applies. Settled with the user on 2026-11-22, with one thing added: the kinds themselves are brought by the WorkBooks that fit a project, and which fit is settled first from its languages and build system. It is set down on the [Guidance unit](/artifacts/guidance-unit.md) card.
- **What a Runner had to work out for itself.** rc.12 had an agent list the questions no WorkBook answered, and showed them at the next plan approval as WorkBooks that are missing. That is how a gap in guidance gets noticed, and nothing here does it.
- **COPE's own WorkBooks as submodules.** The C++ WorkBook is a copy in this repository, with a note of where it was taken from, because its index was changed to say what it applies to in this form. Once its own repository carries that form, the copy becomes a submodule of it. That needs a push to a repository outside this one, which is the user's to make.
- **The PlayBook as a submodule too.** It is a folder of this repository, and its pin is not recorded with a task.

Not yet: LawBook rows; a WorkBook by any fact but the paths of files; and the host loading the memory file itself, which today is handed over as the session's standing words.

# Changes

As COPE learns. It is the part a Retro tunes, and the part a benchmark compares.

# Standing

A candidate, being tested by walking every step a Runner takes in the stories and asking which part makes that step possible. From the user's split. Today it is the body of a role file.
