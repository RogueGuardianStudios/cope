---
type: Agent pattern
name: plan
title: "Plan"
description: "A plan written by one agent and read once by a critic. If the critic objects, a fresh agent amends the plan and another checks the amendment narrowly. What is left comes to the user."
status: draft
---

# What it is for

Making a plan that someone has tried to break before anyone relies on it. One agent writes the plan; a separate one, given the plan and none of the writer's reasoning, looks for what would make it fail.

The critic reads the whole plan, once. Objections are put right by a fresh agent, and a narrow check says whether they were. There is no further round.

# The slots

| Slot | Filled by | Is given | Is not given |
|---|---|---|---|
| planner | the slicer role | the task | |
| critic | the plan-critic role | the task, and what the planner returned | the planner's reasoning, or what it read on the way |
| amender | the plan-amender role | the task, and what the planner and the critic returned: the plan, its open decisions and the objections | the planner's session, the planner's reasoning, or what it read on the way |
| narrow-checker | the amendment-checker role | the task, and what the critic and the amender returned: the objections, and the amended plan with its changed tickets named | the plan as it stood before the amendment, the planner's reasoning or the amender's, or what either read on the way |

# The cycle

1. The planner writes the plan. If it returns anything but `sliced`, the step ends in what it returned, such as `not ready` with its open decisions.
2. One critic is started and given the plan. It reads the whole plan, once.
3. If the critic returns `no objections`, the step ends as `agreed`.
4. If it objects, an amender is started: a fresh session, and never the planner's own session taken up again. It is given the plan, its notes and the objections. A plan's notes are its open decisions, which the planner's report holds. It returns the whole amended plan and names the tickets it changed. If it returns anything but `amended`, the step ends in what it returned.
5. A narrow checker is started, fresh, and given the objections and the amended plan. It reads only the tickets named as changed, and says whether each objection was met and whether the change broke anything it touches.
6. If it returns `every objection met`, the step ends as `agreed`.
7. Otherwise the step ends as `not agreed`. What is left comes to the user. No critic reads the plan again and there is no second amendment.

`agreed` means the critic found nothing, or the narrow check found every objection met. It does not mean the plan is right, and it is not approved by it: the Gate's own checks on a plan and the Orc's approval come after. The plan to propose is the amender's return where there was an amendment, and the planner's where there was none.

# The pattern

The Gate reads this block and nothing else on this card.

```json
{
  "slots": {
    "planner": {
      "role": "slicer"
    },
    "critic": {
      "role": "plan-critic",
      "given": [
        "planner"
      ],
      "not_given": [
        "the planner's reasoning",
        "what the planner read on the way"
      ]
    },
    "amender": {
      "role": "plan-amender",
      "given": [
        "planner",
        "critic"
      ],
      "not_given": [
        "the planner's session",
        "the planner's reasoning",
        "what the planner read on the way"
      ]
    },
    "narrow-checker": {
      "role": "amendment-checker",
      "given": [
        "critic",
        "amender"
      ],
      "not_given": [
        "the plan as it stood before the amendment",
        "the planner's reasoning, or the amender's",
        "what either read on the way"
      ]
    }
  },
  "start": [
    "planner"
  ],
  "moves": [
    {
      "after": [
        "planner"
      ],
      "if": {
        "planner": "sliced"
      },
      "start": [
        "critic"
      ]
    },
    {
      "after": [
        "planner"
      ],
      "end_as": "planner"
    },
    {
      "after": [
        "critic"
      ],
      "if": {
        "critic": "no objections"
      },
      "end": "agreed"
    },
    {
      "after": [
        "critic"
      ],
      "start": [
        "amender"
      ]
    },
    {
      "after": [
        "amender"
      ],
      "if": {
        "amender": "amended"
      },
      "start": [
        "narrow-checker"
      ]
    },
    {
      "after": [
        "amender"
      ],
      "end_as": "amender"
    },
    {
      "after": [
        "narrow-checker"
      ],
      "if": {
        "narrow-checker": "every objection met"
      },
      "end": "agreed"
    },
    {
      "after": [
        "narrow-checker"
      ],
      "end": "not agreed"
    }
  ],
  "outcomes": [
    "agreed",
    "not agreed",
    "not ready",
    "failed"
  ]
}
```
