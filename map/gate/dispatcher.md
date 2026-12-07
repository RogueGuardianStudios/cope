---
type: Node
title: "Dispatcher"
description: "Runners: assembling what one is handed, starting it, passing its questions, checking its report, and ending it."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
intends_to_use: [/gate/ledger.md, /gate/guard.md, /gate/tool-runner.md, /gate/tracker.md, /gate/librarian.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Runners: assembling what one is handed, starting it, passing its questions, checking its report, and ending it.

# Behaviours

- Assembles a scoped task from what was already decided, with the model and effort level the task needs. `dispatcher:assembles-the-task`
- Starts the Runners a PlayBook lays down. What a Runner is for comes from its role in the PlayBook; the Gate has no list of kinds of Runner. `dispatcher:starts-the-playbooks-runners`
- Starts nothing by a PlayBook whose needs are not on the map. Each PlayBook says what kinds of card it needs to start, and the Gate holds it to that. This is where the order of the whole process comes from: it is written nowhere else. From [the grilling of the Grilling PlayBook](/grillings/2026-11-22-the-grilling-playbook.md), round 4, Q21. `dispatcher:starts-only-what-the-map-allows`
- Holds no facts of its own. Everything in a scoped task comes from the Tracker, the Librarian, the Rules or the Library. `dispatcher:holds-no-facts`
- Passes a Runner's question to the Orc and the reply back. `dispatcher:passes-questions`
- Checks a report against the shape it was asked for. `dispatcher:checks-the-reports-shape`
- Holds a report against a check as it is handed in, where the work it is part of names one. A report that does not hold is given back in the same call, with what did not hold, and the Runner goes on in the session it is in. It is given back no more times than that work allows. After that it is taken as it is, and whoever asked for the work holds it again once the session has ended. Each time is recorded. A Retro proposed this and the user adopted it on 2026-11-22: the faults were being found only after a Runner had ended, and each cost a second session. `dispatcher:holds-a-report-as-it-is-handed-in`
- Ends a Runner on the user's word, at its time limit, or when it stops making progress; starts a fresh one a tier up. A Runner has no limit on spend. `dispatcher:ends-a-runner`
- Records how large each scoped task was and how its size divides, and starts none over its kind's hard cap. `dispatcher:records-task-size`

# What it is meant to use

The Ledger, the Guard, the Tool runner, the Tracker, the Librarian. This is intent and not yet a rule: the taxonomy tool reports where the code crosses it and does not fail. It becomes a rule when this part has an agreed spec, since a part with a spec has a settled shape.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
