---
type: Role
role: builder
writing: ticket
worktree: own
tools: [read, list, write, edit, move, delete, run, report]
reads_source: true
session: fresh
needs: [ticket, question]
tier: low
returns: [outcome, files_changed]
status: draft
---

# Builder

Asks for its own worktree and the writing tools, for a ticket. Shows the write set, what is recorded as written, and a granted command. Asks to read the source folder the project's settings name, read only, beside its worktree.
