---
type: Artifact
title: "Guidance unit"
description: "One PlayBook, LawBook, WorkBook or Domain ontology: a versioned folder, portable between projects."
state: sketched
part_of: /cope.md
produced_by: [user]
read_by: [/library.md, /gate.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Carry method from one project to the next, so what was learned once does not have to be learned again.

A Domain ontology is the portable part of a map: a section several levels deep, with its nodes, its connections and the stories that test its logic. It says how something should work, such as where input comes from and how it reaches the player, and nothing about the code.

# Produced by

People: the user, or an author elsewhere. A Retro may propose a change to one, and the user decides.

# Read by

[Library](/library.md) keeps it and selects from it. The [Gate](/gate.md) passes the selected parts on.

# What a WorkBook applies to

A WorkBook says what it is about in its index, as patterns for the paths of files, such as `**/*.cpp`. That is a value a tool can compare, and it needs no list of languages kept anywhere else. The Gate gives a Runner each WorkBook whose patterns fit a file its ticket's paths cover, or a path the ticket names.

Some files do not say on their own what they are. A `.h` file is C or C++. A WorkBook lists those apart, and they count only in a project that holds a file that does say. The user asked for this on 2026-11-20, to tell C from C++.

It is also where a kind of project says what travels together. A Unity WorkBook applies to scenes, prefabs and assets, and carries the [Companion rule](/artifacts/companion-rule.md) that an asset's .meta file lands with it. That WorkBook is not written yet.

# Where a unit says it applies, once a project has its map

Settled with the user on 2026-11-22. What is above is what is built: a WorkBook with file patterns of its own, which needs no map. Once a project has an ontology and a [Taxonomy](/taxonomy.md), two things could each say what a file is, the WorkBook and the taxonomy, and only one can be the authority. This is how it is to be:

- **A WorkBook brings the kinds it knows,** each with how to recognise it. That is the one place a pattern for files is kept. A C++ WorkBook brings source file, header and build file. A Unity WorkBook brings scene, prefab and asset.
- **A project's taxonomy is made of them:** the kinds brought by the WorkBooks that fit the project, and any kinds the project adds of its own.
- **A first look decides which WorkBooks fit.** A WorkBook cannot both define a kind and be chosen by it, so something goes first: the project's languages and its build system, found by a tool, say which WorkBooks fit. They bring the kinds, and the kinds say what each file is.
- **An entry says which kind it applies to.** "A prefab's .meta file travels with it" is about prefabs, wherever they are kept.
- **Guidance can be attached to a node,** by a studio or a project. "Nothing under Gameplay allocates every frame" is about a part of one project, whatever kind of file it is in.
- **A Runner's guidance is gathered by walking the map:** from the ticket's node to the files bound to it, to the kinds those files are of, and up through the node's parents. It is given the entries for those kinds and whatever is attached to those nodes. The walk is what the record keeps, in place of the path of patterns kept today.

It rests on two things that are not built: a taxonomy for a project other than COPE's own, and [Bindings](/artifacts/binding.md) made as code lands. Until then a WorkBook's own patterns stand.

The user had said that WorkBooks and PlayBooks work differently once the map is the ontology. Asked whether this was what was meant, the user said it was not, and that it works. What the user had in mind has not been set down, and neither has what changes for a PlayBook.

# A role belongs to its PlayBook

Said by the user on 2026-11-22. There is no standard set of roles. A role is a part of the PlayBook that defines it, and anyone may write a PlayBook with whatever roles make sense to them. So:

- The Gate names no role, no pattern and no stage in its code. It carries out what a PlayBook says.
- What has a version, is layered and is passed from one project to another is the PlayBook. A role is never changed, shared or counted apart from it.
- A change to a role is a change to a PlayBook. A Retro that proposes one names the PlayBook and the card.
- A PlayBook is layered as a WorkBook is. A project or a studio may hold its own version of one of its cards, and that version stands in place of the PlayBook's for them.
- A Retro, the page and every report work for roles they have never seen.

# How PlayBooks hand on

Settled with the user in [the grilling of the Grilling PlayBook](/grillings/2026-11-22-the-grilling-playbook.md), rounds 3 to 6.

- **No PlayBook calls another,** by name or by reaching into it for a role. The Orc recommended letting one call another as a whole, by name. The user refused it: it cannot be confirmed that the PlayBook called is the one that was meant, and it leads to PlayBooks depending on each other. (Q18)
- **A PlayBook brings every role it uses.** A grilling brings its own fact finder. (Q18)
- **They meet only on the cards.** Each PlayBook says what kinds of card it needs to start and what kinds it leaves. (Q20)
- **The kinds they meet on are COPE's artifacts,** as this map defines them. A user or a Retro may add a kind, as an Artifact card, on the user's word, as any proposal is adopted. A kind that only one PlayBook knows is private to it. (Q22, Q24, Q28)
- **The order of the process is written nowhere.** It follows from what each PlayBook needs to start. The Gate refuses to start one whose needs are not on the map. At each ending the Orc says which could start now, recommends one, and the user chooses. (Q21)
- **Nothing goes to code without a spec the user has agreed,** however short. (Q10)

Open, as a decision of its own for after the above is in place: **the standing word.** The user may say once, for a project, that one kind of card left is to be taken up by a named PlayBook without asking. It would be kept as a setting of the project, with the PlayBook's name and the hash of its words that day. It lapses where the PlayBook is missing or its words have changed, and the user can take it back at any time. No PlayBook names another under it either. (Q27)

It rests on something that is not so today: more than one PlayBook in force in a project at once. A project's settings name one.

# Layers and pins

A guidance unit is kept in a repository of its own and has a version. It is brought into COPE, or into a project, as a git submodule, so git holds its pin: the repository and the commit. A unit may also be made locally, as a plain folder, by the user or from what a Retro proposes; nothing pins that one, and it is known by its hash.

A project's settings name the folders guidance is kept in, each with its layer:

    "guidance": ["workbooks", { "layer": "studio", "folder": "guidance/studio" }, { "layer": "project", "folder": "guidance/ours" }]

The layers are shipped, studio and project, and the more particular wins. The shipped layer needs no naming: the Gate finds the WorkBooks COPE ships beside its PlayBooks. The user chose this on 2026-11-22 over naming the folder in COPE's defaults or copying WorkBooks into each project, so that nothing has to be set up on a machine and a project set up earlier is not left without them. Its cost is that a project's shipped guidance changes when COPE does. Pinning guidance when a plan is approved, noted on the Runner's Guidance card as wanted, is what would hold it still. A project's own WorkBook applies to work under a folder by naming it in its patterns, such as `src/net/**`.

An entry's kind is the folder it is kept in: a standard, a skill, a gotcha, or a rule for mapping that kind of work. A role says which kinds it is given whole, which as rules and which as a list, so a WorkBook never names a role. A studio's coding standards are a WorkBook whose entries are standards, and every role that takes standards is given them.

The first WorkBook is `cpp`, brought over from COPE 0.5.0-rc.12.
