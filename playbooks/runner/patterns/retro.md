---
type: Agent pattern
name: retro
title: "Retro"
description: "One Runner reads the record of work that has been done and proposes changes, the Gate keeps those whose evidence is in the record, and the user decides."
status: draft
---

# What it is for

Learning from work that has been done. A Retro reads the project's record and proposes what would make the next piece of work go better: an entry for a WorkBook, a change to a role, a setting, a check. It changes nothing. What it proposes is kept by the Gate and put to the user.

# The slots

| Slot | Filled by | Is given | Is not given |
|---|---|---|---|
| retro | the retro role | the record, through the `past` tool, and the WorkBooks | leave to change anything |
| keep | the Gate | what the retro proposed | |

# The cycle

1. The retro reads the record and hands in its proposals. If it returns anything but `proposed`, the step ends in what it returned, such as `nothing to propose`.
2. The Gate holds each proposal against the record. One is kept only if every entry it names as evidence is there, it says what kind of change it is and where it belongs, and a WorkBook it names exists. A proposal made before under the same name is counted again and not kept twice.
3. If every proposal held, the step ends as `kept`.
4. If some did not and a round is left, the retro's own session is resumed with what did not hold, and the cycle goes round from 2. The number of rounds is the setting `retro_rounds`.
5. If none is left, the step ends as `not kept`. What held was kept all the same.

`kept` means the proposals are on record with their evidence. It does not mean any is adopted. A proposal seen once, in one session's evidence, is held back until it is seen again. One seen twice waits for the user, who adopts or declines it in their own words.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "retro": {
      "role": "retro"
    },
    "keep": {
      "action": "keep proposals",
      "of": "retro",
      "outcomes": [
        "kept",
        "refused"
      ]
    }
  },
  "counts": {
    "rounds": "retro_rounds"
  },
  "start": [
    "retro"
  ],
  "moves": [
    {
      "after": [
        "retro"
      ],
      "if": {
        "retro": "proposed"
      },
      "start": [
        "keep"
      ]
    },
    {
      "after": [
        "retro"
      ],
      "end_as": "retro"
    },
    {
      "after": [
        "keep"
      ],
      "if": {
        "keep": "kept"
      },
      "end": "kept"
    },
    {
      "after": [
        "keep"
      ],
      "taking": "rounds",
      "resume": "retro",
      "with": [
        "keep"
      ]
    },
    {
      "after": [
        "keep"
      ],
      "end": "not kept"
    }
  ],
  "outcomes": [
    "kept",
    "not kept",
    "nothing to propose",
    "no report",
    "failed"
  ]
}
```
