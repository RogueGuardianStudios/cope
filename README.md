# COPE

COPE lets you run software work through Claude Code as a managed process. This folder is all of COPE. You install it once. After that, COPE is expected to work in any project folder when you type `/cope`.

This is COPE 0.0.1, the first public release. Read this page before you open the folder. It tells you what to have first, how to get COPE and build it, how to install it, and what installing changes on your machine.

## The short version

1. COPE runs on Windows only.
2. Have the five programs below on your machine, and Rust. Test each one with the command given.
3. Clone COPE with git, and keep the folder where you cloned it. COPE runs from that folder. Do not move it afterwards.
4. Build COPE: run the one build command in the folder you cloned.
5. Open the folder you cloned in Claude Code. Claude will say this is COPE and ask whether to install it. Say yes.
6. Open another folder in a new Claude Code session and type `/cope`. A session is one conversation with Claude Code, from the moment you start it in a folder until you close it.

Each step is explained below.

## Two things this page asks you to do many times

### Open a terminal in a folder

A terminal is a window where you type a command and press Enter. On Windows the terminal is called PowerShell. To open one in a folder:

1. Open File Explorer.
2. Open the folder, so that you see what is in it. In the folder you cloned, you see `README.md`.
3. Click the address bar at the top of the window. The address bar is the long box that shows where the folder is.
4. Type `powershell` and press Enter.

A window opens with a line that ends in the name of the folder and a `>`. That is a terminal in the folder. Type a command there exactly as this page shows it, and press Enter.

### Know what a program that is not there looks like

When you type the name of a program that is not on your machine, PowerShell prints a message in red that says the name `is not recognized`. That means the program is not there, or the terminal was opened before you installed it.

Python is different. Where Python is not installed, Windows may open the Microsoft Store, or print `Python was not found`. Both mean that Python is not there.

## What to have before you start

COPE needs five programs to run, and a sixth, Rust, to build it. It does not install them for you. Install any that you do not have, then test all of them.

To test a program, open a new terminal, type the command exactly as shown, and press Enter. Open a new terminal after installing anything, because a terminal that was already open does not see a program installed after it started.

COPE finds a program only as a file whose name ends in `.exe`, in one of the folders your terminal searches for programs. This list of folders is called the PATH. A program can pass the test below and still be reported as missing by COPE, if it was installed in a way that gives no `.exe` file. There is one exception: the install also looks for Claude Code where its own installer puts it. This matters for Claude Code and for Beads, and each of the two has a warning below.

### 1. Claude Code

Claude Code is the program you talk to. COPE runs inside it.

Test it with:

```
claude --version
```

It should print one line with a version number followed by `(Claude Code)`.

If it is not there: Install Claude Code with its own installer: in PowerShell, run  irm https://claude.ai/install.ps1 | iex  and then open a new terminal.

The command in that line, on its own:

```
irm https://claude.ai/install.ps1 | iex
```

It should print that Claude Code was installed.

Use this installer even if you know another way. Install Claude Code with its own installer, and not as an npm package. npm is a program that comes with Node and installs other programs. The npm package does not put a `.exe` file where COPE looks, and COPE would report Claude Code as missing.

### 2. git

git keeps the history of a project's files. COPE uses it to keep each piece of work apart until you approve it.

Test it with:

```
git --version
```

It should print one line that starts with `git version`.

If it is not there: Install Git for Windows from https://git-scm.com/download/win and then open a new terminal.

### 3. Beads

Beads is a small program that keeps a list of tasks. Its program is called `bd`. COPE keeps its tickets in it.

Test it with:

```
bd --version
```

It should print one line with a version number.

If it is not there: Install Beads, the program bd, as its README says at https://github.com/steveyegge/beads and then open a new terminal.

The same warning as for Claude Code holds for Beads. Its README gives more than one way to install it. Choose a way that gives you a file named `bd.exe`, and not the npm package. To see what you have, run:

```
where.exe bd
```

It should print at least one line that ends in `bd.exe`. If no line ends in `.exe`, COPE will report Beads as missing, although `bd --version` works.

### 4. Python, with its YAML library

Python is a programming language. COPE uses it to check its cards. A card is one short text file of a project's map; the map is explained near the end of this page. Python also needs one add-on, the YAML library, which lets it read the top lines of a card.

Test Python with:

```
python --version
```

It should print one line that starts with `Python 3`.

If it is not there: Install Python 3 from https://www.python.org/downloads/ with 'Add python.exe to PATH' ticked, and then open a new terminal.

Then test the YAML library with:

```
python -c "import yaml; print(yaml.__version__)"
```

It should print a version number and nothing else. If it prints an error that says there is no module named yaml, the library is not there.

If it is not there: Run  python -m pip install pyyaml  with the Python that is first on the PATH.

The command in that line, on its own:

```
python -m pip install pyyaml
```

It should end with a line that says pyyaml was installed, or that it is already there.

"The Python that is first on the PATH" means the one that answers when you type `python`. If you have more than one Python, COPE uses only that one.

### 5. Node

Node runs programs written in JavaScript. COPE uses it to write the indexes of its cards.

Test it with:

```
node --version
```

It should print one line: the letter `v` and a version number.

If it is not there: Install Node.js from https://nodejs.org/ and then open a new terminal.

### 6. Rust

Rust is a programming language, and `cargo` is the program that comes with it and builds things. COPE's main program is built on your own machine, from what is in the folder you cloned, and that needs Rust. The install does not look for Rust. The build step does.

Test it with:

```
cargo --version
```

It should print one line that starts with `cargo` and a version number.

If it is not there: install Rust from https://rustup.rs/ and then open a new terminal. On Windows, Rust's installer says what else it needs and offers to get it. Follow what it says.

## Getting COPE and building it

### Clone

1. Choose a folder where COPE can stay, and open a terminal in it.
2. Clone COPE:

   ```
   git clone https://github.com/RogueGuardianStudios/cope.git
   ```

   It should end without an error, and make a folder named `cope` in the folder the terminal is in. That is the folder you cloned, and the rest of this page calls it that.

### Build

COPE's main program is called the Gate. The folder you cloned holds what the Gate is built from, in the `gate` folder, and not the Gate itself. The build step builds the Gate and puts it where the install looks for it, at `bin\cope-gate.exe`.

You need a connection to the internet the first time, because `cargo` fetches the pieces the Gate is built from.

1. Open a terminal in the folder you cloned.
2. Run the build step:

   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1
   ```

   It should end with a line that starts with `The Gate is built:` and holds the version, `0.0.1`. The first time, this takes a few minutes.

The words `-ExecutionPolicy Bypass` are there because Windows does not run a script file from a terminal unless it is told to. They hold for this one command, and change no setting of your machine.

The build step is the file `build.ps1`. What it does:

- If Rust is not there, it writes nothing and tells you so.
- It builds the Gate. If the build fails, it tells you so, and a Gate that was already in the `bin` folder is left as it was.
- It copies the Gate it built to `bin\cope-gate.exe`, and asks that Gate for its version.
- It writes in two places and no other: `gate\target`, where the build keeps its work, and `bin`.

A Gate you build yourself holds the paths of your own folders in a few of its messages. Do not pass it on to anyone else.

## Installing

1. Open a terminal in the folder you cloned.
2. Start Claude Code there:

   ```
   claude
   ```

   It should open Claude Code in that folder. This starts a session.
3. Answer what Claude Code asks first. Expect up to three questions from Claude Code before the question about installing, and none of them installs anything. This is what Claude Code is expected to ask. It was not tried on a machine that is new to COPE. The trial of the install shows what it does ask.
   - The first time Claude Code is started on a machine: to sign in. Sign in.
   - The first time it is started in a folder: whether you trust the folder. Say that you do.
   - Claude reads a short note in the folder and tells you that this is COPE. To look at your machine it has to run one command, and Claude Code is expected to ask for your leave to run it. Allow it. The command only looks. It writes nothing.
4. Claude says whether COPE is installed on this machine, and what it found. Then it asks whether to install it. This is the one question that installs. If Claude says instead that COPE is not built yet, the build step has not been run or did not end well: run it, as "Build" above says, and ask Claude again.
5. Say yes. Claude Code may ask your leave once more, to run the install command. Allow it. Claude runs the install program once and tells you what its report says.
6. When Claude says the outcome is `installed`, close that session. Make a new empty folder for your first project, open a terminal in it, start Claude Code there, and type:

   ```
   /cope
   ```

   It should start COPE in that folder. In an empty folder, COPE is expected to say the folder is a new project and to offer to set it up.

Nothing is written before you say yes to installing.

### What the install program does

The install program looks first and writes afterwards.

1. It looks for the five programs and the YAML library, with the same commands as above. It also checks that the pieces of this folder are all there.
2. If anything is missing, it writes nothing at all. It tells you what is missing and how to get it.
3. If everything is there, it writes the files listed under "What installing changes on your machine" below.
4. It starts COPE's main program once, to see that it answers.
5. It prints one report.

The report is written for Claude to read, not for you. It is a block of text in curly brackets, in a form programs read. Claude reads it and tells you in plain words what it holds: what was found, what was written, why it stopped if it stopped, and what to do next.

The report ends in one of four ways. Claude tells you which:

- `installed`: everything is in place.
- `not installed: something is missing`: nothing was written. Either a program is missing, and then you get it, open this folder in Claude Code again and say yes again. Or this folder itself is not whole, and then you clone COPE again into a new folder, build it, and install from there. Claude tells you which. The install's own words for this case still say to unpack the zip again: COPE was first handed on as a zip, and for a clone they mean to clone again.
- `not installed: COPE is installed from another folder`: nothing was written. Your machine already has COPE from another folder, or has something named `cope` that the install did not put there. Claude tells you which, and where. See "A second COPE folder" below.
- `failed part-way`: something went wrong. Claude tells you what failed, which files had been written by then, and what to do next.

### Installing without Claude's help

You can run the install program yourself. Open a terminal in the folder you cloned. You then see the report itself, the block of text in curly brackets.

To look only, and write nothing:

```
bin\cope-gate.exe install --look
```

It should print a report that says, for each program, either `found` with where it is, or `missing` with how to get it.

To install:

```
bin\cope-gate.exe install
```

It should print a report. In it is a line that starts with `"outcome"`. That line should say `installed`.

Running the install a second time from the same folder is safe. It changes nothing, and the report says each file is as it was.

### A newer COPE

To get a newer COPE, pull it into the folder you cloned and build again.

1. Close every Claude Code session. The build replaces `bin\cope-gate.exe`, and Windows does not replace a program that is running.
2. Open a terminal in the folder you cloned, and pull:

   ```
   git pull
   ```

   It should end without an error.
3. Run the build step again, with the command "Build" above gives.
4. Open the folder you cloned in Claude Code, and say yes when Claude asks whether to install. Running the install again from the same folder is safe.

### A second COPE folder

If you clone COPE a second time, into another folder, and open that folder in Claude Code, the install stops, because your machine already has COPE from the first folder. Claude tells you so, and names the first folder. Nothing is written.

To use the second folder in place of the first, tell Claude to replace it. Claude then runs the install once more, with the word that replaces. Before the install replaces a file, it keeps a copy of the file beside it. Claude tells you where each copy is.

Without Claude, the same is done by this command, in a terminal opened in the second folder:

```
bin\cope-gate.exe install --replace
```

It should print a report whose outcome is `installed`.

## Keep the folder where it is

After installing, keep the folder where you cloned it. COPE runs from that folder: the files written on your machine point at it by its full path. COPE breaks if the folder is moved, renamed or deleted.

If you must move it, close every Claude Code session first. Windows will not move a folder while a program in it is running, and COPE's main program is expected to run in every session.

### If you moved the folder

1. Open the folder, where it is now, in Claude Code.
2. Claude should say that COPE is installed from this folder and that the folder was moved. It asks whether to install. Say yes.

This mends COPE itself, and every project you set up from now on. Claude tells you where the folder was moved from.

One part of this has not been tried on a real machine: that Claude Code then takes COPE's plugin from the new place. It was seen for a plugin added for one project only. The trial of the install shows it for COPE's plugin.

It does not mend a project you set up before the move. Each project holds its own copy of the settings, in the file `.cope/settings.json` in the project's folder, and that copy keeps the old place. The install program does not change it. You mend such a project by hand: Claude tells you which settings in that file to change, and to what.

### If you copied the folder, or left the old one behind

A move is only a move if the old folder is gone. If you copied the folder and did not move it, or if COPE is still in the old place, the install takes the folder you opened as another folder. It stops and writes nothing, as it does for a second COPE folder. Tell Claude to replace, as "A second COPE folder" above says.

## What installing changes on your machine

COPE's main program is called the Gate. It is the file `bin\cope-gate.exe` in this folder, and the install program is part of it.

Installing writes to three places outside the folder. The install's report names the same three. All three are in your home folder. Your home folder is the folder named for you under `C:\Users`.

1. The defaults file: `.cope/defaults.json` in your home folder. It holds the settings every new project starts from, and the full paths of the programs and tools found on your machine.
2. The command file: `.claude/commands/cope.md` in your home folder. This is what is expected to make `/cope` work in every folder.
3. The plugin's entry in Claude Code. A plugin is an add-on for Claude Code. COPE's plugin is named `cope`, and it is what is expected to start the Gate in each session. Claude Code is expected to keep its plugins in files of its own, in the `.claude` folder of your home folder. The install program does not write those files itself. It adds the plugin through Claude Code's own plugin commands, and changes your Claude Code settings in no other way.

Inside the folder it writes one file, `plugin/.mcp.json`, which tells the plugin where the Gate is.

Two more things you may notice:

- **Copies.** When the install replaces a defaults file or a command file that was already there, it first keeps a copy beside the file. The copy's name is the file's name followed by `.replaced-` and the date, for example `defaults.json.replaced-2026-01-31`. The install never removes these copies. They stay until you delete them.
- **A folder made and removed.** To try the Gate, the install makes an empty folder in the system's temp folder, starts the Gate in it for a moment, and removes the folder again. Nothing is left there.

Later, when you use COPE, the Gate keeps a list of the projects it has been started on. It is the file `projects.json`, beside the defaults file, in the `.cope` folder of your home folder. Installing does not write it.

### Taking COPE off your machine

There is no program that removes COPE. You can undo the install by hand. Do the steps in this order.

1. Close every Claude Code session.
2. Open a terminal and take the plugin out of Claude Code:

   ```
   claude plugin uninstall cope@cope --scope user
   ```

   It should end without an error.
3. Take out the place the plugin was added from. Claude Code calls this place a marketplace:

   ```
   claude plugin marketplace remove cope --scope user
   ```

   It should end without an error.
4. Delete `.cope/defaults.json` in your home folder. Delete `projects.json` beside it too, if you do not want the list of projects kept.
5. Delete `.claude/commands/cope.md` in your home folder.
6. Delete any copies beside those two files. Their names hold `.replaced-`.
7. Delete the folder `.claude/plugins/cache/cope` in your home folder, if it is there. Claude Code was seen to leave its own copy of a plugin behind in such a folder.
8. Delete the folder you cloned.

The two commands in steps 2 and 3, and the folder of step 7, are Claude Code's own. They were seen to work for a plugin added for one project only. COPE's plugin is added for you in every project, which is what `--scope user` means, and that case has not been tried yet: the trial of the install shows it.

## What is known not to work

1. **COPE runs on Windows only,** with Claude Code as the program that runs its helpers. No other has been tried.
2. **Clone, build and install have not been tried on a machine that never had COPE.** They were tried on 7 December 2026 on the machine COPE is made on, which already had COPE: what the public repo holds was cloned into a new folder, the build step built the Gate there, and the look found every program and every piece of the folder. The install itself was not run on that clone, because that machine has COPE installed from another folder.
3. **Files that a command writes do not land with a ticket.** Only what a builder writes through the Gate's own tools is committed. Where a ticket's command makes files the project needs, such as copied pictures or a lock file, commit them yourself after the final merge.
4. **Two tickets that change the same files cannot be built side by side.** The second one's landing is refused. Have them built one after the other.
5. **A plan may not come out as "agreed".** The planner's critic and amender can end with objections still open, and you then choose whether to take the plan.
6. **For TypeScript, the Gate reads what a file uses and not the types it declares.** Names reached through a `tsconfig` path alias are counted as outside the project.
7. **Nothing clears a ticket's worktree when it closes.** They are under `.cope/worktrees` in the project and can grow large. Delete them when the work has been merged.
8. **The Gate and any working Runners end when Claude closes.** A Runner is one of COPE's helpers, at work on one task. Close the Claude Code session COPE was started in, and the work that was under way stops.
9. **A Runner cannot ask a question.** It has no way to put one to you while it works.
10. **There is no stop command.** COPE is stopped by closing the Claude Code session it was started in.
11. **A fix round cannot resume a builder from an earlier sitting.** A fix round sends a builder back to mend what a check found in its work. A builder that was at work when Claude closed is not taken up again when COPE is next started.

## What else the folder holds

You do not need any of this to use COPE. It is here so that you can see how COPE is made and check it yourself.

| Folder or file | What it is |
|---|---|
| `README.md` | This page |
| `CLAUDE.md` | The short note Claude reads when you open the folder |
| `.claude-plugin/marketplace.json` | The marketplace file. It tells Claude Code that this folder holds one plugin, `cope`, and where |
| `LICENSE` | The licence, as at the end of this page |
| `build.ps1` | The build step |
| `bin/cope-gate.exe` | The Gate, once the build step has made it. It is not there before |
| `plugin` | COPE's plugin for Claude Code |
| `playbooks` | The instructions COPE gives each of its helpers |
| `workbooks` | What COPE knows about kinds of work, such as a programming language |
| `tools` | Small tools, among them the two that check the map |
| `defaults.template.json` | The settings your defaults file is made from |
| `map` | COPE's own map |
| `gate` | What the Gate is built from |

### COPE's own map

COPE describes every project as a map: a set of short text files, called cards, that say what the project's parts are, how they connect, and what a person does with them. The folder holds COPE's own map, the one COPE itself was built from. It is in the `map` folder. Start with `map/index.md`.

Two commands check the map. Run each in a terminal opened in the folder you cloned. Neither changes anything.

The first checks that the cards are OKF. OKF is the name of the form the cards are written in.

```
python tools/okf/check.py map
```

It should print a count of the cards, and end with the line `Conforms to OKF 0.2.`

The second is the map page's build. It reads the whole map, draws it as a page, checks that every story on the map can be walked from card to card, and then throws the page away.

```
node tools/map-page/try-build.mjs map
```

It should print the line `Every story walks: no problems.` It may print a list of notes after that line. Notes are not faults.

## Licence

COPE is the work of Matthew Scofield and is released under the MIT licence. The licence is given here in full, because it must go with every copy.

```
MIT License

Copyright (c) 2026 Matthew Scofield

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
