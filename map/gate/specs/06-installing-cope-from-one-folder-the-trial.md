---
type: Note
title: "Installing COPE from one folder: the trial"
description: "The card the trial of the install is written down on: each thing a person does on a machine that has never had COPE, what they should see, and a place for what they saw. Nothing on it has been seen yet."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-24T00:00:00Z }
---

**The installer is built, not yet shown.**

This card belongs to the spec [Installing COPE from one folder](/gate/specs/06-installing-cope-from-one-folder.md) and to the journey [Installing COPE on a machine](/journeys/10-installing-cope-on-a-machine.md). The spec says the install is proven only when a person has walked the whole journey once, from the zip, on a machine or a Windows account that has never had COPE. This is the card that person fills in.

You do not have to be a programmer to do this. Every line says what to do and what you should see. Where a line was not what you saw, that is the most useful thing you can write down.

# How to fill it in

1. This card is a text file in the folder you unpacked: `map\gate\specs\06-installing-cope-from-one-folder-the-trial.md`. Open it in Notepad and keep it open through the whole trial.
2. Do the lines in the order they stand, from the top of the card to its end.
3. Every line carries the mark `not yet seen`, and after the mark an empty place. When you have done a line, write what you saw in that empty place, in your own words. Write it also where it was not what the card says.
4. Write each answer on one line, however long it gets. Do not press Enter inside an answer: a new line would break the table. Where a line asks for several things, write them after one another, with commas between them.
5. Change a line's mark to `seen` only when you saw what the line says you should see. Where you saw something else, leave the mark as it is.
6. Do not use the upright stroke that stands between the columns in what you write. It would break the line.
7. Write no person's name, no account name and no folder of the machine. Say "the home folder" and "the COPE folder". Your home folder is the folder named for you under `C:\Users`, so its place holds your account name. This card ships with COPE.
8. When you are done, send this file back to whoever gave you the zip. They put it on COPE's map in place of the empty one. As soon as one line holds an answer, they change the description at the very top, which says that nothing has been seen yet, and write the map's indexes again. If every line reads `seen`, they also take away the sentence in bold at the top and write the date of the trial in its place.

# Three things the lines ask you to do

## Open a terminal

A terminal is a window where you type a command and press Enter. The README at the top of the COPE folder says how to open one in a folder, under "Open a terminal in a folder": open the folder in File Explorer, click the address bar, type `powershell` and press Enter. Where a line says "in a new terminal", open a new one; do not use one that was already open.

## Open a folder in Claude Code

Open a terminal in that folder, type the command below and press Enter. This starts a new session of Claude Code in the folder.

```
claude
```

## List the two folders into a file, and compare two lists

Some lines ask you to list the `.claude` folder and the `.cope` folder of your home folder. The list is long, so the command writes it into a file in your home folder. Type it on one line. Where a line asks for the second, third or fourth list, change the `1` at the end of the command to `2`, `3` or `4`.

```
Get-ChildItem -Recurse -Force "$HOME\.claude", "$HOME\.cope" -ErrorAction SilentlyContinue | Sort-Object FullName | ForEach-Object { "$($_.FullName)  $($_.Length)  $($_.LastWriteTime.ToString('s'))" } | Set-Content "$HOME\cope-trial-list-1.txt"
```

It should print nothing. The file holds one line for each file and folder: where it is, its size, and the date and time it was last written. A folder that is not there yet gives no lines, and that is not a fault.

To compare two lists, here the first and the second:

```
Compare-Object (Get-Content "$HOME\cope-trial-list-1.txt") (Get-Content "$HOME\cope-trial-list-2.txt")
```

It prints the lines that are in one list and not in the other. A line marked `=>` is in the second list only. A line marked `<=` is in the first list only. A file that was written again shows as two lines, one of each mark, with two different times. If the two lists are the same, it prints nothing.

Every line of a list holds the place of your home folder, and with it your account name. Do not send the list files to anyone, and copy no whole line from them onto this card. The lines below ask only for the names of files. When the trial is over you may delete the list files.

# Written by whoever made the zip, before it is handed over

| What to write down | How | Mark | What was seen |
|---|---|---|---|
| The result of the Gate's tests in the repository the zip was made from | Whoever made the zip runs `cargo test` in the `gate` folder of that repository, and writes its last lines here, after one another on one line: how many tests passed and how many failed. The person who does the trial has no repository and leaves this line as it is. | not yet seen | |

# The machine

Do these four now, before the steps. You have already unpacked the zip, or you could not read this card: step 1 below is where you write that down.

For the first, the second and the fourth line there is nothing you should see: change the mark to `seen` when you have written the line. The third line says what you should see.

| What to write down | How to find it, and what to write | Mark | What was seen |
|---|---|---|---|
| The Windows version | Press the Windows key, type `winver` and press Enter. A small window gives a version and a build. Write both, for example "Version 24H2, build 26100.1234". | not yet seen | |
| How Claude Code was installed on this machine | In a new terminal, run `claude --version`. If it prints a version, Claude Code is there: write the line it prints, and write which way Claude Code was put there: by the installer from its own site, as an npm package, or another way. If you do not know which way, write that. If it prints the message in red that says the name `is not recognized`, Claude Code is not there yet: write "not there yet" now. You get it in step 2, as the README says; come back to this line then, and write which way you installed it and the line the command then prints. | not yet seen | |
| Whether Rust is on this machine | In a new terminal, run `cargo --version` and then `rustc --version`. You should see, for each, the message in red that says the name `is not recognized`: Rust is not there for this Windows account. Write what each printed, in a few words. Write also which of these is true: this machine has never had Rust, or only this Windows account is new, or you do not know. A new account on a machine that has Rust gives the same red message, and then this trial does not show that COPE runs without Rust. If either command prints a version, Rust is there: write that, and leave the mark as it is. | not yet seen | |
| Anything you had to do that the README did not say | Keep this line open through the whole trial. Each time you have to do something the README does not tell you, or the README tells you something that was not so, write it here, after what you wrote before. Change its mark to `seen` at the end of the trial, when you have written the last of them. If at the end there was nothing, write "nothing" and change the mark then. | not yet seen | |

# The steps

| Step | What you do | What you should see | Mark | What was seen |
|---|---|---|---|---|
| 1 | Unpack the zip in the place where you mean to keep COPE: right-click the zip, choose "Extract All", and choose the place. You have done this already; write here that you did. | One folder, with a file named `README.md` at its top. This is the COPE folder. | not yet seen | |
| 2 | Read the README. For each of the five programs it names, open a new terminal and run the one command the README gives for it, and the second command it gives for Python's YAML library. | Each command prints a version: Claude Code, git, Beads, Python with its YAML library, and Node. Write the version each one printed, after one another. Where a program is not there, the README says under "Know what a program that is not there looks like" what you see. Install that program as the README says, and write that you did. | not yet seen | |
| 3 | Open the folder in Claude Code: open a terminal in the COPE folder and run `claude`. Answer what Claude Code asks first, as the README says under "Installing". | Claude says that this is COPE and that it is not installed on this machine, and asks whether to install it. Do not answer yet. Write each thing Claude Code asked before that, such as to sign in, to trust the folder, or to let it run a command. What it asks was not seen while COPE was built, so write it as it was, with one care: the question about trusting the folder shows the folder's whole place. Where a question holds a place, write your home folder as "the home folder" and copy no whole path. | not yet seen | |
| 4 | Do not answer Claude yet. In a new terminal, make the first list of the `.claude` and `.cope` folders, now, before the yes. The command is under "List the two folders into a file" above. Open the file it made, `cope-trial-list-1.txt` in your home folder, in Notepad, and search it with Ctrl+F for `defaults.json` and then for `cope.md`. | Nothing of the install is there: the list has no line that holds `.cope\defaults.json` and none that holds `.claude\commands\cope.md`. Write for each of the two whether it was found. | not yet seen | |
| 5 | Go back to Claude. Say yes. If Claude Code asks your leave to run the install command, allow it. | Claude runs the install program once and tells you what its report holds. It says the outcome is "installed", with nothing missing; each of the programs found and where; each file written; that the Gate was tried, with the Gate's version line; and what to do next, which is to open another folder in a new session and run `/cope`. Write in a few words what Claude told you of each of these. Where Claude says where a program or a file is, write your home folder as "the home folder" and copy no whole path. | not yet seen | |
| 6 | Make the second list of the `.claude` and `.cope` folders, now, after the yes: the same command with `2` at its end. Then compare the two lists with the second command under "List the two folders into a file" above. | The compare shows, marked `=>`, a line that holds `.cope\defaults.json` and a line that holds `.claude\commands\cope.md`: the install wrote both. Where the window cuts a long line short with three dots, the name may not show: make the window wider and run the compare again, or look for the name with Ctrl+F in the saved file `cope-trial-list-2.txt`, as you did in step 4. With them it shows lines under `.claude\plugins`, where Claude Code keeps its plugins: a file named `known_marketplaces.json` and a folder `cache\cope` are expected there. Other lines will differ too, because Claude Code writes notes of its own for every session; those are not the install's. Write on one line the names of the files the compare shows under `.cope`, under `.claude\commands` and under `.claude\plugins`, each with its mark, and the name of any other file whose name holds the word `settings`. Write no whole path: a whole path holds your account name. | not yet seen | |
| 7 | In a new terminal, run `claude plugin list --json`. It prints a list in a form made for programs. Look in it for the block between curly brackets that holds the line `"id": "cope@cope"`. | That block is there. In it, the line that starts with `"enabled"` says `true`: the plugin is enabled. The line that starts with `"scope"` says `"user"`: the plugin is at user scope, which means for you in every project. Write what those two lines say. | not yet seen | |
| 8 | Make an empty folder somewhere else, for example a new folder on the Desktop. Open it in Claude Code, which starts a new session, and type `/cope`. Note whether Claude Code asks your leave to read a file, and what you answered: a line further down asks you for it. | The Orc takes its seat and says that the folder is a new project. The Orc is the name COPE gives Claude in this seat. | not yet seen | |
| 9 | Give the Orc a goal for the project, in a sentence or two. Make it up; any small goal will do. | The Orc sets the folder up. Look in the folder with File Explorer: it now holds a folder named `.cope` with its settings, the file `.cope\settings.json`, and a folder named `map` with its one card in it. If you do not see `.cope`, switch on "Hidden items" in File Explorer's View menu. | not yet seen | |
| 10 | Ask the Orc to make one change to that card, such as a clearer first sentence. | The Orc says the change is kept. This shows that the check of the map ran under the Python that was found, and the index tool under the Node that was found. | not yet seen | |
| 11 | Ask the Orc for the address of the page, and open that address in a browser. The page is COPE's own page: the Gate serves it on this machine, and it shows your projects and the work in them. | The page opens at the address the Orc gives, and lists the project. | not yet seen | |
| 12 | Once more, with one program taken away first. Choose git, Beads, Python or Node, and not Claude Code itself: without Claude Code the folder cannot be opened. Close every Claude Code session. Find the program's file: in a terminal run `where.exe` followed by the program's name, for example `where.exe bd`. It prints where the file is. In File Explorer, give that file another name, for example `bd-away.exe`. If `where.exe` printed more than one line with `.exe` at its end, do the same for each. For Python, one of those lines may name a folder called `WindowsApps`: that file is Windows' own stand-in and not Python, so leave it as it is and rename the others. A file under `Program Files` can be renamed only by an administrator: Windows asks, and you say yes, or you choose another program. In a new terminal, run the program's command from step 2 and see that the program is not there: the message in red, or for Python the Microsoft Store opening or the words `Python was not found`. Then make the third list, open the COPE folder in Claude Code and say yes when Claude asks whether to install. Then make the fourth list and compare the third with the fourth. | Claude says before you answer that the program is missing. After your yes, the report's outcome is "not installed: something is missing", it names it, with the line that says how to get it, and nothing is written: in the compare no line under `.cope` or `.claude\commands` shows, because the dates and times of `defaults.json` and `cope.md` are the same in both lists. Write which program you took away, and the names of any files the compare showed under `.cope` or `.claude\commands`, or "none". Write no whole path. | not yet seen | |
| 13 | Put the program back: give each file you renamed its own name again. In a new terminal, run its command from step 2 and see the version. Open the COPE folder in Claude Code again and say yes when Claude asks whether to install. | The same report as in step 12, now with nothing missing: the outcome is "installed". Write in a few words what Claude told you. | not yet seen | |

# What only the trial can show

These three were not seen while COPE was built: no test can show them, and what Claude Code does here was seen only for a plugin added for one project. Write what happened, whatever it was.

| What you do | What you should see | Mark | What was seen |
|---|---|---|---|
| Think back to step 8. The command `/cope` tells Claude to read COPE's command text, a file in the COPE folder, which is outside the project you opened. | Either Claude read it without asking, or Claude Code first asks your leave to read a file outside the folder. Write which it was, the question if there was one, and what you answered. Change the mark to `seen` when `/cope` went on to seat the Orc. | not yet seen | |
| Look again at the block of step 7, the one that holds `"id": "cope@cope"`. | It has a line that starts with `"readFromFolder"`, and that line names the plugin folder inside the COPE folder: the COPE folder's place, and after it `plugin`. Write that line on one line. Where it holds the place of your home folder, do not copy that part: the place is to be written as "the home folder", so that your account name is not on the card. Where the COPE folder is not under your home folder, do not copy its place either: it is to be written as "the COPE folder". If the block has no such line, write the names of the lines it has. | not yet seen | |
| Open the folder of step 8 in Claude Code again, which starts a new session. The session of step 8 itself was closed in step 12, and any session started after the install will do. In the new session, type `/mcp` and press Enter. It lists the tool servers that session has. | The list holds a server whose name holds `cope`, and says it is connected: the session has the Gate's tools. Write the line as it is shown. Press Esc to leave the list. | not yet seen | |

# After the steps

| What you do | What you should see | Mark | What was seen |
|---|---|---|---|
| Move the COPE folder. Close every Claude Code session first: Windows will not move a folder while a program in it is running, and the Gate is expected to run in every session. In File Explorer, move the COPE folder to another place, or give it another name. Open it there in Claude Code and say yes when Claude asks whether to install. Then, in a new terminal, run `claude plugin list --json`. Then make a new empty folder, open it in Claude Code and type `/cope`. Do not use the folder of step 8 for this: a project set up before the move keeps the old place. | Before you answer, Claude says that COPE is installed from this folder and that the folder was moved. After your yes, the outcome is "installed", and Claude tells you the folder was "moved from" the old place. In the list, the block that holds `"id": "cope@cope"` has a `"readFromFolder"` line that names the `plugin` folder inside the new place, and no line that starts with `"errors"`. `/cope` seats the Orc. What Claude Code does with a folder that has moved was seen only for a plugin added for one project, so write what happened at each of these, in a few words each, with no whole path. | not yet seen | |
| Look again at what Claude told you in step 5, and at the line about Rust under "The machine". | The Gate started on a machine that has never had Rust: the report of step 5 holds the Gate's version line and says the Gate was tried and answered. Change the mark to `seen` only if the line about Rust says this machine has never had Rust. | not yet seen | |

# The checks done by hand once for each release

These three are done in the unpacked folder, and not in the repository the zip was made from. The second and the third need Rust, and a connection to the internet the first time, because the build fetches the pieces the Gate is built from. Install Rust only after everything above is done, or do these on another machine, so that the lines about Rust above stay true. Rust is installed from https://rustup.rs. Write here which machine they were done on.

| What you do | What you should see | Mark | What was seen |
|---|---|---|---|
| In a terminal, run `claude plugin validate` followed by a space and the full place of the COPE folder, in double quotes if it holds a space. This only reads; it changes nothing. | It says the folder passes. It may add warnings. Write its last line. | not yet seen | |
| Open a terminal in the COPE folder. Run `cd gate`, then `cargo build --release`. When it has ended, run the Gate it built, which is the file `target\release\cope-gate.exe` inside the `gate` folder: run `target\release\cope-gate.exe version`. | The build ends with a line that starts with `Finished`. This takes a few minutes. The built Gate prints one version line. Write that line. | not yet seen | |
| In the same `gate` folder, run `cargo test`. | It runs to its end, which takes several minutes. Write its last lines here, after one another on one line: how many tests passed and how many failed. Compare them with the repository's own result, which whoever made the zip wrote near the top of this card. | not yet seen | |
