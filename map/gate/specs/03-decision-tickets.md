---
type: Spec
title: "Decision tickets, first cut"
description: "What the Tracker must do to keep an open question as a decision ticket beside the tickets that build, with what the Desk, the page and the Orc do with one: write, say which can be taken now, take up, put down, close with the answer, and list."
state: agreed
status: stable
verified: { by: human:author, at: 2026-11-23T04:26:20Z }
nodes: [/gate/tracker.md, /gate/desk.md, /frontend.md, /orc.md, /artifacts/decision-ticket.md]
answers_to: [/stories/34-settling-a-decision.md, /stories/39-a-grilling.md]
generated: { by: claude/fable-5.2, at: 2026-11-22T00:00:00Z }
---

Agreed by the user on 2026-11-22, together with the spec for Grilling, with the word "Agreed". Written by a spec writer started by hand in the Runner PlayBook's spec-writer role, from the cards and not from the conversation. Its first report was `not ready`, with five decisions the cards did not hold. Those were settled with the user in [the grilling of this spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-decision-tickets-spec.md), and its second report, `written` with no decision open, is what follows, word for word. It was put to the user together with the spec for [Grilling](/gate/specs/04-grilling.md), which rests on it.

**Added on 2026-11-23,** on the user's word in [the grilling of what the Grilling method leaves open](/grillings/2026-11-23-what-the-grilling-method-leaves-open.md), round 1, Q7, after the plan cut from this spec had landed and a reviewer of the whole found that a forced close had been built for the ticket store which nothing could ever need. It is part of this spec as agreed:

- **The ticket store is told what a decision ticket waits on** (to "Writing one" and "Closing one with the answer"). The store's own record is told what each decision ticket waits on, as it already is for a ticket that builds, and not only COPE's own fields on the ticket. So the store refuses a plain close of one that still waits, and a decision ticket is closed with a forced close, since any open one may be closed. Where telling the store fails after the ticket is written, the ticket stands and still waits as COPE works it out, the act is not a refusal, and its reply and its entry in the record say which wait the store could not be told of.

**Added after the user's look by eye,** on 2026-11-23, on the user's word in [the grilling of what the Grilling method leaves open](/grillings/2026-11-23-what-the-grilling-method-leaves-open.md), after the close. The check this spec leaves to the user, "open the page in COPE's own project and see the list under its own heading", failed: the list was on the Overview where the plan had put it, below what is happening now, and in COPE's own project that is several screens down. It is part of this spec as agreed:

- **Where the list is on the page** (to "Listing them on the page"). The list of open decisions is at the top of the Overview, directly under the project's goal and above what is happening now. This is for now: the page's layout is to be thought through again once COPE is more stable.

# Problem

A question that a conversation leaves open is kept nowhere the Gate knows of. Today it lives on a hand-written record of a grilling, or in the Orc's context, and is at risk of being forgotten. The Tracker keeps only tickets that build: nothing marks a ticket as a decision, the Orc has no tool to write, take up or close one, "where am I" does not list them and the page does not show them. In the grilling of 2026-11-22 the user said "ok so we need Decision Teckets then", and agreed that they get a small spec of their own, now, before charting is built.

# Solution

The Tracker keeps decision tickets in Beads beside the tickets that build. A decision ticket holds a name, one question stated sharply, its type, the cards it came from, and what it waits on. It builds nothing.

The first cut: write one; say which can be taken now; take one up so that nothing else does; put one down again; close one with the answer in the user's words; list the open ones in the Gate's answer to "where am I" and on the page. Every one is of the type Conversation. The list is a list and not a graph.

No PlayBook holds this spec: a decision ticket is a kind of card PlayBooks meet on, so the spec for Grilling rests on this one and does not repeat it.

# Behaviours

## The Tracker

- **Writing one** (tracker:writes-a-decision-ticket). The Tracker writes a decision ticket to Beads beside the tickets that build. It holds its name, its question, its type, the cards it came from, and what it waits on. It may wait on other decision tickets and on tickets that build. It is written with the user's words agreeing to it. It is marked as COPE's own, as every ticket is, and marked as a decision. It is open from the moment it is written: it is never "proposed", belongs to no plan and needs no approval.
  - **Value:** After one write the store holds exactly one more ticket. Read back, its name, question, cards and what it waits on are exactly as given, and its type is Conversation. The project's tracker is still accepted as this project's own.
  - **Check:** Automatic, on a Gate whose ticket store is the in-memory stand-in. Write A waiting on nothing, B waiting on A, and E waiting on a ticket that builds. Read each back and compare. Then put a ticket that builds through a plan: it is still written, so the store was not refused as holding tickets COPE did not write.
  - **From:** The Tracker's card. The Decision ticket card, "What is built first". Story 39 step 23. The grilling of this spec's open decisions, Q1, Q4, Q5.
- **Refusing one it cannot keep** (tracker:refuses-what-it-cannot-keep). The Tracker refuses to write a decision ticket that has no name, has no question, comes with no words of the user's agreeing to it, is given no cards, has the name of a decision ticket that is still open, asks for a type other than Conversation, or waits on something that is not a ticket in the store. Nothing is written when it refuses.
  - **Value:** Each of the seven is refused, and the reply says which of the seven it was. The number of tickets in the store is the same before and after each. A new ticket with the name of one that is already settled is written.
  - **Check:** Automatic, on the stand-in: try each of the seven in turn and count the tickets before and after. Then settle a ticket and write a new one with its name.
  - **From:** The Decision ticket card: written only with the user's words; one given no cards is refused; no two open ones have the same name. The Tracker's card: the Conversation type only. The vocabulary: where no rule covers a case, code refuses.
- **Reading one back** (tracker:gives-one-whole). Asked for one decision ticket, the Tracker gives it whole: its name, its question, its type, the cards it came from, what it waits on, where it stands, and its answer once it is settled. This is how the cards a ticket holds are handed back to work that starts from it.
  - **Value:** A ticket written with two cards gives back exactly those two, in the order given, before and after it is settled. Once settled it also gives its answer.
  - **Check:** Automatic, on the stand-in: write one with two cards, read it, close it with an answer, read it again.
  - **From:** The Decision ticket card: "Starting work from the ticket hands those cards back"; "When it is settled, the answer is kept on it". The Desk's card: "A decision ticket links to the cards it holds".
- **Saying which can be taken now** (tracker:says-which-can-be-taken-now). A decision ticket can be taken now when it is open, every decision ticket it waits on is settled, every ticket that builds it waits on has landed, and it is not taken up. Asked, the Tracker returns those by name. Every open decision ticket stands in exactly one of three ways: it can be taken now; it is waiting, with the names of what it waits on; or it is taken up.
  - **Value:** With A waiting on nothing, B waiting on A, C taken up, and E waiting on a ticket that builds and has not landed: the answer is exactly A. B is given as waiting on A and E as waiting on that ticket, each by name. C is given as taken up. When that ticket lands, the answer is exactly A and E. When A is then closed with an answer, it is exactly B and E.
  - **Check:** Automatic, on the stand-in, in those three steps. The ticket that builds is closed the way a landing closes it.
  - **From:** The Tracker's card: "open, waiting on nothing, and not taken up". Story 34 steps 1 and 2. Q1.
- **Taking one up** (tracker:takes-one-up). The Tracker takes up a decision ticket that can be taken now, so that nothing else does. It refuses one that is waiting, already taken up, settled, unknown, or not a decision ticket, and says which.
  - **Value:** The first asking succeeds, and the ticket is no longer among those that can be taken now. A second asking is refused as already taken up. Eight askings for one ticket at the same moment: exactly one succeeds.
  - **Check:** Automatic, on the stand-in: the two askings in turn, then the eight at once, then one asking for each of the other four refusals.
  - **From:** The Tracker's card: "Takes one up so that nothing else does". Story 34 step 4.
- **Putting one down** (tracker:puts-one-down). A decision ticket that was taken up and not settled stays taken up, however long, until it is closed or put down. The Tracker puts one down only with the user's words saying so. Once put down it can be taken up afresh. It refuses to put down one that is not taken up, and refuses with no words of the user's.
  - **Value:** Take C up and put it down with the user's words: C can be taken now again, and a new asking to take it up succeeds. Putting it down with empty words is refused and C stays taken up. Putting down a ticket that is not taken up is refused.
  - **Check:** Automatic, on the stand-in, in those three steps.
  - **From:** The Decision ticket card and the Tracker's card, from Q2. The Orc's card: "Puts down one that was taken up and not settled only on the user's word".
- **Closing one with the answer** (tracker:closes-with-the-answer). The Tracker closes a decision ticket with the answer in the user's words. Any open one may be closed: one that is waiting, one that is taken up, or one that is neither. It need not be taken up first. The answer is kept on the ticket, unchanged. Closing it frees every decision ticket that waited on it. With no answer given it refuses, and it refuses one that is already settled.
  - **Value:** The answer read back from the ticket equals what was given, character for character, a spelling slip included. The ticket is settled and gone from the open list. A ticket that waited only on it can now be taken. Each of the three kinds of open ticket closes. A close with empty words, and a close of a settled ticket, are refused and change nothing.
  - **Check:** Automatic, on the stand-in: close A with the words "ok so we need Decision Teckets then", read it back and compare, and see B among those that can be taken now. Close one that is waiting and one that is taken up. Try the two refusals.
  - **From:** The Tracker's card: "Any open one may be closed with the user's words, whether it is waiting, taken up, or neither". Story 34 step 10 and its last finding. Q3.
- **Building nothing from one** (tracker:builds-nothing-from-one). Nothing is ever built from a decision ticket. It is never in the plan, never ready, building or landed, and no plan's approval touches it. Asking for a Runner, or for a step of a PlayBook, with a decision ticket named as its ticket is refused whatever the role, and so is asking to land one. The other way round holds too: a ticket that builds cannot be taken up, put down or closed with an answer as a decision.
  - **Value:** With one decision ticket that can be taken now and one ticket that is ready to build: the plan, in "where am I" and in what the page reads, lists exactly the one that builds. Starting each role of the test PlayBook that takes a ticket, with the decision ticket named, is refused every time: no session is started and no worktree is made. Landing it is refused. Taking up the ticket that builds is refused.
  - **Check:** Automatic, on a Gate with the stand-in and the test PlayBook: ask for a builder, a checker and a ticket-reviewer on the decision ticket, then a build step, then a landing, and count sessions and worktrees before and after.
  - **From:** The Tracker's card: "Nothing is ever built from one: it is never handed to a Runner as work to build". The Ticket card: "A ticket builds something. An open question is a different thing".
- **Keeping each step in the record** (tracker:records-each-step). Each writing, taking up, putting down and closing of a decision ticket is an entry in the record, naming the ticket and its question. The entry for a write holds the user's words agreeing to it. The entry for a putting down holds the user's words for that. The entry for a close holds the answer in the user's words.
  - **Value:** After a write, a take-up, a putting down, a second take-up and a close of one ticket, the record holds five entries in that order that name it. The user's words in the first, third and fifth equal what was given, character for character.
  - **Check:** Automatic: do the five through the Orc's tools and read the record.
  - **From:** Story 34 step 11. The Decision ticket card: "the user's words agreeing to it, which the Gate keeps in the record". Q2, Q4.

## The Desk

- **The Orc's tools for decision tickets** (desk:offers-the-acts). The Desk offers the Orc five acts on decision tickets: write one, ask which can be taken now, take one up, put one down, close one with the answer. It also lets the Orc read one whole. Each is carried out by the Tracker; the Desk adds no rule of its own. A refusal reaches the Orc as a refusal, with the Tracker's reason.
  - **Value:** The Orc's list of tools holds these. Each gives exactly what the Tracker's behaviours above give. A refused call comes back marked as refused and is in the record as a refusal.
  - **Check:** Automatic: on a Gate with the stand-in, send each call as the Orc would, one message in and one reply out, and compare the reply, the store and the record.
  - **From:** The Desk's card: "Offers the Orc its tools and refuses anything outside them". Story 34 steps 1 to 4 and 10. Q2 for putting one down. Fact: the Orc has no such tool today.
- **Listing them in "where am I"** (desk:lists-open-decision-tickets). In its answer to "where am I" the Desk lists the open decision tickets by name and says which can be taken now. For each of the others it says what it waits on, by name, or that it is taken up. Settled ones are not listed. Where the ticket store could not be asked, the answer says so plainly and does not read as "no open decisions".
  - **Value:** With A that can be taken now, B waiting on A, C taken up and D settled: the answer lists exactly A, B and C, each by its name; only A is marked as one that can be taken now; C is marked as taken up; D is absent. With the store made to fail: the answer says the tickets could not be read.
  - **Check:** Automatic: call "where am I" on a Gate with the stand-in in each of the two cases.
  - **From:** The Desk's card. The Decision ticket card: one taken up "stays listed as taken up". Q7.
- **Telling a later Orc what was taken up** (desk:says-which-were-taken-up-and-not-settled). A decision ticket that was taken up and not settled is still listed as taken up after the Gate has been started again, so that an Orc that starts with nothing learns of it from the Gate and not from a handoff. Work that is picked up again carries on with the ticket it had taken up: it reads the ticket and closes it, with no second taking up. The Gate does not know which piece of work holds a ticket. It trusts the Orc that the work carrying on is the same one.
  - **Value:** Take one up, start a new Gate over the same ticket store, call "where am I": the ticket is listed, by name, as taken up. Read whole, it gives its question and cards. A close with the user's words then succeeds without taking it up again.
  - **Check:** Automatic: as stated, with one stand-in handed to two Gates in turn.
  - **From:** The Desk's card. The Decision ticket card, from Q2. Story 39, on a grilling left unfinished.

## The page

- **Listing them on the page** (frontend:lists-open-decision-tickets). The page lists the open decision tickets by name, each with what it waits on, marks which can be taken now, and shows which are taken up. It is a list and not a graph. It is kept apart from the plan: no decision ticket is among the tickets that build, and no ticket that builds is among the decisions. The page holds nothing of its own and cannot take up, put down or close one: the list is made from what the Gate says each time it is read.
  - **Value:** What the page reads holds the same tickets, names and marks as "where am I" gives at that moment. After a close through the Gate, the page's next read shows the ticket gone and what waited only on it marked as one that can be taken now.
  - **Check:** Automatic for what the page reads: on a Gate with the stand-in, ask for the page's read before and after a close, and compare with "where am I". By eye, once: open the page in COPE's own project and see the list under its own heading, with names and not ids.
  - **From:** The Frontend's card, the line on open decision tickets, with "Holds no state of its own" and "Never drives an agent". Q7.

## The Orc

- **What the Orc does when it writes one** (orc:writes-one-with-the-user). The Orc writes a decision ticket only for a question that can be stated sharply now, whether or not it can be answered now. A question too vague for that gets no ticket. It writes one only with the user's words agreeing to its question, and gives the cards it came from. Whether a question is sharp is the Orc's judgement and no code can test it, so the Gate tells the Orc the rule where it applies: in what it says about the tool that writes one. The user's words and the cards the Gate does hold it to, as "Refusing one it cannot keep" says.
  - **Value:** The rule is in the words the Gate gives the Orc for the write tool. In the first grilling closed after this is built, every question on its record under "left open" is one of two things and never both or neither: a decision ticket that "where am I" lists by that name, or marked there as too vague to state sharply.
  - **Check:** Automatic: read the Orc's list of tools and find the rule in the write tool's words. By reading, once: hold that grilling's record beside "where am I".
  - **From:** The Orc's card: "Writes a decision ticket only for a question that can be stated sharply now"; "Writes a decision ticket only with the user's words agreeing to its question, and gives the cards it came from". The Decision ticket card, the test for writing one.
- **Calling one by its name** (orc:calls-one-by-its-name). The Orc calls a decision ticket by its name to the user, never by a bare id. So that it always can, every reply the Gate gives about a decision ticket carries the ticket's name.
  - **Value:** Every reply of the five acts and of reading one, and every decision ticket in "where am I", holds the name beside any id.
  - **Check:** Automatic: look for the name in each reply made by the checks above.
  - **From:** The Orc's card: "Calls a ticket by its name, never by a bare id". The Decision ticket card, the same.

## The first use

- **The first three decision tickets** (first-decision-tickets). Once every check above passes, the three sharp questions open today are written as the first decision tickets, in COPE's own project, by the Orc with the user: the standing word; whether a Retro may propose taking a change back; and whether the three pieces of Gate code written outside the process are kept or taken out. Each is written as any other is: with the user's words agreeing to its question, and with the cards it came from.
  - **Value:** "Where am I" and the page, in COPE's own project, list exactly three open decision tickets, by those three names. Each, read whole, gives a question and at least one card. The record holds the user's words for each.
  - **Check:** By hand, once: call "where am I" in COPE's own project, read each ticket, and open the page. This is also the one check made against real Beads and not the stand-in.
  - **From:** [The grilling of the Grilling spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 2, Q16, answered "yes to all", and its second read-back, confirmed with "confirm".

# Seams

No new seam is needed. Five that exist are used.

1. **Where tickets are kept.** The rest of the Gate asks the Tracker for tickets through one opening and does not know where they are kept: in Beads, or in the in-memory stand-in the checks use. That opening is widened, not doubled. It learns to write a decision ticket, to tell decision tickets from tickets that build, to put one down, and to keep the answer one is closed with. Both keepers hold tickets in the shape Beads returns and work out where a ticket stands with the same code, so "can be taken now" shown on the stand-in holds for Beads too.
2. **How the checks use the stand-in.** A check makes a Gate with the stand-in put where Beads would be, as the checks of plans, landing and Runners already do, then reads the store directly. One stand-in can be handed to a second Gate, which is how "the Gate was started again" is checked. It can already be made to fail on purpose, which is how "the store could not be asked" is checked. Two things in it must change first: today it writes every ticket as proposed, and it throws away what a ticket is closed with, so an answer could not be read back from it.
3. **The Orc's tools on the Desk:** one message in, one reply out. The acts are added there. Every call the Orc makes is already recorded before it is carried out, with what it was given, and its result or refusal after.
4. **Where things stand.** The Desk makes one answer, which is given to the Orc as "where am I" and to the page inside its one read. The list of open decision tickets is added there once, so the Orc and the page cannot disagree.
5. **The Dispatcher's start of a Runner,** which a single Runner and a step of a PlayBook both go through, and the Landing. The refusals of "Building nothing from one" are made at those two places.

For the spec for Grilling: this spec gives it four things to call. Writing one, taking one up, closing one, and reading one whole, which is what hands back the cards a ticket holds. When a grilling calls them is that spec's to say.

Real Beads. No check today runs against real Beads. Its half is shown by the first real use, "The first three decision tickets".

# Out of scope

- The Research, Prototype and Task types, and decision tickets drawn as a graph. They come when charting is built.
- A ticket that builds waiting on a decision, so that settling the decision is what frees it. It comes when charting is built (Q1). Until then the Orc holds building back itself. Fact: a plan is already refused if one of its tickets waits on anything outside that plan.
- The Chart: "decisions so far", "not yet specified" and "out of scope". Until it is built, a question too vague for a ticket stays on the record of the grilling that left it open.
- How a grilling is run: its rounds, its read-back, that it writes its tickets at the confirmation and takes one up at its start. That is the spec for Grilling. So is starting a piece of the Orc's own work from a decision ticket: this spec says only that the ticket holds its cards and gives them when read.
- Notes kept on a half-settled decision, and a handoff putting them onto its ticket. The Orc's card and story 36 hold them; the first cut is "only what a grilling needs" and they are not in it.
- Changing a ticket's name, question, cards or what it waits on after it is written.
- Checking, when a ticket is written, that each card it names is on the map. The cards say only that one given no cards is refused.
- Showing settled decision tickets on the page. The cards say the open ones are listed. A settled one's answer is on the ticket, in the record, and in the map once the Orc has put it through as a map change.
- The Gate checking that a map change was made before a ticket is closed. Story 34 has the Orc do both; the first cut does not tie them together in code.
- The Gate knowing which piece of work holds a ticket that is taken up (Q2, what it gives up).
- What the tools are called and how what they are given is named. Left to the build, as spec 01 leaves it.

# Notes

- The nine Tracker behaviours here are together the one on the Tracker's card, its behaviour for decision tickets.
- Every decision this spec rests on is on the cards. The five that were open when it was first drafted were settled in the grilling of this spec's open decisions, Q1 to Q5, with Q7 for two readings, and confirmed by the user with "yes".
- **Fact:** what marks a ticket as COPE's own is a block of COPE's fields kept with the ticket in Beads. A tracker holding even one ticket without it is refused whole as not this project's own. So a decision ticket must carry that block, with a mark in it saying it is a decision and of which type. A ticket with no such mark is one that builds, which is every ticket there is today.
- **Fact:** today the Tracker writes every ticket as proposed, and works out one of five standings: proposed, blocked, ready, building, landed. Written that way, a decision ticket would stay proposed for ever, since no plan would approve it. Written open, it would be worked out as ready, and ready is the one thing the Dispatcher looks at before starting a builder. Nothing anywhere looks at what kind of ticket it is. A role that takes a ticket and writes nothing, such as a checker, is started on a ticket in any standing. That is why "Building nothing from one" needs its own refusals.
- **Fact:** the Tracker already records that one ticket waits on another and works out which are free the same way whatever the ticket is. So a decision ticket waiting on a ticket that builds needs no new working-out: it is free when that ticket has landed.
- **Fact:** "where am I" today gives the project, its goal, the Runners, the inbox, the steps, the proposals, First Contact, and every ticket COPE wrote with where it stands. The page gets the same answer inside its one read, with the tickets again beside it. Left alone, decision tickets would show up in both as part of the plan.
- **Fact about a word.** In the code a ticket's "name" is the id Beads gave it, and the words a person would call it by are its "title". The page lists tickets by that id today. In this spec "name" means what the cards mean: the words, never the id.
- **Fact:** the Gate is one process for a project and takes one thing at a time. "So that nothing else does" is kept inside that Gate. Something writing to Beads directly, round the Gate, is not guarded against.
- **Fact:** what Beads last said is kept for five seconds because the page asks often. Any write through the Gate clears it, so the page's next read after a close is fresh.
- The Gate cannot tell whether words it is given are the user's. It refuses where there are none, and keeps what it is given unchanged. Passing them on unchanged is the Orc's rule, already on its card.
- For "The first three decision tickets". The standing word is worded on the first grilling's record (its Q27), and taking a change back in the findings of the journey "COPE learns from its work". No card names the three pieces of Gate code written outside the process, so the Orc states them with the user when that ticket is written. Each of the three can be given the record of the grilling that named it, at Q16, as a card it came from. No ticket to build exists yet for "the first way" the standing word was said to come after, so it will be listed as one that can be taken now.
- For the spec for Grilling, which says it is read again if this spec changes how a ticket is written: a ticket a grilling writes at its confirmation now needs the user's words and at least one card. The confirmation and the card of the grilling would serve, and that is for that spec to say. This spec also adds putting one down, which that spec does not use.
