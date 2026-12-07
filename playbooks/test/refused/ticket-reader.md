---
type: Role
role: ticket-reader
writing: none
worktree: none
tools: [report]
program_tools: [WebFetch]
session: fresh
needs: [ticket]
tier: low
returns: [outcome]
status: draft
---

# Ticket-reader

Asks for the agent host's page-reading tool and needs a ticket. A ticket's words are a project's text, so it is refused at start.
