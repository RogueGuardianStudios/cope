---
type: Agent pattern
name: roamed
title: "Roamed"
description: "A wanderer alone in one slot, and the step ends in whatever it returned."
status: draft
---

# What it is for

Showing a role that reads the machine started through a pattern as well as alone: its report is not screened, and is kept the same whichever way it was started. The names are made up; the Gate goes by what the cards say.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "wanderer": {
      "role": "wanderer"
    }
  },
  "start": [
    "wanderer"
  ],
  "moves": [
    {
      "after": [
        "wanderer"
      ],
      "end_as": "wanderer"
    }
  ],
  "outcomes": [
    "done",
    "no report",
    "marked",
    "failed"
  ]
}
```
