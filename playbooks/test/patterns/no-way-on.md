---
type: Agent pattern
name: no-way-on
title: "No way on"
description: "A pattern with an outcome that goes nowhere, which the Gate must refuse to run."
status: draft
---

# What it is for

Showing that a pattern is checked before it is run: this one says what happens when the reporter returns `done`, and nothing for anything else.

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
      "if": {
        "reporter": "done"
      },
      "end": "done"
    }
  ]
}
```
