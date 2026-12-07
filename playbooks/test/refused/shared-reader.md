---
type: Role
role: shared-reader
writing: none
worktree: shared
tools: [report]
program_tools: [WebFetch]
session: fresh
needs: [question]
tier: low
returns: [outcome]
status: draft
---

# Shared-reader

Asks for the agent host's page-reading tool and works in another slot's worktree, where it would be told what was written there. So it is refused at start.
