---
type: Story
title: "Asking about the project"
description: "The user asks where things stand, or what a piece of landed work did. The Orc answers from what it has, or has a read-only Runner gather the context."
level: macro
owned_by: /cope.md
starts_with: [Plan, Record, Map, Ticket]
ends_with: [Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Asks the Orc something about the project: where things stand, or what a landed ticket did |  |  | C1 | judgement |  |  |
| 2 | Orc | Decides whether the plan and the inbox answer it, or someone needs to look | Plan, Inbox |  | C3 | judgement |  |  |
| 3 | Orc | Asks for a read-only Runner to look, saying what it needs to know |  |  | C2 | judgement |  |  |
| 4 | Gate | Assembles a read-only scoped task with pointers to the tickets, changesets and record entries concerned, and starts a Runner at a low tier | Ticket, Record, Map | Scoped task | C6, C11 | code | Dispatcher |  |
| 5 | Runner | Reads what it was pointed at and reports what it found, with where each fact came from | Scoped task | Report | C7 | judgement | Context, Return | context:pointed-cards-and-one-link, return:truthful |
| 6 | Gate | Checks the report's shape and passes it to the Orc | Report |  | C3 | code | Dispatcher, Desk |  |
| 7 | Orc | Answers the user, saying what the answer rests on | Report |  | C1 | judgement |  |  |
| 8 | Gate | Records the question and the answer |  | Record |  | code | Every part |  |

Where the plan and the inbox answer the question, the Orc answers at step 2 and no Runner is started.

# Opens into lower stories

- Step 5, inside the Runner: gathering context without changing anything.

# Findings

- Looking needs context, and gathering context is a task. It goes to a read-only Runner on a cheap tier, which keeps the Orc's own context for the conversation.
- The Runner is given pointers, not copies, and says where each fact came from.
