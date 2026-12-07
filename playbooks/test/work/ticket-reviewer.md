---
type: Role
role: ticket-reviewer
writing: none
worktree: shared
tools: [read, list, report]
session: fresh
needs: [ticket, question]
tier: low
returns: [outcome, delivered, missing, summary]
status: draft
---

# Ticket-reviewer

Asks to read in a builder's worktree. Hands in the finding that landing needs.
