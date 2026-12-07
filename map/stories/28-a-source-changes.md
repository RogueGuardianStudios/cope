---
type: Story
title: "A source changes"
description: "A wiki page the map was built from is edited later. The map does not change by itself: the user is told and decides."
level: macro
owned_by: /cope.md
starts_with: [Source, Map]
ends_with: [Source, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | Gate | At a start, runs the tool for each kind of source to fetch its fingerprint again, and compares it with the one kept | Source, Tool | Verdict | C5, C19 | code | Tool runner |  |
| 2 | Gate | A page changed: stores an event naming the page and the nodes that cite it | Verdict, Source, Map | Event | C4 | code | Ledger |  |
| 3 | Orc | Reads what changed in the page and judges whether it bears on anything agreed | Inbox, Source |  | C3 | judgement |  |  |
| 4 | Orc | Tells the user what changed and which nodes cite it | Map |  | C1 | judgement |  |  |
| 5 | User | Decides: take the change into the map, or leave the map as agreed |  | Answer | C1 | judgement |  |  |
| 6 | Orc | Passes the decision on unchanged | Answer |  | C2 | judgement |  |  |
| 7 | Library | Notes on the source card that the change was seen, with the new fingerprint | Answer, Source | Source | C4 | code |  |  |
| 8 | Gate | Records the change and the decision | Answer | Record |  | code | Every part |  |

Taking the change in continues as [Changing something agreed](/stories/18-changing-something-agreed.md). A change the Orc judges bears on nothing agreed is still recorded and the fingerprint updated.

# Opens into lower stories

- Step 1, inside the Gate: noticing that a source has changed.

# Findings

- The cards are the source of truth. A document outside COPE is a source the cards cite, so a card never changes because a document did.
- It is handled like a change outside COPE: found by a tool, judged by the Orc, decided by the user.
