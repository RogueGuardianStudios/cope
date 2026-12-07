---
type: Story
title: "Pinning what the original does"
description: "Before a node is ported, what the original does for it is recorded: inputs written by a Runner, outputs captured by running the original."
level: macro
owned_by: /cope.md
starts_with: [Map, Binding, Goal, Setting]
ends_with: [Reference case, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Orc | Asks for a node's behaviour in the original to be pinned |  |  | C2 | judgement |  |  |
| 2 | Gate | Assembles a read-only scoped task with the node, its bindings in the reference and the exactness the goal asks for, and starts a Runner | Map, Binding, Goal, Guidance unit, Setting | Scoped task | C6, C11 | code | Dispatcher |  |
| 3 | Runner | Reads the original's code, not its comments, and writes inputs with literal values that reach every branch and boundary | Scoped task | Reference case, Report | C7 | judgement | Guidance, Limits | guidance:method, limits:applied-to-every-call |
| 4 | Gate | Has the original run on each input, with the outside tools it needs, and captures what it produced | Reference case, Tool | Reference case | C5, C12, C13 | code | Tool runner |  |
| 5 | Gate | Runs the tool that replaces any secret in a captured output with a fixed fake value | Reference case, Tool | Reference case | C5 | code | Tool runner |  |
| 6 | Library | Keeps the cases with the node | Reference case | Reference case | C4 | code |  |  |
| 7 | Orc | Tells the user how many cases were pinned, and which inputs the original refused or could not run | Reference case, Report |  | C3, C1 | judgement |  |  |
| 8 | Gate | Records the cases and how the original was run |  | Record |  | code | Every part |  |

Where the original cannot be run here, cases are built from outputs recorded elsewhere, and the port can be partly proven at best. The original is run only on this machine or in a test environment the user named, never against anything live.

# Opens into lower stories

- Step 3, inside the Runner: writing inputs that pin a behaviour.
- Step 4, inside the Gate: running code nobody here wrote.

# Findings

- The original is the oracle. Where it and a document disagree, the case holds what the original did, and the disagreement goes to the user.
- No agent types an output in. The Runner writes inputs; the Gate captures outputs.
- This is what lets a user who does not know the code approve a port of it.
