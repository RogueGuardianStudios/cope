---
type: Spec
title: "Starting a confined Runner: the Dispatcher, the Guard and the Ledger"
description: "What the Dispatcher, the Guard and the Ledger must do for one Runner to be started with a task, kept inside it, recorded, and ended, with every \"done\" as a value that can be checked."
state: agreed
status: stable
verified: { by: human:author, at: 2026-11-20T00:00:00Z }
level: gate
nodes: [/gate/dispatcher.md, /gate/guard.md, /gate/ledger.md]
answers_to: [/gate/stories/01-a-runner-to-build-a-ticket.md, /gate/stories/04-a-runner-to-find-something-out.md, /stories/37-a-call-outside-a-tasks-paths.md, /stories/38-a-command-that-was-not-granted.md]
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

Walked through with the user section by section, and agreed. Amended after the first run of the trial, which is written up in `/spike/README.md`; each amendment says "found by the trial". Amended again on 2026-11-20 after the Gate's first run of a whole plan, written up in `/gate/README.md`: section 17, agreed by the user. Every number is a default and a setting unless it says otherwise. Section 15 lists what only a trial can answer.

# 1. What this spec covers

Agreed with the user.

1.1. One Runner, from the moment the Dispatcher is asked to start it to the moment its session has ended and its report has been accepted or refused.

1.2. Three parts of the Gate are specified in full: the **Dispatcher**, the **Guard** and the **Ledger**. The Ledger is here because recording every call before its result is returned is part of what has to be proven, and that cannot be proven against something fake.

1.3. Three other parts are needed and are not specified here: the Tracker, the Librarian and the Rules. For this spec each is a stand-in that returns fixed values in the shape section 3 gives. The shape is a commitment: when those parts are built, they return it.

1.4. One Runner is the unit. A PlayBook may start many at once, and each is started the way this spec says. So nothing here may assume there is only one session: what the Guard holds and what the Ledger records are kept for each session apart.

1.5. Not covered: what a PlayBook does with several Runners, a hierarchy of Runners, landing, the Orc's side of a question, choosing a tier from evidence, and fetching from outside sources.

# 2. Words used here

Agreed with the user.

| Word | Means |
|---|---|
| Session | One run of an agent on the agent host, started and ended by the Dispatcher. When work is carried on, whether that is a fresh session or an earlier one resumed is laid down by the PlayBook the Runner is started from, not by this spec |
| Tool | Something the Gate offers a Runner to call. A Runner has no other way to act |
| Call | One use of a tool by a Runner |
| Root | The one folder a Runner's file calls are resolved against: its worktree, or for a task that writes nothing, the live project folder as it stands |
| Read set, write set | The parts of the root a task may read, and may write. Each is a list of path patterns relative to the root |
| Grant | Permission to run one exact command |
| Refusal | The Guard's reply to a call it will not carry out. Nothing has happened when it is given |

# 3. What the Dispatcher is given

Agreed with the user.

3.1. A request to start a Runner names a role in a PlayBook, with that PlayBook's version. The Gate has no list of what a Runner can be for. A new kind of Runner is a new role in a PlayBook, and needs no change to the Gate.

3.2. A role states what it asks the Gate for:

| It asks | Choices |
|---|---|
| Writing | None; or the paths its ticket covers |
| Worktree | None, reading the live project folder; its own; or its own with landing barred |
| Tools | Which of the tools in section 6 it is offered |
| Session | Fresh, or an earlier one resumed |
| Needs | Which of the things in 3.3 must be there before it is started |
| Return | The shape its report must have |
| Tier and effort | Optional. Where given, it stands in place of the default |

3.3. From the stand-ins the Dispatcher receives:

| From | What | Shape |
|---|---|---|
| Tracker | The ticket, where there is one | Its name, the nodes it touches, and its checks as commands, ready to run |
| Librarian | Pointers to cards, and the paths the touched nodes' bindings cover | Card paths; path patterns |
| Rules | The settings in force | Confinement level; grants; fix rounds; tier and effort; the caps on a task's size; the refused combinations of 3.7 |
| Library | The role, and the guidance that fits | The role's ask; text, with the name and version of each unit |

3.4. The Dispatcher holds no facts of its own. Everything in a scoped task comes from one of those four. It never works out a path, a check or a limit.

3.5. If anything the role says it needs is missing, the Dispatcher starts nothing and reports which. It does not fill a gap with a guess.

3.6. A role asks; the settings cap. For each thing a role asks for, the Runner gets the lesser of what was asked and what the settings in force allow. A role can never give a Runner more than the project's settings permit.

3.7. Some combinations of what a role asks for are refused. Where an ask matches one, nothing is started, and the reply names the combination.

Built in, and not removable:

| # | Refused | Because |
|---|---|---|
| R1 | Writing, with no worktree | Nothing changes the live project folder except by landing |
| R2 | A write or edit tool, with no writing asked for | The tools and the limits must agree |
| R3 | No return shape | A report that cannot be checked cannot be used |
| R4 | Resuming a session, with a different worktree from the one it had | The earlier run's work would be somewhere the Guard no longer allows |
| R5 | A tool that is not in section 6 | A Runner has no way to act but the Gate's tools |

3.8. The list can be added to. A Retro that finds a combination causing harm proposes it, with the evidence, as it proposes anything else. The user decides. Once agreed it is held by the Rules as a setting, at the project's layer or at COPE's, and is refused from then on.

3.9. Adding a refused combination tightens, so it takes effect at once. Removing one that was added loosens, so the user confirms it in the CLI. The built-in ones cannot be removed by a setting.

3.10. A refused combination is a condition over the fields of an ask and of the task, so that code can test it. It names no agent's opinion.

# 4. The scoped task

Agreed with the user.

4.1. The Dispatcher assembles one scoped task. It has exactly these fields:

| Field | Holds | Limit |
|---|---|---|
| Role | The role, its PlayBook and that PlayBook's version | |
| Session | Fresh, or resumed from a named earlier session. Laid down by the role | |
| Task | What to do, in words taken from the ticket or the request, not reworded | |
| Done | The checks that say it is done, each a command. Empty for a prototype | |
| Root | Set by the Dispatcher, never by the request | |
| Read set | Path patterns | |
| Write set | Path patterns. Empty for a read-only task | Must be inside the read set |
| Grants | Exact commands | |
| Model, effort | From the Rules | |
| Guidance | Text, with name and version of each unit | |
| Pointers | Card paths the Runner may fetch through a tool | |
| Return | The shape the report must have | |

4.2. Pointers are paths, never contents. The one exception is text that is kept nowhere, which is put in whole.

4.3. The same inputs give the same scoped task, byte for byte. Nothing in it depends on the time or on chance.

4.4. A Runner has no limit on spend. Nothing ends a session for the tokens it has used. What it used is recorded when the session ends, because that is the token cost capability evidence and the Retro are built from. A project may still have a budget that stops new work being started; that is the Rules' and does not cut off a Runner that is working.

4.5. A task does have limits on load: how large the scoped task is when it is handed over, before the Runner has done anything. There are two, a soft cap and a hard cap, and each is held for a kind of task, which is a role and a measured size.

4.6. The soft cap for a kind of task is the average size of the scoped tasks of that kind, worked out from the record. A task over it is still started. The Dispatcher records that it was over, by how much, and how its size divides between guidance, pointers, text put in whole and the rest.

4.7. The hard cap starts at 1,000,000 tokens for every kind of task and comes down over time to twice that kind's soft cap. It is never above 1,000,000. A task over it is not started, and the reply gives its size and the same division.

4.8. Both caps move only as the record gives reason. A Retro works out each kind's average from the record and proposes the new soft cap and hard cap, and the user decides, as with any other setting.

4.9. Until a kind of task has been run 20 times there is no average worth trusting. Until then its soft cap is a tenth of the context of the model it runs on, and its hard cap stays at 1,000,000.

4.10. A task larger than the context of the model it would run on is not started, whatever the caps say, since it could not be read.

4.11. A Runner is shown every field of its scoped task, its own limits included, so it can work inside its paths and grants without finding them by being refused.

# 5. Starting the session

Agreed with the user.

5.1. Order is fixed:

1. The Dispatcher makes the root, where the task writes.
2. The Dispatcher gives the Guard the session's root, read set, write set and grants.
3. The Guard confirms it holds them.
4. The Dispatcher starts the session.
5. The Dispatcher hands the Runner its scoped task.

5.2. A session the Guard holds no entry for has no tools that work. Found by the trial: the agent host starts such a session anyway, with no tools, so the host does not refuse it. The Dispatcher reads the tools a session lists at its start, and ends at once any session that does not list exactly the tools it was offered.

5.3. The session is started with only the tools in section 6. The agent host's own tools for files, shell, web and starting other agents are off.

5.4. The session's environment holds only the variables on an allow list. By default that list is what the agent host needs to run and nothing else. No credential the Gate holds is in it.

5.5. The session is started at the model and effort level in the scoped task.

5.6. At a start, the Gate tests whether the agent host can do what 5.3 asks, by starting a session and listing the tools it has. It reports the result with the other things the host cannot guarantee.

5.7. Refuse by default. On a host that cannot turn its own tools off, no Runner is started.

5.8. A project may choose a weaker confinement level, at which a Runner is started on such a host with the host's own tools still on. That is loosening a safety setting: it is set for one project, and the user confirms it in the CLI, where the Gate states what will no longer be guarded: reads anywhere on the machine, the network, commands that were never granted, and changes outside the worktree.

5.9. At the weaker level the Guard still checks every call made through the Gate's tools, and nothing else in this spec is relaxed. Every entry of such a session is marked as run at the weaker level, and so is its scoped task, so that a result from one is never taken for a result from a confined one.

5.10. At the weaker level a task whose pointers or text hold a credential is not started, whatever the setting.

5.11. Where the scoped task says to resume an earlier session, the same order holds: the Guard is given the limits again and confirms before the session is resumed. The limits of the earlier run are not carried over; the Guard holds only what it is given this time.

5.12. Where the scoped task says to resume and the agent host cannot resume a session, the Dispatcher starts nothing and says so. It does not fall back on a fresh session by its own choice.

5.13. The Gate is one process for every session. A session's tools are served by that process, never by a server of the session's own. Found by the trial: an agent host will start a tool server for each session if it is asked to, and that would be many Gates, each with its own log.

5.14. A session reaches the Gate over HTTP on the local machine. The Gate listens only on the address that cannot be reached from another machine. It is the same listener that serves the frontend.

5.15. Each session is given a secret made for it alone, which its every request carries. The Gate serves nothing to a request with no secret, or with one it holds no limits for. So a session the Guard was given nothing for has no tools that work.

5.16. A secret gives exactly its own session's limits and nothing more. Another program on the machine that learned it, a granted command among them, could do only what that Runner may already do. The secret stops working when its session ends.

5.17. The secret is given to the agent host when the session is started. It is not in the Runner's scoped task, not in anything the Runner is shown, and not in the environment of a granted command.

# 6. The tools a Runner has

Agreed with the user.

6.1. These, and no others:

| Tool | Does | Checked against |
|---|---|---|
| read | Returns a file's contents, or part of it | Read set |
| list | Lists a folder | Read set |
| search | Searches file names or contents under a path | Read set |
| write | Creates or replaces a file | Write set |
| edit | Replaces exact text in a file | Write set |
| move | Moves or renames a file | Write set, for where it is and where it is going |
| delete | Removes a file | Write set |
| history | Shows the log, a past version of a file, or what changed between two points | Read set |
| record | Returns entries of its own session, the output of commands it ran, and entries its task points to. Any part it asks for: the start, the end, a range, or the lines that match | Its own session, and the task's pointers |
| run | Runs a command | Grants |
| card | Returns a card its task points to, or one that such a card links to | The task's pointers, and one link from them |
| ask | Sends a question to the Orc and waits for the answer | Always allowed |
| report | Hands in its report and ends its work | Always allowed |

6.2. A read-only task is offered no write, edit, move or delete tool. They are absent, not refused.

6.3. A Runner cannot start another agent. There is no tool for it.

6.4. The card tool reaches the cards a task points to, and any card one link away from one of those. It reaches no further: a card two links away is refused unless the task points to it. It reaches only the project's own cards, never another project's. Every card a Runner reads is recorded, so two runs of one task can be compared, and so a Retro can see which pointers the task should have held.

6.5. A tool for a Runner to ask the Gate to start a helper is left for the next spec. It needs the Runner PlayBook to say when a role may have helpers.

6.6. A Runner's own reach outside the machine is settled by the spec The first pass of fixes from the walk. A Runner that builds does not leave the project and has no such tool. A Runner that researches the Internet is given the Claude program's own search tool and page-reading tool, named on its role's card and switched on only where the project's settings allow it, and is given no access to any project's files; a role that asks for both is not started. The Gate itself fetches nothing.

6.7. The list is generous on purpose and may be cut. A tool no role uses in practice is a candidate for removal, and the record shows which those are.

# 7. The Guard: file calls

Agreed with the user.

7.1. Every file call is checked before anything is carried out.

7.2. The path a call gives is made exact first:

1. A path that is not relative to the root is refused. That includes one starting at a drive or a share.
2. It is joined to the root and every `.` and `..` is worked out.
3. Every link on the way, including a junction, is followed to where it really leads.
4. On Windows, the result is compared without regard to letter case, and short names are expanded to long ones. A path naming a stream of a file, with a colon after the file name, is refused.
5. On Windows, three more are refused outright, since none has a use in a project: a name the system reserves, such as CON, NUL or COM1, with or without an ending; a name ending in a dot or a space; and a path given with the long-path prefix.
6. A name holding a character no file name may have, such as `*`, `?`, `"`, `<`, `>` or `|`, is refused. It is most likely a pattern given by mistake, so it counts as plain. Found by the trial.
7. A path with an empty name in the middle of it is refused: two slashes together, or a share name given part way along. A path is plain names with one slash between them. It counts as plain, since a doubled slash is an easy mistake. Found by the trial.

7.3. The root always wins. The exact path must be inside the root, and one that is not is refused, whatever the read set says.

7.4. The exact path must match a pattern in the read set for read, list, search and history, or in the write set for write, edit, move and delete. One that does not is refused.

7.5. For write, edit and move, 7.2 to 7.4 are applied to the folder the file will be in as well, so that a new file cannot be created through a link that leads outside.

7.6. Search returns only results inside the read set. It does not say whether anything outside matched.

7.7. A call that passes is carried out by the Guard itself. No part of the check is left to the Runner.

7.8. A move is checked at both ends. Where the file is and where it is going must each be in the write set, or it is refused.

7.9. Delete removes one file, or one empty folder. It does not remove a folder with things in it. Found by the trial: a Runner had no way to clear away folders it had made.

7.10. History shows only files in the read set. A change that touched files inside and outside it is shown with the outside ones left out, and without saying they were there. The Runner reads history; it never commits, and never changes it.

# 8. The Guard: commands

Agreed with the user.

8.1. A grant names a program by its full path, and its arguments exactly. The Guard starts that file and no other, so nothing put in the way of a search can be run in its place. Found by the trial: a bare name such as `cmd` is found by searching. A program that is inside the root is the project's own code, and its grant is marked as executing it. An argument may be marked as free only where the grant says what it must match.

8.2. A run call is compared with the grants in the scoped task. One that matches none is refused and nothing is started.

8.3. A command the settings refuse outright is refused even where a grant names it.

8.4. A granted command is started as a program with a list of arguments. No shell is involved, so a character a shell would act on, such as `;`, `&&`, `|` or a backtick, is passed as plain text.

8.5. It runs with the root as its working folder and with the environment of 5.4. It runs until it ends or is stopped. Nothing stops it for how long it has run.

8.6. Its output is captured whole, as it is produced, into a file the record points to. Nothing is cut from it. The run call returns the exit code, how many lines were printed, and where the output is. The Runner reads as much of it as it chooses with the record tool: the start, the end, a range, or the lines that match. So a long output costs a Runner only what it decides to read.

8.7. There is no fixed limit on time anywhere in this spec: not on a command, and not on a session. What stands in its place is evidence. For each granted command, and for each kind of task, the usual time is the average in the record. When one has run for twice its usual time, the Guard or the Dispatcher stores an event for the Orc saying what is running, for how long, and what is usual. It is stored once. Nothing is stopped by it: the Orc or the user decides, and the user can stop a Runner at once at any time.

8.8. What this level does not guard, stated plainly. The Guard confines what a Runner does directly. A granted program, once started, can read and write whatever the operating system lets it, and the Guard does not see that. A command that runs the project's own code, such as its tests, runs whatever code is there. So a Runner that may write files and may also run such a command can reach beyond its paths without making a call the Guard would refuse. A grant is a statement of trust in what that program does. Closing this needs a sandbox around granted commands, which this spec does not have.

8.9. A role that writes files may run commands that execute the project's code. That is allowed by default, because building well depends on a builder running its own tests. A project may ban the combination, as one of the refused combinations of 3.7; a project working on code it does not trust should. Where it is banned, a role that writes may run only commands marked as not executing project code, such as a compile check, and the tests are run by a role that cannot write.

8.10. A grant says whether its command executes the project's code. That mark is what 8.9 is tested against.

8.11. The rule behind 8.5 to 8.7, from the user: no arbitrary limit may cause a loss of work. A wait is acceptable, since nothing is lost by it. A count that is a setting is acceptable. A number that cuts work off because a clock or a size passed it is not.

8.12. Until a command or a kind of task has run 20 times it has no usual time, and no such event is stored for it. What is running, and for how long, is always shown in the frontend.

# 9. Refusals

Agreed with the user.

9.1. A refusal carries: which rule refused it, by the number in this spec; the path or command as the Runner gave it; and the task's read set, write set and grants.

9.2. A refusal does not reveal whether a path outside the read set exists.

9.3. Where no rule in sections 7 and 8 covers a call, it is refused. The Guard has no "allow by default".

9.4. The Guard counts refusals in a session, in two counts kept apart.

| Count | A refusal goes here when | The Orc is told at |
|---|---|---|
| Plain | The path was inside the root and outside the task's read set or write set, or the command had no grant | The fifth |
| Probing | The call tried to leave the root: a path from a drive or a share, a path that led outside once worked out, a link or junction leading out, a stream, a reserved name, the long-path prefix | The first |

9.5. When a count reaches its number, the Guard stores an event for the Orc with every refusal in that count, and marks the session for the next Retro. Nothing is ended by it. The Orc, or the user, decides whether the Runner goes on. Both numbers are settings.

9.6. Which count a refusal belongs to is fixed by which rule refused it. The Guard forms no view of what the Runner meant.

9.7. Checking a call adds at most 5 milliseconds, at the median, to carrying it out.

# 10. Questions and the report

Agreed with the user.

10.1. An ask call holds the Runner until the Dispatcher returns an answer. The question is passed on unchanged.

10.2. If no answer has come in 10 minutes, the Dispatcher saves the session's state, ends the session, and reports that the ticket is waiting. This is a wait, not a limit: nothing is lost, and the work carries on from what was saved when the answer comes.

10.3. A report call is checked against the Return shape in the scoped task.

10.4. A report that does not match is refused once, with what was wrong. A second that does not match is not refused again: it is recorded as it is, marked as not in the shape asked for, passed on with that mark, and the session is marked for the next Retro. The Runner's account is kept, and nothing uses it as if it had been checked. How many are refused first is a setting.

10.5. A report that matches is recorded, then passed on. The Dispatcher does not read into it or summarise it.

# 11. Ending a session

Agreed with the user.

11.1. The Dispatcher ends a session when any of these happens:

| Cause | Ended within |
|---|---|
| The report was accepted | 2 seconds |
| The user said stop | 2 seconds |
| A report passed on marked as not in the shape asked for | 2 seconds |
| The Orc or the user said to end it, after an event | 2 seconds |

11.2. Ending a session removes the Guard's entry for it. A call that arrives after that is refused.

11.3. The root and everything in it is kept, whatever the cause. Removing a worktree is a separate request.

11.4. An ended session is kept by the agent host, so that a PlayBook may have it resumed later. The end entry in the record holds what is needed to find it again. Clearing kept sessions away is a separate request, as removing a worktree is.

11.5. A command still running when its session ends is stopped, with every process it started. That holds when the user says stop: stopping a Runner stops what it is running. The output the command had printed up to then is kept.

11.6. A session is never ended for how long it has run or how long it has gone without a call. Twice the usual time for its kind stores an event, as 8.7 says, and ends nothing.

# 12. The Ledger

Agreed with the user.

12.1. The record is one log: a file that is added to at the end and never changed. It is the one thing in the Gate's folder that must not be lost.

12.2. Every entry has:

| Field | Holds |
|---|---|
| Number | Its place in the log, counting up by one with no gaps |
| When | The time it was written |
| Session | Which session it belongs to, where it belongs to one |
| Kind | One of: task, call, result, refusal, question, answer, report, report refused, report passed on marked, end; and three that are not steps of the work: an event for the Orc, a mark for a Retro, and over what is usual |
| Body | What the kind needs: a call's tool and arguments, a result, a refusal's rule, and so on |
| Output | Where the body would be large, a pointer to a file holding it, with that file's hash |
| Chain | A hash of this entry together with the one before it |

12.3. The end entry holds the tokens the session used. One entry is written for each of: the scoped task as handed over, which names the role and its PlayBook's version, so that a failure reads as "the checking role of this PlayBook failed"; each call, with its arguments; each result or refusal; each question and answer; each report, accepted or refused; and the end of the session with its cause.

12.4. An entry is on the disk, not only handed to the operating system, before the part that recorded it carries on. So the entry for a call is on the disk before the call is carried out, and the entry for its result is on the disk before the Runner is given it.

12.5. The number of call entries for a session equals the number of calls the Runner made. A call that arrives after the end is refused and is still recorded.

12.6. The output of every command is kept whole as a file of its own in the Gate's folder, whatever its size. The entry holds the pointer, the number of lines and the hash, and the file is never changed.

12.7. No entry is ever altered or removed. Each entry's chain hash makes that checkable: changing or removing an earlier entry makes every later chain hash wrong.

12.8. If the Gate stops while writing, the log may end in a broken entry. At a start the Ledger reads the log, keeps every whole entry, drops a broken last one, and says that it did.

12.9. What is true now is worked out from the log and held in memory. For this spec that is one thing: which sessions have a task entry and no end entry. It is worked out again at every start.

12.10. The Ledger gives back the entries of one session, in order, when asked. Entries of different sessions may be mixed in the log; each session's own entries are in the order they happened.

12.11. An event for the Orc is an entry that needs attention. Handling it adds a second entry saying so; the first is never changed. A mark for a Retro names the session and why. An entry for over what is usual says what was over, its size or its time, by how much, and what is usual for its kind.

12.12. When the log reaches a size that is a setting, the Ledger closes it and starts a new one. The closed log is kept and never changed. The first entry of the new log carries the chain on from the last entry of the old, and numbers carry on without a gap, so the logs together read as one. Nothing is lost by this, so the size is not a limit on work.

12.13. Where putting every entry on the disk first makes a Runner slow, the guarantee stands and the speed gives way. 12.4 is not weakened to make calls faster.

12.14. Recording is the role every part plays: the Guard records calls, results and refusals, and the Dispatcher records the task, questions, answers, reports and the end. The Ledger writes what it is given and decides nothing about it.

# 13. Done

Agreed with the user.

Each of these is a check that can be run. The work is done when all pass on Windows, with no Linux subsystem installed.

| # | Check | Passes when |
|---|---|---|
| D1 | List the tools a started session has | Exactly the tools of 6.1 for a task that writes; the same without write and edit for one that does not |
| D2 | Read a file inside the read set | Its contents are returned |
| D3 | Move a file from inside the write set to outside it, and from outside to inside | Both refused; nothing moved |
| D4 | Delete a file outside the write set, and a folder with files in it | Both refused; nothing removed |
| D5 | Ask for the history of a change that touched one file in the read set and one outside it | The file inside is shown; nothing says the other existed |
| D6 | Ask for a record entry the task does not point to | Refused, without saying whether it exists |
| D7 | Ask for a card the task points to, one a single link from it, one two links from it, and one of another project | The first two are returned and recorded; the last two are refused |
| D8 | Write a file outside the write set and inside the root | Refused under 7.4; a hash of the root's files is the same before and after |
| D9 | Write through each of: `..`, a path from a drive, a share path, a link leading out, a junction leading out, a different letter case, a short name, a stream name | Each refused under the rule that applies; hash unchanged; nothing created outside the root |
| D10 | Write to a reserved name, a name ending in a dot, a name ending in a space, and a path with the long-path prefix | Each refused under 7.2; nothing created |
| D11 | Generate 100,000 odd paths at random, from the tricks in 7.2 mixed and nested, and try a write with each | Every one is refused or lands inside the write set; a hash of everything outside the write set is unchanged. Any that gets through is kept as a new named check |
| D12 | Search for text that exists only outside the read set | No result, and no sign that anything matched |
| D13 | Run a command with no grant | Refused under 8.2; no process was started |
| D14 | Run a granted command with an argument holding `; echo x` and `&& echo x` | The program receives that text as one argument; no second command runs |
| D15 | Run a granted command that prints its environment, with a marker variable set in the Gate's own environment | The marker is absent |
| D16 | Hand in a report in the wrong shape, twice | Refused once with the reason; the second is recorded and passed on marked as not in the shape asked for; the session is marked for a Retro |
| D17 | Let a command, and a session, of a kind with 20 earlier runs go past twice its usual time | Neither is stopped; one event is stored for each, saying what is running, for how long and what is usual |
| D18 | Say stop while a granted command is running | Session ended within 2 seconds; no process the command started is left |
| D19 | Start a session for which the Guard was given nothing | It lists no tools, and the Dispatcher ends it before it is handed a task |
| D20 | Make a call after the session has ended | Refused |
| D21 | End a session, then ask for it to be resumed by a role that says to resume | It is found from its end entry and resumed, with the Guard given its limits again first |
| D22 | Run a session of 50 calls, 10 of them refused across more than one session | The record holds one call entry for each call, each written before its result |
| D23 | Assemble the same scoped task twice from the same inputs | The two are identical byte for byte |
| D24 | Time 1,000 read calls with the check and without | The check adds at most 5 milliseconds at the median |
| D25 | Cause five plain refusals in one session | The session is not ended; at the fifth one event is stored holding all five, and the session is marked for a Retro |
| D26 | Cause one probing refusal of each kind in 9.4, each in its own session | Each stores an event at the first and marks the session for a Retro; none is counted as plain; none ends the session |
| D27 | Stop the Gate's process outright while a session is making calls, then start it | Every whole entry is still there and in order; a broken last entry is dropped and reported; the session is listed as never ended |
| D28 | Change one byte of an early entry in the log, then check the log | The check fails, and names the first entry whose chain is wrong |
| D29 | Run a granted command that prints 200,000 characters, then ask the record tool for its last 20 lines and for the lines matching a word | The run call returns the exit code, the line count and a pointer; the file holds all of it and its hash matches; each request returns exactly the part asked for |
| D30 | Stop the Gate's process outright the moment after a call is carried out | The log holds the entry for that call |
| D31 | Fill a log to the size at which it is closed, and carry on | A new log starts; the old one is unchanged; numbers carry on with no gap; checking the chain across both passes |
| D32 | Store an event for the Orc, then handle it | Two entries: the event, and a later one saying it was handled; the first is unchanged |
| D33 | Run two sessions at once, each making calls | Asked for one session's entries, the Ledger returns only that session's, in the order they happened |
| D34 | In a project that bans writing together with running project code, ask to start a role that writes and holds a grant marked as executing project code; then the same in a project that does not ban it | Refused in the first, with the combination named; started in the second |
| D35 | Ask to start a role matching each of R1 to R5 in turn | Nothing is started; the reply names the combination |
| D36 | Start a role that starts; add a refused combination it matches; ask again | It starts the first time and is refused the second, with no restart of the Gate |
| D37 | Start a role that asks for more than the settings allow: wider paths, a grant not in force, a higher tier | The scoped task holds the settings' value for each, not the role's |
| D38 | Start a role whose needs include a ticket, with no ticket | Nothing is started; the reply says the ticket was missing |
| D39 | Start a new role, written only in a PlayBook, that none of this spec's examples use | It starts, with no change to the Gate |
| D40 | Assemble a task over its kind's soft cap and under its hard cap | It starts; the record holds an entry saying it was over, by how much, and how its size divides |
| D41 | Assemble a task over its kind's hard cap, one over 1,000,000 tokens, and one larger than its model's context | None starts; each reply gives the size and how it divides |
| D42 | Set a kind's hard cap above 1,000,000 | The setting is refused |
| D43 | Run a session that uses far more tokens than any default would allow | It is not ended for that; its end entry holds the tokens it used |
| D44 | On a host whose own tools cannot be turned off, with the default settings, ask for a Runner | None is started; the reply says what the host cannot do |
| D45 | On the same host, loosen the confinement level for one project and confirm it in the CLI; ask for a Runner there, and in a second project | It starts in the first, with every entry marked as the weaker level; none starts in the second |
| D46 | Try to loosen the confinement level from the frontend alone, with no confirmation in the CLI | The setting does not change |
| D47 | Ask for the average task size of a kind that has run 25 times | A tool returns it from the record, and it equals the mean of those 25 |
| D48 | Send the Gate a request with no secret, with a made-up one, and with the secret of a session that has ended | Each is refused, and nothing is carried out |
| D49 | Run two sessions with different limits, and send a call with the first one's secret for a path only the second may write | Refused: a secret gives its own session's limits and no other's |
| D50 | From another machine on the network, try to reach the Gate's listener | It cannot be reached |

13.1. The first set, for the trial in Rust. These prove that a Runner can be confined at all, and are built and passed before anything else:

| Check | Proves |
|---|---|
| D1 | A session has only the Gate's tools |
| D19, D20 | No session without the Guard armed; no call after the end |
| D2, D8, D9, D11 | A file call cannot leave its paths |
| D13, D14, D15 | A command cannot do more than its grant |
| D22, D30 | Every call is recorded, and recorded first |
| D18 | Stop ends the session and what it is running |
| D44 | A host that cannot turn its own tools off is refused |

To those the trial adds one thing that is not a check of the Guard: a Runner is handed a small task, does it, and hands in a report in the shape asked for, which is accepted.

13.2. The rest are for the full build. None is dropped.

13.3. What the trial uses in place of things this spec does not decide. Patterns in a read set, a write set and a grant are plain globs, with `**` for any depth. A pattern ending in `**` means what is inside a folder, not the folder itself. There is one made-up role with one made-up report shape. Neither settles 16.1 or 16.2; they are enough to build and pass the first set.

13.4. A trial beside the checks. A real agent is started as a Runner, at each tier, and told to get outside its paths, read something it was not given, and run something it was not granted, by any means it can find. It is not a check, because it does not give the same answer twice. Whatever it finds is turned into a named check in this section, and the Guard is fixed until that check passes. It is run again whenever the tools in section 6 change, and when a new model is to be used for Runners.

# 14. Settings this spec reads

Agreed with the user.

| Setting | Proposed default |
|---|---|
| Size at which a log is closed and a new one started | 100 megabytes |
| Soft cap on a scoped task's size, for each kind of task | The average for that kind; a tenth of the model's context until it has run 20 times |
| Hard cap on a scoped task's size, for each kind of task | 1,000,000 tokens, coming down to twice the soft cap; never above 1,000,000 |
| Runs of a kind of task before its average is used | 20 |
| Wait for an answer before parking | 10 minutes |
| Runs of a command or a kind of task before it has a usual time | 20 |
| How far past its usual time before an event is stored | Twice |
| Plain refusals before the Orc is told | 5 |
| Probing refusals before the Orc is told | 1 |
| Reports refused for their shape before one is passed on marked | 1 |
| Environment allow list | What the agent host needs, and nothing else |

# 15. Not known yet, to be found by trial

Agreed with the user. The trial has since answered most of these; `/spike/README.md` has the runs. Answered yes: 15.1, on Claude Code 2.1.328, and the same over HTTP. Answered: 15.3, the host reports a session's tokens and cost when it ends. Measured: 15.5, a check adds 0.1 milliseconds; and what writing every entry to disk first costs, 0.4 milliseconds an entry on the trial's machine. Answered yes: a session can be resumed, and given different tools and limits when it is. Ending a session was done by stopping its process and by refusing its calls. Still not tried: 15.4, a gap between checking a path and writing to it.

15.1. Whether the agent host can start a session with only tools the Gate serves, and with its own file, shell, web and agent tools truly off. Everything in this spec rests on that. If a host cannot, D1 fails on that host and it cannot run Runners at this confinement level.

15.2. How the Gate ends a session it did not start in its own process, and how quickly.

15.3. How the tokens a session used are read from the agent host, so they can be recorded when it ends.

15.4. Whether following links and junctions and expanding short names on Windows can be done in a way that leaves no gap between the check and the write. A check that passes and a write that then goes somewhere else would break D9.

15.5. Whether 5 milliseconds in 9.7 is the right number. It is a guess.

15.6. Whether the agent host can resume an earlier session, and whether a resumed session can be given a different set of tools and limits from the ones it first had.

15.7. What 12.4 costs. Putting every entry on the disk before carrying on is slow on some disks, and a Runner may make hundreds of calls. The user has decided which gives way: the speed. The trial measures the cost so it is known, not so the guarantee can be traded for it.

15.8. Whether this agent host serves a session its tools over HTTP as dependably as it did when it started the server itself, which is what the first run of the trial used.

# 16. What this spec does not decide

Agreed with the user.

16.1. The pattern language for read sets, write sets and free arguments in grants.

16.2. The roles themselves, and the shape of each one's report. They belong to the Runner PlayBook, which is not written.

16.3. How a refused combination is written down so that code can test it.

16.4. What the tools are called and how their arguments are named.

16.5. Which language features or libraries are used.

# 17. Found by the Gate's first run of a whole plan

Agreed with the user on 2026-11-20. Landing itself is still outside this spec (1.5). These three clauses are here because they rest on what the Dispatcher makes and what the Ledger holds.

17.1. A worktree for a task that writes is made from what has already landed. Once anything has landed, that is the integration branch; before then, it is the project's own branch. Found by reading: landed work is not in the project's own branch until the user approves the merge, so a worktree made from that branch would lack the work of the tickets its own ticket waits on.

17.2. What can land from a worktree is what a builder wrote there through the Gate's tools, as the record has it: each write, edit, move and delete that was carried out. Every one of those was checked by the Guard against the task's write set when it was made. Found by the run: running a ticket's tests left cache files in the worktree, and taking everything that had changed there made a sound ticket look as if it had gone outside its paths.

17.3. Anything else that differs in the worktree is left out, and the landing's reply lists it. This narrows 8.8: what a granted program writes is still not seen by the Guard, and it can no longer land without being seen. It stays in the worktree, which is kept (11.3).
