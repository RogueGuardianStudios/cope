---
type: Story
title: "Handing off to a fresh context"
description: "The Orc's context is getting full. It writes a handoff to its inbox, clears its context, and picks up from the handoff with only what the next step needs."
level: macro
owned_by: /cope.md
starts_with: [Setting, Goal, Decision ticket]
ends_with: [Handoff, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Compares how much it has sent the Orc since its context was last cleared with the setting for how much is too much, and says in its next reply that a handoff is due | Setting |  | C3 | code | Desk |  |
| 2 | Orc | At the next natural stopping point, writes a handoff: what was being done, what is half-settled and which way the user was leaning, what to do next, with pointers and not copies |  | Handoff | C2 | judgement |  |  |
| 3 | Gate | Checks the handoff's shape and size, puts the notes on any half-settled decision onto its ticket, and stores the handoff where the inbox shows it first | Handoff, Decision ticket, Setting | Handoff, Decision ticket | C10 | code | Desk, Tracker, Ledger |  |
| 4 | Orc | Tells the user the handoff is written and nothing agreed is lost, and asks them to clear the context and run /cope again: on Claude Code, '/clear then /cope' |  |  | C1 | judgement |  |  |
| 5 | User | Clears the context and runs /cope |  |  | C1 | judgement |  |  |
| 6 | Orc | Starting empty from /cope, asks the Gate where it is |  |  | C2 | judgement |  |  |
| 7 | Gate | Is already running, so does not start again or ask for a project. Returns the initial COPE context, which is the Orc's role and rules, the project and its pinned goal; then the handoff; then the rest of the inbox | Goal, Handoff, Inbox |  | C3 | code | Session, Desk |  |
| 8 | Orc | Reads the handoff, follows its pointers for only what the next step needs, and tells the user where they are picking up | Handoff |  | C3, C1 | judgement |  |  |
| 9 | Gate | Marks the handoff as taken up, starts counting again, and records it | Handoff | Record |  | code | Ledger |  |

The Gate saying one is due is only one way in. A PlayBook can call for a handoff at a set point, such as after each settled decision while charting; the Orc can decide to; the user can ask. The same steps 6 to 8 are what happens after a crash or a compaction, with no handoff to read: the Orc starts from the initial context and the inbox.

# Opens into lower stories

- Step 1, inside the Gate: counting what it has sent.
- Step 7, inside the Gate: /cope when the Gate is already running.

# Findings

- The Orc's context is a cache, not a store. The test in values: clear it at any moment, and nothing agreed is lost.
- A handoff carries the one thing kept nowhere else: the state of a conversation in progress.
- The Gate's replies are the only way COPE reaches the Orc, since there are no hooks. So replies are kept small, and a rule is given in the reply to the call it applies to.
- This is what wayfinder's 'one decision per sitting' becomes: not a fixed limit, a handoff a PlayBook can call for.
- The user clears the context, on the Orc's request. It is two commands and needs nothing from the host that a hook would give. A host that lets an agent clear its own context could skip the request; that is left to each host.
- /cope has two cases: no Gate running, where it starts one; and a Gate already running in this session, where it only seats the Orc again.
