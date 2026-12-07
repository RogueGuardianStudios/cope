---
type: Agent pattern
name: report
title: "Report"
description: "The smallest pattern there is: one slot, and the step ends in whatever it returned."
status: draft
---

# What it is for

Showing a step from start to end with one Runner.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "reporter": {
      "role": "reporter"
    }
  },
  "start": [
    "reporter"
  ],
  "moves": [
    {
      "after": [
        "reporter"
      ],
      "end_as": "reporter"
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
