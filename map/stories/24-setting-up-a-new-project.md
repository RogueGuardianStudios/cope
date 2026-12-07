---
type: Story
title: "Setting up a new project"
description: "A new project has just been created. A preset that fits it is offered, and the settings that cannot be changed later are confirmed before they are locked in."
level: macro
owned_by: /cope.md
starts_with: [Project, Preset, Setting]
ends_with: [Setting, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Runs the fact-detecting tool on the new project's folder. Where the folder is empty, takes as a fact what the user has told the Orc the project will be | Tool | Verdict | C5, C12 | code | Tool runner |  |
| 2 | Orc | Asks which presets there are |  |  | C2 | judgement |  |  |
| 3 | Gate | Returns the presets from its store, each with what it sets and which of its settings cannot be changed later | Preset |  | C3 | code | Rules |  |
| 4 | Orc | Chooses the ones that fit the facts and puts them to the user | Preset, Verdict |  | C3, C1 | judgement |  |  |
| 5 | User | Picks one, or none |  | Answer | C1 | judgement |  |  |
| 6 | Orc | Passes the choice on unchanged | Answer |  | C2 | judgement |  |  |
| 7 | Gate | Checks the machine for what that preset says its kind of project needs, and returns anything missing together with the settings the preset would lock | Answer, Preset |  | C3 | code | Session |  |
| 8 | Orc | Puts each irreversible setting to the user, saying it cannot be changed afterwards | Preset |  | C3, C1 | judgement |  |  |
| 9 | User | Confirms them, or changes one before it is locked |  | Answer | C1 | judgement |  |  |
| 10 | Orc | Passes the confirmation on unchanged | Answer |  | C2 | judgement |  |  |
| 11 | Gate | Applies the preset's settings at the project's layer and locks the ones confirmed | Answer, Preset, Setting | Setting |  | code | Rules |  |
| 12 | Gate | Records the preset, each setting it applied and each one locked, with the user's words | Answer | Record |  | code | Every part |  |

This follows [Starting COPE](/stories/11-starting-cope.md) for a new project. With no preset, the project starts on COPE's defaults, and any setting that is irreversible is still confirmed before it is locked.

# Opens into lower stories

- Steps 3, 7 and 11, inside the Gate: presets in its store, and locking a setting.

# Findings

- A preset is at the level of a project and is not part of one. It is kept by the Gate in its own store, not in a project's folder, and is not a card.
- Some settings can be changed after setup and some cannot. Each preset says which, and the irreversible ones are confirmed before they are locked in.
- Which presets fit a project is the Orc's judgement, from facts a tool detected. Applying one is the Gate's.
