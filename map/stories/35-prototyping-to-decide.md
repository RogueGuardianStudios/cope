---
type: Story
title: "Prototyping to decide"
description: "The question is how something should behave or look, and cannot be answered on paper. A Runner builds something rough and throwaway for the user to drive."
level: macro
owned_by: /cope.md
starts_with: [Decision ticket, Map, Story, Setting]
ends_with: [Prototype, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Orc | Asks for a prototype, stating the one question it is to answer | Decision ticket |  | C2 | judgement |  |  |
| 2 | Library | Returns the branch of the Prototype PlayBook for that question: how it behaves, or how it looks | Guidance unit |  | C8 | code |  |  |
| 3 | Gate | Sets up a worktree nothing can land or merge from, assembles a scoped task with the node, its stories and the question, and starts a Runner | Decision ticket, Map, Story, Guidance unit, Setting | Scoped task | C6, C11, C12 | code | Dispatcher |  |
| 4 | Runner | Builds the throwaway. For behaviour: something the user can drive through the node's stories, with the full state shown after every action. For looks: several versions that differ in structure | Scoped task | Prototype, Report | C7 | judgement | Guidance, Agent profile | guidance:method, profile:where-it-writes |
| 5 | Gate | Passes the prototype to the Library, which keeps it as a card marked as throwaway, and to the frontend | Prototype | Prototype | C4, C9 | code | Librarian, Desk |  |
| 6 | Frontend | Shows it for the user to drive, or says how to run it | Prototype |  | C9, C16 | code |  |  |
| 7 | User | Drives it, and says what is wrong, what they assumed would be different, or which version they want |  | Answer | C1 | judgement |  |  |
| 8 | Orc | Takes that as the answer to the question, or asks for another round | Answer |  | C2 | judgement |  |  |
| 9 | Gate | Throws the worktree away, keeps the prototype as evidence for the decision, and records the question and the answer | Answer, Prototype | Record |  | code | Dispatcher |  |

The answer goes back into [Settling a decision](/stories/34-settling-a-decision.md) at step 6. Nothing from a prototype lands. The real thing is built through a ticket with checks, from the spec the decision goes into.

# Opens into lower stories

- Step 4, inside the Runner: the Prototype PlayBook's two branches.
- Step 3, inside the Gate: a worktree nothing can land from, as for a benchmark.

# Findings

- A prototype's walkthroughs are the node's stories, made something a person can press.
- It has no checks on purpose, so it is built where nothing can merge from. It is the one kind of work exempt from landing conditions, because it never lands.
- The mechanics of several versions side by side differ by technology. They belong in a WorkBook each, including one for Unity.
- Taken from the prototype skill, which agrees on the key rule: a prototype is never promoted to the real thing.
