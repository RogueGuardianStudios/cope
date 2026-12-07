---
type: Role
role: checker
writing: none
worktree: shared
tools: [read, list, run, report]
session: fresh
needs: [ticket, question]
tier: low
returns: [outcome]
status: draft
---

# Checker

Asks to read and run in a builder's worktree. Shows a check run on another session's work.
