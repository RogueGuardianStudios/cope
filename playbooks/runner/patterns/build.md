---
type: Agent pattern
name: build
title: "Build"
description: "One ticket from ready to landed: a builder, then a checker and a reviewer side by side, then the Gate lands it or the builder is resumed."
status: draft
---

# What it is for

Taking one ticket from ready to landed.

# The slots

| Slot | Filled by | Works in | Is not given |
|---|---|---|---|
| builder | the builder role | a worktree of its own | |
| checker | the checker role | the builder's worktree | the builder's report |
| reviewer | the ticket-reviewer role | the builder's worktree | the builder's report, or the checker's |
| land | the Gate | | |

# The cycle

1. The builder builds the ticket. If it returns anything but `done`, the step ends as `stopped`.
2. The checker and the reviewer are started side by side on its work.
3. When both have returned, the Gate tries to land the work. It lands only if every check came back clean and the reviewer found everything the ticket delivers.
4. If it lands, the step ends as `landed`.
5. If it does not, and a fix round is left, the builder's own session is resumed with the raw results and what the reviewer found missing, and the cycle goes round from 2. The number of fix rounds is the setting `fix_rounds`.
6. If none is left, the step ends as `rounds used up`.

A step also ends as `failed`, saying why, where the Gate could not carry a move out.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "builder": {
      "role": "builder"
    },
    "checker": {
      "role": "checker",
      "in_worktree_of": "builder",
      "not_given": [
        "the builder's report"
      ]
    },
    "reviewer": {
      "role": "ticket-reviewer",
      "in_worktree_of": "builder",
      "not_given": [
        "the builder's report",
        "the checker's report"
      ]
    },
    "land": {
      "action": "land",
      "outcomes": [
        "landed",
        "refused"
      ],
      "maker": "builder",
      "checker": "checker",
      "reviewer": "reviewer"
    }
  },
  "counts": {
    "fix rounds": "fix_rounds"
  },
  "start": [
    "builder"
  ],
  "moves": [
    {
      "after": [
        "builder"
      ],
      "if": {
        "builder": "done"
      },
      "start": [
        "checker",
        "reviewer"
      ]
    },
    {
      "after": [
        "builder"
      ],
      "end": "stopped"
    },
    {
      "after": [
        "checker",
        "reviewer"
      ],
      "start": [
        "land"
      ]
    },
    {
      "after": [
        "land"
      ],
      "if": {
        "land": "landed"
      },
      "end": "landed"
    },
    {
      "after": [
        "land"
      ],
      "taking": "fix rounds",
      "resume": "builder",
      "with": [
        "checker",
        "reviewer"
      ],
      "telling": "raw results"
    },
    {
      "after": [
        "land"
      ],
      "end": "rounds used up"
    }
  ],
  "outcomes": [
    "landed",
    "stopped",
    "rounds used up",
    "failed"
  ]
}
```
