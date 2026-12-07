---
type: Journey
title: "Changing how cautiously COPE runs"
description: "The user looks at the settings, tightens some, loosens others, and uses evidence to decide."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Starts a new project and picks a preset, such as Unity | The settings that preset applies, and the ones that cannot be changed later, to confirm | [Setting up a new project](/stories/24-setting-up-a-new-project.md) |
| 2 | Opens the settings in the frontend | Every setting: the value in force, the layer it comes from, its default, what it does, its history | [Looking in the frontend](/stories/23-looking-in-the-frontend.md) |
| 3 | Tightens something, such as how many Runners work at once | The change applied at once | [Loosening a safety setting](/stories/08-loosening-a-setting.md) |
| 4 | Grants a command for this project, such as running the build | A request to confirm in the CLI, stating what it allows | [Loosening a safety setting](/stories/08-loosening-a-setting.md) |
| 5 | Is asked for a command a Runner was not granted | The request, and the choice: no, yes for this ticket, or yes from now on | [A command that was not granted](/stories/38-a-command-that-was-not-granted.md) |
| 6 | Tells the Orc to go ahead and merge one piece of work when it is done | The delegation recorded, with the conditions it holds under | [Loosening a safety setting](/stories/08-loosening-a-setting.md), [The final merge](/stories/06-final-merge.md) |
| 7 | Reads the Retro's proposal to change a setting, with its evidence | The proposal, and what it rests on | [A Retro proposal](/stories/07-retro-proposal.md) |
| 8 | Wants proof before adopting it, and runs the saved benchmarks with and without the change | How each run compared with the original and with the best so far | [Running a benchmark](/stories/22-running-a-benchmark.md) |
| 9 | Asks how a command they granted has been used | Which Runners used it, on which nodes, how often, and how they answered each request | [Asking about the project](/stories/21-asking-about-the-project.md) |

# Findings

1. **Presets.** Written: [Setting up a new project](/stories/24-setting-up-a-new-project.md). A preset is kept by the Gate, not in a project. Irreversible settings are confirmed before they are locked in.
2. **Looking.** Written: [Looking in the frontend](/stories/23-looking-in-the-frontend.md). No agent is involved.
3. **Running a benchmark.** Written: [Running a benchmark](/stories/22-running-a-benchmark.md). Only the original outcome and the best are kept, and a model that meets a benchmark is saved as evidence of what it can do.
4. **Reading how a grant was used** needs no story of its own. It is a question about the project, answered from the record: [Asking about the project](/stories/21-asking-about-the-project.md).
5. **Granting for one ticket and granting from now on are different.** Step 5 offers both. The Setting artifact has layers, and a ticket is one of them, but no story shows a grant made at that layer and lapsing when the ticket closes.
