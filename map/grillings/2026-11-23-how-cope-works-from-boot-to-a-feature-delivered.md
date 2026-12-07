---
type: Note
title: "Grilling: how COPE works from boot up to a feature delivered, and what charting must hold"
description: "The answers the user gave on 2026-11-23 that bear on charting, copied word for word from the planning record they were settled in, so that a spec for charting can be written from the map. Kept by hand until the Gate can record a grilling itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-23T00:00:00Z }
---

# What this is

On 2026-11-23 the user and an agent settled, in a planning record kept outside the map, how COPE works from boot up to a feature delivered. That record is temporary and nothing in COPE may depend on it. This card is a copy of the answers in it that bear on charting, each word for word as it was read back to the user and confirmed. Nothing here was decided while copying. Where an answer names another question of that record, the name is given in quotation marks and has no link.

Five answers follow. The first is the walk. The second is what the Gate has and lacks for a chart, found by an agent reading the code. The third is how a grilling ends, which charting rests on and which has its own spec. The fourth holds one behaviour that charting's spec is to carry, for the changed Plan pattern. The fifth is the part of the answer on Domain ontologies that says where in charting one is suggested.

# The answers

## How COPE works from boot up to a feature delivered

Answered 2026-11-23 with the user over six rounds. Read back to the user, who said "yes to all 3".

**Boot**

- COPE works out from the folder which of three options it is, says so, and the user can correct it: a new project (an empty folder), an existing COPE project (a folder COPE has set up), an existing non-COPE project (code and no COPE).
- On a non-COPE project, First Contact does its best to bring it up to the baseline of an existing COPE project, with nothing asked of the user. The baseline is the ontology, the code graph and the taxonomy. Journeys and behaviours for existing code are written only as a feature touches them.

**Charting is the frame**

- The Orc works by the Charting PlayBook on all three. It is the same process for a new project and for a new feature on an existing one. The name is charting and the chart; Wayfinder is the skill it was taken from.
- Where going wide finds nothing open, the Orc says so and no chart is made.

**The structure that does not change**

- Journeys, then stories, then behaviours, then the spec, then the implementation. The user: "mapping out the Journeys and stories gives us the diffrent layers of the Onological Map".
- On a new project the order is: the goal; journeys from the user's side; the stories those open into, with the parts of the ontology decided as the stories need them; the behaviours of each part, with values; the spec.
- The taxonomy's kinds come from the WorkBooks that fit the project, and the project adds its own, as settled on 2026-11-22.

**What charting leaves**

- A spec for the whole project (a part gets a spec of its own only where that one is too coarse to cut tickets from), the ontology, journeys, behaviours, the WorkBooks chosen with any extra kinds named, and readiness to plan.
- A feature on an existing project leaves the same, scoped to the feature.

**A grilling**

- It is how one decision is settled with the user. It is never the frame.
- Any decision of the user's that is not on the map starts one, whether or not a chart exists.
- Inside a chart, it ends by putting its decision on the map, and the chart says what comes next. With no chart, it ends by recommending the next step.

**From the spec onward**

- Unchanged from the cards: a plan cut into tickets; each ticket built, checked and reviewed by different agents; a review of the whole; a demonstration the user watches; the merge; a Retro's proposals.

**Not done before it is shown**

The user: "I think the issue is that you are marking it "Done" before any wrok can prove that it is done."

- The user's own word (a confirmation, an agreement, an approval) is recorded the moment it is given, separately from whether the thing is finished.
- A decision is finished only when it is on its card and the map's checks passed.
- A chart is finished only when no decision is open and nothing is left too vague to ask.
- A spec is finished only when the user agreed it and every behaviour in it names a check.
- A ticket is finished only when its checks were run by an agent other than the builder, and met.
- A feature is delivered only when all three hold: every behaviour's check was run and met on the merged code; the user watched the demonstration and approved; the map shows those behaviours as shown.

**What the answer put on the route**

- The three proofs stand. In proofs one and two the run goes through charting and ends with a feature delivered.
- What stands of Grilling is kept as it is. The ending of a grilling is reworked through every step of the process. "The Grilling plan's two gaps" is closed as overtaken.
- The first thing done after this is bringing the journey and story cards into line, with the exact wording put to the user first.
- Three new questions: "How a grilling ends, inside a chart and outside one"; "What the Gate has and lacks for a chart"; "The order of the building, up to proof one".
- "Does COPE's chain follow published practice" can now be taken.
- Nothing is built until the order is agreed.

**Assumed and not asked,** written on the route as findings: "the map shows a behaviour as shown" needs a state the cards may not have; whether "Going down a level" needs changing now that a spec for the whole project comes first.

## What the Gate has and lacks for a chart

Answered 2026-11-23 by an agent working alone (about 225,000 tokens). The findings in full, with the place in the code for each: "the research record". Nothing was built or run; the integration branch (`cope/integration`) was read without being checked out. Three of its claims were checked again afterwards and held: no file under `gate/src` holds the word "chart" on either branch, `playbooks/` holds only `grilling`, `runner` and `test`, and `gate/src/work.rs` is on the integration branch and not on `main`.

**What the Gate has that charting can use**

- Decision tickets, whole for the one type there is (Conversation), the same on both branches: write, what waits on what, which can be taken now, take up, put down, close with the answer, listed in "where am I" and on the page. 47 tests, all on a stand-in store; none against real Beads.
- A read-only Runner, on both branches, through the Runner PlayBook's finder and its find-out pattern. The machinery is tested on stand-in roles; no test starts the shipped finder.
- Starting a PlayBook's work by its name (`start_work`), on the integration branch only, with 10 tests. By reading, it would find a `playbooks/charting` folder with no change to code.
- A change to a card tried on a copy against the map's checks, on both branches.

**What it lacks**

- The chart itself. No code knows one. The Orc's card tools could write a card of type Chart but cannot write its sections ("Decisions so far", "Not yet specified", "Out of scope").
- A line added when a decision is settled. Closing a ticket touches no card.
- "Not yet specified" (words in one tool description only) and "out of scope" (nothing).
- Which of the three boot options a folder is. The Gate tells a COPE project from the rest, and does not tell an empty folder from one holding code; it sends one fixed message for both and never says which for the user to correct.
- Research, Prototype and Task tickets; a Runner worked from a ticket (refused today); which tickets belong to which chart; a list of settled tickets; "the chart is finished"; changing a ticket after it is written.

**Which PlayBook cards would have to be written**

- `playbooks/charting/PLAYBOOK.md`, a front card naming its method, and `playbooks/charting/method.md`, on the pattern of the Grilling PlayBook, plus the index a tool writes.
- A research role card only if charting brings its own role.
- With them, and not PlayBook cards: an agreed spec for charting; the chart card, the two stories and the journeys brought into line; the Orc's instructions (`plugin/commands/cope.md:25-35`), which today give a different order from the agreed walk and name no decision ticket.

**One choice the research could not settle, for the user**

Where charting's research role lives. Its own role (no code on either branch can start a role from a PlayBook the settings do not name; the same unbuilt code Grilling's fact finder waits on); or the Runner PlayBook's finder (works today, but names another PlayBook's role, which the Grilling PlayBook forbids itself); or the Gate starting research from a research ticket (nothing does this).

**Not determined**

Whether any test passes; whether decision tickets work against real Beads; whether a Chart card would pass a project's OKF check; whether `tools/stories/generate.mjs` still makes the story cards; what counts as an empty folder at boot.

## How a grilling ends, inside a chart and outside one

Answered 2026-11-23 with the user over two rounds. Read back to the user, who said "yes to both". This is what the amended Grilling spec must say. Nothing is built by this answer.

**Three states**

- A grilling is open, then confirmed, then finished.
- Confirmed: the user's word on the read-back is recorded, at once.
- Finished: every decision of the read-back is on its card and the map's checks passed.
- "Where am I" lists confirmed work as unfinished, naming each decision not yet on its card and what turned it away.

**Decisions are tried early**

- Each decision is tried on a copy of the map in the round it is answered.
- The read-back is made only from decisions that passed.

**A decision that still fails after the confirmation**

- The confirmation is kept and is never refused once the user's word is recorded.
- Every other decision goes on; one turned away stops no other.
- This holds for all three ways of being turned away: by the Librarian, by the map's checks, or as badly formed.
- The one turned away is recorded with the work, with the user's words kept and the reason given.
- It is passed again through the confirmation tool and keeps its link to the work.
- It is changed or dropped only on the user's words, recorded word for word, never reworded by the Orc alone.

**At finished, and not before**

- The Gate closes the decision ticket the work started from. The Orc has no separate closing step.
- Inside a chart, the Gate writes the chart's line at that moment, from the ticket's title and the answer.
- A grilling knows only "the ticket I started from". The Grilling cards name no other PlayBook.
- Charting reaches a grilling only by a ticket of the Conversation type being taken up.
- With no chart, the next step is recommended at finished. Any spec written from the work waits for finished too.

**Vague questions**

- Inside a chart: onto the chart under "Not yet specified".
- With no chart: into the grilling's record, and named in the recommended next step.
- Never blocking finished.

**Dropping work**

- The user can drop a piece of work in their own words at any point before finished.
- The Gate records it as dropped with those words, no longer lists it as unfinished, and puts down the ticket it started from.
- A later Orc tells the user what is unfinished and asks. It does not start it again before asking anything.

**Tools and refusals**

- The spec gains a behaviour: the listing of each tool names every argument the Gate accepts for it, checked by a test that reads the listing.
- Three refusals stand: a start given both cards and a ticket; a start again given anything but the work's name; a second round under a number the work already has.
- Three change: a fact may be asked for confirmed work until it is finished; the refusal of a confirmation with no answer for the ticket goes; a start from a ticket naming a card not on the map is allowed, and the Orc is told which card is not there.

**The user's words holding a link to something that is not a card**

- The record keeps the user's words exactly as given.
- The work's card shows such a link as plain words, so the map's check does not read it as a link.
- This answers "Words passed to the Gate that hold a link to something that is not a card", closed as carried in.

**Handed on, not decided here**

- The critic's eleven shortfalls ("FALLS SHORT, NOT OBJECTIONS" in `.cope/by-hand/04-grilling/amended-3-to-8.critic-3.json`) go as notes to whoever amends the plan.

**What it changes**

- Rows B10, B11, B12, D6, D7, D8 and D9 of the agreed Grilling spec reopen.
- The closing of a decision ticket on `main` changes for tickets worked by a grilling.
- "The order of the building, up to proof one" can now be taken.

**Assumed and not asked,** written on the route as findings: what the Gate does with the chart's line when the ticket belongs to no chart is taken to be nothing; whether a ticket of the Conversation type can be closed any way other than by a grilling finishing; what "tried on a copy of the map" does when two decisions of one grilling touch the same line.

## Does the changed Plan pattern land with no test of its own

Answered 2026-11-23 with the user over two rounds. Read back to the user, who said "yes to all 3". Nothing is built by this answer, and nothing starts being built from it alone.

**The answer.** The Plan pattern card is changed by one cards-only ticket, with no test of its own at that moment. The test comes in charting's spec and lands before the rehearsal.

**What the one ticket covers**

- The block on the Plan card (`playbooks/runner/patterns/plan.md`), as "the research record" has it, and the card's own words.
- Two new role cards: `plan-amender` and `amendment-checker`. The amendment is a role of its own, not a section on the slicer's card.
- The Orc's instructions (`plugin/commands/cope.md`): the plan proposed is the amender's where there was an amendment, and the planner's where there was none.
- The line in the Gate's README.
- The names stand unless the ticket's critic objects: slots `amender` and `narrow-checker`; outcome words `amended` and `every objection met`; `agreed` and `not agreed` kept.

**What the ticket leaves alone**

- The slicer's card. A plan's "notes" are its open decisions, which the planner's report already holds. No new key.
- The setting `plan_rounds`, which no Runner pattern would read. Removing it is code.
- The test PlayBook's copy (`playbooks/test/patterns/plan.md`), which keeps the old shape until the test lands.

**The test, as one behaviour in charting's spec**

"A step run through the Plan pattern as the Runner PlayBook ships it ends as the card says", shown on five paths:

1. The critic has no objections: the step ends agreed.
2. The critic objects, a fresh amender amends, the narrow check finds every objection met: the step ends agreed.
3. The same, but an objection is left: the step ends not agreed and comes to the user, with no further round.
4. The planner cannot plan: the step ends as the planner returned.
5. The amender cannot amend: the step ends as the amender returned.

The test reads the Runner PlayBook's own Plan card, with stand-in role cards, not a second copy of the block kept in the test PlayBook.

**Not shown yet**

- Until that test lands the card change is "changed, not yet shown". Charting's by-hand plan is its first use, not its proof.
- Nothing in this answer has been done. No card was changed.

**What the answer put on the route**

- A line under "Settled so far".
- Lines under "Not yet planned": charting's spec carries the Plan pattern behaviour; `plan_rounds` to be removed later, as code; whether the tests of the old way back (a resumed planner handed the objections) are kept or dropped, for charting's spec writer; the rules for a good ticket sit on two cards (slicer and plan-amender) and must be kept the same; before the ticket is planned, this answer and the one from "How the building is done until COPE can run its own work" are copied onto a grilling record on COPE's map, which was agreed there and not checked as done.

**Assumed and not asked.** The ticket itself is planned under the Plan card as it reads today, since the new one does not exist until it lands. It comes third in the order, after the merge and the cards brought into line.

## How a Domain ontology gets into the Library and onto a map, and which are held first

**The words.** "The ontology" alone always means the project's parts and how they connect. The Library's kind is always written "Domain ontology" in full.

**How one gets onto a map.** The Orc reads the list at the start of charting. While the ontology's parts are being decided, at the stories step, it suggests one at the moment the parts in hand fit. The fit is the Orc's judgement; no code matches them. A suggestion gives the name, the version, what it covers, the parts and stories it would add, where it came from, and which of the user's parts it overlaps. For each overlapping part the user says "keep mine" or "take the placed one"; nothing is merged for them. A refusal is recorded and the same one is not suggested again in that project unless the user asks.
