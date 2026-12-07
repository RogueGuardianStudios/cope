---
type: Note
title: "Grilling: the Plan pattern lightened"
description: "The user's answers of 2026-11-23 on how the Plan pattern is changed, and what an agent found by reading the Gate's code about whether it can run the changed pattern, with the block as it would read. Copied word for word from the planning record they were settled in, so that the change can be planned from the map."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-23T00:00:00Z }
---

# What this is

A copy, word for word, of two things kept until now in a planning record outside the map, which is temporary and which nothing in COPE may depend on. Nothing here was decided while copying. Where a text names another question of that record, the name is given in quotation marks and has no link. How the change lands, by one cards-only ticket, and its test, are on [the record of how COPE works from boot up to a feature delivered](/grillings/2026-11-23-how-cope-works-from-boot-to-a-feature-delivered.md), under "Does the changed Plan pattern land with no test of its own".

# The user's answer: how the building is done until COPE can run its own work

Answered 2026-11-23 with the user over two rounds. The answer below was read back to the user, who said "yes to all 3" (to closing it, to committing it, and to the memory notes being updated).

**What was wrong.** The user: "we have been simulating the process not actually resepecting it". The by-hand run had the roles and reports without the discipline: one slicer carried across separate pieces of work, no count kept, and work moving on while decisions were open.

**Kept**

- No code before a spec the user has agreed.
- A fresh agent for each role, briefed by cards and never by the conversation.
- The builder and the one who checks are different agents, and the Orc writes no code.
- Each ticket keeps its builder, checker and ticket reviewer, with a review of the whole at the end of a plan.
- The user's leave to build an agreed plan, told and not asked at each landing.

**The rule for running by hand**

- The PlayBook cards are followed word for word.
- Anything wanted lighter is decided with the user, written onto the card, and only then used. No by-hand shortcuts.
- One plan is in flight at a time. Its tickets are built side by side only where the plan says they touch different files.

**Lightened: three changes to the Plan pattern card** (`playbooks/runner/patterns/plan.md`)

- Each amendment is made by a fresh planner, handed the plan, its notes and the objections.
- One critic reads the whole plan, once.
- After the amendment, a narrow check by a fresh agent given only the objections and the changed tickets: was each objection met, and did the change break anything it touches. What is left comes to the user. No third round.

**How that card change is made.** Through the process as the cards say today:

1. This answer is copied onto a grilling record on COPE's map.
2. A fresh agent finds out whether the Gate can run the changed pattern as it is: "Can the Gate run the changed Plan pattern as it is".
3. If it can, the change is one cards-only ticket, planned, read by a critic, built, checked and reviewed. If the Gate needs code, it needs a spec the user agrees first, and it comes back to the user before anything else.

**What a piece of work may cost before it comes back to the user**

"Tokens worked" is new input plus output, counted from each agent's record when it finishes. It leaves out the Orc's own conversation and the re-reading of cached text.

| Piece of work | Limit in tokens worked |
|---|---|
| Writing one spec | 0.8 million |
| Planning one plan (slicer, critic, amendment, narrow check) | 2 million |
| One ticket (builder, checker, ticket reviewer) | 0.8 million |
| The review of a whole plan | 0.5 million |

- The running count is shown at every landing.
- "Agreed" also covers a plan whose narrow check found every objection met.
- A limit reached, or an objection left over, always stops and asks.
- The limits are looked at again after the Grilling plan has landed. The planning figure rests on an estimate of about 1.4 million, since no fresh slicer has been measured.

**What the answer put on the route**

- A line under "Settled so far" and a note under "Notes" carrying the by-hand rule, the limits and one plan at a time.
- A new open question, worked by an agent alone: "Can the Gate run the changed Plan pattern as it is".
- A line under "Not yet planned": the Plan pattern card is changed, through the process, before the six Grilling tickets are amended.

## The rounds, with the user's words

#### What was counted before round 1

The 55 agents dated 2026-11-23, from their own records. "Tokens worked" is new input plus output; re-reading of cached text is left out.

| Role | Agents | Tokens worked | Share |
|---|---|---|---|
| Slicer | 2 | 10.8 million | 50% |
| Plan critic | 16 | 4.6 million | 21% |
| Builder | 10 | 2.3 million | 11% |
| Ticket reviewer | 10 | 1.2 million | 6% |
| Checker | 10 | 0.4 million | 2% |
| Spec writers, review of the whole, others | 7 | 2.4 million | 10% |

Each slicer was one agent kept alive for ten hours and sent back 7 and 11 times, growing to 600,000 to 950,000 tokens held. Critics' objections by round: 5 then 3; 10 then 4; 6 then 6.

#### Round 1 (2026-11-23)

Six questions were put: the core stays; no agent kept alive and sent back; one critic reads a whole plan once; a narrow check after the amendment and then the user; the building side unchanged; a limit in tokens with a stop.

Before answering any of them the user said, word for word:

> So the issue is that we have been simulating the process not actually resepecting it and fallowing it like we are now.

Checked against `playbooks/runner/patterns/plan.md`. Not as the card says: one slicer carried across separate pieces of work (the pattern resumes the planner only inside one plan); no count kept; work moved on while decisions were open. As the card says, and still costly: a fresh critic reads the whole plan every round; the planner's own session is resumed with the objections; three critics per plan is the pattern's own limit.

| # | Asked | Recommended | The user's words |
|---|---|---|---|
| 0a | Is this your meaning: the by-hand run copied the look of the process (roles, critics, reports) without its discipline (stop at each handover, one thing at a time, settle before moving on, each agent kept to its one piece of work), and the way the route is worked is that discipline? | Yes | "yes to both" |
| 0b | Until COPE runs its own work, is the by-hand run held to the PlayBook cards word for word, with anything wanted lighter decided here, then written as a change to the Plan pattern card before it is used, and never done as a by-hand shortcut? | Yes | "yes to both" |

Round 1 as put again after 0a and 0b:

| # | Asked | Recommended | The user's words |
|---|---|---|---|
| 1 | Does the core stay: no code before a spec the user has agreed, a fresh agent for each role briefed by cards, the builder and the one who checks being different agents, and the Orc writes no code? | Yes, keep all four | "yes to all 6" |
| 2 | Is the Plan pattern changed so that each amendment is made by a fresh planner handed the plan, its notes and the objections, where today the card resumes the planner's own session? | Yes, change the card | "yes to all 6" |
| 3 | Is the Plan pattern changed to one full reading by a critic, where today a fresh critic reads the whole plan every round, up to three times? | Yes | "yes to all 6" |
| 4 | Is the Plan pattern changed so that after the amendment a fresh agent, given only the objections and the changed tickets, answers whether each objection was met and whether the change broke anything it touches; what is left comes to the user; no third round? | Yes | "yes to all 6" |
| 5 | Is the building side left as the cards have it: builder, checker and ticket reviewer for each ticket, and a review of the whole at the end of a plan? | Yes, unchanged | "yes to all 6" |
| 6 | Is there a limit in tokens worked for each piece of work, counted from the agents' records, shown to the user at every landing, with a stop when it is reached? | Yes | "yes to all 6" |

#### Round 2 (2026-11-23)

Four questions were put, numbered 7 to 10: the four limits; the card change made through the process; one plan in flight at a time; the leave to build stands with the count added. The user's words to the round:

> yes to all 3

Four were asked and the answer names three, so the user was asked which it covers before any of the four was taken as settled. Asked "Is it yes to all four, or is there one you are holding back or want changed?", the user said:

> yes to all 4

| # | Asked | Recommended | The user's words |
|---|---|---|---|
| 7 | Are the limits, in tokens worked: 0.8 million for writing one spec; 2 million for planning one plan (slicer, critic, amendment, narrow check); 0.8 million for one ticket (builder, checker, ticket reviewer); 0.5 million for the review of a whole plan; looked at again after the Grilling plan has landed? The count leaves out the Orc's own conversation and the re-reading of cached text. | Yes | "yes to all 4" |
| 8 | Does the change to the Plan pattern card go through the process as the cards say today, with no edit by hand: the confirmed answer copied onto a grilling record on COPE's map; a fresh agent finds out whether the Gate can run the changed pattern as it is; if it can, one cards-only ticket, planned, read by a critic, built, checked and reviewed; if the Gate needs code, a spec the user agrees first, and it comes back to the user before anything else? | Yes | "yes to all 4" |
| 9 | Is only one plan planned or built at any time, its tickets built side by side only where the plan says they touch different files? | Yes | "yes to all 4" |
| 10 | Does the leave to build stand (a plan is built once agreed; the user is told, not asked, at each landing), with three additions: "agreed" also covers a plan whose narrow check found every objection met; each landing's message carries the running count; a limit reached, or an objection left over, always stops and asks? | Yes | "yes to all 4" |

What 0b settles without a further question: a fresh slicer for each new piece of work, since that is the pattern as written.

# What an agent found: can the Gate run the changed Plan pattern as it is

Found by an agent working alone, reading the Gate's code. These are facts as read on 2026-11-23, not decisions.

### Verdict

**Yes.** The block can be rewritten to say all three changes, and the Gate as it stands reads it as sound and has what it needs to run it. No code changes.

Three things go with that yes:

1. **Two role cards must be written.** The Gate's check of a pattern does not look for them, so the block passes without them, but a real step would end as `failed` when it reached the first one.
2. **"Given only" is said by the card and not enforced by the Gate.** This is the same as for the critic today. See finding 2.
3. **The changed pattern would have no test.** Every test of the plan pattern runs the test PlayBook's copy, which keeps the old shape. See finding 5.

### The block as it would read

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

**Run:** with this block on the copy, the Gate said `plan: sound. 4 states; it ends as agreed, not agreed, whatever a slot returned; at most 4 moves`, and the command ended with code 0. The card as it is today says `sound. 6 states ... at most 6 moves`.

How the block says each change:

| Change | How the block says it |
|---|---|
| Each amendment is made by a fresh planner, handed the plan, its notes and the objections | Move 4 starts the slot `amender`. A started slot is always a fresh session. It is given what the planner and the critic returned. |
| One critic reads the whole plan, once | Nothing leads back to the critic. There is no count and no `resume`. |
| A narrow check, then the user, no third round | Move 5 starts `narrow-checker`, given what the critic and the amender returned. Moves 7 and 8 both end the step. |

Names I chose, which the ticket may change: the slot names `amender` and `narrow-checker`; the role names `plan-amender` and `amendment-checker`; the outcome words `amended` and `every objection met`. The words `agreed` and `not agreed` are kept, since "the answer" says "agreed" also covers a plan whose narrow check found every objection met.

### The five things to find out

#### 1. Can a move start a slot afresh a second time, where it now resumes?

**Yes, a move can. But the planner slot itself cannot be the one, if it is to be handed the objections.**

- **Read:** a `start` move may name any slot, whether or not it has run. The check asks only that the slot exists (`gate/src/engine.rs:65`). The net puts no limit on it (`gate/src/net.rs:139-144`).
- **Read:** starting a slot again makes a new session and puts it in place of the old one for that slot (`gate/src/engine.rs:365-369`). A started session is fresh: it is started with no session to resume (`gate/src/dispatch.rs:304`, and `"session": "fresh"` at `gate/src/dispatch.rs:250`).
- **Read:** the pattern today already does this for the critic, which is started fresh each round. A test shows it: the roles started are planner, critic, planner, critic (`gate/tests/patterns.rs:197`).
- **Read:** what a started slot is handed comes from `given` on the slot, not from the move (`gate/src/engine.rs:358-363`). `with` is read only for a `resume` move (`gate/src/engine.rs:409-411`). So a planner slot started again would need `"given": ["critic"]` to be handed the objections.
- **Run:** the Gate refuses that. With `given: ["critic"]` on the planner and a move that starts the planner again, it said `the agent pattern plan cannot be run: the slot planner can be started before critic has run, which it needs`. The rule is at `gate/src/net.rs:103-107`: the planner is started first, before any critic has run.

So the amendment needs a slot of its own. Since there is only one amendment, that costs nothing.

#### 2. Can a slot be given another slot's return, and the plan, without the planner's session?

**Yes.**

- **Read:** `given` is a list, and a slot is handed each named slot's report, whole, under the heading "What the <slot> returned" (`gate/src/engine.rs:314-326`, `gate/src/engine.rs:358`). The plan is the planner's report. The objections are the critic's report.
- **Read:** nothing else of the other slot goes with it. The new session is started fresh (`gate/src/dispatch.rs:304`). Only a `resume` move reaches the earlier session (`gate/src/engine.rs:270-279`, `gate/src/dispatch.rs:376-401`).
- **Read:** a test shows a slot being given another's return in its task (`gate/tests/patterns.rs:185-187`).

Three limits, all **read**:

- **A report is given whole or not at all.** The Gate cannot hand over part of one (`gate/src/engine.rs:323-324`). So the narrow checker is handed the amender's whole report. For it to be handed "only the changed tickets", the choice is between a report that holds only those, and a report that holds the whole amended plan and names the changed tickets. The second is the one that works, because the Gate makes a plan from one session's `tickets` (`gate/src/plan.rs:154-160`), so the amender's report must hold them all. The narrow checker's role card then tells it to read only the tickets named as changed.
- **Every slot is also handed the step's question and its pointers,** such as the spec card (`gate/src/engine.rs:339`, `gate/src/engine.rs:364-365`). And a role with the `read` tool and no ticket may read the whole project (`gate/src/dispatch.rs:192`).
- **`not_given` is not acted on.** No code reads it. It only changes the pattern's hash (`gate/src/engine.rs:501`). This is so for the critic today.

"Its notes": the slicer's report has no key for notes. Its keys are `outcome`, `tickets` and `open_decisions` (`playbooks/runner/write/slicer.md:13`). Under the Gate, a plan's notes can only be a key of the planner's report. If notes are wanted, the slicer card must ask for them. I could not tell what "its notes" means in the by-hand run.

#### 3. Can a third slot with its own role card be added?

**Yes, and a fourth.**

- **Read:** slots are whatever the block names. Each needs a role or an action, and nothing limits how many (`gate/src/engine.rs:30-47`). The build pattern has four (`gate/src/net.rs:221-226`).
- **Read:** a role is found by its name, as a card in any folder of the PlayBook but `patterns` (`gate/src/playbook.rs:71-85`). No role is named in the Gate's code.
- **Read:** a role's card must give a report shape, and a role that writes nothing must ask for no writing tool, or the Gate refuses to start it (`gate/src/playbook.rs:112-131`).
- **Read:** a role that needs a question is satisfied by what it is given, even with no note from the Orc (`gate/src/engine.rs:359-363`, `gate/src/dispatch.rs:163-165`).
- **Read:** the Gate makes a plan from any session whose report holds `tickets`, whatever its role is called (`gate/src/plan.rs:16-26`). So a plan can be proposed from the amender's session.

#### 4. Does a role card for the narrow check exist, or must it be written?

**It must be written. So must a card for the amendment.**

- **Read:** the Runner PlayBook's roles are builder, checker, reviewer, ticket-reviewer, finder, mapper, slicer, plan-critic, spec-writer, reader, map-checker, story-finder, first-contact and retro (the folders under `playbooks/runner`). None is a narrow check of an amendment.
- **Read:** the plan-critic card is for a full reading. It tells the critic to go through every behaviour of the spec and search the code (`playbooks/runner/write/plan-critic.md:27-33`). Its outcome words are `no objections` and `objections` (`playbooks/runner/write/plan-critic.md:51`).
- **Read:** the slicer card says nothing about amending a plan it is handed. It says "You cut an agreed spec into tickets" (`playbooks/runner/write/slicer.md:19`).
- **Read:** a fresh slot is handed the reports with no words about what to do with them. The words "What you handed in was looked at ... Take it into account" are said only to a resumed session (`gate/src/engine.rs:329-331`). So the instruction to amend has to be on a role card.

The amender could be filled by the slicer role, with a section added to the slicer card. The block would then say `"role": "slicer"` and `"if": { "amender": "sliced" }`. I chose a card of its own because the narrow checker needs the changed tickets named, and a report's keys are set for each role (`gate/src/dispatch.rs:606`). That choice is the ticket's to make.

What the two cards need, from the code:

| Card | Must have |
|---|---|
| `plan-amender` | `writing: none`, `worktree: none`, `needs: [question]`, the report keys `outcome`, `tickets`, `open_decisions` and one naming the changed tickets. `outcome` is `amended`, or `not ready`. `tickets` holds the whole amended plan. |
| `amendment-checker` | `writing: none`, `worktree: none`, `needs: [question]`, a report with `outcome` and what is left. `outcome` is `every objection met`, or any other word. |

**Read:** a missing role card is not found by the pattern check, which asks only that `role` is text (`gate/src/engine.rs:36`). **Inferred:** a step would then end as `failed` at that slot, saying the PlayBook has no such role (`gate/src/playbook.rs:85`, `gate/src/engine.rs:265-267`).

#### 5. Which tests name the Plan pattern's present shape?

**None reads the Runner PlayBook's plan card. Changing that card breaks no test.** This is inferred from reading; the tests were not run.

| Where | What it names | Reads which card |
|---|---|---|
| `gate/src/net.rs:298-317` | A copy of the Runner block written into the test: slicer, plan-critic, `resume`, `plan_rounds`, at most 6 moves | None |
| `gate/tests/patterns.rs:159-231` | Four tests: agreed at once; objections go back to a resumed planner; never agreed; a planner that cannot plan | `playbooks/test/patterns/plan.md` |
| `gate/tests/patterns.rs:490-500` | A resumed planner has the guidance it began with | `playbooks/test/patterns/plan.md` |
| `gate/tests/patterns.rs:548` | The plan pattern holds no steps of another | `playbooks/test/patterns/plan.md` |
| `gate/tests/common/world.rs:45`, `:49` | Every test world uses `playbooks/test`, with `plan_rounds` of 1 | |
| `gate/src/engine.rs:499` | `plan_rounds` only as text in a hash test | None |

The only test that reads a pattern from `playbooks/runner` reads `retro.md` (`gate/tests/retro.rs:34`).

What follows, **inferred**:

- The test PlayBook's plan card keeps the old shape, so the two PlayBooks would no longer match.
- The new shape would have no test of a step run through it. Adding one means a change to `playbooks/test` and to `gate/tests/patterns.rs`, which is code.
- `resume` with `with` and no `telling`, which is how objections go back today, would be used by no shipped pattern but the test one.

### What else names the present shape and is not a test

A cards-only ticket would leave these saying the old thing:

- The words of the card itself: its description, its table of slots and its cycle (`playbooks/runner/patterns/plan.md:5`, `:15-28`).
- The Orc's instructions: "objections go back to the planner for as many rounds as the settings allow" (`plugin/commands/cope.md:16`). They would also need to say that the plan to propose is the amender's report where there was an amendment, and the planner's where there was none.
- The Gate's README (`gate/README.md:118`).
- The setting `plan_rounds` would be read by no Runner pattern. An unused setting does no harm (`gate/src/engine.rs:221`).

### What I could not verify

- **No step was run through the changed pattern.** The Gate read it as sound. That it then moves as the block says rests on reading `gate/src/engine.rs`, not on a run.
- **The tests were not run,** so "breaks no test" is from reading.
- **The built Gate was taken to be the code I read,** because it is newer than every source file. I did not build it.
- **Whether real agents behave as the two new cards ask.** Every test uses a stand-in for the agent, and the README says the way back of the plan pattern has never been taken with a real model (`gate/README.md:132`).
- **What "its notes" means** for a plan.
