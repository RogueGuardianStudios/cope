**This note holds only where this folder holds one of two files at its top: the built Gate, `bin/cope-gate.exe`, or the marker of the public clone, `.cope-public-clone`.** Look for both before you read on, and do what the first of these three that fits says. Where the Gate's file is there, go to "COPE: a note for Claude" below; the marker is then not looked at. Where the Gate's file is not there and the marker is, do only what "COPE: not built yet" says, next below. Where neither is there, this note asks nothing of you: stop reading here, say nothing about this note, and go on with what you were asked. The repository COPE is made in, and every copy and worktree of it, holds neither file. Anywhere else this note asks nothing of you.

# COPE: not built yet

Where the Gate's file is not there and the marker is, this folder is the public clone of COPE, and COPE's main program, the Gate, is not built yet. COPE is installed only after it is built. Do these four things and no other.

1. **Say that this is COPE,** cloned from its public repository, and that it is not built yet: the Gate has to be built before COPE can be installed.

2. **Say that building needs Rust,** and that the README in this folder says how to see whether Rust is there and how to get it.

3. **Give the person the build command,** exactly as it stands here, and tell them to run it themselves, in a terminal opened in this folder:

   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1
   ```

4. **Tell them to ask you again** when the command has ended with a line that says the Gate is built. The Gate's file is then there, and the part below holds.

Build nothing and write nothing: you do not start the build, you do not look at whether COPE is installed, and you start no program to see whether Rust is there. Leave the build to the person.

# COPE: a note for Claude

Where the Gate's file is there, this folder is COPE with its Gate in place, and the person has opened it to install COPE on this machine. Installing is done by one program, that Gate. Your part is to run it, to ask one question, and to pass on what it reports. Do this before anything else, in this order, with each command run from the top of this folder as it is written here.

1. **Say that this is COPE**, and that you will first look at whether it is installed on this machine, which writes nothing.

2. **Look.** Run `bin/cope-gate.exe install --look`. It writes nothing. It asks Claude Code at most two things: its version and, where nothing is missing, its list of plugins. It prints one report and nothing else. Say from its report whether COPE is installed on this machine, and pass on what "From the look" below lists.

3. **Ask the person whether to install it.** Ask that one question and wait for the answer. Before their yes, run nothing more and write nothing. Where the report said 'from this folder', say with the question that COPE is already installed from this folder.

4. **Install.** Only on their yes, run `bin/cope-gate.exe install`, once. Any other answer is not a yes: run nothing. Do not run it a second time on your own, whatever it reports. It ends with a code other than 0 for every outcome but 'installed'; that is its answer and not a fault for you to mend, so read the report.

5. **Report.** Pass on what "From the install" below lists.

## The report

Each run prints one report: one JSON object on standard output, and nothing before or after it. Below, a key of the report stands between backticks, and a word the report says stands in quotes. The person is not a programmer. Tell them what each key holds in plain sentences; do not show them the JSON or the names of the keys unless they ask. A sentence the report holds is already written for the person: pass it on whole, in its own words.

Where a key named below is not in the report, it does not apply to this run: say nothing of it.

## From the look

Pass on, in this order:

- `is_installed`, whole. It is 'not at all', 'from this folder', 'from another folder', or a longer sentence. Where it is a longer sentence, say all of it and not only its first words.
- `programs`: each one by its `name`. Where its `state` is 'found', say where it is (`path`) and the `version` it printed. Where its `state` is 'missing', say its `get` line, word for word: it says how to get it.
- `pieces`: these are the pieces of this folder. Speak of them only where one has the `state` 'missing': say which, and that this folder is then not whole.
- `moved` and `moved_from`, where they are there: the folder was moved, and `moved_from` is the place it was moved from. Say the sentence under `moved`, whole.
- `earlier_projects`, where it is there: whole.
- `other_folder` and `points_at_it`, where they are there: the other COPE folder this machine's COPE is installed from, and which places name it.
- `the_persons_own`, where it is there: which places hold something named as COPE's that COPE's install did not write.
- `already_there`: what the look found at each of the three places the install writes to outside this folder. For each place say what `is` says. Where the place has a `folder`, a `why` or, for the plugin's entry, an `also`, say each of them whole. `also` holds one sentence for each second entry of the plugin that Claude Code lists.
- `failed_call`, where it is there: Claude Code's list of plugins could not be read. Say the `why` it holds.

## From the install

Pass on, in this order:

- `outcome`, word for word. It is one of four: 'installed', 'not installed: something is missing', 'not installed: COPE is installed from another folder', 'failed part-way'.
- `why`, whole, where it is there. It is there for every outcome but 'installed'.
- `programs`: as from the look. Each one found and where, each one missing and its `get` line.
- `files`: each file by its `name`, with its `state`: 'written', 'as it was', 'not written', or 'replaced, copy kept at' followed by a place. Where a file has a `copy`, say where the copy is: it is the person's file as it was before the install replaced it.
- `plugin_entry`: what was done with the plugin's entry in Claude Code. It is 'written', 'as it was' or 'not written'.
- `settings_rewritten`, where it is there: which settings of the person's defaults file were rewritten.
- `moved`, `moved_from` and `earlier_projects`, where they are there: as from the look.
- Whether the Gate was tried. Where `gate_version` is there, say the line it holds. Where `gate_tried` is there, say three things from it: that the Gate was started; what it answered, which stands under `folder_is` and for a Gate that works is 'a new project'; and whether the folder made for the try was removed, which stands under `folder_removed`. Where neither is there, the Gate was not tried: say so.
- `failed_call`, where it is there: the program that failed and what it printed.
- `next`, whole, last. It is there for every outcome and says what the person is to do now.

**Where the outcome is not 'installed', `why` and `next` are what the person needs: never the outcome alone.** The outcome's words can mislead without them. The outcome 'not installed: COPE is installed from another folder' is also given where no other folder was found and something of the person's own stands in the way; `why` says which it is, and `next` says what the person can do.

## Rules

**Do none of the steps yourself.** The program finds the programs COPE needs, writes the files and sets up the plugin. You install no program, write or change no file in this folder or outside it, run no plugin command of Claude Code, and change no setting, also when the report says something is missing or failed part-way. Say what the report says, and leave what to do about it to the person.

**Report only what the program's report holds:** each program found and where, anything missing and how to get it, each file written, that the Gate was tried, and what to do next. Add nothing: no advice of your own, no guess at a cause, and no word that something works which the report does not say.

**Where the look itself cannot be run, or prints something that is not the report,** say so, show the person what was printed, word for word, and run nothing else: not the install, and no command of your own to find out why or to mend it. The same holds where the report has the key `cannot_look`: it says why this folder cannot be looked at; say it whole and stop.

**The look may be run again; the install is run once.** The look writes nothing, so run it again where the person asks, or where they say they have put something right and want to see. The install is run once for the person's yes. It is run again only on a new yes from the person: for example when they have got a program that was missing, and ask you to install.

**COPE from another folder.** Where the report's outcome is 'not installed: COPE is installed from another folder', say so, with `why` and `next`, and stop. Run `bin/cope-gate.exe install --replace` only if the person asks for it, in their own words, after hearing that.
