---
type: Agent pattern
name: find-out
title: "Find out"
description: "One question answered by one finder, who reads and changes nothing."
status: draft
---

# What it is for

Answering one question by looking. One slot, and no way back: the step ends in whatever the finder returned.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "finder": {
      "role": "finder"
    }
  },
  "start": [
    "finder"
  ],
  "moves": [
    {
      "after": [
        "finder"
      ],
      "end_as": "finder"
    }
  ],
  "outcomes": [
    "answered",
    "partly",
    "not found",
    "no report",
    "failed"
  ]
}
```
