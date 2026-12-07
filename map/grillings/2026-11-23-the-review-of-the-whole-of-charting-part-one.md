---
type: Note
title: "Grilling: what the review of the whole of charting's part one found, and what the user decided"
description: "The findings of the review of the whole plan for part one of the charting spec, copied word for word from the reviewer's report, with the user's four answers of 2026-11-23 on what is done about them. Kept by hand until the Gate can record a review and a grilling itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-23T00:00:00Z }
---

# What this is

Part one of [the charting spec](/gate/specs/05-charting.md) was built as four tickets, each built, checked and reviewed by different agents. A reviewer of the whole then read the work as one piece. Its outcome: "the whole holds, with findings". Its summary, word for word:

> The four tickets fit together. Read end to end in the code, a new project goes from an empty folder through set-up with a goal, a journey with a step opening into nothing, the stories wanted, parts, connections, a story, and the step tied to the story, with no step where one ticket blocks another. The map checks a set-up project really runs (the OKF checker from the user's defaults, then the Gate's own reading) accept every card the instructions tell the Orc to make, in the order they tell it to. Every plain fact in the instructions about what the Gate cannot yet do is still true, and nothing is said to be impossible that is now possible. No finding is a break in the code and none must be fixed before the merge. The findings are places where the instructions, the method card and the Gate's messages pull in different directions or lead the Orc to something it has no tool for. Three of them are likely to show on the walk. Two things outside the plan decide whether the walk can start at all: the work is not yet where the user's COPE looks for it, and an agent host that writes a folder of its own into the empty folder makes the Gate say 'code'.

The findings below are the reviewer's own words. The user's decisions follow them, with the user's words. It is closed.

# The user's decisions (2026-11-23)

Four questions were put, each worded so that "yes" takes the recommended answer. The user's words to all four: "yes to all 4".

| # | Asked | Recommended | The user's words |
|---|---|---|---|
| 1 | On a small project where nothing is open, are journeys, parts and behaviours agreed with the user and written directly, with a grilling started only where a question comes up that the user has to weigh? (Finding 1.) | Yes. It rests on the user's own words, "a grilling settles one decision"; agreeing a journey step is not that kind of decision. | "yes to all 4" |
| 2 | Are findings 1 to 5 put right in one small ticket, planned and built through the process, before the user's walk? | Yes | "yes to all 4" |
| 3 | Of the choices found in the changes: kept are "the thinnest version first" said in the plan step's question, a grilling of a decision ticket started from the cards the ticket came from for now, when the goal is asked on code that is not yet a COPE project (after the user has been taken through the card of how right the mapping came out, and only where the folder was set up with no goal), and the three refusals of a correction (no words of the user's; not one of the two options; what the Gate already takes the folder as). Changed, folded into the same fix ticket: the destination is agreed with the user before charting is started (finding 8); the Gate's message for code says to call set_up with their goal if they gave one, and with none if not (finding 9, part a); and the line "Once the thin version has landed, ask which part to work on first", which the first ticket dropped from the Orc's instructions, is put back. Left for a ticket of its own, later: a correction, or an entry in the record, lost in silence where the Gate fails to start just after a folder is set up. | Yes | "yes to all 4" |
| 4 | Is `main` brought up to the integration branch now, with the route's update committed? | Yes | "yes to all 4" |

So the fix ticket covers findings 1, 2, 3, 4, 5 and 8, part (a) of finding 9, and the line put back. For finding 1 the decision is the user's answer to question 1. For each of the others, what is done is what the reviewer said would put it right, unless a planner finds that cannot be done as said, in which case it is an open decision.

# The findings the fix ticket covers

### Finding 1

**What.** Two ways of settling a decision are given and nothing says which applies where going wide finds nothing open. The method says that then 'the journeys, parts and behaviours are decided directly'. The instructions say 'Any decision of the user's that is not on the map starts a grilling, whether or not a chart exists', while the journey, story and behaviour bullets and 'To change the map' describe agreeing a thing and writing it with create_card or change_card. On a small new project an Orc may start a grilling (rounds, read-back, confirmation, none of it recorded) for every journey, or for none.

**Where.** playbooks/charting/method.md, 'Where nothing is open'; plugin/commands/cope.md lines 12, 24, 28 to 30 and 36

**Against the spec.** Behaviour 3 point 3 against behaviour 14 item 7. Both are built as the spec words them, so this is a tension inside the spec and not a departure by a builder.

**How it is known.** By reading the two texts side by side. The record (the boot-to-feature grilling, line 30) says only 'no chart is made'; the word 'directly' is the spec's.

**What would put it right, as the reviewer saw it.** The user says which it is. Then one sentence in the instructions: for example, that where nothing is open the journeys, parts and behaviours are agreed and written as 'To change the map' says, and a grilling starts only where a question comes up that the user has to weigh.

### Finding 2

**What.** The method tells the Orc that the spec is written by 'a readiness test, then the spec is written, then the user agrees'. The Orc has no readiness tool, the instructions never use the word, and no plain fact tells the Orc to say so. 'Then the spec is written' points at 'From a node to tickets', which goes straight to the spec-writer.

**Where.** playbooks/charting/method.md, 'When the chart is finished'; plugin/commands/cope.md lines 16 and 33; the tool list in gate/src/orc.rs

**Against the spec.** Behaviour 3 point 9 and behaviour 14's value, 'nothing in them gives another order'.

**How it is known.** A search for 'readiness' in gate/src, playbooks/runner and plugin found nothing. The tool list holds no such tool. On COPE's map the test is a Gate tool in story 14 step 10. The nearest things that exist are map_standing and the spec-writer's 'not ready'.

**What would put it right, as the reviewer saw it.** A plain fact in the instructions: the Gate has no readiness test yet; before the spec the Orc calls map_standing and tells the user what is open, and the spec-writer reports 'not ready' where a decision is missing.

### Finding 3

**What.** The Gate's own list of what is open pulls toward the old order. On a project just set up, map_standing lists 'has no behaviours yet' and 'Nothing is decided yet about what it is made of', and never says that no journey is written. Its note and the instructions (line 25) both say to take what is open to the user one thing at a time. The instructions' order is journeys first.

**Where.** gate/src/ontology.rs, found_in and the note in standing; plugin/commands/cope.md line 25 against lines 27 and 28

**Against the spec.** Behaviour 14's value, 'nothing in them gives another order'. The spec does not ask for a finding when there is no journey, so this is a gap between tickets 1 and 4 and not a departure.

**How it is known.** By reading found_in: journeys add findings only for steps of journeys that exist. The unit test in ontology.rs gives those two lines for a project just set up.

**What would put it right, as the reviewer saw it.** Either map_standing says, on a project with parts or stories wanted and no journey, that no journey is written yet; or one sentence in the instructions that the order of what is taken to the user is the method's and not the list's.

### Finding 4

**What.** The last line of the instructions gives a different first thing to say than the boot bullet. It says 'Begin by calling where_am_i and telling the user, in a few lines, where the project stands and what is waiting on them'. The boot bullet says the first thing the user is told is which of the three the Gate found. Also, after set_up the Orc calls where_am_i again and the Gate now answers 'an existing COPE project', so an Orc following the boot bullet to the letter may announce that right after having said 'a new project'.

**Where.** plugin/commands/cope.md line 49 against line 8; gate/src/orc.rs, where_am_i

**Against the spec.** Behaviour 12's value ('The first thing the user is told names one of the three') and behaviour 14 item 1.

**How it is known.** By reading. No test reads the last line.

**What would put it right, as the reviewer saw it.** Reword the last line to say which of the three first, then where the project stands. Add that the three are said once, at the start of a sitting.

### Finding 5

**What.** After a correction from code to a new project, the instructions still send the Orc to First Contact. The folder is set up with its goal as the user said, but 'Mapping code that is already there' says to map 'before any work is planned in a folder that holds code and has no parts on its map', which is exactly that folder. After set-up nothing the Gate says to the Orc carries the correction: where_am_i says 'an existing COPE project' and the correction is only an entry in the record.

**Where.** plugin/commands/cope.md line 9 against line 8; gate/src/orc.rs, where_am_i

**Against the spec.** Behaviour 12: 'the Gate records them and goes on as the user said', and its value, 'what follows is what follows for the corrected option'. The Gate's half holds; the Orc's half does not.

**How it is known.** By reading. The tests in boot_corrected.rs stop at set-up and the entry in the record.

**What would put it right, as the reviewer saw it.** One sentence in the mapping bullet: not where the user corrected the folder to a new project, unless they ask for the code to be mapped. It matters on the walk only if the Gate says 'code' in the user's empty folder; see the notes before the walk.

### Finding 8

**What.** The Orc gives the destination to the Gate before the method has it agreed. The instructions have the Orc say the destination in must_be_settled when it calls start_work, and the Gate refuses a start without it. The method handed back then opens with 'Agree the destination with the user first'.

**Where.** plugin/commands/cope.md line 27; gate/src/work.rs, start; playbooks/charting/method.md, 'The destination'

**Against the spec.** Behaviour 3 point 1 against behaviour 14 item 6.

**How it is known.** By reading work.rs: a blank must_be_settled is refused.

**What would put it right, as the reviewer saw it.** One clause in the charting bullet: agree the destination with the user before starting charting; for a new project it is its agreed spec.

### Finding 9

**What.** Small differences between the Gate's messages and the instructions, sentence by sentence. (a) In a folder holding code the Gate says 'Then call set_up with no goal'; the instructions and set_up's listing say with the goal if the user gave one. (b) In an empty folder the Gate says 'If they want a project here, ask'; the instructions ask with no 'if'. (c) Neither first message says the user can correct what was found, or names correct_folder; only the instructions and the tool's listing do. (d) where_am_i's listing says it returns the project, its goal, the Runners and the inbox, and not which of the three. (e) set_up's listing speaks of 'a folder that already holds code', which after a correction is not what decides. (f) The instructions do not say a journey needs a purpose or where its card goes; create_card's listing requires the one and suggests /journeys/ for the other.

**Where.** gate/src/orc.rs: serve_unset, why_as_corrected and the listings of set_up, where_am_i and create_card; plugin/commands/cope.md lines 8 and 28

**Against the spec.** Behaviours 11, 12 and 14 item 1. None contradicts the spec.

**How it is known.** By reading each message against the boot bullet.

**What would put it right, as the reviewer saw it.** Bring the code message into line ('with their goal if they gave one, and with none if not'), and add half a sentence on correcting to the two first messages.

Of finding 9, only part (a) is in the fix ticket.

# The findings left for later

Not in the fix ticket. Each is the user's to bring back.

### Finding 6

**What.** The grilling method, which the charting method leans on ('A fact the decision waits on is found inside that grilling'), tells the Orc to ask the Gate to start a Runner in the Grilling PlayBook's own fact-finding role. No tool does that, and the plain facts in the grilling bullet do not name it. They name the rounds, the confirmation and starting from a ticket.

**Where.** plugin/commands/cope.md line 36; playbooks/grilling/method.md, 'Facts are looked up, never asked'; gate/src/orc.rs, start_runner ('a role from the Runner PlayBook')

**Against the spec.** Behaviour 14 item 7, and its value that the instructions lead nowhere the Gate has no tool for. Seam 6 names the unbuilt parts of the grilling and leaves this one out.

**How it is known.** A search for 'finds_facts' and 'fact-finder' in gate/src found nothing. The tool list has no tool for it. The find-out pattern and the Runner PlayBook's finder exist and would serve.

**What would put it right, as the reviewer saw it.** A fourth plain fact in the grilling bullet: the Gate cannot yet start the grilling's own fact-finder; a fact is found with start_step and the pattern find-out.

### Finding 7

**What.** With no chart, the lines the method puts under 'Not yet specified' and 'Out of scope' have nowhere to be kept, and the instructions say only 'tell the user so'. The test that a spec is asked for 'only when nothing is left too vague to ask' then rests on what the Orc remembers of the conversation, and is lost with a fresh context.

**Where.** plugin/commands/cope.md lines 33, 38 and 39; playbooks/charting/method.md, 'The chart'

**Against the spec.** Behaviour 3 points 4 and 9. Known and accepted by stopping at part one; behaviours 5 to 10 put it right.

**How it is known.** By reading. The tool list has no tool for a chart.

**What would put it right, as the reviewer saw it.** Nothing before part two, unless the user wants the Orc to say where it keeps such lines meanwhile. It matters on the walk only if going wide finds something open.

### Finding 10

**What.** Read as one text, the instructions repeat themselves and are not in the order of the walk. The journeys bullet says what a journey's step holds twice, and that a journey naming a story not on the map is not kept twice. The goal is asked and pinned in lines 8 and 25. 'No decision open and nothing too vague' is in lines 33, 38 and 39. The bullets for building, planning and merging (lines 15 to 22) stand before the walk from the goal to the spec (lines 25 to 35), so the file's order is build first and plan after. The second Domain ontology moment (suggest one at the stories step) has no plain fact of its own.

**Where.** plugin/commands/cope.md

**Against the spec.** Behaviour 14's value, 'nothing in them gives another order'. The spec also says the instructions are unchanged from the spec onward, so moving bullets was not asked of any ticket.

**How it is known.** By reading the file top to bottom.

**What would put it right, as the reviewer saw it.** One cards-only ticket after the walk: move the walk above 'To have a ticket built', and cut the repeats.

### Finding 11

**What.** The journey tests run with the Gate's own reading of the map as the only check. A project set up from the user's defaults also runs the OKF checker on every change, and no automatic test puts a Journey card through that. The spec lists this as a fact to be found by running.

**Where.** gate/tests/journeys.rs line 27 (map_checks empty); tools/okf/check.py; the user's .cope/defaults.json

**Against the spec.** Behaviour 13's check, and the spec's note 'whether a card of type Chart or Journey passes a project's map checks as they are'.

**How it is known.** By reading check.py against the card new_card_on writes. It asks for front matter that parses, a type, a status of the three names, 'generated' with 'by', and links that lead to a file in the bundle. A journey card meets all of these. A step naming a story that is not there is refused by both checks, and the Gate's own message names the step. Not run.

**What would put it right, as the reviewer saw it.** One test that keeps a journey with the OKF checker among the map checks; or the walk itself shows it.

# What the reviewer said the user should know before the walk

- The work is on the integration branch and not yet where your COPE looks. Your defaults name the PlayBooks at the author's repository/playbooks, and that folder holds grilling, runner and test, and no charting. Until the work is merged there, the Gate is rebuilt, and the plugin's cope.md is the new one, starting charting is refused and the Orc reads the old instructions.
- The Gate calls a folder new only if it holds nothing but git's folder, a readme, a licence and a .gitignore. If your agent host writes a folder of its own there before the Gate's first answer (for example a .claude folder when you allow a tool), the Gate will say 'code that is not yet a COPE project'. I did not check whether it does. If that happens, say it is wrong and the Orc should pass your words on. Then watch whether it still tries to map the code first (finding 5).
- A folder that is not a git repository is set up all the same, with a note that nothing can be built there until it is one. Running git init first keeps it a new project.
- A correction made before set-up is kept only if the folder is set up in the same sitting. The Orc should tell you so.
- The Gate keeps no chart yet. If going wide finds open questions, the sharp ones become decision tickets and the vague ones and what is ruled out live only in the conversation. The Orc should say so.
- Decision tickets are kept in Beads, by the program 'bd'. The spec lists whether they work against real Beads as not yet found out, and this plan did not touch it. If the Orc writes one on the walk, that is the first real trial.
- A grilling's rounds and confirmation are not recorded, a grilling cannot start from a ticket, and its own fact-finder cannot be started. A decision you confirm goes onto its card as an ordinary change to the map.
- There is no list of Domain ontologies. The Orc should say so when charting starts and go on.
- There is no readiness test the Orc can run. Before the spec, expect map_standing and the spec-writer's own 'not ready', or nothing (finding 2).
- Watch for three things: whether the Orc starts a grilling for every journey or writes them with you directly (finding 1); whether it goes to parts and behaviours before journeys because the Gate's list of what is open names those first (finding 3); and what it says first (finding 4).
- Part two is not built: the chart (behaviours 5 to 10) and the Plan pattern's test (15). The goal of code mapped before its goal was said is on the project's card only, and 'where am I' does not show it.
