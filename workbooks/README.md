# WorkBooks

A WorkBook is guidance for a kind of work: what goes wrong in it, how its tools are used, and the standards its work is held to. Each is a folder here, with a `WORKBOOK.md` that is its index and its entries under `entries/`.

A WorkBook says what it applies to in its index, as patterns for the paths of files:

    applies_to_files: [**/*.cpp, **/*.hpp, **/CMakeLists.txt]

Some files do not say on their own what they are: a `.h` file is C or C++, and a `CMakeLists.txt` builds either. Those go in a second list, which counts only in a project that holds a file the first list fits:

    applies_to_files_where_the_project_has_those: [**/*.h, **/CMakeLists.txt]

So a header brings the C++ WorkBook in a project with C++ in it, and not in one that is all C.

A WorkBook fits a ticket when its patterns fit a file the ticket's paths cover, or a path the ticket names.

## The kinds a WorkBook brings

A WorkBook says what kinds of thing its kind of work is made of, each with a pattern that recognises it:

    kinds: [**/test_*.py=Test, **/tests/**=Test, **/*.py=Module]

A file is of the first kind whose pattern it fits, so the more particular pattern goes first. A WorkBook also says how a file of its kind of work names what it uses, so that the Gate can read what uses what from a project as a fact: `finds_uses: c-include`, `finds_uses: python-import` or `finds_uses: es-import`. Those three ways are built. The third is for TypeScript and JavaScript: it reads the module a file names in `import`, `export ... from` and `require`. A name that begins with `./` or `../` is a file of the project, and any other name is counted as outside it, under its package. Path aliases set in a `tsconfig` are not read: a name through one is counted as outside. In the same way it says how a file declares a type, so that the Gate can read the types a project's code declares and what each is a kind of: `finds_things: cpp-types` or `finds_things: python-classes`. A project's taxonomy is the kinds brought by the WorkBooks it stands on, with any kinds of its own in front of them. A project stands on a WorkBook the user names for it, or one that applies to a file it already holds.

The `repository` WorkBook brings kinds and nothing else, for the files any repository holds beside its code: documents, images, scripts, data files and what the hosting service reads. It has no entries, and a Runner is not told to read it.

## What a Runner is given

An entry's kind is the folder it is in: `entries/standards`, `entries/skills`, `entries/gotchas`, `entries/mapping`. A WorkBook knows nothing of roles, and a role knows nothing of any WorkBook. They meet on the kinds. A role in a PlayBook says which kinds it is given whole, which as rules, and which as a list:

    guidance_in_full: [standards]
    guidance_rules: [skills]
    guidance_listed: [gotchas]

What a role takes from each WorkBook that fits goes into the Runner's memory file, `MEMORY_<its id>.md`, made fresh for its task just before it starts:

- A kind taken whole is given in full, as rules the Runner holds to.
- A kind taken as rules becomes rules, from each entry's "Use when" line: when you do this, you must first read that.
- A kind taken as a list is named, to be read with the `guidance` tool.

A studio's coding standards are a WorkBook like any other. Its entries go under `entries/standards`, and every role that takes standards is given them.

## Layers, and where a WorkBook is kept

A WorkBook lives in a repository of its own, with its own version, so that a studio's practice can change without COPE changing and a project can say which version it stands on. It is brought in as a git submodule, and git holds the pin: the repository and the commit. The Gate fetches nothing; `git submodule update --init` does.

A WorkBook may also be made here, as a plain folder. Nothing pins that one. It is known by the hash of every word in it.

The setting `guidance` lists the folders, each with its layer:

    "guidance": [
      "workbooks",
      { "layer": "studio", "folder": "guidance/studio" },
      { "layer": "project", "folder": "guidance/ours" }
    ]

A plain string is the shipped layer. The WorkBooks in this folder need no naming: the Gate finds them beside the PlayBooks it ships with, for every project. `"shipped_guidance": false` leaves them out. A folder that is named and is not there, or holds no WorkBook, stops a Runner from being started.

With every task the Gate records what pins each WorkBook given: git, with the repository, the commit and whether the folder was changed since; a `.cope-source.json` note in a folder that was copied from somewhere; or nothing, for one made here.

Where two layers speak to one thing, the more particular wins: project over studio over shipped. A WorkBook stands in place of one of the same name in a more general layer. To replace single entries it names them:

    sets_aside: [cpp/std-warnings]

What was set aside, and by what, is recorded with every task.

## What the Gate hands over itself

Some moments the Gate can see, because every call goes through it. A WorkBook may name an entry for those, and the Gate hands it over with the result of the call, once:

    when_writing: [**/*.hpp=g-public-header]
    when_a_command_fails: [g-first-error]

A Runner with no ticket, such as a planner, has nothing for a WorkBook to fit. Its memory names the WorkBooks that are about the project, as a rule to read each before settling anything it is about. What its role takes, it takes from the WorkBooks the project stands on.

## What a WorkBook says about mapping

A role knows no language. What is particular to a kind of work when its code is mapped, such as that a C++ header belongs with the source that implements it, is an entry under `entries/mapping` in that kind of work's WorkBook. The `mapper` role takes that kind whole:

    guidance_in_full: [mapping]

A rule that would only be true of one language or one repository does not go in a role. It is proposed for a WorkBook, with what was seen that calls for it, and the user decides.

The setting `guidance` names the folders WorkBooks are kept in.

`cpp` was brought over from COPE 0.5.0-rc.12, where it came from the repository its `.cope-source.json` names. The top of its index was changed, to say what it applies to in this form, and it was given an entry on mapping.
