---
type: Agent pattern
name: web-research
title: "Web research"
description: "One question answered from the Internet by a web-reader, whose report a web-screener reads first and returns with what it took out."
status: draft
---

# What it is for

Answering one question from the Internet. The web-reader searches and reads pages, and hands in its report. The web-screener is given that report, takes out anything worded as an instruction to its reader, and returns it with a list of what it took out. The step ends in what the screener returned, and the Orc is handed that, marked as outside text, and never the first report. The Gate starts a role whose card names a tool of the Claude program only through a pattern like this one, and only where the project's setting lets a Runner reach the Internet.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "web": {
      "role": "web-reader"
    },
    "screener": {
      "role": "web-screener",
      "given": [
        "web"
      ],
      "not_given": [
        "the web-reader's session",
        "what the web-reader read on the way"
      ]
    }
  },
  "start": [
    "web"
  ],
  "moves": [
    {
      "after": [
        "web"
      ],
      "if": {
        "web": "no report"
      },
      "end": "no report"
    },
    {
      "after": [
        "web"
      ],
      "start": [
        "screener"
      ]
    },
    {
      "after": [
        "screener"
      ],
      "end_as": "screener"
    }
  ],
  "outcomes": [
    "answered",
    "partly",
    "not found",
    "no report",
    "marked",
    "failed"
  ]
}
```
