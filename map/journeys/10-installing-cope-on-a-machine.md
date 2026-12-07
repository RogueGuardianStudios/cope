---
type: Journey
title: "Installing COPE on a machine"
description: "A person is given COPE as one zip, opens the unpacked folder in Claude Code, says yes, and can then run /cope in any folder."
level: user
owned_by: /cope.md
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-24T00:00:00Z }
---

A journey is told from the user's side: what they do and what they see. Each step opens into one or more macro stories. A step with no story to open into is a finding.

# Steps

| # | The user | And sees | Opens into |
|---|---|---|---|
| 1 | Is given COPE as one zip, and unpacks it where they mean to keep it | A folder with a README at its top |  |
| 2 | Reads the README and makes sure the programs it names are on their machine | The list: Claude Code, git, Beads, Python with its YAML library, Node |  |
| 3 | Opens the folder in Claude Code | Claude saying this is COPE, that it is not yet installed on this machine, and asking whether to install it |  |
| 4 | Says yes | Claude running the folder's install program, and then what it did: which programs it found and where, anything missing and how to get it, where it wrote the person's defaults, and that the `/cope` command and the plugin are in place |  |
| 5 | Where something was missing, installs it and asks again | The same report, now with nothing missing |  |
| 6 | Is told the install was tried | That the Gate was started once in an empty folder and answered as it should |  |
| 7 | Opens another folder in a new session and runs `/cope` | The Orc saying which of the three the folder is | [Starting COPE](/stories/11-starting-cope.md) |

# Findings

1. **Steps 1 to 6 have no story to open into.** No story covers installing COPE. The steps were agreed by the user on 2026-11-24; the record is [the grilling on installing COPE from one folder](/grillings/2026-11-24-installing-cope-from-one-folder.md).
2. **Windows only, and COPE runs from where it was unpacked.** Both were decided in that grilling. A folder that is moved is mended by running the install again from its new place.
3. **The journey is built and not yet shown.** Its spec is [Installing COPE from one folder](/gate/specs/06-installing-cope-from-one-folder.md). Where it is shown is [the card of the trial](/gate/specs/06-installing-cope-from-one-folder-the-trial.md), which a person fills in on a machine that has never had COPE.
