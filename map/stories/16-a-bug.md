---
type: Story
title: "A bug"
description: "The user says something does not do what was agreed. The Orc has a Runner check it, or goes straight to a plan to fix it."
level: macro
owned_by: /cope.md
starts_with: [Map, Binding]
ends_with: [Spec, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Says something does not do what was agreed |  |  | C1 | judgement |  |  |
| 2 | Orc | Decides whether it needs checking first, or is plain enough to go straight to a fix | Map |  | C2 | judgement |  |  |
| 3 | Gate | Assembles a read-only scoped task and starts a Runner to look into it | Map, Binding | Scoped task | C6, C11 | code | Dispatcher |  |
| 4 | Runner | Looks into it: runs the behaviour's checks, reads the code, and reports what kind of fault it is | Scoped task | Report | C7 | judgement | Task, Agent profile, Limits | task:done-is-runnable-checks, profile:only-its-tools, limits:applied-to-every-call |
| 5 | Gate | Captures the raw result of each check the Runner ran | Tool | Verdict | C5, C12, C13 | code | Tool runner |  |
| 6 | Orc | Reads the report and the raw results, and tells the user what was found | Report, Verdict |  | C3, C1 | judgement |  |  |
| 7 | User | Says what the behaviour should be, in values |  | Answer | C1 | judgement |  |  |
| 8 | Orc | Asks for a spec for the fix | Answer |  | C2 | judgement |  |  |
| 9 | Gate | Assembles a read-only scoped task and starts a Runner to write the spec | Map, Answer, Binding | Scoped task | C6, C11 | code | Dispatcher |  |
| 10 | Runner | Writes the spec. Where a check should have caught the fault, that check comes first | Scoped task | Spec, Report | C7 | judgement | Context, Guidance | context:pointed-cards-and-one-link, guidance:method |
| 11 | Orc | Puts the spec to the user, who agrees it | Spec | Answer | C3, C1 | judgement |  |  |
| 12 | Gate | Records the bug, what was found and the agreed spec | Spec, Answer | Record |  | code | Every part |  |

When the Orc goes straight to a fix, steps 3 to 6 are left out. The work then continues as [Cutting tickets](/stories/02-cutting-tickets.md). Where the fault is that the node itself says the wrong thing, it continues as [Changing something agreed](/stories/18-changing-something-agreed.md).

# Opens into lower stories

- Step 4, inside the Runner: looking into a fault.

# Findings

- There are many kinds of bug, and no fixed list of them here. The Runner that looks into it reports what kind it is.
- Whether to check first or go straight to a fix is the Orc's judgement.
- Where a check is written for the fault, the fix may land only if that check fails on the code as it was and is met on the code as fixed. That is a condition in values, so the Gate can enforce it.
