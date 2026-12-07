---
type: Note
title: "Grilling: what the Grilling method leaves open"
description: "The record of the grilling that settles what the builder and the reviewer of the Grilling PlayBook's cards found the spec does not hold, once the method was written out in full for an Orc to follow. Kept by hand until the Gate can record a grilling itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-23T00:00:00Z }
---

# What this is

The record of one grilling, kept by hand as [the first one](/grillings/2026-11-22-the-grilling-playbook.md) settled. It is closed: the user's confirmation is under "Closed", near its end.

# What called for it

The first ticket of the plan cut from the spec for [Grilling](/gate/specs/04-grilling.md) wrote the Grilling PlayBook as three cards. It was built by a fresh agent in the builder role, its checks were run again by a second, and a third read the cards against the ticket and the spec, one behaviour at a time. It found everything delivered, and the ticket landed.

Writing the method out in full for an Orc to follow showed places where the spec says less than the method has to. The builder named one: the three later grillings kept by hand say what each recommended answer gives up, because the user twice asked for the pros and cons before answering, and no behaviour of the spec holds it. The reviewer named others: one rule the card holds that is wider than the spec, and several places where an Orc could read the words two ways.

A decision that is the user's and is not on the map starts a grilling, so this one was started. It holds the six of those that change what the user meets in a grilling.

# Facts found

- The grilling skill the method is drawn from says that a question which waits on a fact still being looked for belongs to a later round, and that the rest are asked meanwhile.
- In all four grillings kept by hand, questions were numbered once across the whole grilling, Q1 onwards, and a question kept its number when it was asked again.
- In all four, where the user answered "yes" to a numbered question, what went onto the card was the answer the Orc had recommended, in the words of the question, with the user's own words kept on the record beside it.
- The method card as landed says, under "Before the first round": "What a card already holds is decided. Do not ask it again." A card can hold a sketch, or a decision marked as open.

# Round 1

Each question is one open decision, in the Orc's words, with the answer the Orc recommends, what that rests on, and what it gives up.

| # | Question | Recommended | Rests on | Gives up |
|---|---|---|---|---|
| Q1 | For each question, beside the answer it recommends and what that rests on, the Orc also says what the recommended answer gives up? | Yes. | What the user did: asked for the pros and cons twice, and once they were given with each question, answered each round in one message. | Each question is a line longer. |
| Q2 | "What a card already holds is decided. Do not ask it again" is made narrower: a decision already on a card is not asked again, unless the user asks to open it again. What a card holds only as a sketch, or marks as open, may be asked? | Yes. | The first grilling's Q15, that the user can start a grilling at any time, on anything, and the fact that a card can hold what is not yet decided. | Nothing the Orc can see. |
| Q3 | A question that turns on a fact still being looked for is held for the round after the fact is in. The Orc says which question is waiting, and on what. Where the fact cannot be found, the Orc says so and asks the question all the same, saying what it could not find? | Yes. | The grilling skill the method is drawn from. | Sometimes one round more. |
| Q4 | Where the user answers "yes" to a numbered question, what goes onto the card is the answer the Orc recommended, as the question worded it. The user's own words are kept on the record beside it. Where the user answers in words of their own, those words are what goes onto the card? | Yes. | How all four grillings kept by hand were done. | A line on a card can be in the Orc's words and not the user's, where the user said only yes. |
| Q5 | "Where the user declines" means either: the user will not have a grilling, or will not decide one question inside one. Either way the decision stays open and nothing rests on a guess. Inside a grilling it is read back under what is left open. Outside one, the Orc words the question at once and asks whether to write it down as a decision ticket? | Yes. | The first grilling's Q23, and the Orc's own judgement. | Nothing the Orc can see. |
| Q6 | Questions are numbered once across a whole grilling and keep their number when asked again. The round passed with a decision is the round in which its question was last answered? | Yes. | How all four grillings kept by hand were numbered. | Nothing the Orc can see. |

Asked on 2026-11-23. Before it was answered, one more question was added to the round. It follows, and the user's answer to all seven follows it.

## One more question, added to the round before it was answered

It is not about the method. It came the same hour from the other plan, and it is the user's, so it is asked with the rest.

The plan cut from the spec for [decision tickets](/gate/specs/03-decision-tickets.md) has wholly landed. A reviewer of the whole found four things that should be put right before it is merged, and one fix ticket was cut for them. One of the four: a forced close was built for the real ticket store, because the store refuses to close a ticket that still waits on an open one. But the Gate never tells the store what a decision ticket waits on. It keeps that only in COPE's own fields on the ticket. So the forced close forces nothing. The reviewer said: either the store is told, or the forced close goes. The slicer chose to tell the store, and said the cards settle it. The critic of the fix ticket read the same cards and found they do not: every sentence the slicer cited is already true of the code as it stands.

Facts: for a ticket that builds, the Gate does tell the store what it waits on. The card for COPE as a whole names Beads as "the ticket engine: tickets, dependencies, claims". Nothing the user sees through COPE differs between the two ways: where a ticket stands is worked out from COPE's own fields either way.

| # | Question | Recommended | Rests on | Gives up |
|---|---|---|---|---|
| Q7 | The real ticket store is told what each decision ticket waits on, as it already is for tickets that build. The forced close stays, and is then needed. The other way is not to tell it, and to take the forced close out? | Yes, tell it. | The card for COPE as a whole, which names the store as the engine for what waits on what, and the fact that tickets that build are already done this way. Also the Orc's own judgement: a store whose own record says a waiting ticket is free is a trap for whatever reads the store next, the graph that comes with charting among them. | One more call to the store for each thing a new ticket waits on. And one new edge: where that call fails after the ticket is written, the ticket stands, COPE still knows it waits, and the Gate says which wait the store could not be told of. The store's own record of that one wait is then never mended. |

The user's answer, to all seven:

> yes to all

Accepted as recommended: Q1 to Q7. None was changed. No answer opened a further question, so no second round was asked.

# Read-back

Put to the user on 2026-11-23, before the closing confirmation. Each decision names where it goes once the user confirms.

## Goes to the spec for Grilling, as additions, and from there to the method card by one small ticket

- For each question, beside the answer it recommends and what that rests on, the Orc says what the recommended answer gives up (Q1). Also to the Orc's card.
- A decision already on a card is not asked again, unless the user asks to open it again. What a card holds only as a sketch, or marks as open, may be asked (Q2).
- A question that turns on a fact still being looked for is held for the round after the fact is in, and the Orc says which question is waiting and on what. Where the fact cannot be found, the Orc says so and asks the question all the same, saying what it could not find (Q3).
- Where the user answers "yes" to a numbered question, what goes onto the card is the answer the Orc recommended, as the question worded it, with the user's own words kept on the record beside it. Where the user answers in words of their own, those words go onto the card (Q4).
- "Where the user declines" means either that the user will not have a grilling, or will not decide one question inside one. Either way the decision stays open and nothing rests on a guess. Inside a grilling it is read back under what is left open. Outside one, the Orc words the question at once and asks whether to write it down as a decision ticket (Q5).
- Questions are numbered once across a whole grilling and keep their number when asked again. The round passed with a decision is the round in which its question was last answered (Q6).

## Goes to the spec for decision tickets, as an addition, and from there to the fix ticket

- The real ticket store is told what each decision ticket waits on, as it already is for tickets that build. The forced close stays. Where telling the store fails after the ticket is written, the ticket stands, and the Gate says which wait the store could not be told of (Q7). Also to the Tracker's card and the Decision ticket card.

## Answers of earlier grillings that these change

None. Q1 adds to the first grilling's Q11, which had the Orc say what each recommendation rests on.

## Left open

What is kept for later, below.

## Assumed without asking

1. The user's "yes to all" was taken as yes to each of the seven, the one added to the round before it was answered among them.
2. That no answer opened a further question. The Orc judged it so.

# Closed

Asked whether this is what was settled, the user said:

> yes

So the grilling is closed. What follows was settled before it: the fix ticket for decision tickets is finished with Q7 in it and built, and one small ticket puts Q1 to Q6 onto the method card.

# What it changed

Written after the confirmation, each with a link back here:

- [Grilling](/gate/specs/04-grilling.md), the spec: six additions under its opening (Q1 to Q6).
- [Decision tickets](/gate/specs/03-decision-tickets.md), the spec: one addition under its opening (Q7).
- [Orc](/orc.md): says what each recommended answer gives up (Q1).
- [Tracker](/gate/tracker.md) and [Decision ticket](/artifacts/decision-ticket.md): the ticket store is told what a decision ticket waits on (Q7).

The method card of the Grilling PlayBook is not changed here. It is changed by a ticket cut from the spec, built and checked as any other.

# After the close

One question, on the page. The spec for decision tickets leaves one check to the user: to open the page in COPE's own project and see the list of open decisions under its own heading. The user looked on 2026-11-23, after the plan had landed and the page's Gate had been started again on it, and said:

> I don't see anywhere where I can see "Open decisions" on the COPE frontend

The Orc loaded the page itself. The list is on the Overview, as the ticket asked, between what is happening now and the map. But in COPE's own project what is happening now lists every Runner and every entry of the inbox from earlier sittings, dozens of them, so the heading stands several screens down. The check by eye failed, and nothing automatic could have shown it: no check runs the page's script.

The Orc asked whether the list should move to the top of the Overview, directly under the project's goal and above what is happening now, and recommended yes: open decisions are what waits on the user, so they belong where the user sees them first. The user's answer:

> Yes for now we will still need to think about the Frontends layout and cappablites more Once COPE is more stable and able

So the list moves, for now. The page's layout, and what the page can do, are to be thought through again once COPE is more stable. Written to [Decision tickets](/gate/specs/03-decision-tickets.md), the spec, as an addition, and to the [Frontend](/frontend.md)'s card. It is built by one small ticket, cut, checked and reviewed as any other.

Seen by the Orc while looking, and kept as a finding: the box of Runners lists every Runner of earlier sittings, though the words it shows when it is empty are "None in this sitting".

# Kept for later

Other things the reviewer named that the user does not meet in a grilling, or that a later ticket of the plan settles. They are on the reviewer's report, kept with the plan:

- That the Orc passes an answer once for each answer or once for each round, and where an explanation is kept on the record. For the tickets that build the round's record.
- That a term left open on the user's word leaves a decision that uses it unable to be read back.
- That the fact finder's report pairs each fact with where it came from by their order in two lists, which a check of the report's keys cannot hold.
- Five things on the cards that only a reading holds and no check would catch if they were taken out, the section the Gate puts before a role's words among them.
