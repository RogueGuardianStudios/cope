---
type: Concept
title: "The Runner, one level down"
description: "What was worked out about the Runner with the user on 2026-11-20: its parts, the levels above it, PlayBooks as nets, and what is still open."
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Why this was opened

The one Runner PlayBook held seven roles, each a file welding together what an agent may be and how a kind of work is done. The user said that should not all be on one PlayBook, and that a Runner looks like a task, an agent profile and whatever guidance the task needs. The Runner was opened one level down to settle it, the way the Gate was.

# Five levels

| Level | Is |
|---|---|
| PlayBook | The steps for a kind of job, and for each outcome of a step, which step comes next |
| Step | One task, and the [Agent pattern](/artifacts/agent-pattern.md) it is put through |
| Agent pattern | Slots, the cycle between them, the outcomes it can end in, and who judges each |
| Slot | A [Agent profile](/artifacts/agent-profile.md), guidance, a return, and what it is deliberately not given |
| Runner | One agent filling one slot, once |

A Runner is made of seven parts, listed on [its card](/runner.md). They were tested by tagging each of the 29 steps a Runner takes in the stories with the part or parts it turns on: 28 were placed. Context and Starting state were added by that walk.

# A PlayBook is a net

The user saw that a PlayBook whose steps have outcomes, some of which lead back, is a Petri net. Work is a [Token](/artifacts/token.md), a place is where it waits, and a transition is a slot doing its job or the Gate routing. That makes a PlayBook something a tool can check before it is used:

1. Every outcome of every slot goes somewhere.
2. From any state it can reach, it can still finish or reach the user.
3. No slot is unreachable.
4. Nothing waits for ever at a join.
5. Every way back passes through a counted place, so every loop is bounded.

For that to stay provable, the Gate routes on an outcome from a fixed list and on a count, and on nothing else. Nobody writes a net by hand: a PlayBook's author writes steps, outcomes and where each goes, and a tool makes the net and checks it.

# Loops

- Every way back is written down in the PlayBook or the agent pattern.
- Every way back is counted, and the count is a setting.
- When the count is used up the work goes up to the Orc and the user, with everything kept. It does not go round again.
- A round that leaves the raw results no better is the signal to stop early.
- Going back past something the user agreed, such as a spec, stops and asks.

# Decided by the user

- A token carries the state of the task at that point, so that a Retro can audit it.
- That state is hashed from the log the Gate keeps, and not from the worktree.
- A Unity .meta file is ignored by agents and travels with its asset by a [Companion rule](/artifacts/companion-rule.md) in a Unity WorkBook.
- The two names: an **agent profile** is what one agent may be, and an **agent pattern** is how one or more are put together. The user's first use of "agent profile" covered both.
- The model is not part of an agent profile. It is chosen for each task and recorded.
- A **role** is a name for one pairing of agent profile, guidance and return. "Builder" is a role; "writes in a worktree of its own" is the profile under it. A slot in an agent pattern names a role.
- What arrives while a Runner works is a **message**, of three kinds: an answer, a result, and a change of limits. Each is recorded. A change of limits ends that Runner's turn, and the Gate starts it again with the new limits, so that limits never change under a session that is running. The user agreed this on one condition: the Gate must be able to have the Runner pick up where it left off.
- The Gate runs the cycle, in every agent pattern. Two kinds are built and the kind of work chooses between them: a fixed agent pattern, and one with a lead that may ask the Gate for helpers up to a count. No agent starts another itself, and none approves work on its maker's own account. The user had proposed an Executor that runs helpers and approves their work. What that offered and a fixed agent pattern cannot, adapting to work nobody could lay out in advance, is kept by the lead.

# Still open

- Whether a PlayBook's ways back between steps are built from the start, or agent patterns first with PlayBooks as straight sequences. The user asked for more detail and a worked example.
- How the agent pattern for a task is chosen. Proposed: the PlayBook names it for each step, and may give a rule by the task's measured size; where it leaves a choice, the Orc makes it, says why, and that is recorded. The user asked to see it drawn.

# Picking up where it left off

The user's condition on messages. Two ways, in this order:

1. **The agent host resumes the session.** The Runner has everything it had learned. This is how a fix round works today, and the trial showed Claude Code does it. The host's own name for a session is to be written to the log as soon as it is known, as spec 02 lays down, so that this also works after the Gate has been stopped and started.
2. **Where the host cannot, a fresh Runner starts from the last token.** It is given the task again, the work as the last one left it, and what the last one had reported. It has not got what the last one had in mind, and the record says so. The Gate never falls back to this by its own choice without saying it did.

Either way the Runner is given a handoff, as the user decided on 2026-11-22. The Gate makes it from its record: what changed and who granted it, what the last turn wrote, ran and was shown, what it asked and was answered, and a parting note where the Runner left one. It is a file named for that Runner alone, `HANDOFF_<its id>.md`, beside its memory and no part of it, since a memory names no one task and a handoff is about one. What every role holds to tells every Runner, in the same words, to call the `handoff` tool before its first action, and where there is a handoff the Gate refuses every other call until it has been read.

That costs every Runner one call, most of which will be answered "there is none". The user took the cost for what it buys: the record shows that each Runner read what it was handed. The user first proposed a sentence saying there might be a handoff. It was made a rule because nine Runners told that guidance was there to read had read none of it, and it is read through a tool because a memory cannot name its Runner and a Runner can open nothing under `.cope`. The parting note was the agent's suggestion, and the user agreed it the same day on three conditions: it has a fixed shape the Gate checks, the handoff sets it apart as the last Runner's own account, and a handoff is complete without one. None of this is built, and the Runner PlayBook's own words are not changed until the tool is there to call.

Three stories were brought in line with this on 2026-11-22: [A question while away](/stories/05-question-while-away.md), [A call outside a task's paths](/stories/37-a-call-outside-a-tasks-paths.md) and [A command that was not granted](/stories/38-a-command-that-was-not-granted.md). In each, a yes from the user ends the Runner's turn, and it starts again with the new limits and reads its handoff first. A Runner parked on a question is asked for its parting note before it is parked, which the user has not spoken to.

# What is built

As of 2026-11-20, in the Gate:

- An engine that moves a task through an agent pattern, routing on the one word a slot returned and a count of rounds left.
- Three patterns as files in the Runner PlayBook: build, plan and find-out. Build is the cycle that was written into the Gate's code before.
- A token written to the log at each move, naming the one before it.
- Every pattern read as a net before it is run, and from the command line.
- No role named in the Gate's code.

Not built: a pattern with a lead, a PlayBook's own steps and the ways back between them, agent profiles apart from roles, the hash of each written file in a token, and a step read back by a Gate started later. A role file still welds a profile to its guidance.

# The parts' behaviours, and what shows them

Drafted on 2026-11-20. The user read six of the seven cards on 2026-11-22, and what was agreed and what is still open is in the section after this one. Each of the seven parts' cards now says two kinds of thing, kept apart: what the Gate guarantees, which code carries out and a test can show, and what is asked of the agent, which is its own judgement and which only a benchmark or a Retro can give evidence for. There are 45 guarantees and 8 things asked.

Every step a Runner takes in the stories names the behaviours it turns on, and `tools/walk/build.mjs --who Runner` reads them. All 36 steps name behaviours: there were 28, and the stories brought in line on 2026-11-22 added eight, seven for the handoff and one for writing the tests that say a ticket is done. One more, a Runner finishing its ticket as COPE closes, fitted no part, and the user settled that day that it is the Gate's step. By the least of the guarantees that hold each step: 13 are shown, 5 are built and no test shows them, 17 are sketched, and 1 rests on the agent's judgement alone. The sketched ones rose from 5 because the stories now walk what was decided and is not yet built: the handoff, the turn a change of limits ends, a question's shape, and tests a builder cannot change. No step uses a connection its part owns no piece of.

What that walk found:

- Reading the cards a task points to, and one link further, is built and no test shows it. Four steps rest on it.
- Handing a Runner text itself, such as a document's pages or part of the record, is not built. A Retro, a map from documents and an outside tool all need it.
- Limits that change by ending the Runner's turn, and a fresh Runner carrying on from saved work, are not built.
- A profile that names its host, and a profile kept apart from guidance, are not built. A role file still holds both.

# The user's read of the part cards

On 2026-11-22 the user read the behaviours on six of the cards, all but Guidance, line by line.

- Agreed, every line: Context, Agent profile, Return and Starting state.
- Task: agreed. "Decides when the work is finished" was reworded with the user to "Decides when to hand its work in". A Runner decides to hand in, and its checks decide whether the work is done.
- Limits: agreed, but for one line. "Worked out by the Gate" was reworded with the user to say that working them out is by rule and takes no judgement, and that the judgement was made earlier, in the ticket. Of "a change ends the Runner's turn", the user asked for examples, and then asked whether a handoff could be added to what a Runner is given as it starts, for a Runner that carries on after such a change. That was agreed the same day, and is set down under "Picking up where it left off". The user also asked for a test of "a refusal shows the Runner its read set, its write set and its grants", and one was written that day.
- The user's rule, set down on the second read: adjusting what done is, is to be treated the same as making a decision that cannot be undone, and is never done quietly. Where a test expects 3, the Runner judged by it cannot make it expect 2 without the user's override. On the first read the user had agreed something weaker, a mark in the record on any write to a file a Runner's own checks run, with "does not edit its own checks" left as asked of the agent. The rule takes the place of both. What is left asked of the agent is not getting round a check another way. The user then settled who writes them: a Runner other than the builder writes the tests that say a ticket is done, from the spec, before building starts. The ticket names their files, which are outside the builder's write set, and they are approved with the plan. That is how the Gate knows what a check rests on, and it follows the rule already held, that no agent approves work on its maker's own account. A builder's own further tests stay its own. This adds a test-writing role to the Runner PlayBook, which is not changed until it is built. Not worked out: how those files reach a builder's worktree, the story of the user granting an override, and who then makes the change. The agent suggested the test-writing role and never the builder; the user has not spoken to that.
- Decided: a Runner still working when COPE closes is let carry on by the Gate until the time limit. It is the Gate's step and not the Runner's, and it applies only where COPE closes while work is being done.
- Decided the same day: the two Agent profile lines about the profile file itself are checks on that file, made when it is read. A profile that names no host is not started, and neither is one that holds anything but its five fields. A file with no room for prose cannot hold guidance. Both wait on profiles being files apart from roles.
- Decided the same day: the Runner's two connections are made exact on [its card](/runner.md). Tool calls and the replies to them end on Limits, where each call is checked. A report, a question and a request to land end on Return. When to ask stays asked of the agent, under Guidance; what a question must hold is a shape, which the Return card now lays down and the Gate can check.
- Decided the same day: a card is marked as verified by the user for one exact wording, and a change after that voids it. Context was marked that day. Task, Agent profile, Limits, Return and Starting state changed after the read, and the user read the 16 lines that had changed the same day, agreeing 15. Agent profile, Limits, Return and Starting state were marked then. Task was marked the same day, once the user had agreed the lines that carry the rule on what done is. The one new line on Guidance was agreed; the rest of that card has not had the user's read.
- Decided the same day: "no tool to land, merge or push" belongs to the Agent profile, because it is about which tools exist, and the strongest limit is a tool that is not there. The Limits card drops its copy. That a Runner cannot change its own limits is already said there.

# Not yet in the map

The stories still hand a Runner one scoped task. Half the starts in them hand over no guidance, and none hands over a profile or a return. They are to be brought into line once the open questions are settled.
