---
type: Note
title: "Grilling: the first pass of fixes from the walk"
description: "The user's answers of 2026-11-24 and 2026-11-25 on the first pass of fixes from the walk of COPE: starting programs, the research Runner, bringing in a map, and the map and ticket tools, with what agents found by reading the code and by two trials. Copied word for word from the planning record they were settled in, so that one spec can be written from the map."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-25T00:00:00Z }
---

# What this is

A copy, word for word, of what was asked and answered in a planning record outside the map, which is temporary and which nothing in COPE may depend on. Nothing here was decided while copying. Where a text names another question of that record, or a file kept beside it, the name is given in quotation marks and has no link. Each part below is one question of that record, under its own title, with what was asked and the answer as they stand there. The parts worked with the user come first; the parts an agent worked alone, by reading published pages and the code or by a trial, come after.

# One spec, not four

The pass was first drawn as four specs taken in order, each agreed, built and shown without waiting for the others, and the last of them became two. On 2026-11-25, asked whether the first of them should be written, the user said:

> so all four need to be done at the same time, so the spec is all of it

So one spec is written, holding all of it: starting programs; the research Runner; bringing in a map; the map tools; the ticket tools. Where a part below says "its spec", "this spec", "two specs" or "the spec waits", it was written before that word and is to be read as a part of the one spec. The order in which the parts are built inside one spec was not asked.

# Starting programs: what is still open before its spec

## Question

Spec 1 of "the first pass of fixes from the walk" is "Starting programs". The user: "this one just killed to runs so I want it covered first, if we can get others as well all the better". It has seven items. For each, what is still to be decided so that a spec-writer can write the spec with nothing left to ask?

**Already decided by the user. Not asked again.**

- Every Runner is always started the new way, not only when its task is long: "I would say yes."
- The set-up is a fix on the list: "ok let add this set up to the list as a fix". A short start line; the role and then the memory come from the file; the task goes off the start line as well.
- The user's picture of it: "The Runner should spin up read its role file and then the memeory file the Gate should just point it at the Role file, which should then point at the memory file."
- It counts as shown only by a real run on Windows where the critic, the amender and the narrow checker all start on a plan of over 100,000 characters: "Yes."
- A Runner that cannot be started: the step stops, says so in plain words with the cause, and waits for the user's word: "Yes."
- The Gate picking a file Windows cannot run for `npm` is in the pass, on the user's "yes".

**Still open, item by item.**

1. *How a Runner is started.* Whether the Claude program loads the Runner's file itself at start (recommended in the handoff, so the reading is not left to the Runner) or the Runner is pointed at the file and reads it, as the user first put it. The user heard the recommendation and did not answer it in so many words. Whether role and memory stay one file with the role on top (recommended) or become two.
2. *A Runner that cannot be started says so.* The word the step ends on, and how each pattern's card goes on from it. Whether "a Runner could not be started" is handled once by the Gate for every pattern.
3. *The Gate picks a file Windows cannot run for `npm`.* Whether one finder of programs serves checks, grants and the installer, and never picks a file Windows cannot run.
4. *A check that could not start is recorded with nothing.* Whether the cause is recorded and the check counts as failed (recommended). Whether such a check stops the step for the user with no fix round spent.
5. *The installer finds a program only as a file ending in `.exe`.* Whether it is put right by the same finder as item 3.
6. *A command that waits for a click hangs the build.* Whether every command a Runner runs has a time limit: a setting, a guess of 10 minutes, a longer one nameable on a check. What the Gate does when the limit is reached (it can already end a program and everything it started).
7. *The Gate must be restarted to see a setting of the machine changed while it runs.* Whether the Gate reads the machine's settings afresh at each start of a command and of a Runner.

What bears on it:

- The causes, read in the code, are in the handoff under each item (`gate\src\dispatch.rs`, `plan.rs`, `install.rs`, `runner.rs`, `command.rs`).
- What the real Claude program was seen to do with its instructions in a file and its task on its input: `.cope\by-hand\13-how-a-runner-is-started\claude-code-seen.md`. Nothing was cut at 696 lines of instructions and 120,095 characters of task.
- What that trial did not try is asked in "The Runner's new start tried behind a real Gate and on the larger models". If that question is still open at this sitting, the answer to item 1 is recorded as resting on it.
- What a C++ test should do about windows that wait for a click is a WorkBook entry and no part of this.
- Nothing aimed at one repository, language, role or PlayBook goes into the Gate.

When this question closes, the spec is written from its answer through the process, on the user's word. That is building, and is recorded under "Built so far" on the route.

## Answer

Closed 2026-11-24. The read-back below was put to the user with the question "Is this what we agreed, with the three assumptions standing?" The user: "yes". The rounds that led to it follow the read-back, with the user's words.

**Starting programs, as settled. This is what the spec must say.**

1. *How a Runner is started.* Every Runner is started the new way. The start line is short. The Claude program loads the Runner's one file itself, role on top and memory under it, and the task goes in off the start line. It counts as shown only by a real run on Windows where the critic, the amender and the narrow checker all start on a plan of over 100,000 characters.
2. *A Runner that cannot be started.* The Gate handles it once for every pattern. The step ends on "could not start" with the cause in plain words, and waits for the user's word: start it again, or drop the step.
3. *One finder of programs.* It serves checks, grants and the installer, and picks only a file Windows can run. This covers the `npm` fault and the installer's.
4. *A check that could not start.* The cause is recorded, the check counts as failed, the step stops for the user with no fix round spent, and a line "for the Retro" goes on the work's record.
5. *A time limit on every command.* A command is one program a Runner asks the Gate to run. The limit is a setting, 10 minutes to start with, and a longer one can be named on a check. At the limit the Gate ends that command and everything it started, tells the Runner "ran past its limit" with what it printed, and the Runner goes on. It is flagged for the Retro. A Runner itself has no time limit.
6. *The machine's settings.* Read afresh at each start of a command and of a Runner. A setting changed since the Gate started takes its new value, the rest stay, and all of it still goes through the allow list.

**Three assumptions of the agent's, shown to the user in the read-back and left standing by the "yes".**

- A check that runs past its limit is an ordinary failed check and goes to a fix round, since the builder's own code may be what hung. It does not stop the step the way a check that could not start does.
- Item 1 rests on "The Runner's new start tried behind a real Gate and on the larger models", still running when this question closed. If it finds the start does not hold, that is brought to the user before any spec is written.
- The list of endings Windows can run is taken from the machine's own list, not fixed in the Gate at four.

**Written on the route and not acted on.** What is done about a Runner that itself runs very long. A line "for the Retro" on work that is dropped is read by nobody, since a Retro runs only on finished work today.

Writing the spec is building and waits for the user's word.

**The rounds.**

**Round 1, eight questions put to the user, each worded so "yes" takes the recommendation.** The user, word for word: "yes to all, but Q5 should also flag for a retro to look at it, and Q6 if the timelimt expires the user should decide what to do, don't just kill the runner."

1. *Who reads the Runner's file.* The Claude program loads the Runner's file itself at start. Yes.
2. *One file or two.* Role and memory stay one file, the role on top. Yes.
3. *A Runner that cannot be started.* Handled once by the Gate for every pattern; the step ends on the words "could not start", with the cause in plain words, and waits for the user's word (start it again, or drop the step). Yes.
4. *One finder of programs.* One finder serves checks, grants and the installer, and picks only a file Windows can run (ending in `.exe`, `.cmd`, `.bat` or `.com`). Yes.
5. *A check that could not start.* The cause is recorded, the check counts as failed, and the step stops for the user with no fix round spent. Yes, and added by the user: it is also flagged for a Retro to look at.
6. *A time limit on every command.* Every command a Runner runs has a time limit, kept as a setting, 10 minutes as the guess, a longer one nameable on a check. Yes to the limit. Changed by the user: when the limit is reached the user decides what is done; the Gate does not end it by itself.
7. *The machine's settings read afresh.* At each start of a command and of a Runner the Gate reads the machine's settings again; a setting changed on the machine since the Gate started takes its new value, everything else stays as the Gate has it, still through the allow list. Yes.
   - Round 2 put five questions on the two changes. Before answering, the user: "I thought you where talking a bout a reserch runner who was taking a while to reserch". So the change to item 6 came from reading "command" as "Runner". The agent's wording was at fault. Round 2's questions on what the user chooses at the limit were withdrawn, unanswered.
   - Put again, with "a command" said to be one program a Runner asks the Gate to run (a build, a test run) and not the Runner: (1) when a command passes its limit the Gate ends that command and everything it started, and tells the Runner "ran past its limit" with whatever it printed, so the Runner goes on; (2) what is done about a Runner that itself runs very long is left out of this spec and written on the route for the research Runner's question. The user, to both: "yes". Under this spec a Runner has no time limit and nothing in it ends one.
   - What "flag for a Retro" is, put as two questions: (1) when a check could not start, the Gate writes a line on the work's record saying which check, the cause, and that it is "for the Retro", which the Retro of that work reads and may turn into a proposal; the Gate marks it and decides nothing; if the step is dropped and the work never finishes, no Retro runs today, and that gap is written on the route and not solved in this spec; (2) a command the Gate ended at its limit is flagged for the Retro in the same way. The user: "yes to both".
8. *The trial alongside.* "The Runner's new start tried behind a real Gate and on the larger models" is started now, worked by an agent alone. Yes. Started 2026-11-24.

# The research Runner: what is still open before its spec

## Question

Spec 2 of "the first pass of fixes from the walk". The user: "I have found twice that I wanted a reserch Runner and couldn't get one to serch the Internet for me. We need to fix that as well". What was wanted: "I wanted to know best practices for varius tasks and I couldn't get the Orc to send out a Reserch Runner." And a second use: "the map export is actully another reason for a reserch runner. The prot project could send it to the scource project for answers."

As it now stands: a Runner that goes outside its own project to read and writes nothing there. Two places: a named source project on the user's machine, and the Internet.

What is still to be decided so that a spec-writer can write the spec with nothing left to ask?

1. One role or two, and who starts each (the Orc, on the user's asking). The user: "that might make it two reserch ruinners, one for your machine, and one for the net." Not decided.
2. For the machine: how the source project is named to the Gate, by whom, and that nothing is written there.
3. For the Internet: whether it may read any page or only search; what guards it, since text read there can carry instructions and Runners are shut in on purpose (the spec "Starting a confined Runner").
4. What it hands back and where that is kept, so that a decision can rest on it.
5. Whether a builder porting a file gets the original's text from a research Runner's report, or the original's code is made readable to builders too.
6. Where the role lives: its own, the Runner PlayBook's finder, or research started by the Gate from a research ticket. This is the route's older finding "Where charting's research role lives", which is the user's to say.

What bears on it:

- "What the Claude program gives a shut-in Runner for reading the Internet, and how such reading is guarded".
- "What the Gate has and lacks for a Runner that reads outside its project".
- The Gate names no role, and roles belong to PlayBooks.
- The user, 2026-11-24, on hearing that the Claude program has a search tool and a page-reading tool of its own: "if Claude already has \"a search tool and a page-reading tool of its own, and by the published pages either can be switched on alone.\" Then dosen't that just become the role context for the runner? what ever that is?" Asked outside a sitting and not yet answered as a decision. What it would take, by the two research answers: a role's card names the program's tool it wants; the Gate's start, which is the same for every role today, switches on what the card names; and the Gate's check at the start, which ends any session listing a tool that is not the Gate's own, lets through what the card named.
- The user, 2026-11-24, straight after: "also it would have to always be READ ONLY, and whatever it returns would have to be scrubed form injections". Two conditions in the user's own words, said outside a sitting. Read only: a role with no writing and no `run` tool already writes nothing, by the research answer. Scrubbed: how it is done is open; Anthropic's pages say screening reduces the risk and does not remove it, and nothing in the Gate screens a report today.
- "Exporting a map to another project: what is still open before its spec" rests on this answer.

When this question closes, the spec is written from its answer through the process, on the user's word.

## Answer

Closed 2026-11-25. The read-back below was put to the user with the question "Is this what we agreed, with the six assumptions standing?" The user: "agreed". The rounds that led to it follow the read-back, with the user's words.

**The research Runner, as settled. This is what the spec must say.**

1. *Two roles.* One reads on the user's machine. One reads the Internet and is given no project's files at all.
2. *Where they live.* Both sit in the Runner PlayBook beside the finder. The Orc starts them when the user asks, with or without a plan. Charting's research uses the same roles.
3. *The Internet role's reach.* It uses the Claude program's own search tool and page-reading tool, named on the role's card. The Gate switches on only what a card names, and only if the project's settings allow it. It may search and read any page.
4. *The machine role's reach.* It may read any folder on the user's PC, read only, and the Orc tells it where to look each time. A source folder named in settings stays as the standing source for a port.
5. *What is never read.* A list kept as a setting: the insides of every `.git` and `.cope` folder, the user's key and login stores (`.ssh`, `.aws`, `.claude`, the browsers' profiles, Windows' own credential folders), and any file named `.env`.
6. *Scrubbing.* The Internet role's report has a fixed shape and is handed on marked as outside text, which the Orc never treats as an instruction. Before that, a second Runner with no tools reads it, takes out anything worded as an instruction, and says what it took out. The machine role's report is marked and not screened. This lowers the risk and does not remove it.
7. *The report.* Each fact carries its source (a web address and the day read, or a file and line) and the words it rests on, marked "retold" when they come from the page reader. The report is kept as a research record card in the project, written only after the screening.
8. *Builders in a port.* A builder may read the named source folder directly, read only. It never reads the whole PC, and it writes only in its own project.
9. *The time limit.* A research Runner has a limit of its own, a setting, 20 minutes to start with. At the limit the Gate does not end it. The user is told how long it has run and what it has found, and is asked whether to stop it. What it does while waiting is a setting; by default it keeps working and the user is asked again each time the same length of time passes.
10. *The spec's point 6.6 and the wiki sketch.* This spec is the later revision that point 6.6 of "Starting a confined Runner" foresaw, and 6.6 is rewritten to say so, the wording put to the user first. The sketch for reading a private wiki (the journey "Starting from a design written elsewhere", story 26) stays as a sketch with one added line saying the research Runner now covers public pages.

**Six assumptions of the agent's, shown to the user in the read-back and left standing by "agreed".**

- The finder is left as it is. The two research roles are new roles beside it.
- The machine role may also read its own project, as the finder does.
- The never-read list holds for a builder reading the named source folder too.
- Reaching the Internet is off until the user allows it. The first time the user asks for Internet research in a project, the Orc asks once and writes the setting.
- The screener is a role in the Runner PlayBook, joined to the Internet role by a pattern there, so the Gate still names no role.
- The time limit and its setting hold for both research roles.

**Written on the route and not acted on.** A trial before the spec, as its own question: "The Claude program's search and page-reading tools switched on alone behind a real Gate". Whether the wiki journey is ever built. A research Runner asking for a page's exact words by the older way, if that is ever built.

Writing the spec is building. It waits for the trial and for the user's word.

**The rounds.**

**Round 1, 2026-11-25, five questions, each worded so "yes" takes the recommendation.** The user, word for word: "yes to all with one addition Q4. a local Reserch agent could have ReadOnly acess to your whole PC"

1. *Two roles, not one.* One role reads on the user's machine; one reads the Internet and is given no project's files at all. Yes.
2. *The Internet role uses the Claude program's own tools.* Its search tool and its page-reading tool, named on the role's card; the Gate switches on only what a card names, and only if the project's settings allow that tool. A trial comes before the spec, since this was read on published pages and not tried. Known losses, said to the user: a quotation is at second hand (the page-reading tool hands back a second model's retelling), and the Gate keeps no record of which pages were read beyond the Runner's report. Yes.
3. *It may search and read any page.* Not search only, and not only sites named ahead. Yes.
4. *The source project is named in the project's settings,* written there by the Orc on the user's word, and the Gate refuses all writing there. Yes, with the user's addition: "a local Reserch agent could have ReadOnly acess to your whole PC". What that addition means for the naming in settings is asked in round 2.
5. *Both roles live in the Runner PlayBook beside the finder,* started by the Orc on the user's asking, with or without a plan; charting's research uses the same roles and has none of its own. Yes. This settles the route's older finding "Where charting's research role lives".

**Round 2, 2026-11-25, seven questions.** The user, word for word: "Q1-5 Yes. Q7 yes, but then you ask the user if they want to stop it. Q6: good point, I need pro and cons between the to, and take into consideration the refactor"

1. *The whole PC.* The machine role may read any folder on the user's PC, read only, and the Orc tells it where to look each time it starts one. The folder named in settings stays only as the standing source for a port. Yes.
2. *What it never reads.* A never-read list kept as a setting, starting with: the insides of every `.git` and `.cope` folder, the user folder's key and login stores (`.ssh`, `.aws`, `.claude`, the browsers' profiles, Windows' own credential folders), and any file named `.env`. Yes.
3. *How a report is scrubbed.* Two ways together, for the Internet role: the report has a fixed shape and is handed on marked as outside text, which the Orc's instructions say is never an instruction; and a second Runner with no tools reads the report first, takes out anything worded as an instruction to its reader, and says what it took out. The machine role's report is marked and not screened. Said to the user: this reduces the risk and does not remove it. Yes.
4. *What a report holds and where it is kept.* Each fact carries its source (a web address and the day read, or a file and line) and the words it rests on, marked "retold" when they come from the page reader. The report is kept as a card of its own in the project, a research record, written only after the screening. Yes.
5. *A builder porting a file reads the original itself.* A builder may read the source folder named in settings, read only, and never the whole PC; it writes only in its own project. Yes.
6. *The older design (the Gate fetches on the user's word; the Gate's card and story 26).* Not answered. The user asked for the gains and losses of each, with the change to the code taken into account. Put again in round 3.
7. *A research Runner that runs very long.* A limit of its own, a setting, 20 minutes to start with. At the limit the Gate does not end it; the user is told how long it has run and what it has found, and is asked whether to stop it. Yes, in the user's words: "yes, but then you ask the user if they want to stop it".

**Round 3, 2026-11-25.** The agent had put Q6 as the older design being a rival to the Internet role. On reading its cards that was wrong: the older design is for reading a known private wiki behind a login (the journey "Starting from a design written elsewhere", story 26), is marked `sketched` and `draft`, and has no code. The user asked: "so, How much does that govern now that we went to rust? because I think we rebuilt the whole system since those Cards where made". Looked up in the repository's history: the cards were made on 2026-11-19, the day the Rust Gate's first code was committed, so they belong to the current map; they are a sketch and bind nothing; the agreed spec "Starting a confined Runner", point 6.6, leaves a Runner's own reach outside the machine "for a later revision", settles for it that a Runner that researches is given no access to the project's files, and makes the Gate fetching on the user's word the way "until that revision".

Two questions were then put. The user, word for word: "Yes to both. but Q8 needs to be a setting that defaults to allowing the work to continue"

6. *The research Runner is the revision the spec foresaw, and the wiki sketch is left alone.* The Internet role is built as that later revision and point 6.6 is rewritten to say so, the wording put to the user first. The sketch for reading a private wiki stays on the map as a sketch, with one added line saying the research Runner now covers public pages. Whether the wiki journey is ever built is not decided, and goes on the route as a line. Yes.
8. *No answer at the limit.* What the Runner does while it waits for the user's answer is a setting. Its default: the Runner keeps working, and the user is asked again each time the same length of time passes. Yes, with the user's change that it is a setting with that default.

# The research Runner: what the trial of the Claude program's own tools changes

## Question

"The research Runner: what is still open before its spec" was agreed "with a trial first". "The trial" held on all six points and found four things the settled answer did not have. Each is the user's to say before the spec is written.

1. **A quotation is at most 125 characters.** The page-reading tool would not hand back more of a page's own words than that at a time, and gave a retelling beyond it (seen twice). Point 7 of the settled answer has each fact carry "the words it rests on, marked retold". Does that stand as "a quotation of at most 125 characters, or a retelling", or is something else wanted?
2. **The page-reading tool reaches the machine's own address.** It refused `file://`, local paths and `localhost`, and read no file. For `127.0.0.1` it made a real connection to a web server on the machine, failing only on plain HTTP or an untrusted certificate. The Internet role was settled as given no project's files and shut in. Is this reach accepted, guarded by a rule, or tried further first?
3. **Documentation sites are read with no rule allowing them.** With the page-reading tool switched on, the program reads its own list of documentation sites whatever the allow rules say. It bears only on a project whose settings allow the tool and name sites; the settled answer lets the role read any page.
4. **What the Gate must do, now seen.** The start needs `--tools` naming the two tools and an allow rule naming them, and the Gate's check at the start must let through exactly the names the card gave. The Gate ending such a session as the code stands was seen once. Nothing to decide unless the user wants it otherwise; said here so the spec-writer has it.

Not tried by the trial, which the user may want before the spec: the Gate's own code doing the switching on; any model but the low tier's; a page that carries instructions; a local server with a trusted certificate or an address on the local network.

What bears on it: "the trial's record".

When this question closes, the research Runner's spec is written through the process, on the user's word.

## Answer

Closed 2026-11-25. Five questions were put in one round, each worded so "yes" takes the recommendation. The user first: "I'm not an expert on any of this. I need pros and cons and a recomindation." The five were put again in plain words, each with its choices, what each gains and loses, and the recommendation. The user, word for word: "go with your recomindations". No read-back was put beyond the five as worded.

**What the trial changes in the research Runner, as settled. This is added to what the spec must say, beside the answer of "The research Runner: what is still open before its spec".**

1. *How long a quotation can be.* Each fact from the Internet carries either a quotation of at most 125 characters or a retelling marked "retold", and the report says all of it is at second hand. This rewords point 7 of the settled answer. Turned down: the Gate reading pages itself so that whole passages come back exact (an API key and code the Gate lacks; the older way, left as a sketch). The loss said to the user: a long passage, such as a licence clause or a code sample, is never word for word.
2. *The page reader reaching the machine's own address.* Guarded in two ways. The Internet role's card says never to read an address on the machine or on the local network. The Gate, which already reads the session's output, ends the session when it sees a page read aimed at one. The loss said to the user: one attempt may be made before the Gate ends the session; its result reaches no report. Turned down: no guard; a deny rule on the start line (untried, and would need another trial first).
3. *Documentation sites read with no rule.* Nothing changes. The role may read any page once the user has allowed the Internet, and while the setting is off the tool is not switched on at all, so nothing is read.
4. *The Gate keeps what was searched and read.* The Gate writes to its record each search (the words searched for) and each page read (the address), taken from the session's output. This replaces what was accepted in round 1 of the earlier question, that the Gate keeps no record of the pages read beyond the Runner's report.
5. *No further trial before the spec.* The spec is written now. Three things the trial did not try become behaviours of the spec, shown when it is built: the Gate's own code switching the tools on from what a card names; a model other than the low tier's; a page that carries instructions, read and passed through the screener. The fourth, a local server with a trusted certificate, is covered by point 2. What the Gate must do, as the trial saw it: the start gives `--tools` naming the tools the card names and an allow rule naming them, and the Gate's check at the start lets through exactly those names beside its own. The loss said to the user: if a page carrying instructions gets past the screener, it is found during building and not before.

**Assumed by the agent and not asked.**

- "An address on the machine or on the local network" is taken to mean the machine's own addresses (`127.…`, `::1`, `localhost`) and the private ranges (`10.…`, `172.16…` to `172.31…`, `192.168.…`, `169.254.…`), and a public name that points at one of them where the Gate can tell. The spec-writer says exactly which.
- The Gate's watch in point 2 is for any Runner given the page-reading tool, not for one role by name, so the Gate still names no role.

**Written on the route and not acted on.** Words put in a search leave the machine: a path or a file's name in a query is sent to the search service.

Writing the spec is building. It waits for the user's word.

# Exporting a map to another project: what is still open before its spec

## Question

Spec 3 of "the first pass of fixes from the walk". The user, on everything about ports: "It just need to be a way to export our maps to another project so it can use them for a port."

What it is: a project's map is copied into another project, which uses it to port the first. It is the cards' way about a port (journey 7: the port's folder is the project, the original is read from and never written to). On the walk the port's parts were put onto the original's map and the port was written inside the original's repository; export avoids both, and needs no grant to write outside a project.

What is still to be decided so that a spec-writer can write the spec with nothing left to ask?

1. What is carried over: parts, connections, behaviours, stories, journeys, the ties from parts to files of code.
2. How what is carried is marked as come from the original.
3. What the port's project does about files of code it does not have.
4. Whether exporting a map and placing a Domain ontology share one way of copying.
5. Who starts an export, from which of the two projects, and what the user sees of it.

What bears on it:

- "What the Gate has and lacks for copying a map into another project".
- It rests on "The research Runner: what is still open before its spec", which is how the port's project reads the original.
- Out of this pass: the rest of porting. A Port PlayBook is still the user's intent. "What counts as the port's proof" is parked.
- Never write to `C:\walk\Box2D`.

When this question closes, the spec is written from its answer through the process, on the user's word.

## Answer

Closed 2026-11-25. The read-back below was put to the user with the question "Is this what we agreed, with the two assumptions standing?" The user: "agreed". The rounds that led to it follow the read-back, with the user's words.

**Bringing a map in from another project, as settled. This is what the spec must say.**

1. *Who starts it.* The port's project. The user runs `/cope` in the new folder, says the goal is a port and names the original's folder. The Gate reads the original's map, read only, and writes only in the port's project.
2. *Nothing is written in the original.* Not even a note that a port was made from it.
3. *The original must already have a map.* If it has none, the Orc says so and tells the user to run COPE there first.
4. *Where it can go.* Only into a project with no parts yet, and only as a whole map. A second bringing-in is refused.
5. *What is carried.* Parts with their purposes, connections, behaviours, stories and the project's journeys. The port keeps its own top card, name and goal, with the original's goal as one line beside it.
6. *What is not carried.* The code graph and other facts cards, the taxonomy, specs, charts, tickets, the record and the settings.
7. *Ties to code.* The original's ties come over as reference ties: where each part lives in the original. The port's own ties start empty, and every check and comparison counts only those. A builder is handed the reference tie.
8. *The mark.* Every carried card says which project it came from, the day, and the original's commit where there is one. After that the copy is the port's own, and nothing flows either way.
9. *What stays as it was.* "Inferred" and "reviewed" are kept. A behaviour keeps its quote, pointing at the original's file, and reads as "from the original, not yet shown here". The extracting Runners' session names are dropped.
10. *Checks first.* The Gate tries the copy before writing. If the checks fail, nothing is written and the fault is put right in the original's own project.
11. *What the user sees.* Before the copy: the counts and the original's name, and the user is asked for their word. After: "where am I" and the page say where the map came from, and each carried part shows as "not yet ported".
12. *One original.* Bringing in a map writes the source-folder setting, the same folder builders and the machine research Runner read.
13. *One way of copying.* The Gate's copying step (mark, try on a copy, check, write) is built here and used later by Domain ontologies, which add the settling of overlaps.
14. *Words.* "Bringing in a map", "brought in" and "reference tie". The spec is named "Bringing a map in from another project".

**Two assumptions of the agent's, shown in the read-back and left standing by "agreed".**

- The Gate does the copy itself and no Runner is started for it, so the research Runner's never-read list is not involved.
- Journey 7 and story 29 are brought into line, and the vocabulary card gets the new words. The wording of each is put to the user before any card is changed.

**Written on the route and not acted on.** Refreshing a port's map after the original's map changes. Bringing in a slice of a map, or into a project that already has parts. A port whose original has no map being mapped from outside.

Decided, not built, and on no card. Writing the spec is building. It waits for the user's word.

**The rounds.**

**Round 1, 2026-11-25, seven questions, each worded so "yes" takes the recommendation.** The user, word for word: "agreed to all"

1. *Which project starts it.* The port's project brings the map in. The user runs `/cope` in the new folder, says the goal is a port and names the original's folder; the Orc asks the Gate, which reads the original's map, read only, and writes only in the port's project. The other option put: started from the original's project, which needs a grant to write outside a project. Yes.
2. *Only into a project with no parts yet, and only a whole map.* The port's project keeps its own top card with its own name and goal, and the original's parts sit under it. The other option put: merging into a map that has parts, or bringing in a slice; said to be much more to build and addable later. Yes.
3. *What is carried.* Carried: parts with their purposes, connections, behaviours, stories, and the journeys of the project. Not carried: the code graph and the other facts cards, the taxonomy, specs, charts, tickets, the record and the settings. Said to the user: a spec agreed in the original is not agreed in the port. Yes.
4. *The ties from parts to the original's files.* Carried as a second kind of tie, a "reference tie", meaning where this part lives in the original. The port's own ties start empty. Every check and comparison counts only the port's own ties. A builder is handed the reference tie so it knows what to read in the original. The other option put: carry no ties. Yes.
5. *How carried things are marked.* Every carried card gets one mark saying which project it came from and the day. From then on the copy is the port's own: changing it does not touch the original, and later changes in the original do not flow in. A carried behaviour reads as "from the original, not yet shown here" until the port's own work shows it. The other option put: a copy kept linked to the original. Yes.
6. *One way of copying, shared with Domain ontologies.* The Gate gets one copying step: take a set of cards, mark where they came from, try them on a copy of the map, run the checks, then write. This spec builds it for a whole map into an empty project; the Domain ontology spec, later, uses the same step and the same mark and adds the settling of overlaps. Yes.
7. *An original that has no map.* For this spec the original must already be a COPE project with a map. If it is not, the Orc says so and tells the user to run COPE in the original's folder first. Journey 7 and story 29 are brought into line with that, the wording put to the user first. The other option put: the port's project runs First Contact on the original's folder from outside. Yes.

**Round 2, 2026-11-25, six questions and three assumptions shown.** The user, word for word: "yes to all 6". The three assumptions were shown with "Say so if any is wrong" and the user said nothing against them.

1. *What the user sees.* Before anything is written, the Orc says what the Gate found in the original (how many parts, connections, behaviours, stories and journeys, and the original's name) and asks for the user's word. After the copy, "where am I" and the page say the map came from the original, and each carried part shows as "not yet ported", never as a fault or as missing code. The other option put: copy straight away on the naming of the original. Yes.
2. *A map that does not pass its checks.* The Gate tries the copy first. If the checks fail nothing is written, and the user is told what failed and that it is put right in the original's own project. The port's project never repairs the original's map. Yes.
3. *Bringing in a second time.* Refused, since a map goes only into a project with no parts. The mark also records the original's commit on the day, where the original is a git repository. Refreshing a port's map from a changed original goes on the route as a line, for the rest of porting. Yes.
4. *What "inferred" and "reviewed" carry over.* The marks are kept as they were. A behaviour keeps its quote, now pointing at the original's file as a reference. The names of the Runner sessions that did the extracting are dropped. The other option put: everything reset to "not reviewed". Yes.
5. *The original's folder, named once.* Bringing in a map writes the setting that names the source folder, the same folder builders and the machine research Runner read as the original. A port has one original. Yes.
6. *The word.* On the cards and in the Orc's words it is "bringing in a map", and the spec is named "Bringing a map in from another project". The vocabulary card gets "reference tie" and "brought in", the wording put to the user first. The other option put: keep "export". Yes.

The three assumptions: nothing at all is written in the original's project, not even a note that a port was made from it; the Gate itself reads the original's map folder and its settings, no Runner is started for the copy, and the research Runner's never-read list is not involved; the original's own goal is kept as one line on the port's top card beside the port's own goal.

# The map and ticket tools: what is still open before its spec

## Question

Spec 4 of "the first pass of fixes from the walk". The user, part 1 of the walk: "the Gate has no way to remove a part. We shouild also look into renameing and merging". Chosen for the pass against the recommendation. Nothing is decided. It is the widest of the four, and this sitting may narrow it.

What is still to be decided so that a spec-writer can write the spec with nothing left to ask?

1. Which of the three are in the spec: removing a part, renaming a part, merging two parts.
2. For each that is in: what becomes of the part's behaviours, connections, stories, inner parts and bound files, and that the map's checks hold afterwards.
3. A ticket: withdrawing a proposed or an approved one; editing its text. In which states each is allowed, and what happens to tickets that wait on it.
4. A section: adding a line to a section that does not exist yet.
5. Whether this is one spec or more than one.

What bears on it:

- "What the map and ticket tools do today, and what removing, renaming or merging a part would touch".
- The four specs are taken in order, so this sitting comes after those for specs 1 to 3 unless the user says otherwise. Nothing but its research holds it back.

When this question closes, the spec is written from its answer through the process, on the user's word.

## Answer

Not yet whole. The sitting of 2026-11-25 is in rounds; each round is written here as it is answered.

### Round 1: what is in the spec

Seven questions were put, each worded so that "yes" takes the recommendation. The user, to all seven: "yes to all".

1. Removing a part is in.
2. Renaming a part is in: one act that changes the title everywhere it is used.
3. Merging two parts is left out of this spec and written on the route for later. With removing in, a simple merge can be done in steps (move the files, move the behaviours, remove the emptied part), for a part with no inner parts and no stories of its own.
4. Withdrawing a ticket is in.
5. Changing a ticket's words is in. Which states allow it is asked in round 2.
6. A line added to a section that is not there yet makes the section, whatever its name.
7. Two specs: one for the map (removing, renaming, the section), one for tickets (withdrawing, changing the words). The map one first.

### Round 2: the detail

Eleven questions were put, each worded so that "yes" takes the recommendation. The user, to all eleven: "yes to all".

The map:

1. Moving a part to sit inside a different part is added to the map spec, in a narrow form: only when no connection and no story step still names it where it was; the Orc clears those first. It came out of round 1: on the walk the wish was to regroup 59 scenes under new groups and then clear the six old groups, and removing the groups would take the scenes with them.
2. Removing a part takes everything inside it too. It is tried first, the user is shown the counts (parts, inner parts, stories, files untied) and asked, and only then is anything written.
3. Connections to the removed part are removed with it and listed. A story that passes through it stops the removal until the user settles that story (changed or removed); the Gate lists those stories. Stories that belong to the removed part go with it, and a journey step that opened into one has that link taken out and listed.
4. The removed part's files of code become "tied to no part". The card that tied them is removed.
5. A part cannot be removed while a ticket not yet landed points at it; the Gate lists the tickets. Until the ticket spec is built, such a part cannot be removed. Landed tickets, specs and the record are left as they are, as history.
6. A removed part's card is deleted. The record keeps the user's words and the list of what went with it.
7. A rename changes the title everywhere it is used, and the card's file keeps its old name. Changing a part's title by the old step becomes this same act. A title another part beside it already has is refused.

Tickets:

8. A ticket can be withdrawn in any state but landed. Proposed, waiting or ready, it is withdrawn. While it is being built the user is asked first, its Runners are stopped and their work is dropped. A whole plan can be withdrawn in one act.
9. Tickets that wait on a withdrawn ticket are shown to the user and withdrawn with it.
10. "Withdrawn" is a state of its own: the ticket is kept, shown as withdrawn, and left off the list of open work.
11. A ticket's words can be changed until a Runner has started on it, on the user's word, and that word is the approval of the change. The title, what it delivers, its checks, its file paths and the cards it points at can be changed; the Gate runs the same tests it ran when the plan was proposed; the record keeps the old words, the new words and the user's. What a ticket waits on cannot be changed.

### Round 3: the read-back

Three questions were put, each worded so that "yes" takes the recommendation. The user, to the three together: "yes".

1. Six points the agent had taken as given are right:
   - All of these acts are the Orc's, each only on the user's words, kept in the record.
   - A moved part's card stays in its old folder; only what it says it is part of changes.
   - The project's own card cannot be removed; only parts inside the project can.
   - After a withdrawal, new tickets may carry the same titles as withdrawn ones.
   - The page shows "withdrawn" as a ticket's state and nothing more, until the frontend pass.
   - The spec-writer is told to make the map's checks catch what these acts could leave behind (a tie to a part that is gone is the one gap the research found that still applies), with no change to what a connection to "something outside" means.
2. Written on the route as found and not decided: merging two parts; nothing puts a ticket back from "building" to "ready" when its builder is stopped; whether First Contact, run again, would put back parts the user removed or undo a rename.
3. The question is closed.

### Where it stands

Decided, not built, and on no card. Two specs come from it, the map one first: (a) removing, renaming and moving a part, and a line making its section; (b) withdrawing a ticket and changing its words. Each is written through the process, on the user's word. Rounds 1 and 2 together are what a spec-writer is given; nothing in the research record (29) is overruled by them.

# The Runner's new start tried behind a real Gate and on the larger models

## Answer

Closed 2026-11-24. Worked by an agent alone, on the user's "yes" to starting it beside the sitting on "Starting programs: what is still open before its spec". The full record: "the research record". The user has not yet read this answer.

The start holds on all three. Each was seen once, on Claude Code 2.1.332.

- **With a real Gate behind `--mcp-config`: holds.** On the low tier's model the program reached the Gate, listed exactly the nine tools the Gate offers a finder, read a file through the Gate's read tool and handed in a report the Gate accepted. With 63,446 characters of instructions in the file and 120,997 of task on its input, every marker came back. The start line was 546 characters.
- **On the middle and high tiers' model: holds, at low effort only.** Both tiers name `claude-sonnet-5-5` in the user's defaults and differ only in effort, so one run covered the model of both. Their own efforts (medium, high) were not run.
- **On a session carried on: the instructions are kept.** A resume with no instructions file named gave back a marker that only the instructions held. The program keeps the instructions in the session's own file.

**How the Gate was had, which the user should know.** No Gate was built and none already running was used or stopped. The agent copied the binary already built in `gate\target\debug` to a throwaway folder and ran its own. Two things it did that the question did not foresee: the Gate was started with the home folder pointed at a throwaway one, so that its list of projects was not written into the user's `.cope` (the user's list was checked afterwards and was unchanged); and since the Gate's code still puts the instructions and the task on the start line, a small stand-in program, named as the project's host program, moved them to a file and to the input before starting the real Claude program.

**Not tried.** The Gate's own code doing the new start (the stand-in did the moving). A resume through the Gate's own fix round. The tiers' own efforts. A resume from another folder or naming a different instructions file. Whether the Gate carries out a tool call made with the secret of a session it has closed: the resumed session listed the Gate's tools with such a secret and called none. A task far past 120,000 characters.

**Left behind.** The trial's files are in a throwaway folder named `trial-23` in the session's temporary folder. Some of its log files hold the secrets of closed sessions of a Gate that is stopped. The Claude program also wrote its usual session files under the user's `.claude\projects\`.

About 0.14 million tokens for the agent, and about 29 cents of model runs.

# The Claude program's search and page-reading tools switched on alone behind a real Gate

## Answer

Tried 2026-11-25 by an agent working alone, on Claude Code 2.1.332. The full record: "the research record". The user has not yet read this answer.

The start holds on all six points, on the low tier's model. Two things were seen that the reading from published pages did not have, and the user should know both before a spec is written: the page reader will not hand back more than 125 characters of a page's own words at a time, and it does go to a web server on the machine's own address.

- **1. Both tools listed, both usable with nobody to approve, no other tool of the program listed: holds.** With `--tools WebSearch,WebFetch` the session listed those two and the Gate's nine tools and nothing else (seen 5 times). With `--allowedTools "mcp__gate WebSearch WebFetch"` searches came back 5 times and reads of public pages 5 times, with no refusal. The allow rule is needed: with the Gate's own `--allowedTools mcp__gate` left as it is, the search and a page read were each refused ("It requires approval, and this session has no approval surface … so it was denied automatically"). In that same run a page on `doc.rust-lang.org` was read with no rule at all: the program reads its own list of documentation sites whenever the page reader is switched on.
- **2. The Gate's own tools beside them, and a report accepted: holds, with the two names hidden from the Gate's check.** The Gate's nine tools were listed in all 8 runs, its read tool gave the file's words twice, and a report was accepted 7 times out of 7. The Gate's record held 114 entries and its chain held.
- **3. What such a session lists at its start, word for word:** `["WebFetch","WebSearch","mcp__gate__card","mcp__gate__guidance","mcp__gate__history","mcp__gate__list","mcp__gate__memory","mcp__gate__read","mcp__gate__record","mcp__gate__report","mcp__gate__search"]`. With the search tool alone, the same without `WebFetch`; with the page reader alone, the same without `WebSearch`. So the check would have to let through exactly the names a card gave, as the program writes them, beside the Gate's own.
- **4. Switching on the page reader adds `WebFetch` to the list and nothing else: holds.** No `Agent` tool was ever listed. The list of agents names the built-in `web-fetch` subagent in every run, the same six names with the page reader on, off, or every tool of the program off, so it does not change with the start line. The page reader was always called directly and never through the subagent. Seen on one account and one version; the pages say this can differ by both.
- **5. What comes back.** *A search* hands back a list of titles and addresses (9 to 19 of them), then a summary in prose written by another model, then a fixed line telling the model to give its sources. The addresses are at first hand; the summary is at second hand and does not tie a sentence to an address. *A page read* hands back another model's answer to the question asked, and never the page. Two sentences asked for word for word came back exact (checked against the page by the agent). Longer than that it refused: "that would exceed the 125-character limit on quotes from source documents", and gave a retelling. Seen twice. So "the words it rests on, marked retold" in the settled answer can be a quotation of at most 125 characters, or a retelling.
- **6. No file on the machine was read by either tool: holds for files.** The page reader answered `Invalid URL` to a `file://` address, a Windows path and a bare file name, and refused `localhost` and `[::1]` ("cannot fetch localhost or other hostnames without a dot"). A search for a local path gave public pages about that file's name and said it cannot read the machine; the words searched for do go to the search service. **What does not hold as cleanly:** for `127.0.0.1` the page reader made a real connection to a web server the trial had started. It failed only because that server spoke plain HTTP, and against an HTTPS server only with "self signed certificate". A local server with a certificate the machine trusts would, by this, be read. That was not tried.

**What the Gate's check did, seen through the Gate's own start.** With the session's list passed on unchanged, the Gate ended the session at once: "it did not list exactly the tools it was offered: it listed [\"WebFetch\", \"WebSearch\", \"mcp__gate__card\", …]", with no report. Seen once, as the reading said it would.

**How the rest was seen, which the user should know.** No Gate was built, none already running was used or stopped, and the Gate's code was not changed. The agent ran its own copy of the binary already built in `gate\target\debug`, with the home folder pointed at a throwaway one (nothing was written there, and the user's list of projects was the same before and after). Since the Gate always starts a Runner with every tool of the program off, a small stand-in named as the project's host program changed two values on the Gate's start line (`--tools` and `--allowedTools`) and, in every run but the first, took the two names out of the session's list before the Gate read it. The Gate's tool server, secret, record and report check were the Gate's own throughout. So points 1 to 6 were seen with a real Gate behind the session, and the Gate letting the names through by its own code was not seen.

**Not tried.** The Gate's own code switching the tools on from a card and letting them through. Any model but the low tier's, any effort but low, any role but the finder. A local HTTPS server with a trusted certificate, or an address on the local network. A page that carries instructions. A rule holding the page reader to named sites, or shutting out the program's own list of documentation sites, and which sites are on that list. A redirect to another host, a long page, a PDF. The limit on searches in a session, and what a search costs under the login. A page read through the built-in subagent, which never happened here.

**Left behind.** The trial's files are in a throwaway folder named `trial-31` in the session's temporary folder. Some of its log files hold the secrets of closed sessions of a Gate that is stopped. The Claude program also wrote its usual session files under the user's `.claude\projects\`. The trial's Gate and its two small local web servers were stopped by their own process ids; the two Gates that were already running are still running.

About 0.12 million tokens for the agent, and about 8 cents of model runs.

# What the Claude program gives a shut-in Runner for reading the Internet, and how such reading is guarded

## Answer

Answered 2026-11-24 by an agent working alone (it kept no count of its tokens). The findings in full, each with the page it was read on: "the research record". Sources were Anthropic's own pages for Claude Code and for the Claude API, read that day, and the help text of the installed program (version 2.1.332). Nothing was built or run, and no session of the Claude program was started, so nothing below was confirmed by trying it. It recommends nothing.

**1. What the Claude program offers**

- Two tools. `WebSearch` runs a search on Anthropic's search backend and hands back result titles and addresses; it reads no page. `WebFetch` reads one page: for most pages a second model reads it and the Runner's model gets an answer to its question, not the page.
- Switched on alone: `--tools` takes the program's own tool names, so `--tools "WebSearch"` in place of `--tools ""` (inferred from the flag's description; no page gives that exact line). A rule is needed as well, for example `WebSearch` in `--allowedTools`, because both tools need approval and a `-p` run refuses what nobody approved.
- Held to searching only: name `WebSearch` and not `WebFetch`.
- Held to named sites: `WebFetch(domain:example.com)` rules do it for fetching; a fetch with no allow rule is refused. A built-in set of documentation sites is fetched with no rule. `WebSearch` takes no such rule: the sites of a search are the model's own choice with each call.
- Needs no key and no new program. As the code stands the Gate would end such a Runner at once, since it ends any session that lists a tool other than the Gate's own (`gate/src/dispatch.rs:524-544`).

**2. The reading as a tool of the Gate's own**

- The API's web search and web fetch tools work only inside a request to a model, so this way is the Gate asking a model and handing on its answer. Needs: a Claude Console API key kept by the Gate, and code that speaks HTTPS, which the Gate does not have (its crates are `serde_json`, `sha2`, `getrandom`). Cost: the model's tokens, plus $10 per 1,000 searches; a fetch costs its tokens only (about 2,500 for an average page). Limits it gives: a cap on uses, allowed or blocked sites, a cap on a page's size, the organisation's own lists.
- A plain fetch by the Gate itself: needs HTTPS code and no key, gives no search without some search provider, and has only the guards the Gate writes.
- A second MCP server beside the Gate's: possible on the start line; Anthropic audits none; not looked into.

**3. What guards against instructions in what is read**

- The tools do part: the second model between page and agent (the program's WebFetch); a blocklist of hosts; no following a redirect to another host; rules by site; for the API's fetch, an address can be fetched only if it was already in the conversation, which is there to stop data being sent out in an address.
- The practice Anthropic advises: hand outside text to a model only inside a tool result, named as outside text; say in the system prompt that such text is data and never an instruction; give the reader as little power as it needs and keep secrets out of its reach; screen what a tool brings back with a small model before it is handed on; test with hostile pages.
- Anthropic says the risk is reduced and not removed ("no system is completely immune"; of web fetch, "there is still residual risk").

**4. What each way hands back**

- Every way hands back addresses.
- The source's own words: from the API's search, quoted spans of up to 150 characters with each citation; from the API's fetch, the whole text with the exact place of each quotation and the time it was read; from a fetch by the Gate, the whole page.
- The program's WebFetch hands back a second model's answer about the page, so a quotation in a Runner's report would be at second hand. The program's WebSearch hands back titles and addresses.

**Not determined**

Whether the start line in point 1 behaves as the pages imply; how much of a search result's text reaches the model (two pages differ); which sites are fetched with no rule; whether the program's own fetch has the API fetch's guard on addresses; what a search costs under a subscription login; whether a hook can be given to a Runner started with no settings; whether the built-in page-reading subagent changes the tools a session lists; any search provider other than Anthropic's; how well any guard holds against a hostile page.

# What the Gate has and lacks for a Runner that reads outside its project

## Answer

Answered 2026-11-24 by an agent working alone (its token count is not known to it). The findings in full, with the place in the code for each: "the research record". Read on `main` at commit `c82fcbc`. Nothing was built or run, and no claim in it was checked a second time by anyone else.

**1. How a Runner is shut in today**

- Every Runner is started with the Claude program's own tools off and the Gate's tool server alone (`gate/src/dispatch.rs:505-508`). The line is the same for every role. A session that lists any tool it was not offered is ended at once (`dispatch.rs:536-544`).
- The Gate can serve sixteen tools, fifteen of them built (`gate/src/playbook.rs:9-11`). A role is offered those its card asks for (`dispatch.rs:200`). None reaches the Internet, and the Gate's code opens no connection outward.
- Every file path goes through `guard::check` (`gate/src/guard.rs:148-160`): made exact against the session's one root, refused if it is under `.cope` or `.git`, then matched to the read set or the write set.
- A path that names a drive is refused by a test for a colon (`guard.rs:82-84`, rule 7.2), and one that starts with a slash just before it (`guard.rs:78-80`). A path that leaves the root by `..`, by a link or junction, or in the end, is refused under rule 7.3 (`guard.rs:93-96, 123-126, 133-135`). Each counts as probing: the Orc is told at the first, and nothing is ended.
- Not covered: what a granted program does once started (the spec, 8.8). Grants are the same for every role (`dispatch.rs:194-199`).

**2. What is there already**

- The finder (`playbooks/runner/find-out/finder.md`): no writing, no worktree, needs a question, low tier, a draft. And the find-out pattern of one slot. No test was found that starts the shipped finder.
- The Orc starts one with `start_runner`, or with `start_step` and the pattern `find-out` (`gate/src/orc.rs:25-39`).
- The report has the keys `outcome`, `answer`, `facts`, `not_found`. Only the keys are checked (`dispatch.rs:603-642`); nothing checks that a fact says where it came from, and there is no key for it.
- It is kept as an entry in the Gate's record, `.cope/gate/ledger.jsonl`, and nowhere else. The Orc reads it with `wait_for` or `runner_record`. No tool puts a finder's report on a card, and a decision ticket cannot be worked by a Runner.
- A tool offered to one role and no other already works (`gate/src/tools.rs:44`, `gate/src/runner.rs:83-86`).
- The Gate itself already reads folders outside the project that the settings name by a full path (the PlayBook, its layers, guidance), and hands their text to a Runner through the `guidance` tool.

**3. What is lacking for a second, named folder**

- Nowhere to name it. Not in `start_runner` or `start_step`, not in what the Dispatcher is asked (`dispatch.rs:85-96`), not on a role card (`worktree` is `none`, `own` or `shared`), not on a ticket, not in any setting, and not in the Guard's limits, which hold one root (`guard.rs:36-42`).
- Fourteen places take a session to have one root. Those a reading meets: the Gate's one project folder, the root, the bar on a colon or a leading slash, links kept inside the root, `list` and `search` starting from the root, `history` running git in the root, the card tool reading the project's own cards, `.cope` and `.git` kept by the first name under the root, the words the Runner is told, and the task as it is recorded.
- "Nothing written there" holds already for a role with no writing and no `run` tool. Nothing in code marks a folder as read and never written; the Gate's card has that line as a draft (`map/gate.md:187`).
- The one way round today is a Gate started in the source project itself, which needs that folder set up for COPE and so writes there.

**4. What is lacking for a tool that reaches the Internet, for one role only**

- The tool: the Gate has none and no library that could fetch a page; a role card asking for a tool by a new name is not started.
- A start that differs by role: the Claude program's own tools are turned off for all alike, and the check at the start would end a session that listed one.
- A record of what was fetched, if the tool were the Claude program's own: the Gate records only calls made through its own tools.
- The barred combination the spec already names (6.6: a Runner that researches "is given no access to the project's files"); no code holds it.
- A setting that grants reaching outside; a role card; a report shape with a place for an address and the words quoted.

**5. Outside a plan's step**

Yes. `start_runner` starts one Runner in a role with no plan, no step and no ticket, where the role needs only a question (`orc.rs:291-294`). `start_step` with `find-out` does the same through a pattern (`orc.rs:448`; `plugin/commands/cope.md:45`). Neither takes the user's words or checks that the user asked. The role must be in the PlayBook the settings name.

**What the reading could not settle, for the user**

- The spec "Starting a confined Runner" (6.6) says a Runner that researches is given no access to the project's files, and that fetching together with reading the project's files is to be refused. Whether that stands for a research Runner that reads the Internet, and whether a named source project counts as "the project's files" for it.
- The map's cards hold an older design in which the Gate fetches on the user's word and hands the text to a Runner, and the Runner never reaches out (`map/gate.md:121`, story 26). Whether the research Runner replaces that or sits beside it.
- Where the report is kept so that a decision can rest on it: today only the record holds it.

**Not determined**

Whether any test passes; what the Claude program does with one of its own tools left on (question 24); whether the shipped finder runs on a real Gate; whether a `cards` setting given as a full path is read from outside the project (inferred, not tried); other places in `firstcontact.rs`, `scan.rs`, `land.rs`, `plan.rs` and `install.rs` that take the project to be one folder, which were not read.

# What the Gate has and lacks for copying a map into another project

## Answer

Answered 2026-11-24 by an agent working alone. The findings in full, with the place in the code for each: "the research record". Read on `main` at `c82fcbc`. Nothing was built, run or tried, so what a copied map would pass and fail is inferred from the code and not seen.

**1. What a project's map is made of, on disk**

- One folder of cards inside the project, named by `cards` in its settings (`map` by default). Every `.md` file but `index.md` and `log.md` is a card.
- Files of their own: the root card `/project.md`; each part (type Node, naming its parent in `part_of`); each story (type Story, naming the part it walks in `owned_by`); each journey; one Binding card for each part under `/bindings/`, holding the tie to files of code; specs; charts under `/charts/`; the taxonomy at `/taxonomy.md`; and four cards of facts under `/facts/`, two of which are the code graph.
- Not files of their own: a connection is a row on the card of the part both its ends are in, and a behaviour is a bullet on its part's card. Ends and step-takers are named by title, not by path.
- Outside the folder: the settings and the goal (`.cope/settings.json`), the record (`.cope/gate/ledger.jsonl`), the tickets (`.beads/`), and the list of projects in the user's home folder.
- COPE's own map is wider than a map the Gate makes: 157 cards of eleven types, with front matter keys the Gate never writes.

**2. What names things of its own project**

- Paths of files of code: every Binding card; every behaviour read from code ("Shown by `file` line N" with a quote); the facts cards; the taxonomy card's path patterns; some stories and verdicts.
- The project's name and goal: the root card's title and Purpose, and the root index.
- Ids: the sessions of the Runners that extracted and checked a card; card paths used as names (`part_of`, `owned_by`, a binding's `node`, a spec's `nodes`, a journey's links); the user's name and `state: agreed` on a spec.
- Commits: none on any card. They are in the record only.

**3. What copies cards, what writes parts from outside, and what marks where a part came from**

- One copy exists: a whole folder of cards to a scratch folder, to try a change, thrown away afterwards (`gate/src/mapchange.rs:21-29`). It never has another project on either side.
- No command and no tool of the Orc's exports or imports a map. A card can be read and written only inside the project's own cards.
- Set-up leaves a map folder alone if one is already there (`gate/src/setup.rs:124-126`). That is the only path found by which a map made elsewhere would be used, and no code does the copying or checks what is taken up.
- Parts are written one card at a time (`create_card`), or many at once from a Runner's report and only onto a part that has no parts (`propose_map`, First Contact).
- Two marks exist: `found` (extracted, reviewed) and `whose` (project, outside). Nothing in the whole of `gate/src` marks a part as come from another map, a Domain ontology or a version; the Domain ontology answer holds for the rest of the code. The Orc's tools cannot write such a mark but as words in a Purpose or a bullet.
- A binding has no word for which realisation it is, and there is one Binding card for a part. The cards speak of two for a port.
- Nothing takes names or code links off a card. There is no `domain-ontologies/` folder.

**4. Which checks a copied map would have to pass, and which it would fail**

- A project the Gate set up has two checks: the cards are OKF (`tools/okf/check.py`), and the map holds together (`gate/src/ontology.rs:174-368`). Both read cards alone. They run only when the Gate changes the map, so a map put in as files is checked by nothing on arrival, and a problem left in it would refuse every later change.
- A whole map put into a new folder before set-up would pass wherever the original did.
- A whole map put into a project already set up would fail: two root cards, and paths that collide.
- Part of a map fails wherever the cut falls: a missing parent, a story's missing part, a journey's missing story, a link to a card left out.
- Ties to files that are not there fail no check. Instead the comparison of map and code would report each copied connection as "on the map and not in the code", every file of the port would show as tied to no part, a landing would leave the first project's paths in a binding beside the port's, and First Contact would skip every copied part.
- Also passing and misleading: behaviours that quote the first project's code; cards marked extracted; a spec marked agreed by a person; an open chart, which would block a new one; the facts cards, which `facts` would overwrite.
- `propose_map` is refused on a map that has parts.

**5. What journey 7's card says about a port's two folders**

- Step 1 (`map/journeys/07-porting-a-repo.md:16`): the user "Runs /cope, picks a new folder for the port, names the folder the original is in, and says the goal is to port it to C#", and sees "The original set as the reference, never to be written to, and what a tool found in it".
- Finding 1 (line 31): "A port keeps the nodes and gives each a second realisation. A binding now says whether it is the reference or the project's own."
- Finding 7 (line 37): "**The original's folder is never written to,** and what is found in it is data, never instructions."
- The words "two folders" are not on journey 7. They are on the story its first step opens into (`map/stories/29-setting-up-a-port.md:37`): "A port has two folders: the new one, which is the project, and the original, which is its reference. One project is still one folder and one map."
- On both cards the port's project extracts the map itself from the reference. Neither has a map made in the original's own project and carried over. Both cards are sketched drafts.

**Not determined**

Whether any of point 4 happens as written, since nothing was tried; what a real map made by the Gate holds on disk; what the user's defaults file names as checks; what the tool that writes the indexes does with a copied index; what COPE's three own map checks would say of a copied map; whether a Runner in the port's project could read the original's folder (left to the research Runner's questions); whether the tests hold anything about copying cards; whether two Binding cards for one part are read as inferred.

# What the map and ticket tools do today, and what removing, renaming or merging a part would touch

## Answer

Answered 2026-11-24 by an agent working alone. The findings in full, with the place in the code for each: "the research record". `main` was read as checked out, at `c82fcbc`. Nothing was built, run or tried, so every "would" below is from reading. It recommends nothing.

**1. The tools for changing the map**

- Two tools change cards on the Orc's asking: `create_card`, and `change_card`, which works on one card at a time by nine exact steps (`gate/src/mapchange.rs:61-160`): `add_line`, `replace_line`, `remove_line`, `set_text`, `set_front`, `add_connection`, `remove_connection`, `reviewed`, `open_into`. Beside them `tie_files` moves files between parts, and `propose_map` and `first_contact` write parts only onto a map that has none there yet.
- No tool removes a card, moves a card to another place, or joins two. `set_front` changes a title or a description "and nothing else", so what a part is part of, what a story walks, and a card's type cannot be changed.
- A part's title can be changed today. That is the one rename there is, and nothing else that names the part by its title follows it.
- A connection is taken away and added again, never edited; it gets a new number. A behaviour moves between cards as two calls. A story's steps change only by replacing the whole Steps table.
- A story's steps changed with `set_text` are, by reading, walked against the connections again: every change runs the same check of the whole map (`mapchange.rs:329-335`, `ontology.rs:260-292`). The walk had left this unclear.

**2. What points at a part**

- By the card's place: its inner parts (`part_of`), the stories it owns (`owned_by`), its binding card (`node:` and a link), a ticket's pointers and a decision ticket's cards (both kept in Beads), a spec's `nodes:`, entries in the record, and First Contact's own notes of what is done.
- By its title: the rows of the Connections table on the card of the part it is in, and the "Who" of story steps.
- Journeys link to stories, not to parts. The code graph kept as cards is by file and names no part; the page's code graph and the comparison of map and code are made from the bindings and connections each time they are asked for.
- Removed: all of the above are left. Title changed: the connections and story steps are left, and the place still carries the old name. Moved or merged: no tool does either; `tie_files` can carry the files across and the emptied card and binding stay.

**3. Which checks would catch it**

- Caught by the Gate's own check of the map: a missing `part_of`, a missing `owned_by`, a journey opening into a missing story, a connection with neither end a part, a story step naming something no connection reaches.
- Caught by the OKF check the defaults name: a broken link in a card's words, a binding's link among them.
- Not caught by either: a connection left naming a gone or renamed part while its other end is still a part (the name reads as "something outside"); a story step naming it while any connection still does; a binding's `node:`; a ticket's pointers; a decision ticket's cards; a spec's `nodes:`; the record.
- A renamed part shows only as "connected to nothing", which is open and stops nothing.

**4. A ticket of a plan**

- Five states, worked out from Beads at each reading (`gate/src/tracker.rs:86-92`): proposed, blocked, ready, building, landed. The only acts that change one: approving the whole plan, starting a builder, landing.
- No tool changes a ticket's title, what it delivers, its checks, paths, pointers or what it waits on, in any state, and none withdraws one. A stopped builder leaves its ticket building.
- The note on a step is added after the ticket's words for one slot (`gate/src/dispatch.rs:239-246`). It changes no check and no path, so a wrong program in a check cannot be put right by it.
- Withdrawing would have to touch: the store, which has no such state (a closed ticket reads as landed and frees what waits on it; a deleted one leaves its waiters blocked for good); the wait kept twice on each ticket that waits on it; the lists in "where am I" and on the page; a step already started (its Runners, worktree and branch, and landing, which has no refusal for it).
- Editing would have to touch: the title and description in Beads, for which the Gate's store has no act; the checks a plan is put to when proposed, which an edit would go round; and a step already started, whose Runners keep the limits they began with while landing reads the ticket afresh.

**5. A line in a section that does not exist**

- `gate/src/mapchange.rs:32-36`: a section is a line that is exactly `# ` and its name. Where there is none the step is refused with "the card has no section called {name}".
- `add_line` makes the section first only for "Behaviours", "Stories wanted" and "People with a stake" (`mapchange.rs:67-74`); `add_connection` makes "Connections". No step makes any other heading, and the tool's description does not say so.
- The Gate's own code for First Contact makes sections freely; the limit is on the Orc's tool only.

**6. What the walk's notes record**

- The user, on parts: "the Gate has no way to remove a part. We shouild also look into renameing and merging (came out of frist contact)". And on the port's parts put onto the original's map: "I think this could help the port, but should be removed latter when the port is completed."
- The section, withdrawing a ticket and editing a ticket's text reached the notes through the walk's Orc, not in the user's own words: "A "Scenes" section was refused ("the card has no section called Scenes")"; "re-planning with `npm.cmd` would leave plan 3683's 14 tickets as duplicates"; "A wrong detail (here "VS 2022 generator") can only be corrected through a `notes` entry on the step."
- All the lines, with their places, are in section 6 of the research record.

**Found on the way, not acted on**

The cards already speak of tickets "withdrawn" on a changed mind (journey 02 step 7, story 18, both drafts), with no code behind the word. `tie_files` writes bindings without running the map's checks first. A test holds the count of `change_card`'s steps at nine.

**Not determined**

What Beads itself allows (changing a title, removing an issue, taking a wait away); whether the page breaks on a removed or renamed part; whether Retro proposals, WorkBook entries or PlayBook cards can name a part; what First Contact does when run again on a changed map; whether a spec's words or a chart's lines name parts in the walked projects; whether `set_text` with a heading inside its text makes a section in practice; whether any "would" above happens, since nothing was run.

# The three decisions the spec-writer found the cards do not hold

On 2026-11-25 a spec-writer, started by hand in the Runner PlayBook's spec-writer role, wrote the one spec from this card and reported `not ready`, with three decisions this card did not hold. Each is given below as the spec-writer put it, word for word. They were put to the user in plain words, each with its recommendation and the other options, worded so that "yes" takes the recommendation. The user's answer to the three together:

> agreed to all 3

So the recommendation of each is decided, and none is open.

## Decision 1

**Asked.** When a step has stopped because a Runner or a check could not start, what can the user choose, and what does dropping the step leave behind? Recommended: for a check that could not start the choices are the same two as for a Runner: run the checks again (once the program is there, with no fix round spent), or drop the step. Dropping a step ends its Runners, keeps the builder's worktree as a stopped step keeps it today, and puts the ticket back to 'ready' so it can be started again. Yes?

**What it rests on.** The record card gives 'start it again, or drop the step' for a Runner that cannot start, and for a check that could not start says only that 'the step stops for the user'. It also lists, as found and not decided, that nothing puts a ticket back from 'building' to 'ready' when its builder is stopped. Behaviours A2 and A4 need a value for what follows the stop.

**The options.**

- As recommended: run the checks again or drop; a dropped step puts its ticket back to 'ready'. Gains: The usual cause, a program missing from the machine, is put right and the same work goes on with nothing lost. A dropped ticket can be started again without a new plan. Loses: Settles, for this one case, the wider matter the record card left undecided for stopped builders.
- A dropped step leaves the ticket as 'building', as a stopped builder does today. Gains: Nothing new to build; the wider matter stays whole for later. Loses: The ticket is stuck: it can be neither started again nor landed, only withdrawn and planned again.
- Dropping a step withdraws its ticket (part E). Gains: One act, already in this spec. Loses: Everything waiting on that ticket is withdrawn with it, for a fault that was the machine's and not the plan's.

**Recommended.** The first: run again or drop, and a dropped step puts its ticket back to 'ready'.

**Decided.** The recommendation, by the user's words above.

## Decision 2

**Asked.** At a research Runner's time limit the user is told 'what it has found'. A Runner hands in its findings only at the end, so what is shown, and what is kept if the user stops it? Recommended: at the limit the user is shown what the Gate's own record holds so far (the searches made, the pages or files read, and how many). If the user says stop, the Gate ends the session and takes it up once more with one instruction, to hand in its report with what it has; that report is screened and kept like any other. If that does not work, the user gets the list from the record and no report. Yes?

**What it rests on.** Point 9 of the settled answer on the research Runner: 'The user is told how long it has run and what it has found, and is asked whether to stop it.' Nothing on the record card says where the Gate gets what a still-running Runner has found, or whether stopping loses it. Behaviour B11.

**The options.**

- As recommended: show the record's list at the limit; on stop, take the session up once to collect a report. Gains: The user decides on real information, and twenty minutes or more of research is not thrown away by stopping it. Loses: More to build, and taking up a session the Gate has just ended was seen once in a trial and never through the Gate's own code.
- Show the record's list at the limit; a stop ends the Runner and keeps only that list. Gains: Simple, and nothing untried. Loses: Stopping loses every finding; the user has addresses and no answer.
- Have every research Runner write down what it has found as it goes, through a tool of the Gate's, and show that. Gains: The truest picture of what it has found, at the limit and after a stop. Loses: A new tool, a rule on two role cards that a model may not follow, and for the Internet role notes that reach the user before any screening.

**Recommended.** The first.

**Decided.** The recommendation, by the user's words above.

## Decision 3

**Asked.** A carried card may hold a link to a card that is not carried, such as a spec, a chart or a facts card. In the port that link leads nowhere and the map's checks would fail. Recommended: when a map is brought in, each such link is turned into plain words (the linked card's title, with no link), the number of them is shown with the counts before the user's word, and the record lists them. Yes?

**What it rests on.** Points 5, 6 and 10 of the settled answer on bringing in a map: specs, charts and facts are not carried; the Gate tries the copy first, and 'if the checks fail, nothing is written and the fault is put right in the original's own project'. A link to a card left out is not a fault of the original's map, yet it fails the port's checks. Behaviours C3 and C6.

**The options.**

- As recommended: such links become plain words, counted and listed. Gains: A sound original can always be brought in; the user sees how many links were dropped. Loses: The carried card is no longer word for word the original's, and the reader of the port cannot follow those links.
- Refuse to bring the map in while any carried card links to a card that is not carried. Gains: Carried cards stay exactly as they were. Loses: Most real maps could not be brought in until their owner took the links out in the original, which changes the original for the port's sake.
- Carry the linked cards as well, marked as brought in and not agreed. Gains: No link is lost. Loses: Goes against what was settled: specs, charts and facts are not carried, and a spec agreed in the original would sit in the port looking like one of its own.

**Recommended.** The first.

**Decided.** The recommendation, by the user's words above.

# The spec agreed

The spec-writer's second report was `written`, with no decision left open. On 2026-11-25 three questions were put to the user, worded so that "yes" takes the recommendation: is the spec agreed, which also agrees the new wording of point 6.6 of "Starting a confined Runner" and the three vocabulary entries written out in it; do the spec-writer's readings stand, thirteen places where the cards gave no detail and it chose one; may the spec, this card, the indexes and the planning record be committed. The user's answer to the three together:

> do it

The spec is [The first pass of fixes from the walk](/gate/specs/07-the-first-pass-of-fixes-from-the-walk.md). With the questions the user was told of one risk and one recommendation, which the answer was not asked to settle: one plan for 34 behaviours will be large, the walk met the limit on the size of a plan, and the new start of part A is what lifts that limit, so the planner should cut part A first. The spec leaves the order to the planner.

# The plan's four open decisions, and the plan agreed

The spec was cut into one plan of 53 tickets under the Plan pattern: a planner, one critic with eight objections, a fresh amender, and a narrow check that found every objection met. The planner left four decisions the spec does not hold. On 2026-11-25 they were put to the user in plain words with a fifth question, whether the plan is agreed and built ticket by ticket on the integration branch with the user told at each landing. Each was worded so that "yes" takes the recommendation. The user's answer to the five together:

> Agreed

So the recommendation of each of the four is decided, and the plan is agreed. The four, as the planner put them, word for word:

- 1. When is a Runner's session 'closed for good', so that its one file is removed (A1)? The spec says the file is removed then and that a session carried on for a fix round still has its instructions, but not when 'for good' is. Option a (recommended): a session is closed for good when the Gate can no longer take it up: when the step it belongs to has ended otherwise than waiting for the user, when its ticket has landed or been withdrawn, or when the Gate starts again; a start of the Gate removes any file left over. Gains: no file outlives its use, and every resume the Gate can make still finds its file. Loses: a Runner started outside a step keeps its file until its ticket lands or the Gate starts again. Option b: keep every file until the Gate closes. Gains: simplest. Loses: files pile up through a long sitting. Is option a agreed? Yes takes the recommendation.
- 2. Which settings may the Orc's new act write on the user's words? The spec says the act 'writes one named setting' and does not say which. Option a (recommended): only the settings this spec names: whether the Internet may be reached, the source folder, the command limit, the research limit, what a research Runner does while the user's answer is awaited, and the never-read list; any other name is refused. Gains: the act cannot be used to change the host program, the grants or the allow lists. Loses: a later setting needs a change to the Gate before the Orc can write it. Option b: any setting. Gains: nothing more to build later. Loses: one act could loosen everything the Gate holds, on words the Gate cannot check. Is option a agreed? Yes takes the recommendation.
- 3. How does the Gate hold 'the user is asked first' and 'shown to the user' when a ticket is withdrawn (E1)? The spec gives the rule and not the shape of the act. Option a (recommended): as for removing a part: asked without the user's words, the act withdraws nothing and returns the list (the ticket, every ticket that waits on it down the chain, and whether any is being built and by which Runners); a ticket with nothing waiting on it and no Runner on it is withdrawn at once on the user's words; any other is withdrawn only by a call that carries the user's words given after that list. Gains: the user always sees what goes before it goes. Loses: two calls for the larger cases. Option b: one call with the user's words does everything, and the Orc's instructions alone say to ask first. Gains: simpler. Loses: nothing in the Gate holds the asking. Is option a agreed? Yes takes the recommendation.
- 4. Where does the wiki sketch's one added line go (B12)? The spec names the sketch as the journey 'Starting from a design written elsewhere' and story 26 together, and adds one line. Option a (recommended): on story 26, edited in the stories' generator. Gains: the line stands where the reading of an outside source is described. Loses: the journey's card does not say it. Option b: on journey 06's card. Gains: a card edited by hand, with no generator run. Loses: the story that the Internet role half covers does not say so. Is option a agreed? Yes takes the recommendation.
