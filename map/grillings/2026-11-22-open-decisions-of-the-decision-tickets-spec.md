---
type: Note
title: "Grilling: the open decisions of the decision tickets spec"
description: "The record of the grilling that settles what the spec writer could not find on the cards when it wrote the spec for decision tickets, with one decision the story of a grilling left open. Kept by hand until the Gate can record a grilling itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-22T00:00:00Z }
---

# What this is

The record of one grilling, kept by hand as [the first one](/grillings/2026-11-22-the-grilling-playbook.md) settled. It is closed: the user's confirmation is under "Closed", near its end.

# What called for it

[The second grilling](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md) closed with two specs to be written and brought to the user together: one for the Grilling PlayBook and one for decision tickets.

The spec for Grilling was handed in as `written`, with no decision open. It is on the map as a draft, [Grilling](/gate/specs/04-grilling.md), not agreed.

A fresh agent was started by hand in the spec-writer role for decision tickets. It was given the role's card and the cards, and not the conversation. It reported `not ready`: the spec is drafted whole, with fourteen behaviours, and five decisions are not on the cards. Its draft is held in its own session, which is resumed with the answers once they are on the cards.

A sixth decision came from the user's walk of [the story of a grilling](/stories/39-a-grilling.md) on the same day: the story's findings say that when the card of a grilling is made is not settled.

A decision that is the user's and is not on the map starts a grilling, so this one was started.

# Facts found

By the spec writer, in the Gate's code, and passed on here:

- The Tracker already records that one ticket waits on another, and works out from that which are free. It does this the same way whatever the ticket is.
- The Gate is one process for a project and takes one thing at a time. "So that nothing else takes it up" is kept inside that Gate.
- The Gate already refuses a change to the map that comes with no words of the user's.
- The first cut has no way to change a decision ticket's name or question once it is written. That was left out as not among the five things a grilling needs.
- No ticket to build exists yet for "the first way" that the standing word was said to come after. So whatever is decided below, the standing word would be listed today as one that can be taken now.

# Round 1

Each question is one open decision, in the Orc's words, with the answer the Orc recommends, what that rests on, and what it gives up.

| # | Question | Recommended | Rests on | Gives up |
|---|---|---|---|---|
| Q1 | A decision ticket may wait on other decision tickets, and also on tickets that build, so that a decision can wait for something to be built. A ticket that builds waiting on a decision, so that settling the decision is what frees it, comes with Wayfinder? | Yes. | The fact that the Tracker already records what waits on what for any ticket, and the Orc's own judgement. | Until Wayfinder, building cannot be held back by an open decision through the tickets. The Orc has to hold it back itself. |
| Q2 | A decision ticket that was taken up and never settled stays listed as taken up. The Orc can put it down again, on the user's word, and it can then be taken up afresh. A piece of work that is picked up again carries on with the ticket it had taken up? | Yes. | The Orc's own judgement, and the fact that one Gate serves a project. | The Gate does not know which piece of work holds a ticket. It trusts the Orc that the work carrying on is the same one. |
| Q3 | A decision ticket need not be taken up before it is closed. Any open one may be closed with the user's words, whether it is waiting on something, taken up, or neither? | Yes. | The story of settling a decision, whose findings say a decision that undoes an earlier ticket has that ticket closed in the same step. | A ticket can be closed while what it waits on is still open. Nothing stops the user deciding early. |
| Q4 | The Gate refuses to write a decision ticket that comes with no words of the user's agreeing to it, as it does for a change to the map, and keeps those words in the record? | Yes. | The Decision ticket card, which says the Orc writes the question with the user, and the fact that the Gate already holds map changes to this. Also the fact that a ticket cannot be changed once written. | The Orc cannot note a question for later on its own. It has to ask the user first, every time. |
| Q5 | A decision ticket holds the cards it came from, given when it is written, such as the record of the grilling that left it open. Starting work from the ticket hands those cards back? | Yes. | The user's words on Wayfinder, that links are kept between all the cards, and the Desk's card. | One more thing the Orc must give when it writes a ticket. A ticket written with no cards is refused. |
| Q6 | The card of a grilling is made again from the record each time the record grows: after each round, at the confirmation, and when the next step is chosen. So an unfinished grilling can be opened, and the choice is on it? | Yes. | How the three grillings kept by hand were kept: each answer was written on the card as it was given. | The card changes while the grilling runs, so the map shows a grilling that is not closed. The card says so itself. |
| Q7 | Two readings the spec writer made that no card states: two open decision tickets may not have the same name, since they are always called by name; and a ticket that is taken up is listed as taken up, and not only left unmarked? | Yes. | The Decision ticket card, which says one is called by its name and never by a bare id. | Nothing the Orc can see. |

Asked on 2026-11-22. Before answering, the user asked:

> Given the pros and cons what is your recomindations?

This is not an answer, and all seven stay open. The Orc said it recommends yes to each, having weighed what each gives up. It named Q4 as the closest call: the Orc cannot note a question on its own. It still recommends yes there, because a ticket cannot be changed once written, and because a question that comes up while the user is away is already kept, parked in the inbox, by [a question while away](/stories/05-question-while-away.md). It also pointed out one thing in Q5 that the question as asked in the conversation left unsaid: a ticket written with no cards is refused.

The user's answer, to all seven:

> yes to all

Accepted as recommended: Q1 to Q7. None was changed. No answer opened a further question, so no second round was asked.

# Read-back

Put to the user on 2026-11-22, before the closing confirmation. Each decision names the card it goes to once the user confirms.

## Decision tickets. Goes to: the Decision ticket card and the Tracker's card, and from them to the spec

- A decision ticket may wait on other decision tickets and on tickets that build. A ticket that builds waiting on a decision comes with Wayfinder (Q1).
- One that was taken up and never settled stays listed as taken up. The Orc can put it down again, on the user's word, and it can then be taken up afresh. Work that is picked up again carries on with the ticket it had taken up (Q2).
- It need not be taken up before it is closed. Any open one may be closed with the user's words, whether it is waiting, taken up, or neither (Q3).
- The Gate refuses to write one that comes with no words of the user's agreeing to it, and keeps those words in the record (Q4).
- It holds the cards it came from, given when it is written. One written with no cards is refused. Starting work from the ticket hands those cards back (Q5).
- Two open ones may not have the same name. One that is taken up is listed as taken up (Q7).

## The card of a grilling. Goes to: the Ledger's card, and from it to the spec for Grilling

- The card is made again from the record each time the record grows: after each round, at the confirmation, and when the next step is chosen. An unfinished grilling can be opened, and its card says it is not closed (Q6).

## Answers of earlier grillings that these change

None. Q6 adds to the second grilling's Q7, which said the Gate writes a card for each grilling from its record and did not say when.

## Left open

Nothing new.

## Assumed without asking

1. The user's "yes to all" was taken as yes to each of the seven, and to the one thing in Q5 that was pointed out only before the answer: a ticket written with no cards is refused.
2. That no answer opened a further question. The Orc judged it so.

# Closed

Asked whether this is what was settled, the user said:

> yes

So the grilling is closed. Its next step was settled before it began: the two specs, for decision tickets and for Grilling, are finished and brought to the user together. Nothing is built before the user agrees them.

# What it changed

Written after the confirmation, each with a link back here:

- [Decision ticket](/artifacts/decision-ticket.md): six lines under what is built first (Q1 to Q5, Q7).
- [Tracker](/gate/tracker.md): the same, in its behaviour for decision tickets.
- [Ledger](/gate/ledger.md): the card of a piece of the Orc's work is made again each time its record grows (Q6).
- [Desk](/gate/desk.md): work started from a decision ticket is handed the cards the ticket holds (Q5).
- [Orc](/orc.md): writes a ticket only with the user's words and its cards, and puts one down only on the user's word (Q2, Q4, Q5).
- [A grilling](/stories/39-a-grilling.md) and [Settling a decision](/stories/34-settling-a-decision.md): the stories, changed to match (Q6, Q3).
