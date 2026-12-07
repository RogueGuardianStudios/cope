---
type: Story
title: "Starting COPE"
description: "The user runs /cope in a fresh CLI session, picks or creates a project, and the Orc pins its goal."
level: macro
owned_by: /cope.md
starts_with: [Project]
ends_with: [Project, Goal, Map, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Runs /cope in a CLI session |  |  | C1 | judgement |  |  |
| 2 | Orc | Takes its seat in that session, or refuses if the session has already been used for something else and says why |  |  | C15, C1 | judgement |  |  |
| 3 | Agent host | Starts the Gate's tool server for this session |  |  | C18 | code |  |  |
| 4 | Gate | Checks the machine: git, Beads, the agent host. Starts with no project open and brings up the frontend |  | Event |  | code | Session |  |
| 5 | Gate | Reports what this host cannot guarantee, such as a locked Orc seat |  |  | C3 | code | Session |  |
| 6 | Orc | Tells the user the frontend's address and any gap, and asks which folder | Project |  | C3, C1 | judgement |  |  |
| 7 | User | Picks a known project or a folder, in the frontend or by pasting its path to the Orc |  | Answer | C16 or C1 | judgement |  |  |
| 8 | Gate | Receives the choice, and works out from the folder which of three it is: a new project (an empty folder), an existing COPE project (a folder COPE has set up), or an existing project that is not yet a COPE project (code and no COPE) | Answer |  | C9 or C2 | code | Desk |  |
| 9 | Orc | Says which of the three it is. The user can correct it |  |  | C3, C1 | judgement |  |  |
| 10 | Gate | Opens the project, or creates one with an empty top node. Refuses a project another session has open | Answer, Project | Project, Map | C4 | code | Unplaced |  |
| 11 | Orc | For a new project, asks for its goal and what done looks like |  |  | C1 | judgement |  |  |
| 12 | User | States the goal |  | Answer | C1 | judgement |  |  |
| 13 | Orc | Pins the goal | Answer | Goal | C2 | judgement |  |  |
| 14 | Gate | Records the start, the gaps reported, the project and the goal |  | Record |  | code | Unplaced |  |

For a new project the Orc asks for the goal, pins it, and starts charting. For an existing COPE project the Orc reads the inbox, which the Gate produces from the events still unhandled in its store, and gives a digest of what finished, parked or failed since the last session; a new feature the user asks for starts charting. For code that is not yet a COPE project, First Contact makes the map with nothing asked, as in [Extracting a map](/stories/10-extracting-a-map.md), and the goal is asked after it.

# Opens into lower stories

- Steps 4 and 10, inside the Gate: start-up checks, and creating a project.

# Findings

- There is no launcher part. The agent host starts the Gate when the user runs /cope.
- No hooks are used, so other agent hosts can run COPE. The Orc's seat is not locked on a host that cannot lock a running session; the gap is reported at start.
- Whether a session has already been used is known only to the agent in it, so step 2 is the Orc's own judgement and not a check.
