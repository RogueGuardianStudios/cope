---
type: Role
role: stray-tool
writing: none
worktree: none
tools: [report]
program_tools: [WebSearch, Bash]
session: fresh
needs: [question]
tier: low
returns: [outcome]
status: draft
---

# Stray-tool

Asks for the agent host's search tool and for its command tool. Only the search tool and the page-reading tool of the agent host's may be asked for, so it is refused at start.
