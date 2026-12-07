---
type: Note
title: "Grilling: the open decisions of the two plans"
description: "The record of the grilling that settles what the slicers and the plan critics could not find in the two agreed specs when the plans for decision tickets and for Grilling were cut. Kept by hand until the Gate can record a grilling itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-23T00:00:00Z }
---

# What this is

The record of one grilling, kept by hand as [the first one](/grillings/2026-11-22-the-grilling-playbook.md) settled. It is closed: the user's confirmation is under "Closed", near its end.

# What called for it

The user agreed two specs on 2026-11-22: [decision tickets](/gate/specs/03-decision-tickets.md) and [Grilling](/gate/specs/04-grilling.md). Each was cut into a plan by a fresh agent in the slicer role of the Runner PlayBook, started by hand, and each plan was put to a fresh agent in the plan-critic role, which was given the plan and not the slicer's reasoning.

- **Decision tickets:** five tickets. The first critic had five objections and the slicer answered them. A second critic had three, and the slicer is answering those. One of the three is not the slicer's: the branch a builder's worktree is made from is behind. No decision of the user's about the spec is open.
- **Grilling:** eight tickets, in one chain. The critic had ten objections. The slicer answered six, and reported `not ready` on the rest: four decisions that neither the spec nor a card holds.

A decision that is the user's and is not on the map starts a grilling, so this one was started. It holds the four, and three more that are the user's to give before anything is built.

# Facts found

By the slicers and the critics, in the code, and passed on here:

- A project's own version of a PlayBook's card is kept in a folder named for the PlayBook. A studio's is kept in one folder that names no PlayBook, because a project has had only one PlayBook until now.
- A card of this map runs to several thousand words and may link to ten others.
- A change to the map can be a step that writes no line: taking a line away, taking a connection away, changing a title or a description, or marking a part as reviewed.
- The Orc's instructions have a part, "From a goal to a map", that tells the Orc to take what is open to the user one thing at a time, in a set order.
- The Gate makes a builder's worktree from the branch `cope/integration` and lands onto it. That branch is an older point on the same line as `main`, 57 commits behind. It has neither of the two specs, nor the tools the tickets' checks run.
- The real ticket store was tried in a throwaway folder outside the project by one slicer and one critic, and every command the plan rests on worked. What that does not show is the Gate's own code that will call those commands, because the automatic checks use a stand-in for the store.

# Round 1

Each question is one open decision, in the Orc's words, with the answer the Orc recommends, what that rests on, and what it gives up.

| # | Question | Recommended | Rests on | Gives up |
|---|---|---|---|---|
| Q1 | A PlayBook found by its name, as Grilling is, has no studio's version of its cards until several PlayBooks in force is settled with Wayfinder. Only a project's own version stands in place of the PlayBook's? | Yes. | The second grilling's Q1, which held several PlayBooks in force for Wayfinder, and the Orc's own judgement. | A studio cannot keep its own Grilling method yet. A project can. The spec's words "or a studio" wait. |
| Q2 | When the Orc starts a piece of its own work, the cards it named are handed back whole. The cards those link to are handed back as a pointer each: where the card is, its title and what it is about. The Orc reads those that bear on the subject before the first round? | Yes. | The Desk's card, which says it keeps replies small, a summary and pointers, and the fact of how long cards are. | The Orc can miss a decision on a linked card it did not open. It is trusted to open the ones that matter. |
| Q3 | At the confirmation the Gate writes the link back itself: it ends each line a decision adds or replaces with a link to the card of the work, with the round and the number of the question. A new card gets the link as a line of its own. A step that leaves no line to carry a link, such as taking a line away, is not taken as part of a confirmation and is made afterwards as an ordinary change? | Yes. | How the cards carry it today, done by hand, and COPE's own rule that what code can hold is not left to an agent. | A confirmation cannot take a line away or change a title. Such a change is made after it, and is not tied to the grilling in the record. |
| Q4 | The part of the Orc's instructions called "From a goal to a map" is reworded: its steps keep their order, and what is open at each step is put to the user as a grilling, in rounds, and no longer one thing at a time? | Yes. | The first grilling's Q2, that grilling is the one method wherever a decision of the user's is needed, and the spec's "whenever". | The way a new project is talked through changes, shortly before the day both ways of starting must work, and it has not been tried. |
| Q5 | Before the first ticket is built, the branch `cope/integration` is brought up to `main`. It is a plain catch-up, since it is an older point on the same line. Tickets land onto it. When the last ticket of a plan has landed and every check passes on the whole, `main` is brought up to it? | Yes. | The facts above, and the user's standing yes to commit each slice as its tests and checks pass. | Nothing the Orc can see. The older point stays in the history. |
| Q6 | Once the decision tickets plan has landed, and before COPE's own tickets are touched, the Orc tries all six acts once, through the Gate as built, on a throwaway project with the real ticket store: write, read, say which can be taken, take up, put down, close? | Yes. | The slicer's and the critic's finding that no check shows the Gate's own code against the real store. | A few minutes. |
| Q7 | Each plan may be built as soon as a critic has no objections to it, without coming back to the user first: decision tickets first, and Grilling after it has landed. A plan that ends as not agreed, or finds another decision of the user's, comes back to the user and is not built? | Yes. | The Orc's own judgement: the user has seen the outline of both plans, and the time left. | The user does not read the final words of each ticket before it is built. They are kept, and a ticket's review is by a third agent against those words. |

Asked on 2026-11-23. The user's answer, to all seven:

> yes to all

Accepted as recommended: Q1 to Q7. None was changed. No answer opened a further question, so no second round was asked.

# Read-back

Put to the user on 2026-11-23, before the closing confirmation. Each decision names where it goes once the user confirms.

## Goes to the spec for Grilling, as additions made after it was agreed, and from there to the plan

- A PlayBook found by its name has no studio's version of its cards until several PlayBooks in force is settled with Wayfinder. Only a project's own version stands in (Q1). Also to the Librarian's card.
- When the Orc starts a piece of its own work, the cards it named are handed back whole, and the cards those link to as a pointer each: where the card is, its title and what it is about. The Orc reads those that bear on the subject before the first round (Q2). Also to the Desk's card.
- At the confirmation the Gate writes the link back itself, at the end of each line a decision adds or replaces, with the round and the number of the question. A new card gets it as a line of its own. A step that leaves no line to carry a link is not taken as part of a confirmation, and is made afterwards as an ordinary change (Q3). Also to the Ledger's card.
- "From a goal to a map" in the Orc's instructions is reworded: its steps keep their order, and what is open at each step is put to the user as a grilling, in rounds (Q4). Also to the Orc's card.

## Goes to this record only, as the user's word for things the Orc does by hand

- `cope/integration` is brought up to `main` before the first ticket is built. Tickets land onto it. When the last ticket of a plan has landed and every check passes on the whole, `main` is brought up to it (Q5).
- Once the decision tickets plan has landed, and before COPE's own tickets are touched, the Orc tries all six acts once, through the Gate as built, on a throwaway project with the real ticket store (Q6).
- Each plan may be built as soon as a critic has no objections to it, without coming back to the user first: decision tickets first, Grilling after it has landed. A plan that ends as not agreed, or finds another decision of the user's, comes back and is not built (Q7).

## Answers of earlier grillings that these change

None. Q2 narrows the second grilling's Q3, which said the Gate hands back the cards named and the cards they link to, and did not say in what form.

## Left open

The three questions kept for decision tickets, below.

## Assumed without asking

1. The user's "yes to all" was taken as yes to each of the seven.
2. That an addition to an agreed spec, on the user's word in a grilling, is written onto the spec's card as the one made at the agreement was, and does not need the spec replaced by a new one.
3. That no answer opened a further question. The Orc judged it so.

# Closed

Asked whether this is what was settled, the user said:

> yes

So the grilling is closed. Its next step was settled inside it (Q7): each plan is built once a critic has no objections to it, decision tickets first.

# What it changed

Written after the confirmation, each with a link back here:

- [Grilling](/gate/specs/04-grilling.md), the spec: four additions under its opening (Q1 to Q4).
- [Desk](/gate/desk.md): cards named are handed back whole, and the cards they link to as pointers (Q2).
- [Librarian](/gate/librarian.md): a PlayBook found by its name has no studio's layer yet (Q1).
- [Orc](/orc.md): what is open at each step of working out a map is put to the user in rounds (Q4).

One thing differs from the read-back. It said Q3, the Gate writing the link back, goes also to the Ledger's card. That was the wrong part: the link is written where a change to the map is applied, which is not the Ledger. It is on the spec, which is what the plan is cut from, and on no part's card.

Q5, Q6 and Q7 are the user's word for things the Orc does by hand, and are kept on this record only.

# After the close

One question. The second critic of the plan for Grilling found a fault in what Q3 settled: the Gate ends each line a decision adds or replaces with the link, but on a part's card a behaviour's line must end with its name, or the tool that walks the map cannot read it. By hand the link has gone before the name.

The user asked for the options. The Orc gave three: (A) the Gate puts the link before a behaviour's name where a line ends with one, and at the end of the line otherwise, as the cards carry it today; (B) the link always goes last, and the tool is changed to read a name that a link follows; (C) the link does not go on the line, and the Gate adds a line of its own to the card, which would undo Q3. It recommended A, since Q3 rested on how the cards carry it today, and asked whether it is A. The user's answer:

> do it

Written to [Grilling](/gate/specs/04-grilling.md), the spec, beside its third addition.

# Kept for decision tickets

Three sharp questions the slicer and the critic raised that hold nothing up. Each becomes a decision ticket once decision tickets are built, with the user's words agreeing to it:

1. Once a grilling is confirmed it counts as finished. Should a decision or a ticket the Gate refused at the confirmation be able to be passed again, still tied to that grilling?
2. A grilling that is never confirmed stays listed as unfinished for ever. Should there be a way to drop one?
3. If the user's words in a grilling hold a link to a card that is not there, the map's own check fails for the whole map. Should the Gate guard the grilling's card against that?
