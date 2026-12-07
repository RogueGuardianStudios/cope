---
type: Role
role: cpp-builder
writing: ticket
worktree: own
tools: [read, list, write, edit, move, delete, run, guidance, memory, report]
session: fresh
needs: [ticket, question]
tier: low
returns: [outcome, files_changed]
status: draft
---

# Builder

Asks for its own worktree and the writing tools, for a ticket. Shows the write set, what is recorded as written, and a granted command.
