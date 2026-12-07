---
type: Node
title: "Ledger"
description: "The record: one ordered log, added to and never changed, and what is true now worked out from it."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
uses: []
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

The record: one ordered log, added to and never changed, and what is true now worked out from it.

# Behaviours

- Keeps every entry the other parts record, in the order they happened. It does not do their recording for them: recording is a role every part plays. `ledger:keeps-every-entry`
- Checks its chain over each entry as it was written, byte for byte, and not over the entry read and written out again. So a number that does not read back as the same number cannot make a whole log look broken, and an entry changed after it was written is still found. `ledger:chain-is-over-what-was-written`
- Shows a Runner the record, where its role has the `past` tool: an overview of every session with what was marked for a Retro, which Runners were sent back and with what, which reports were given back as they were handed in, and what was refused; one session, call by call; every entry of one kind; one entry in full; and the memory a session was started with. It reads and changes nothing. `ledger:shows-a-runner-the-record`
- Records what the Orc puts to the user by a PlayBook, round by round: what was asked, the answer recommended for each and what it rested on, the user's words, which recommendations were accepted and which changed, each fact a Runner was sent for and what it found, the closing confirmation, and the next step chosen. It is kept for a Retro, which can then see where recommendations keep being overturned and where the user was asked what could have been looked up. From [the grilling of the Grilling PlayBook](/grillings/2026-11-22-the-grilling-playbook.md), round 1, Q5, and round 2, Q8. `ledger:records-rounds-with-the-user`
- Writes a card from its record of the rounds of a piece of the Orc's work, so that a decision on the map links back to a card the user can open. The record stays the source, and the card is made from it and never edited by hand. It is made again each time the record of that work grows: after each round, at the confirmation, and when the next step is chosen. So work that is not finished can be opened, and its card says it is not closed. From [the grilling of its spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 1, Q7, and [the grilling of the decision tickets spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-decision-tickets-spec.md), round 1, Q6. `ledger:writes-a-card-from-the-rounds`
- Stores events and marks them handled with a second entry. The inbox is a view of it. `ledger:events-and-handled`
- Works out what is true now from the log at every start. `ledger:state-from-the-log`
- Answers a repeated request from its stored answer. `ledger:repeated-request`
- Stores a handoff where the inbox shows it first. `ledger:handoff`

# What it may use

The Ledger stands on nothing but the Gate's own ground. Every other part records through it, so nothing it does may depend on any of them. This is settled, and `tools/code-graph/build.mjs` fails when the code says otherwise. A part may always use the ground of the Gate it is part of.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
