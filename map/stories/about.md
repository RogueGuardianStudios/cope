---
type: Note
title: "About the stories"
description: "What a story is, the scale stories come at, and what walking the first ones found."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Stories

A story is a walk through the map: a sequence of steps, each saying who acts, what it reads, what it produces, and which connection carries the hand-off. Stories test the map. A step that names a part, behaviour, artifact or connection the map lacks is a finding.

## Scale

Stories exist at every level, like the map.

- A story is owned by the lowest node that contains all its actors. Every story here has actors that are parts of COPE, so COPE owns them and they are macro stories.
- One step of a story may open into a lower story, owned by the part that step happens inside.
- The lower story must start with the artifacts the step reads and end with the artifacts it produces. That is the test that the detail still adds up to the step.

No lower stories exist yet. Each macro story lists the steps expected to open.

## Checks, run by hand until a tool exists

1. Every actor is a part or outside party in the map.
2. Every behaviour named is stated on that part.
3. Every artifact read was produced earlier in the story or is a starting condition.
4. Every hand-off uses a connection that exists and carries that artifact.
5. A step marked code sits on a part that is code; an approval sits with the user or the Orc.

Across all stories: anything in the map no story touches is dead or untested; an artifact produced and never read, or read and never produced, is a hole.

## Macro stories

| Story | What it walks |
|---|---|
| [01 Deciding a node](/stories/01-deciding-a-node.md) | A map change from conversation to the Library |
| [02 Cutting tickets](/stories/02-cutting-tickets.md) | A ready node becoming tickets in Beads |
| [03 A ticket to landing](/stories/03-ticket-to-landing.md) | One ticket from claim to the integration branch |
| [04 Checks fail](/stories/04-checks-fail.md) | The fix ladder and one tier up |
| [05 A question while away](/stories/05-question-while-away.md) | Park, digest, answer, resume |
| [06 The final merge](/stories/06-final-merge.md) | Review, demonstration, approval, merge to main |
| [07 A Retro proposal](/stories/07-retro-proposal.md) | A proposed check, adopted by the user |
| [08 Loosening a safety setting](/stories/08-loosening-a-setting.md) | A frontend edit confirmed in the CLI |
| [09 A hand edit](/stories/09-hand-edit.md) | A map file changed outside COPE |
| [10 Extracting a map](/stories/10-extracting-a-map.md) | First contact with existing code |
| [11 Starting COPE](/stories/11-starting-cope.md) | /cope, picking or creating a project, pinning the goal |
| [12 Closing COPE](/stories/12-closing-cope.md) | The CLI closes; Runners finish or are parked; COPE stops |
| [13 Placing a Domain ontology](/stories/13-placing-a-domain-ontology.md) | A game's Input and Inventory ontologies placed on the map |
| [14 Going down a level](/stories/14-going-down-a-level.md) | Fleshing out Input until it can be specified |
| [15 Recovering from a crash](/stories/15-recovering-from-a-crash.md) | COPE died without closing; nothing is lost or half-landed |
| [16 A bug](/stories/16-a-bug.md) | Something merged does not do what was agreed |
| [17 Stopping a Runner](/stories/17-stopping-a-runner.md) | The user ends a Runner and decides what next |
| [18 Changing something agreed](/stories/18-changing-something-agreed.md) | A change that conflicts with a plan, a spec or the map; also abandoning |
| [19 A change outside COPE](/stories/19-a-change-outside-cope.md) | The workspace changed without a ticket; every journey walked again |
| [20 A report that disagrees](/stories/20-a-report-that-disagrees.md) | A report against the raw results; the Orc judges |
| [21 Asking about the project](/stories/21-asking-about-the-project.md) | A read-only Runner gathers context for an answer |
| [22 Running a benchmark](/stories/22-running-a-benchmark.md) | A saved task run again; the original and the best kept |
| [23 Looking in the frontend](/stories/23-looking-in-the-frontend.md) | Reading what is kept, with no agent |
| [24 Setting up a new project](/stories/24-setting-up-a-new-project.md) | A preset offered; irreversible settings confirmed before they lock |
| [25 A baseline for existing code](/stories/25-a-baseline-for-existing-code.md) | The project's own tests run on the user's yes; otherwise nothing is assumed to work |
| [26 Reading an outside source](/stories/26-reading-an-outside-source.md) | A wiki's pages fetched on the user's word, and kept as sources |
| [27 A map from documents](/stories/27-a-map-from-documents.md) | A design in writing read into a proposed map |
| [28 A source changes](/stories/28-a-source-changes.md) | A page the map cites is edited later |
| [29 Setting up a port](/stories/29-setting-up-a-port.md) | The original as a reference never written to; unknowns found out by running |
| [30 An outside tool the project needs](/stories/30-an-outside-tool.md) | Read up on, put on the map, explained; keep, replace or rebuild |
| [31 Pinning what the original does](/stories/31-pinning-what-the-original-does.md) | Inputs written, outputs captured by running the original |
| [32 Proving a ported part](/stories/32-proving-a-ported-part.md) | Old and new on the same inputs, fresh inputs, a canary, one verdict |
| [33 Charting open decisions](/stories/33-charting-open-decisions.md) | Something too big for one conversation: a destination, decision tickets, research started |
| [34 Settling a decision](/stories/34-settling-a-decision.md) | One open decision settled by the user and put into the map |
| [35 Prototyping to decide](/stories/35-prototyping-to-decide.md) | Something throwaway to drive, for a question paper cannot answer |
| [36 Handing off to a fresh context](/stories/36-handing-off-to-a-fresh-context.md) | The Orc writes a handoff, clears its context and picks up from it |
| [37 A call outside a task's paths](/stories/37-a-call-outside-a-tasks-paths.md) | The Gate refuses before anything happens; more room is the user's to give |
| [38 A command that was not granted](/stories/38-a-command-that-was-not-granted.md) | Nothing runs until the user allows it, for a ticket or from now on |

## Part names

These stories were first written against seven parts and have been walked again against five. The Orc and every Runner are agents: they decide, and their steps are marked judgement. The Gate and the Frontend are code and the Library is storage: they enforce and keep, and their steps are marked code. A Runner never touches the world directly. It asks the Gate, which carries out the call and records the raw result.

The stories are checked by `tools/map-page/build.mjs`, which walks every step against the map and fails when a step names something the map lacks.

## What the first pass found

Walking these ten against the first draft of the map found: six missing artifacts (Plan, Changeset, Answer, Approval, Demonstration, Fact), two missing connections (User to Frontend, the Runner's tools to the workspace's files), five connections that did not carry what a story needed, and twenty-seven missing behaviours. Each story lists its own findings. All are applied to the map.
