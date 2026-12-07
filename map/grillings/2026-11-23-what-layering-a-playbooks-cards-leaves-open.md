---
type: Note
title: "Grilling: what layering a PlayBook's cards leaves open"
description: "The record of the grilling that settles what the spec writer could not find on the cards when it wrote the spec for a PlayBook's cards being layered, code that was built before any spec was agreed. Kept by hand until the Gate can record a grilling itself."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-23T00:00:00Z }
---

# What this is

The record of one grilling, kept by hand as [the first one](/grillings/2026-11-22-the-grilling-playbook.md) settled. Its read-back was confirmed by the user on 2026-11-23; its answers are not yet on any card (see "The user's confirmation" at the end).

# What called for it

On 2026-11-23 the user decided what becomes of the three pieces of Gate code written before any spec was agreed: "Keep, and bring each under a spec". It is on [the record of the grilling of the Grilling spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), after the close. The first of the three is a PlayBook's cards being layered: a project's own version, or a studio's, of a card standing in place of the PlayBook's own. The behaviour is on the [Librarian](/gate/librarian.md)'s card.

A fresh agent in the spec-writer role was told to write the spec from the cards and the user's decisions and never from the code, and to list whatever the code does that nobody decided. It reported "not ready". It found eight behaviours the cards do hold, and fifteen choices the code makes that no card and no decision of the user's holds. Several of them change what the eight mean. A decision that is the user's and is not on the map starts a grilling, so this one was started. The spec writer is resumed when it closes.

# Facts found

- No project uses a layer today. COPE's own project and the copy of Box2D hold no version of any PlayBook's card, and their settings name no studio's folder. So nothing has to be moved, whichever way these are answered.
- In COPE's own project git leaves the whole of COPE's folder out, the settings and the Gate's own folder with it. A project's own version of a card is kept in the Gate's own folder. So it is on one machine, in one copy of the project, with no history.
- COPE now ships two PlayBooks, the Runner's and Grilling. A studio's folder names no PlayBook: its cards are laid over whichever PlayBook the project's settings name.
- The PlayBooks COPE ships hold only cards. Where a layer holds a card, the Gate reads from a copy of the PlayBook it puts together, and that copy holds only cards.
- The code does not do one of the eight behaviours the cards hold: the page is not told which cards came from a layer.
- One existing check asserts something nobody decided: that a studio's version of a PlayBook's front card changes the version number the record holds.

# Round 1

Each question is one open decision, in the Orc's words, worded so that "yes" accepts the answer the Orc recommends, with what that rests on and what it gives up.

| # | Question, with the recommended answer | Rests on | Gives up |
|---|---|---|---|
| Q1 | A version stands in for the card at the same place in the PlayBook: the same folder and the same file name. Where the PlayBook as put together then holds two cards that give one role, or one pattern, the same name, nothing is started by it, and the reason names both cards? | The Librarian's card says "the one of its name" and no card says what makes it the same card. The code goes by place. Today a version put in the wrong folder leaves both cards in, and which one is read depends on the order the machine lists folders in. | A project's version must sit in the same folder as the card it stands in for. A doubled name stops work until one card is taken out. |
| Q2 | A layer may add a card the PlayBook does not hold, such as a new role. No layer may take a card away? | The Library's card: a project may layer its own rows, branches and checks over a pinned unit. It is what the code does. | A project cannot drop a role it does not want. It can only put its own in its place. |
| Q3 | A layer may hold its own version of a PlayBook's front card, but the PlayBook's name and its version number are always read from the PlayBook's own front card? | The Library's card: every selection is recorded with the unit's version. Today a layer's front card can change the name the record calls the PlayBook by, while the project's own versions are still looked for under the old name. | A studio cannot give its variant a version number of its own. The record tells variants apart by the layer and by the hash of the words. One existing check asserts the opposite and would be changed. |
| Q4 | Where the PlayBook's own card has changed since a version was first put over it, the Gate says so and never stops work for it: on a Runner's task, in "where am I" and on the page? | A version stands in whole, so a later change by the PlayBook's author to that card never reaches the project, and today nobody is told. The Orc's own reading of the user's rule that nothing that matters is done quietly. | More to build: the Gate must remember which words a version was first put over. A notice the user may come to pass over. |
| Q5 | A project's own versions are kept in a folder inside the project that git keeps, so they travel with the project and have a history? | Today they are in the Gate's own folder, which git leaves out. A fresh copy of the project, or a colleague's, works by the PlayBook's own cards and nothing says so. The Guidance unit card shows a project's layer as a folder in the project. | The code that writes an adopted change has to write to the new place. The versions are seen by everyone who has the repository. Where exactly the folder is, is a question for the next round. |
| Q6 | Inside a studio's folder there is one folder for each PlayBook, called by the PlayBook's name, as the project's own versions are arranged? | Today a studio's folder names no PlayBook, and its cards are laid over whichever PlayBook the settings name. COPE now ships two PlayBooks. | A change to an arrangement nobody uses yet. It also takes away the reason a PlayBook found by its name was given no studio's version; whether that is lifted is a question for the next round. |
| Q7 | There are three layers and no more: the PlayBook's own, one studio's, and the project's own. Settings that name a second studio's folder, or a layer by any other name, are refused? | The cards name three. For WorkBooks the code already refuses a layer that is not one of the three. For a PlayBook the code takes any number, by any name. | A company with two levels above a project, such as a group and a team, cannot have both. It can be added later by a decision. |
| Q8 | Where the settings name a studio's folder that is not there, or name a layer with no folder, nothing is started and the reason names it. A folder that is there and holds no card is fine? | The Runner's Guidance card: guidance that is named and is not there stops the Runner and is never quietly left out. The Library's card: it never falls back silently. Today it is read as holding nothing, without a word. | A shared folder that has been moved or is not reachable stops all work in the project until it is put right. |
| Q9 | Every version is checked when the layers are put together. One that cannot be read, is not a role the Gate would start, or is not a sound pattern stops the start, and the reason names the layer and the card? | The vocabulary: where no rule covers a case, code refuses. Today a bad version is found only when that card is used, and the reason does not say the card came from a layer. | One bad card in a layer stops every start by that PlayBook, the roles it does not touch as well. |
| Q10 | A version may be put into a layer by hand. Wherever the Gate says which layer a card came from, it also says when the version is not one the Gate itself wrote on the user's word? | A studio's version can only be made by hand today. For the map's own cards the Library reports a card edited by hand. | Anyone who can write to the folder can change what a Runner is told, with no word of the user's on the record. It is said, and it is not stopped. |
| Q11 | The layers are read afresh each time anything is started, as built. A Runner at work keeps the words it was started with. Holding versions still for a whole plan waits on pinning? | It is what the code does. The Runner's Guidance card notes holding guidance still for an approved plan as wanted and not built. | Where a layer changes while a plan is being built, its Runners can work under different versions. The record shows it, by the hash of the words. Nothing prevents it. |
| Q12 | How the Gate puts the layers together is left to the code. The spec holds two things about it: what is read is the words the layers hold now, so a put-together copy that was changed afterwards is not trusted; and a file of a PlayBook that is not a card is not lost? | No card speaks of a copy. Today a copy is trusted by its name and never checked again, and it holds only cards. | A little more work at each start. Old copies are still never cleared and pile up slowly; that is kept as a finding. |
| Q13 | A task records the card and the layer that won, as built, and no more for now. The studio's folder, what pins it, and a version that was set aside by a more particular one wait on pinning? | The Librarian's card asks only for the layer each card came from. The hash already says exactly which words were given. | The record does not show that a studio's version was there and was set aside by the project's. |
| Q14 | The start of the Orc's own work, the start of a step of a pattern, and the start of First Contact each say which layer a card came from, as a Runner's task does? | Today each throws the list away. The Orc cannot tell that the method it was handed is the project's own, and the page cannot be told either. | Three more places change, one of them in code the Grilling plan is still building, so it is built after that plan has landed. |
| Q15 | A PlayBook that gives itself no name is refused. What becomes of two PlayBooks that give themselves the same name is left to the grilling of more than one PlayBook in force? | Today a project's own versions are kept under the PlayBook's name alone, and for a PlayBook with no name the folder that holds every PlayBook's versions is itself taken as its layer. | Two PlayBooks of one name share a project's versions for now. |
| Q16 | The page being told which cards are the project's own, standing in place of the PlayBook's own, belongs to this spec. It is not built, so it becomes a fix ticket: what the page reads of a PlayBook names the layer of each such card, and the page marks it? | The journey "COPE learns from its own work", step 4. A version can be looked at however it came to be there, so it belongs here and not with the spec for adopted changes. | Some work on the page now, though the user has said the page's layout is to be thought through again later. |

Asked on 2026-11-23.

## The user asked for what each way gains and loses

The user's words:

> ok I am not an expert on thoses 16 questions so I'm going to need pros and cons with a recomindation for each

The Orc gave, for each question, the ways it could go, what each gains and what each loses, and its recommendation. No recommendation changed. What it gave:

What layering is: a PlayBook is a set of instruction cards for agents. Layering lets one project, or a studio (a house style across several projects), keep its own edit of one card without touching the original. When COPE learns from its work and the user adopts a change to a card, that change is kept as the project's own version.

**Q1. What counts as the same card.**
- By place, and a doubled role name is refused (recommended). Gains: it is predictable, and a file put in the wrong folder is caught. Loses: a misplaced file stops work until it is put right.
- By the role's name, wherever the file sits. Gains: forgiving about where a file is put. Loses: cards that are not roles, such as a method, have no such name to match by.
- As built: by place, doubles not caught. Gains: nothing to build. Loses: which of two cards is read can differ from one machine to another.

**Q2. Adding and taking away.**
- Add yes, take away no (recommended, as built). Gains: a project can add a role of its own, and no layer can hollow a PlayBook out. Loses: a project cannot drop a role.
- Stand in only, no adding. Gains: simplest, and a misnamed file never quietly becomes a new card. Loses: a project that needs one more role must copy the whole PlayBook.
- Both. Gains: most freedom. Loses: a layer could take the checker out of a PlayBook and weaken the process.

**Q3. The front card.**
- May be layered, name and version always the original's (recommended). Gains: the record always says truthfully which PlayBook and which version. Loses: a studio cannot number its own variant, and one existing check changes.
- Layered like any card, as built. Gains: nothing to change. Loses: the record can name a version the PlayBook's author never made, and a layer that changes the name loses the project's versions.
- Never layered. Gains: simplest. Loses: the rules every role holds to, which are on that card, cannot be changed for one project.

**Q4. When the original changes under a version.**
- Say so, never stop work (recommended). Gains: the user learns that an author's fix is not reaching the project. Loses: more to build, and one more notice.
- Say nothing, as built. Gains: nothing to build. Loses: a project drifts from its PlayBook and nobody knows.
- Stop until the user has looked. Gains: cannot be missed. Loses: one update to a PlayBook stops work in every project that holds a version.

**Q5. Where a project's versions are kept.**
- In the project, kept by git (recommended). Gains: they travel with the project, have a history, and a colleague gets the same. Loses: everyone with the repository sees them, and the code that writes an adopted change must write to the new place.
- In the Gate's own folder, as built. Gains: nothing to change. Loses: on a fresh copy of the project, or a new machine, they are gone and nothing says so.
- The Gate's folder first, the repository on the user's word. Gains: try alone, then share. Loses: two places to explain and more to build.

**Q6. How a studio's folder is arranged.**
- One folder for each PlayBook (recommended). Gains: a studio's card for one PlayBook can never be laid over another. Loses: a change to something built that nobody uses yet.
- As built, no PlayBook named. Gains: nothing to change. Loses: with two PlayBooks shipped, a studio's card goes over whichever one the settings name.

**Q7. How many layers.**
- Three and no more (recommended). Gains: it matches the cards and how WorkBooks work, and a slip in the settings is caught. Loses: a group and a team cannot each have a layer.
- Any number, as built. Gains: freedom. Loses: which version wins depends on the order of a list in the settings, and the record can name layers nobody defined.

**Q8. A studio's folder that is named and is not there.**
- Nothing is started, and the reason names it (recommended). Gains: nobody works by the wrong instructions without knowing. Loses: a shared folder that cannot be reached stops work.
- Work is started, and the task says the folder was missing. Gains: work goes on. Loses: agents work without the studio's rules, and it is said only in a record someone has to read.
- Say nothing, as built. Gains: nothing to build. Loses: the same, with nothing said.

**Q9. A version that is broken.**
- Check every version first, and refuse (recommended). Gains: found at once, with the layer named, and not half way through a plan. Loses: one bad card stops everything by that PlayBook.
- Found when the card is used, with the layer named. Gains: roles the bad card does not touch keep working. Loses: found late, perhaps after other work of the plan is done.

**Q10. Versions put in by hand.**
- Allowed, and the Gate says which versions it did not write on the user's word (recommended). Gains: a studio's layer can exist at all today, the user can edit a card directly, and the record tells an adopted version from one that was slipped in. Loses: it is said and not stopped.
- Allowed and not said, as built. Gains: nothing to build. Loses: no telling an adopted version from any other.
- Only what the Gate wrote is read. Gains: every version leads back to the user's own words. Loses: no studio's layer until that is built, and no putting a card right by hand.

**Q11. When the layers are read.**
- Afresh at each start, as built (recommended). Gains: an adopted change is in force at the next start, and nothing to build. Loses: a layer changed while a plan is built gives that plan mixed versions.
- Held still for one step. Gains: one step is of a piece. Loses: more to build, and a plan is still not held.
- Held still for a plan. Gains: what is wanted in the end. Loses: it needs pinning, which is not built.

**Q12. How the layers are put together.**
- Left to the code, with two things required (recommended). Gains: the spec says what must be true and not how, and a copy that was changed or is out of date cannot be read. Loses: a little more work at each start; old copies still pile up.
- Trust the copy, as built. Gains: nothing to change. Loses: a copy changed afterwards is read with no notice, and a file that is not a card is missing from it.
- No copy at all. Gains: nothing to go out of date. Loses: working code written again for nothing the user would see.

**Q13. What the record holds about a layer.**
- The card and the layer that won, as built (recommended). Gains: nothing to build, and the hash already says exactly which words. Loses: no trace of a studio's version that the project's set aside.
- More: the folder, what pins it, what was set aside. Gains: a Retro could see a studio's version being hidden. Loses: more to build now, for pins that do not exist yet.

**Q14. Who else says which layer.**
- The Orc's own work, a step and First Contact say it too (recommended). Gains: the Orc knows the method it was handed is the project's own, and the page can be told. Loses: three places change, after the Grilling plan has landed.
- Only a Runner's task, as built. Gains: nothing to build. Loses: nothing else in the record tells.

**Q15. Names.**
- No name is refused; the same name twice is left for later (recommended). Gains: closes a real muddle cheaply. Loses: two PlayBooks of one name stay muddled.
- Settle the same name now, by keeping versions by name and version number. Gains: complete. Loses: each time a PlayBook's version goes up, a project's versions would stop applying, which is a larger decision than this one.
- As built. Gains: nothing to build. Loses: both muddles stay.

**Q16. The page.**
- It belongs to this spec, and a fix ticket builds it (recommended). Gains: the user can see what has been changed for the project without reading files. Loses: page work before the layout is thought through again.
- Only what the page reads names the layer now; the mark on the page waits for the layout. Gains: no page work done twice. Loses: the user cannot see it until then.

## The user's answer to round 1

> agree with the recomindations

The Orc's reading: all sixteen recommended answers are accepted, Q1 to Q16, each as the question words it. The user's words came after the Orc's message that gave what each way gains and loses, which ended by naming two other things that wait on the user, the two first decision tickets not yet written. The Orc does not read these words as an answer to those two: it asked.

# Facts found for round 2

- COPE writes nothing to a project's own list of what git leaves out. In COPE's own project that list leaves the whole of COPE's folder out, and that folder also holds things that belong to one machine: the settings, which name a program by its place on this machine, and the worktrees.
- The rule that a PlayBook found by its name has no studio's version is in three places: the answer to Q1 of [the grilling of the two plans' open decisions](/grillings/2026-11-23-open-decisions-of-the-two-plans.md), the first addition of 2026-11-23 to the agreed spec for [Grilling](/gate/specs/04-grilling.md), and one landed test. The reason recorded for it was the fact that a studio's folder names no PlayBook. Q6 takes that fact away.
- The setting that names a studio's folder is `playbook_layers`, a list. It is a different setting from `guidance`, which names the folders of WorkBooks. The code also takes an entry in it called "project".

# Round 2

Three questions that the answers to round 1 opened. Each is worded so that "yes" accepts the first way, which is the one the Orc recommends; the other ways follow it with what each gains and loses.

| # | Question, with the recommended answer | Rests on | Gains | Loses | The other ways |
|---|---|---|---|---|---|
| Q17 | A project's own versions are kept in a folder of their own at the top of the project, `own-playbooks`, with one folder inside it for each PlayBook, by the PlayBook's name. A setting may name another place? | Q5 and Q6. COPE's own folder also holds things that belong to one machine, and projects leave the whole of it out of git. | Git keeps the versions unless a project says otherwise. They are in plain sight. They are arranged as a studio's are. | One more folder at the top of each project that holds a version. | Inside COPE's folder, outside the Gate's own. Gains: everything of COPE's is in one place. Loses: wherever a project leaves COPE's whole folder out of git, as COPE's own does, the versions still do not travel until that project's list is changed by hand. |
| Q18 | Now that a studio's folder holds one folder for each PlayBook, a PlayBook found by its name reads a studio's version like any other. The rule that it has none is lifted? | Q6. The reason recorded for the rule was that a studio's folder names no PlayBook. | One rule for every PlayBook, however it is found. | It changes an answer of an earlier grilling, an addition of the agreed spec for Grilling, and one landed test, so it is a change to what done is, said here and not made quietly. One more thing in the fix ticket. | The rule stays until more than one PlayBook in force is settled. Gains: no agreed spec changes now. Loses: two ways of reading a PlayBook stay, with the reason for the difference gone. |
| Q19 | The setting stays as it is called today, apart from the one that names WorkBooks' folders, and holds at most one studio's folder and at most one place for the project's own, until the settings as a whole are specified? | Q7 and Q17. The Rules, which own the settings, are a stand-in today. | Nothing is renamed twice. | Two settings name folders of guidance for now, one for WorkBooks and one for PlayBooks. | Both under the one setting that names WorkBooks' folders. Gains: one place to look. Loses: a change to a setting whose whole shape is to be decided later anyway. |

Asked on 2026-11-23.

## The user's answer to round 2

> agree with the recomindations Q17-19

The Orc's reading: the three recommended answers are accepted, Q17, Q18 and Q19, each as the question words it.

# Read-back

Put to the user on 2026-11-23. Nothing is written to another card until the user confirms.

## Goes to the spec for a PlayBook's cards being layered, which the spec writer is resumed to finish

All nineteen answers. The spec is written from the cards and these answers, never from the code. Once the user has agreed it, a reviewer reads the code against it and what it finds becomes fix tickets.

## Goes also to the [Librarian](/gate/librarian.md)'s card

- Q1: a version stands in for the card at the same place; a doubled name of a role or a pattern is refused, naming both cards.
- Q2: a layer may add a card and may not take one away.
- Q3: a layer may hold a front card, and the PlayBook's name and version are always its own.
- Q4: the Gate says when the PlayBook's own card has changed under a version, and never stops work for it.
- Q7: three layers and no more; anything else in the settings is refused.
- Q8: a studio's folder that is named and is not there stops the start, with the reason; an empty one is fine.
- Q9: every version is checked when the layers are put together, and a bad one stops the start, naming the layer and the card.
- Q10: a version may be put in by hand, and the Gate says which versions it did not write on the user's word.
- Q14: the start of First Contact says which layer a card came from.
- Q15: a PlayBook that gives itself no name is refused.
- Q18: a PlayBook found by its name reads a studio's version like any other.

## Goes also to the Guidance unit's card

- Q5 and Q17: a project's own versions are kept in the project, in `own-playbooks`, one folder for each PlayBook, where git keeps them; a setting may name another place.
- Q6: a studio's folder holds one folder for each PlayBook, by its name.

## Goes also to other parts' cards

- Q14: the [Desk](/gate/desk.md)'s card, for the start of the Orc's own work, and the [Dispatcher](/gate/dispatcher.md)'s, for the start of a step of a pattern.
- Q16: the [Frontend](/frontend.md)'s card and the Desk's: what the page reads of a PlayBook names the layer of each card that came from one, and the page marks it.

## Answers of earlier grillings that these change

- Q18 changes the answer to Q1 of [the grilling of the two plans' open decisions](/grillings/2026-11-23-open-decisions-of-the-two-plans.md), and the first addition of 2026-11-23 to the agreed spec for [Grilling](/gate/specs/04-grilling.md): a PlayBook found by its name no longer goes without a studio's version. Both get a note that says so and names this record. One landed test changes with it. It is a change to what done is, and it is made on the user's word here.

## Stays in the spec and on no part's card

Q11 (read afresh at each start), Q12 (how the layers are put together is the code's, with two things required), Q13 (what a task records about a layer), Q19 (the setting stays as it is called).

## Left open

- What becomes of two PlayBooks that give themselves the same name. It waits on the grilling of more than one PlayBook in force.
- Holding versions still for a whole plan, and recording the studio's folder and what pins it. Both wait on pinning.
- Clearing the old copies the Gate puts together. Kept as a finding.

## Assumed without asking

- That what the reviewer finds is built after the Grilling plan has landed, since Q14 changes code that plan is still building.
- That the code that writes an adopted change is moved to write where Q17 says in the same fix work, though how a change is adopted is the other spec's: otherwise a change would be written where nothing reads it.
- As recorded before: that layering comes first of the three pieces of code, and the other two when agent patterns and First Contact are specified again.

# The user's confirmation

Asked on 2026-11-23 as three questions, each worded so that "yes" took the Orc's recommendation, after the user asked for what each gains and loses ("I am not an expert on this. I need pros and cons, and recomindations").

| # | Asked | The user's words |
|---|---|---|
| 1 | Do you confirm the nineteen answers and where each goes, as the read-back lists them? | "yes to all 3" |
| 2 | Is the first assumption reworded, from "is built after the Grilling plan has landed" to "is built when layering is picked up from parked"? The other two stand as written. | "yes to all 3" |
| 3 | Does the writing onto the cards wait, parked with the rest of layering? | "yes to all 3" |

What follows from it:

- The read-back is confirmed. The first line under "Assumed without asking" now reads: that what the reviewer finds is built when layering is picked up from parked. It is left above as it was put to the user.
- **Nothing is on any card yet.** The Librarian's, the Guidance unit's, the Desk's, the Dispatcher's and the Frontend's cards, and the notes on the two earlier records, are not written, and the spec is not finished. They wait until layering is picked up again. Until then these answers are decided and not shown, and are not to be counted as done.
