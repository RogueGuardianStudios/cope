---
type: Story
title: "Loosening a safety setting"
description: "The user loosens a safety setting in the frontend. It takes effect only after they confirm it in the CLI."
level: macro
owned_by: /cope.md
starts_with: [Setting]
ends_with: [Setting, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Changes a setting on the page | Setting |  | C16 | judgement |  |  |
| 2 | Frontend | Sends the edit as a setting change |  | Setting change | C9 | code |  |  |
| 3 | Gate | Compares the change with the direction the setting declares as looser. Tightening, or not a safety setting: applies it at once | Setting change, Setting | Setting |  | code | Rules |  |
| 4 | Gate | Loosening a safety setting: holds it as pending and files an event | Setting change, Setting | Event | C3 | code | Rules |  |
| 5 | Orc | Asks the user in the CLI, stating what the change allows | Event |  | C1 | judgement |  |  |
| 6 | User | Confirms, with a reason |  | Answer | C1 | judgement |  |  |
| 7 | Orc | Passes the confirmation on unchanged | Answer |  | C2 | judgement |  |  |
| 8 | Gate | Applies the setting at the chosen layer and records who, when and why | Answer, Event | Setting, Record |  | code | Rules |  |
| 9 | Frontend | Shows the value now in force and its history | Setting |  | C9, C16 | code |  |  |

With the CLI closed there is no COPE running, so a setting cannot be changed at all.

# Opens into lower stories

- Steps 3, 4 and 8, inside the Gate: the settings layers and which settings count as safety.

# Findings

- Whether a change loosens or tightens is not a judgement: each setting declares which direction is looser.
- The page alone can never loosen a safety setting.
