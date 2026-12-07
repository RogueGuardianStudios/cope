---
type: Note
title: "About the journeys"
description: "What a journey is and how it opens into stories."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Journeys

A journey is a walkthrough told from the user's side: what they do and what they see. It is the top of the scale. Each of its steps opens into macro stories, and each of those opens into lower stories as the map goes down.

| Scale | Told from | Owned by | Steps open into |
|---|---|---|---|
| Journey | The user | The whole system | Macro stories |
| Macro story | The parts of COPE | The whole system | Stories inside one part |
| Lower story | The parts of one part | That part | Stories inside one of its parts |

The same test applies at each step down: the lower walk must begin with what the step above reads and end with what it produces.

A step with no story to open into is a finding. It means the map has not walked something the user will do.

## Written

| Journey | What it walks |
|---|---|
| [01 A new project to its first merged work](/journeys/01-new-project-to-first-merge.md) | Create a project, agree the goal, break it into systems, flesh them out, plan and run work |
| [02 Coming back to a project](/journeys/02-coming-back.md) | Catch up after closing COPE with work in flight, answer what waited, carry on |
| [03 Bringing in existing code](/journeys/03-existing-code.md) | Map a codebase that already exists, correct the map, start changing it |
| [04 Something goes wrong](/journeys/04-something-goes-wrong.md) | A failed ticket, a stopped Runner, a bug, a crash |
| [05 Changing how cautiously COPE runs](/journeys/05-how-cautiously-cope-runs.md) | Presets, settings, grants, delegation, and evidence for each |
| [06 Starting from a design written elsewhere](/journeys/06-a-design-written-elsewhere.md) | A new Unity game whose details are all in a wiki |
| [07 Porting a repo to another language](/journeys/07-porting-a-repo.md) | A repo the user knows little about, ported to C#, with outside tools nobody present understands |
| [09 COPE learns from its own work](/journeys/09-cope-learns-from-its-work.md) | A Retro's proposal adopted, made by the Gate, and shown to have helped or not |
| [08 A large change or refactor](/journeys/08-a-large-change.md) | Open decisions charted and settled one at a time before anything is planned; also how a fresh project's shape is worked out |

## Left for later

Carrying a proven part of one map to another project. A special case, to be mapped after the normal stories.
