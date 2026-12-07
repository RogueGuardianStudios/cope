---
type: Node
title: "Tracker"
description: "The tickets and decision tickets in Beads: writing them, what blocks what, which are ready, and their state."
kind: service
nature: code
state: sketched
level: gate
part_of: /gate.md
intends_to_use: [/gate/ledger.md, /gate/tool-runner.md, /gate/librarian.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

The tickets and decision tickets in Beads: writing them, what blocks what, which are ready, and their state.

# Behaviours

- Writes slices to Beads as proposed tickets behind one approval gate, and closes the gate on approval. `tracker:proposes-behind-one-approval`
- Advances the frontier of ready tickets and claims one. `tracker:advances-and-claims`
- Writes decision tickets beside the tickets that build, each with what it waits on. Says which can be taken now: open, waiting on nothing, and not taken up. Takes one up so that nothing else does, and closes it with the answer in the user's words. Nothing is ever built from one: it is never handed to a Runner as work to build. The first cut holds the Conversation type only. One may wait on other decision tickets and on tickets that build. It is written only with the user's words agreeing to it and with the cards it came from, and no two open ones have the same name. One that was taken up and not settled stays taken up until it is closed or, on the user's word, put down. Any open one may be closed with the user's words, whether it is waiting, taken up, or neither. From [the grilling of its spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-grilling-spec.md), round 2, Q13, and [the grilling of the decision tickets spec's open decisions](/grillings/2026-11-22-open-decisions-of-the-decision-tickets-spec.md), round 1, Q1 to Q5 and Q7. The ticket store's own record is told what each one waits on, as it is for a ticket that builds. From [the grilling of what the Grilling method leaves open](/grillings/2026-11-23-what-the-grilling-method-leaves-open.md), round 1, Q7. `tracker:decision-tickets`
- Sets a human gate on a ticket, marks one failed, stopped or superseded. `tracker:gates-and-end-states`
- Produces the plan as a view of the tickets. `tracker:plan-as-a-view`
- Closes a ticket whose work has landed, which frees what waited on it. `tracker:closes-what-landed`

# What it is meant to use

The Ledger, the Tool runner, the Librarian. This is intent and not yet a rule: the taxonomy tool reports where the code crosses it and does not fail. It becomes a rule when this part has an agreed spec, since a part with a spec has a settled shape.

# Standing

A candidate. It was proposed from the Gate's behaviours and is being tested by resolving every step the Gate takes in the macro stories to one part. See [the Gate](/gate.md).
