---
type: Node
title: "Desk"
description: "Everything the Orc and the frontend see of the Gate: its tools, its replies, and what the page reads."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
intends_to_use: [/gate/ledger.md, /gate/guard.md, /gate/tool-runner.md, /gate/librarian.md, /gate/tracker.md, /gate/landing.md, /gate/dispatcher.md, /gate/rules.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Everything the Orc and the frontend see of the Gate: its tools, its replies, and what the page reads.

# Behaviours

- Offers the Orc its tools and refuses anything outside them.
- Keeps replies small: a summary and pointers. Gives a rule in the reply to the call it applies to.
- Answers "where am I" with the initial context, any handoff, then the inbox.
- Counts what it has sent the Orc and says when a handoff is due.
- Starts a piece of the Orc's own work by a PlayBook, such as a grilling. The Orc says what it is about and what must be settled. The Desk has the start recorded, and hands back that PlayBook's method and the cards that already hold decisions on the subject, so that nothing decided is asked again. The Orc names those cards, or the open decision it starts from, and the Desk hands back them and the cards they link to. It does not search the map by words. The cards named are handed back whole. The cards they link to are handed back as a pointer each: where the card is, its title and what it is about. The Orc reads those that bear on the subject. A decision ticket links to the cards it holds, so work started from one is handed those. It knows no PlayBook by name: which one, and what its method is, come from the PlayBook. From [the grilling of the Grilling PlayBook](/grillings/2026-11-22-the-grilling-playbook.md), round 2, Q7, and [the grilling of its spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 1, Q3, and [the grilling of the decision tickets spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-decision-tickets-spec.md), round 1, Q5, and [the grilling of the two plans' open decisions](/grillings/2026-11-23-open-decisions-of-the-two-plans.md), round 1, Q2. `desk:starts-the-orcs-work-by-a-playbook`
- Says in its answer to "where am I" which pieces of the Orc's own work were started and not finished, so that an Orc that starts with nothing learns of them from the Gate and not from a handoff the earlier Orc may never have written. From [the grilling of its spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 1, Q8. `desk:says-what-the-orc-left-unfinished`
- Lists the open decision tickets by name in its answer to "where am I", and says which can be taken now. From [the grilling of its spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 2, Q13. `desk:lists-open-decision-tickets`
- Serves the frontend its reads, and takes its edits and clicks as events.

# What it is meant to use

The Ledger, the Guard, the Tool runner, the Librarian, the Tracker, the Landing, the Dispatcher. This is intent and not yet a rule: the taxonomy tool reports where the code crosses it and does not fail. It becomes a rule when this part has an agreed spec, since a part with a spec has a settled shape.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
