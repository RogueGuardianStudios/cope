---
type: Story
title: "A Runner to check, not build"
description: "The building Runner says it is done. A second Runner is started in the checking role, with the checks and the work, and without the builder's account of it."
level: gate
owned_by: /gate.md
opens: [03-7, 06-1]
starts_with: [Ticket, Setting, Plan]
ends_with: [Scoped task]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By |
|---|---|---|---|---|---|---|
| 1 | Dispatcher | Sees the building Runner report it is done, and reads in the Runner PlayBook which role comes next | Ticket, Guidance unit |  |  | code |
| 2 | Tracker | Returns the ticket's checks, and for a review of the whole work, the plan's tickets | Ticket, Plan |  | C10a | code |
| 3 | Rules | Returns the settings in force, with the commands the checks need already granted | Setting |  |  | code |
| 4 | Dispatcher | Assembles a scoped task for the checking role: the checks to run and the branch to run them on. It leaves out the builder's notes and its account of what it did | Ticket, Setting, Guidance unit | Scoped task |  | code |
| 5 | Dispatcher | Sets the tier by rule: the default for checking is the lowest. Running checks and saying what they showed needs little | Setting |  |  | code |
| 6 | Guard | Takes paths that may be read and not written, and the granted commands | Scoped task |  |  | code |
| 7 | Dispatcher | Starts a session on the agent host with only the Gate's tools, at that model and effort level | Scoped task |  | C11 | code |
| 8 | Dispatcher | Hands the Runner its scoped task | Scoped task |  | C6a | code |
| 9 | Runner | Has each check run through the Gate, and reports what they showed | Scoped task | Report | C7a, C7b | judgement |

Reviewing the whole of a plan's work before the final merge is the same story, given every ticket's changes, and at a tier set by how much there is to read.

# Findings

- What a checker is not given matters as much as what it is. It sees the work and the checks, and not the builder's story of why it is right.
- That the builder and the checker are different Runners is laid down by the Runner PlayBook. The Dispatcher reads it there and does not decide it.
