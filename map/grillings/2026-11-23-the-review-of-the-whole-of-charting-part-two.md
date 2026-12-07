---
type: Note
title: "Grilling: what the review of the whole of charting's part two found, and what was decided"
description: "The findings of the review of the whole plan for part two of the charting spec, copied word for word from the reviewer's report, with what was decided about each on 2026-11-23 under the user's leave to decide what can be undone. Kept by hand until the Gate can record a review itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-23T00:00:00Z }
---

# What this is

Part two of [the charting spec](/gate/specs/05-charting.md) was built as six tickets, each built, checked and reviewed by different agents. With [part one](/grillings/2026-11-23-the-review-of-the-whole-of-charting-part-one.md) the whole spec is built. A reviewer of the whole then read part two as one piece. Its outcome: "the whole holds, with findings". Its summary, word for word:

> Part two hangs together. Read end to end in the code, a chart can be made, given tickets and lines, have a decision's line written at the close, be finished only when nothing is open or vague, drop out of 'where am I', and be followed by a second chart; no ticket's work blocks another's. The Orc's instructions name every tool the spec's work added, no 'cannot yet' is left that is no longer true, and nothing is said to be possible that is not. Nothing found must be fixed before the merge. The findings are places where the Orc is not told enough (finishing the chart before the spec, which tickets are the chart's, what cannot be corrected on a chart), a few edges in the chart's card, and what only real Beads and a real Orc can show. The two-Gates fault cannot be reached through the program: every way of starting a Gate takes the project's lock first. One thing outside the code matters most for the walk: the plugin's server setting points at a build made before this commit, on a main branch that does not hold this work.

The findings below are the reviewer's own words.

# What was decided, and by whom

The user had said, while part one was being built: "you can approve anything that is not reversable and not a git action to get the build through part two. I have approved the plan, and you keep stopping it be fore it is ready for me to look at." That was read as: what can be undone and is not a git action is decided for the user and shown to them afterwards. So the decisions here were taken for the user by the agent running the work, and are the user's to overrule.

- **Put right now, in one small fix ticket:** findings 2, 3, 4, 7 and 8. For each, what is done is what the reviewer said would put it right, taking the way that changes words in the Orc's instructions and not what the Gate refuses: for finding 2, the sentence in "Then the spec is written" (the Gate is not made to refuse a spec while a chart is open; that is left for the user to decide); for finding 7, the sentence in the instructions (the Gate's `finish_chart` is not changed). Finding 8 is a change in the Gate, as the reviewer gives it. If a planner finds one of these cannot be done as said, it is an open decision.
- **Left for later, each the user's to bring back:** findings 6, 9, 10 and 11.
- **Not a fault in the work:** finding 1 (the build the user starts is from before this work) is put right by the merge and a new build, on the user's word. Finding 5 (never tried against real Beads) was tried on 2026-11-23 in a throwaway project and held; what that trial found is below.

# The findings the fix ticket covers

### Finding 2

**What.** Nothing tells the Orc to have the chart finished before the spec is asked for, and the Gate does not hold a spec back while a chart is open. The chart's paragraph says to call finish_chart 'when the user says the charting is done'; the paragraph 'Then the spec is written' names neither the chart nor finish_chart. An Orc whose user never says 'done' in so many words can go straight to the spec-writer. The chart then stays open, 'where am I' goes on naming it, and the next make_chart (the next feature) is refused until someone calls finish_chart.

**Where.** plugin/commands/cope.md lines 33 and 38; playbooks/charting/method.md 'When the chart is finished'; gate/src/orc.rs (start_runner and keep_spec read no chart)

**Against the spec.** Behaviour 3, value 'no spec is asked for while a decision of the chart is open or a line stands under Not yet specified'; behaviour 14 point 11.

**How it is known.** Read the instructions top to bottom and the diff of orc.rs: no path from the spec step to finish_chart, and no check of the chart in the spec's tools.

**What would put it right, as the reviewer saw it.** One sentence in 'Then the spec is written': where a chart is open, ask the user whether the charting is done, call finish_chart with their words, and ask for the spec only once the Gate says finished. Whether the Gate should also refuse is the user's to decide.

### Finding 3

**What.** A decision ticket written during charting without for_chart belongs to no chart for good, and the chart can be finished while it is open. Two places invite it: the 'Decision tickets' paragraph comes before the chart's and tells the Orc to write a ticket with no word of for_chart; and the grilling method (handed whole) tells the Orc to write a ticket at the confirmation for each question still open, with nothing saying that inside a chart these are the chart's. There is no tool to attach a ticket to a chart afterwards, and nothing says so.

**Where.** plugin/commands/cope.md lines 37 and 38; playbooks/grilling/method.md lines 109 to 113; gate/src/decisions.rs write_for

**Against the spec.** Behaviour 7 ('a decision ticket the Orc writes for the open chart is written as belonging to it') and behaviour 9: the Gate does as specified, but the Orc is not led to it reliably.

**How it is known.** Read write_for and chart::finish: only tickets whose chart key is the chart's card count; read both texts for what they say of for_chart.

**What would put it right, as the reviewer saw it.** In the 'Decision tickets' paragraph: while a chart is open, every ticket written for that piece of planning, also one a grilling leaves open, is written with for_chart true. Say plainly that a ticket cannot be given to a chart after it is written.

### Finding 4

**What.** A chart cannot be corrected, and the Orc is not told. No tool changes a chart's name or destination, takes away or corrects a line under 'Out of scope' or 'Decisions so far', or drops a chart. change_card refuses with 'a chart is changed only through the Gate's own tools for a chart', which have no such act. A chart made in error can only be finished: close each of its tickets with the user's words, take away each vague line, call finish_chart.

**Where.** gate/src/chart.rs (remove_line acts on Not yet specified only); gate/src/orc.rs change_card; plugin/commands/cope.md line 38

**Against the spec.** None: dropping a chart and changing one are out of scope. The gap is that no plain fact tells the Orc, which behaviour 14 asks of the instructions in spirit.

**How it is known.** Read every public act of chart.rs and the list of tools.

**What would put it right, as the reviewer saw it.** Two sentences in the chart's paragraph: what cannot be changed once written, and how a chart made in error is ended.

### Finding 7

**What.** A line the Gate could not write at a close can no longer be put on once the chart is finished. finish_chart does not look at whether a line is missing, and add_chart_line acts only on the open chart. If the last decision's line was turned away and the Orc finishes before the user has said how it is to read, the chart is one line short for good.

**Where.** gate/src/chart.rs finish and add_line; plugin/commands/cope.md line 38

**Against the spec.** The spec's note 'a chart can be one line short ... until it is put right': there is then no way to put it right.

**How it is known.** Read finish (checks only open tickets and vague lines) and add_line (refuses with no chart open).

**What would put it right, as the reviewer saw it.** A sentence in the instructions: put a missing line on before finish_chart. Or have finish_chart name lines recorded as not written.

### Finding 8

**What.** An answer of one line that ends with a line break is written with '(the answer goes on: read the ticket)' though it does not go on. An Orc that passes the user's words with a trailing line break gets this on every close.

**Where.** gate/src/chart.rs first_line and line_of_a_close

**Against the spec.** Behaviour 8, value 'the answer as the ticket holds it, character for character', as settled for an answer of one line.

**How it is known.** Read first_line: 'more than one line' is any line break anywhere in the text.

**What would put it right, as the reviewer saw it.** Count an answer as more than one line only where a second piece that is not blank follows a line break.

# The findings left for later

### Finding 1

**What.** The build and the instructions the user would start are not this commit. The plugin's server setting names the main repository's gate/target/debug/cope-gate.exe, built 2026-11-23 08:26; this commit was made at 22:08. The main repository is on branch main at f8134f0, and its plugin/commands/cope.md does not name make_chart. Started as things stand, the walk would run without the chart, or with instructions and binary that do not match.

**Where.** plugin/.mcp.json in the integration worktree; the author's repository (main, f8134f0); gate/target/debug/cope-gate.exe

**Against the spec.** None: outside the spec. It decides whether the walk tries this work at all.

**How it is known.** Read .mcp.json; git rev-parse and branch in the main repository; grep for make_chart in its cope.md gave 0; the exe's date against the commit's date. I did not check which copy of cope.md the /cope command really loads.

**What would put it right, as the reviewer saw it.** Bring the integration branch into main (the user's final merge), build the Gate from it, and check that the cope.md that /cope loads is the new one, before the walk starts.

### Finding 5

**What.** Decision tickets of a chart have never been shown against real Beads. bd 1.3.1 is on this machine, and its help shows the flags the code uses (create --title, -d, --metadata, --silent; close --force, --reason; list --all --limit 0 --json). What the stand-in store cannot show: (1) whether the chart key inside metadata.cope comes back in 'bd list --all --json', since belonging to a chart, 'where am I' marking and finish_chart all read it from there; (2) whether close_reason comes back unchanged for an answer of several lines or with quotes; (3) whether bd changes or refuses a title (length, trimming), since the chart's line uses the title read back as the ticket's name; (4) what 'bd close --force' does to one that waits (its help says 'pinned issues or unsatisfied gates'); (5) the first 'bd init' in the walk's folder and how long each bd call takes, since each act on a ticket starts the program; (6) the five seconds for which the Gate keeps what Beads last said, which hides a change made to Beads outside the Gate from finish_chart. The chart's line itself is made from the answer as given to the Gate and not as read back from Beads, so the line cannot be wrong where Beads alters the answer.

**Where.** gate/src/tracker.rs: Beads::write_decision_of_chart, close_decision, kept, decision

**Against the spec.** The spec's note 'whether decision tickets work against real Beads' is still not found out; behaviours 7, 8, 9 and 10 are shown on the stand-in only.

**How it is known.** Read the Beads store's code; ran bd --version and three --help commands, nothing else. No test in the diff runs bd.

**What would put it right, as the reviewer saw it.** One trial by hand in a throwaway folder on a Gate with real Beads: make a chart, write two tickets for it with one waiting on the other, close one with an answer of two lines, call read_chart and finish_chart.

### Finding 6

**What.** The chart's card is read strictly by its bytes, and three things a person or an editor can do make the open chart vanish or stick. (1) Saved with Windows line ends, or with a byte-order mark: the front matter is no longer found, the card is no longer a chart to the Gate, 'where am I' names no chart, every chart tool says 'no chart is open', and make_chart is refused with 'there is already a card at /charts/chart-1.md, and it is not a chart'. Its open tickets still exist; closing one records 'the card at ... is not a chart' and no line. Nothing tells the Orc that a chart was there. (2) The empty line after '# Destination' removed, or the last line break of the file removed while 'Out of scope' is empty: the part is not found and adding a line fails with 'has no part called ...'. (3) A vague line written by hand without '- ' at the start of the line is not counted, so the chart can be finished with it standing. Git will not cause (1) on this machine: its system setting core.autocrlf is 'input'.

**Where.** gate/src/chart.rs: front, is_a_chart, charts, after_destination, part, lines_of, make

**Against the spec.** Behaviour 10 ('learns of the chart from the Gate') fails silently after such an edit. The spec is silent on hand edits.

**How it is known.** Read the functions and followed each case through; git config --show-origin for core.autocrlf.

**What would put it right, as the reviewer saw it.** Where a file under charts/ says 'type: Chart' but cannot be read as one, say so in 'where am I' and in the refusals, naming the card; or read line ends leniently as the general card reader does.

### Finding 9

**What.** A chart's card is numbered one more than the count of charts found. If a chart's file is deleted or made unreadable while a later one exists, the next number is taken, and make_chart is refused with words that say the card there 'is not a chart' when it is one. No chart can then be made until the files are put right by hand.

**Where.** gate/src/chart.rs make

**Against the spec.** Behaviour 5, 'once the first chart is finished, a second is made'. An edge only.

**How it is known.** Read make.

**What would put it right, as the reviewer saw it.** Take the first number not in use.

### Finding 10

**What.** The tests of 'a Gate started again' start the second Gate while the first is still alive, each with its own hold on the one record. The real program forbids this with its lock, so the tests show a state real use cannot reach, and they stay whole only because the first Gate writes nothing afterwards. This is where the builder and reviewer met the broken record.

**Where.** gate/tests/chart_decisions.rs second_gate; gate/tests/chart_finished.rs second_gate

**Against the spec.** Behaviours 7 and 10, 'on a second Gate started over the same project and store': shown, but not as a Gate started again after the first has ended.

**How it is known.** Read second_gate and gate/src/main.rs start.

**What would put it right, as the reviewer saw it.** Drop the first Gate before the second opens the record.

### Finding 11

**What.** The chart's paragraph of the instructions is not in the method's order. The close and the unwritten line come before the vague and ruled-out lines, and 'where am I' and read_chart sit in the middle. Everything is there and nothing contradicts; an Orc can follow it because the method gives the order.

**Where.** plugin/commands/cope.md line 38

**Against the spec.** Behaviour 14, 'nothing in them gives another order': it gives none, but five tickets' sentences stand in the order they landed.

**How it is known.** Read the paragraph against the method's ten points.

**What would put it right, as the reviewer saw it.** Reorder the paragraph: make; tickets with for_chart; vague lines and taking one away; ruled-out lines; the line at a close and what to do when it is not written; reading; finishing.

# The trial against real Beads (2026-11-23)

An agent drove a Gate built from this work as an Orc would, in a throwaway project, with the real `bd` program (1.3.1), the map's checker and the index tool. Every step held: a chart made and kept on disk; two tickets written for it, one waiting on the other, with the chart's card kept in Beads; lines added under each part; a ticket closed with an answer of two lines, the line written on the chart and the answer kept whole in Beads; the chart finished only once its vague line was gone, and not held open by a ticket of no chart; a second chart made; everything the same after the Gate was started again; the record's chain holding. A name of 300 characters was kept whole. A ticket that waits on an open one is refused by `bd` and closed all the same by the Gate, which forces the close. A change made to Beads outside the Gate is seen by the Gate up to five seconds later.

Two things it found that are not about the chart:

- **Beads' first start commits into the project's repository.** The first decision ticket written in a fresh project runs `bd init`, which with `bd` 1.3.1 makes a commit on the user's branch ("bd init: initialize beads issue tracking") and adds a top-level `.gitignore`; the Gate then removes that `.gitignore`, so the tree shows it as deleted and is never clean. The cause is taken to be in the Tracker's code that starts Beads, whose comment assumes Beads only adds lines to `.gitignore`. Whether it gets in the way of a builder's worktree or the final merge was not tried. Not in the fix ticket: how Beads is to be started is not settled by the charting spec.
- **A ticket closed with `bd` by hand leaves no line on the chart,** since the line is written by the Gate's own close.

# What the reviewer said the user should know before the walk

- The build and instructions that /cope starts today are from before this work. Merge, build, and check which cope.md is loaded, or the walk will not try the chart.
- Only one Gate can hold a project folder. If a page Gate started with 'serve' is alive on the walk's folder, the Orc's seat will not come up there, and the only sign is that the Orc has no COPE tools.
- Two Gates cannot break the record through the program: the lock stops the second. The broken record the builder met came from tests that open the record without the lock.
- Decision tickets of a chart have not been tried against real Beads. Try it once by hand in a throwaway folder first, or expect the walk to be that trial.
- The Orc is not told to have the chart finished before the spec. If it goes to the spec with the chart open, ask it to call finish_chart; until then the next chart is refused.
- A ticket written without 'for the chart' can never be given to the chart, and the chart can be finished with it open. Watch that 'where am I' marks each ticket of the planning as the chart's.
- A chart cannot be corrected or dropped: not its name, its destination, a ruled-out line or a decision's line. A chart made in error is ended by closing its tickets, taking away its vague lines and finishing it.
- An answer of more than one line shows on the chart as its first line only. Give the decision in the first line.
- Do not edit a chart's card by hand. Windows line ends make the Gate stop seeing the chart, and it then refuses to make another without saying why.
- Still not built, and said so in the instructions: a grilling started from a ticket with its rounds and confirmation recorded, the readiness test, the list of Domain ontologies, pinning a goal after a folder of code is set up. Not built and not said: dropping or correcting a chart, the chart on the page.
- Shown only by the walk itself: that a real Orc keeps the order journeys, stories with parts, behaviours, spec; that no spec is asked for while the chart is open; that the Orc says which of the three the folder is and passes a correction on. Behaviours 3, 12 and 14 name that trial as their check.
