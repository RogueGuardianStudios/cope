---
type: Story
title: "Proving a ported part"
description: "A node has been ported. The port and the original are run on the same inputs, then on inputs nobody used, and a tool works out the verdict."
level: macro
owned_by: /cope.md
starts_with: [Reference case, Changeset, Ticket, Goal]
ends_with: [Binding, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | Has the port's checks run again from clean and captures the raw results | Changeset, Tool | Verdict | C5, C12, C13 | code | Tool runner |  |
| 2 | Gate | Has the port run on every reference case's input and runs the comparison tool on each pair. The tool says same or different | Reference case, Tool | Verdict | C5, C12, C13 | code | Tool runner |  |
| 3 | Gate | Assembles a read-only scoped task and starts a Runner that did not build the port, to write inputs nobody has used | Reference case, Guidance unit | Scoped task | C6, C11 | code | Dispatcher |  |
| 4 | Runner | Writes at least ten fresh inputs: boundaries, empty, huge, in an unusual order | Scoped task | Reference case, Report | C7 | judgement | Guidance, Return | guidance:method, return:shape-is-checked |
| 5 | Gate | Has the original and the port run on each fresh input and runs the comparison tool | Reference case, Tool | Verdict | C5, C12, C13 | code | Tool runner |  |
| 6 | Gate | Runs the canary tool: breaks one line of the port in a scratch copy and confirms a check then fails | Changeset, Tool | Verdict | C5, C12 | code | Tool runner |  |
| 7 | Gate | Runs the tool that works out the verdict from those results: proven, partly proven or not proven, with the reasons | Verdict, Tool | Verdict | C5 | code | Tool runner |  |
| 8 | Orc | Tells the user the verdict and every difference, word for word | Verdict |  | C3, C1 | judgement |  |  |
| 9 | User | Accepts a difference as intended, with a reason, or sends it back |  | Answer | C1 | judgement |  |  |
| 10 | Orc | Passes that on unchanged | Answer |  | C2 | judgement |  |  |
| 11 | Gate | Marks the port's realisation verified only on a proven verdict, and records every result and every accepted difference with its reason | Answer, Verdict | Binding, Record | C4 | code | Landing |  |

A difference sent back continues as [Checks fail](/stories/04-checks-fail.md). Malformed inputs are tried only where the goal says behaviour must match exactly, quirks included; otherwise the verdict says they were left out. That a Runner who did not build the port writes the fresh inputs is laid down by the Port PlayBook.

# Opens into lower stories

- Steps 2 and 5, inside the Gate: comparing two outputs, and which fields may differ.
- Step 7, inside the Gate: the rules for a verdict.

# Findings

- Checks that pass on the cases the builder chose prove little. Fresh inputs from another Runner are what catch a port that only matches where it was looked at.
- A canary proves the checks can fail. Checks that stay green when the code is broken pin nothing.
- A run in which nothing executed, or everything was skipped, is not proven. It is never a pass.
- Only the user accepts a difference, and proven is evidence for their approval, not the approval.
