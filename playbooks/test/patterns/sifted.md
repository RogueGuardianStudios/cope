---
type: Agent pattern
name: sifted
title: "Sifted"
description: "A far-reader, and then a sifter given its report, which takes out anything worded as an instruction and hands it back with a list of what it took out."
status: draft
---

# What it is for

Showing a role given a tool of the Claude program started as it may be: through a pattern in which a role with no tool but the one that hands in its report is given its report. The names are made up; the Gate goes by what the cards say.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "far": {
      "role": "far-reader"
    },
    "sifter": {
      "role": "sifter",
      "given": [
        "far"
      ],
      "not_given": [
        "the far-reader's session",
        "what the far-reader read on the way"
      ]
    }
  },
  "start": [
    "far"
  ],
  "moves": [
    {
      "after": [
        "far"
      ],
      "if": {
        "far": "no report"
      },
      "end": "no report"
    },
    {
      "after": [
        "far"
      ],
      "start": [
        "sifter"
      ]
    },
    {
      "after": [
        "sifter"
      ],
      "end_as": "sifter"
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
