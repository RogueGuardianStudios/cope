---
type: Story
title: "A grilling"
description: "A decision is the user's and is not on the map. The Orc asks in rounds, each question with a recommended answer, until nothing is left to ask and the user confirms."
level: macro
owned_by: /cope.md
starts_with: [Map, Decision ticket, Guidance unit]
ends_with: [Map, Record, Decision ticket]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Asks to be grilled on something. Or the Orc meets a decision that is the user's and is not on the map, and says it must be settled before it goes on |  |  | C1 | judgement |  |  |
| 2 | Orc | Tells the Gate it is starting a grilling: what it is about, what must be settled for it to be done, and the cards or the open decision it starts from | Map, Decision ticket |  | C2 | judgement |  |  |
| 3 | Gate | Records the start, and asks the Library for the method of the PlayBook the Orc named, for the cards the Orc named and for the cards those link to. It does not search the map by words |  | Record | C8, C4 | code | Desk | desk:starts-the-orcs-work-by-a-playbook |
| 4 | Library | Returns the PlayBook's method, with its version, and those cards | Guidance unit, Map |  | C8, C4 | code |  |  |
| 5 | Gate | Hands them to the Orc | Guidance unit, Map |  | C3 | code | Desk | desk:starts-the-orcs-work-by-a-playbook |
| 6 | Orc | Asks the user every question that can be asked now, numbered, each with a recommended answer worded so that yes accepts it, and says what each recommendation rests on | Map |  | C1 | judgement |  |  |
| 7 | Orc | Needs a fact for one of the questions, and asks the Gate for a Runner to find it. It does not ask the user |  |  | C2 | judgement |  |  |
| 8 | Gate | Assembles a read-only scoped task in the PlayBook's own fact-finding role, confined to the project, and starts a Runner | Guidance unit, Map | Scoped task | C6, C11 | code | Dispatcher | dispatcher:assembles-the-task, dispatcher:starts-the-playbooks-runners |
| 9 | Runner | Finds the fact and reports it, with where it came from | Scoped task | Report | C7 | judgement | Context, Return | context:pointed-cards-and-one-link, return:truthful |
| 10 | Gate | Checks the report's shape, records it and passes it to the Orc | Report | Record | C3 | code | Dispatcher | dispatcher:checks-the-reports-shape |
| 11 | Orc | Gives the user the fact, with the question it bears on | Report |  | C1 | judgement |  |  |
| 12 | User | Answers. Accepts some recommendations, changes one, asks for more on another, and leaves one unanswered |  | Answer | C1 | judgement |  |  |
| 13 | Orc | Passes each answer on unchanged as it is given, naming the grilling and the round | Answer |  | C2 | judgement |  |  |
| 14 | Gate | Keeps the round on its record: what was asked, what was recommended and on what, the user's words, and which recommendations were accepted and which changed. No other card is changed yet | Answer | Record |  | code | Ledger | ledger:records-rounds-with-the-user |
| 15 | Orc | Explains what the user asked about: the options and what each leads to. Asks the unanswered question again, with those the answers opened | Map |  | C1 | judgement |  |  |
| 16 | Orc | With nothing left to ask, reads back each decision with the card it goes to, each term settled, what is left open, and anything it assumed without asking | Map, Record |  | C1 | judgement |  |  |
| 17 | User | Confirms, or says what is wrong |  | Answer | C1 | judgement |  |  |
| 18 | Orc | Passes the confirmation on unchanged, with each decision as a map change to the card the read-back named, and a decision ticket for each question still open that can be stated sharply | Answer | Map change, Decision ticket | C2 | judgement |  |  |
| 19 | Gate | Records the confirmation | Answer | Record |  | code | Every part | ledger:records-rounds-with-the-user |
| 20 | Gate | Makes the card of the grilling again from its record, as it does each time the record grows, so that each decision can link back to a card the user can open | Record | Map |  | code | Ledger | ledger:writes-a-card-from-the-rounds |
| 21 | Gate | Runs the validation tool on the changes | Map change, Tool | Verdict | C5 | code | Tool runner | tool-runner:runs-it |
| 22 | Library | Applies the changes, each linking back to the card of the grilling | Map change, Verdict | Map | C4 | code |  |  |
| 23 | Gate | Writes the decision tickets, and closes the one the grilling started from with the answer | Decision ticket, Answer | Decision ticket | C10 | code | Tracker | tracker:decision-tickets |
| 24 | Orc | Recommends the next step by one plain test. Where questions are still open or too vague to ask, charting. Where none are, a spec | Map |  | C1 | judgement |  |  |
| 25 | User | Chooses |  | Answer | C1 | judgement |  |  |
| 26 | Orc | Passes the choice on unchanged | Answer |  | C2 | judgement |  |  |
| 27 | Gate | Records the choice | Answer | Record |  | code | Every part | ledger:records-rounds-with-the-user |

Where the user says at step 17 that something is wrong, what is wrong becomes questions and the story goes back to step 6. A new read-back follows, and the grilling ends only when a read-back is confirmed whole. Where a question left open is too vague to state sharply, no ticket is written for it: it stays on the record, and the Orc recommends charting. Where the grilling started from a decision ticket, the Gate takes the ticket up at step 3 and closes it with the answer at step 23. Once each PlayBook says what kinds of card it needs to start, the Gate will also say after step 19 which PlayBooks could start from what is now on the map. That is not built, and until it is the Orc recommends by the plain test of step 24 alone. Research outside the project is not yet possible, since the Gate cannot fetch from outside, and the Orc says so when asked. Where a grilling is left unfinished, a later Orc learns of it from the Gate's answer to "where am I", starts again at step 2 and is handed the record of the rounds so far, and nothing answered is asked again. Where the user chose a spec, [Going down a level](/stories/14-going-down-a-level.md) follows. Where they chose charting, [Charting open decisions](/stories/33-charting-open-decisions.md).

# Opens into lower stories

- Steps 3 and 14, inside the Gate: starting a piece of the Orc's own work by a PlayBook, and recording a round.
- Step 9, inside the Runner: finding one fact and changing nothing.

# Findings

- Settled with the user in the grilling kept at /grillings/2026-11-22-the-grilling-playbook.md, which was itself done this way by hand. Until the Gate can start and record a grilling, each one is kept as a card.
- The Gate knows nothing of grilling by name. It starts a piece of the Orc's own work by whichever PlayBook the Orc names, hands back that PlayBook's method, and records rounds with the user. What a round is for is the PlayBook's to say.
- A grilling brings its own fact finder. No PlayBook reaches into another for a role, and none calls another.
- The Gate saying which PlayBooks could start next is not a step of this story yet. It needs each PlayBook to say what kinds of card it needs to start, and more than one PlayBook in force in a project. Neither is built, and neither is specified yet: both wait on the grilling of Wayfinder.
- Silence is never a yes. A question left unanswered at step 12 is asked again at step 15, and the grilling cannot reach step 16 with it open unless the user says to leave it open.
- An answer is recorded the moment it is given and reaches no other card until the confirmation. In the first grilling one answer in round 3 changed two answers of round 1. Settled in the grilling kept at /grillings/2026-11-22-open-decisions-of-the-grilling-spec.md, with decision tickets, which the user said are needed now.
- Walked by the user on 2026-11-22, who had three faults put right: the card written from the record had no step, the Gate's steps named no part of the Gate, and a step had the Gate say which PlayBooks could start, which it cannot do yet.
- The card of the grilling is made again each time its record grows: after each round at step 14, at the confirmation at step 20, and when the next step is chosen at step 27. So an unfinished grilling can be opened, and its card says it is not closed. Settled in the grilling kept at /grillings/2026-11-22-open-decisions-of-the-decision-tickets-spec.md.
