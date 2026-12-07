---
type: Procedure
name: first-contact
title: "First Contact"
description: "A repository that already holds code is read, from its files to a map of it, with nobody asked: its taxonomy, its code graph and its ontology, and a card that says how right it came out."
status: draft
---

# What it is for

Meeting a repository that already holds code. It gives the project's taxonomy, its code graph and its ontology, to the best the Gate and its Runners can do, and it asks nobody anything on the way. What it writes is marked as extracted from the code and reviewed by nobody. A user's interview and a Retro put right what it got wrong.

It needs no goal. What is in a repository does not depend on what anyone means to do with it.

# The stages

| Stage | Done by | What it gives | What it is held against |
|---|---|---|---|
| facts | the Gate | The kinds of file, what each file uses, the types the code declares, and the taxonomy card | Nothing. These are read from the files, by the way each WorkBook names |
| top level | the mapper role | The parts of the whole project, how they talk, whose each is, and kinds of the project's own | The files: a part's files must be there, and no file goes to two parts |
| lower levels | the mapper role, one for each part large enough | The parts of each of the project's own larger parts | The files tied to that part, and no others |
| behaviours | the reader role, one for each part of the project's own code | What each part does, and what it is for | The code: each behaviour quotes the file that shows it, and the Gate finds the quote |
| stories | the story-finder role, one for each level that has parts | What each level does from start to end, as steps taken by its parts | The map: every hand-off follows a connection |
| check | the map-checker role, one for each card | A verdict on every purpose, behaviour, connection and story | The code, read by a Runner that was not given how the claim was come to |
| report | the Gate | A card that says what was made and how right it came out | Counts the Gate makes itself |

A stage may say `given_back_at_hand_in`: how many times a Runner's report is given back as it is handed in, in the same call, with what did not hold. The Runner puts it right in the session it is in, which costs far less than a second session. So far the Gate does this for the stories stage only.

A Runner whose report does not hold once its session has ended is asked again in its own session, with what did not hold, as many times as its stage's `rounds`. On the last round what holds is kept and the rest is left out. A Runner that hands in nothing is started once more.

A stage does what is not yet done. First Contact that was stopped is started again and goes on.

# What nobody is asked

Anything. No Runner in it can ask the Orc or the user. What a Runner cannot settle from the files it says it did not understand, and that is gathered on the report card.

What First Contact cannot give is what the project is for. It writes what the project appears to be, and leaves the purpose to the user.

# What is to change

Said by the user on 2026-11-22: First Contact is to be adjustable, and not written into the Gate at all. As it stands the Gate knows each stage by its name and carries it out in its own code. So this card can put the stages in another order, change who fills them and change their numbers, and it cannot add a stage or change what one does. It is to become something the Gate carries out with no knowledge of its own of what First Contact is.

# The procedure

The Gate reads this block and nothing else on this card. `side_by_side` is how many Runners work at once. The Gate knows each stage by its name, and carries it out; the order, the role, the rounds and the numbers are here. A stage may also carry `adds`: words added to the task of every Runner of that stage.

```json
{
  "side_by_side": 4,
  "stages": [
    { "name": "facts" },
    { "name": "top level", "role": "mapper", "rounds": 3 },
    { "name": "lower levels", "role": "mapper", "rounds": 2, "where_a_part_has_more_code_files_than": 10, "levels_down": 1 },
    { "name": "behaviours", "role": "reader", "rounds": 2 },
    { "name": "stories", "role": "story-finder", "rounds": 2, "given_back_at_hand_in": 3 },
    { "name": "check", "role": "map-checker", "rounds": 1 },
    { "name": "report" }
  ]
}
```
