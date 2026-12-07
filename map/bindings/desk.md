---
type: Binding
title: "Desk, in the Gate's crate"
description: "The files that realise the Desk in this repository."
node: /gate/desk.md
realisation: own
files: [gate/src/orc.rs, gate/src/api.rs, gate/src/page.rs, gate/web/index.html, gate/tests/orc_route.rs, gate/tests/decision_listed.rs, gate/src/work.rs, gate/tests/work_started.rs, gate/tests/charting_playbook.rs, gate/tests/orc_instructions.rs, gate/tests/boot.rs, gate/tests/boot_corrected.rs, gate/tests/chart_made.rs, gate/tests/chart_decisions.rs, gate/tests/chart_lines.rs, gate/tests/chart_line_on_close.rs, gate/tests/chart_finished.rs]
state: unverified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Desk](/gate/desk.md): Everything the Orc and the frontend see of the Gate.

# Files

- `gate/src/orc.rs`: The Orc's tools, their replies, and where things stand.
- `gate/src/api.rs`: What the page reads.
- `gate/src/page.rs`: The map's own page, made by the project's tool.
- `gate/web/index.html`: The page.
- `gate/tests/orc_route.rs`: The Orc's tools reached over the listener, by the Orc's secret.
- `gate/tests/decision_listed.rs`: The open decision tickets in "where am I", in what the page reads, and on the page.
- `gate/src/work.rs`: Starting a piece of the Orc's own work by a PlayBook it names, and what the start hands back.
- `gate/tests/work_started.rs`: The Orc's own work started by a stand-in PlayBook: the entry for the start, the method and the cards handed back, and that the Gate's code names no PlayBook.
- `gate/tests/charting_playbook.rs`: The Charting PlayBook as it is shipped, started by its name where no setting names it: the method card handed back word for word, with its version.
- `gate/tests/orc_instructions.rs`: The Orc's instructions read against the Orc's list of tools: every tool they name is in the list.
- `gate/tests/boot.rs`: The Gate started in made-up folders: its first answer says which of the three a folder is, nothing is written in one that is not set up, and a folder holding only a readme, a licence and a git ignore file is not set up without a goal.
- `gate/tests/boot_corrected.rs`: The Gate started in made-up folders and corrected: a correction of which of the three it found is one entry in the record in the user's words once the folder is set up, setting up then goes as the user said, and a folder that is set up cannot be corrected.
- `gate/tests/chart_made.rs`: A chart made through the Orc's tools on a made-up project, a decision ticket written for it and closed, its line on the chart, and the chart named in "where am I".
- `gate/tests/chart_decisions.rs`: The open chart read whole through the Orc's tools, with exactly its own open decision tickets and how each stands, and the same on a second Gate started over the same project and ticket store.
- `gate/tests/chart_lines.rs`: Lines added under Not yet specified and Out of scope on the open chart through the Orc's tools, one taken away, each act one entry in the record with the user's words, and the count of vague lines in "where am I".
- `gate/tests/chart_line_on_close.rs`: The chart's line when a decision ticket closes: written whichever way the ticket closes, not written for a refused close or a ticket of no chart, and where it cannot be written the close stands and the reply and the record say why.
- `gate/tests/chart_finished.rs`: The Gate asked whether the open chart is finished: not while a decision ticket of it is open or a vague line stands, the user's word recorded apart, a second chart made once the first is finished, and no chart named in "where am I" then.

# State

Unverified. The code is there and has not been proven against a spec's checks. Code that exists and has not been proven is unverified, however long it has been there.
