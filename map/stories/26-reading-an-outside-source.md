---
type: Story
title: "Reading an outside source"
description: "The details of the project are written down somewhere outside COPE, such as a wiki. The user gives the link, allows it to be read, and the pages become sources."
level: macro
owned_by: /cope.md
starts_with: [Setting]
ends_with: [Source, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Gives the Orc a link to where the details are written down |  | Answer | C1 | judgement |  |  |
| 2 | Orc | Passes it on and asks for it to be read | Answer |  | C2 | judgement |  |  |
| 3 | Gate | Compares the request with the grants in force. Reaching an outside source is not granted, so it holds the request and stores an event | Answer, Setting | Event | C3 | code | Guard |  |
| 4 | Orc | Asks the user to allow it, saying what will be fetched and from where | Inbox |  | C3, C1 | judgement |  |  |
| 5 | User | Allows it |  | Answer | C1 | judgement |  |  |
| 6 | Orc | Passes the approval on unchanged | Answer |  | C2 | judgement |  |  |
| 7 | Gate | Runs the tool for that kind of source and fetches the pages, with credentials it holds and no agent sees | Answer, Tool | Source | C5, C19 | code | Tool runner, Guard |  |
| 8 | Library | Keeps one card for each page: where it is, when it was read, and a fingerprint of what was read | Source | Source | C4 | code |  |  |
| 9 | Gate | Records what was fetched and on whose word | Answer | Record |  | code | Every part |  |

The pages are not copied into the project. The card points at each one. The text that was fetched is held only while it is being used: what is wanted from it becomes cards, and the rest is discarded. Where no tool exists for that kind of source, the Library says so and nothing is fetched.

The research Runner now covers public pages.

# Opens into lower stories

- Step 7, inside the Gate: fetching with credentials no agent sees.

# Findings

- COPE had no way to reach anything outside itself. Added an outside source as a party and a connection from the Gate to it.
- Reaching the network is more than a Runner's defaults allow, so it is a grant and the user confirms it.
- Credentials for the source are held by the Gate. Neither the Orc nor a Runner ever sees them.
