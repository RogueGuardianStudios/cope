---
type: Story
title: "Setting up a port"
description: "The goal is to port a repo to another language. The original becomes the project's reference, never written to, and what the user cannot say about it is found out by running it."
level: macro
owned_by: /cope.md
starts_with: [Project, Setting]
ends_with: [Goal, Verdict, Record]
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Steps

| # | Who | Does | Reads | Produces | Over | By | Part | Behaviour |
|---|---|---|---|---|---|---|---|---|
| 1 | User | Says the goal is to port a repo to another language, and names the folder the original is in and a new folder for the port |  | Answer | C1 | judgement |  |  |
| 2 | Orc | Passes that on unchanged | Answer |  | C2 | judgement |  |  |
| 3 | Gate | Sets the original's folder as the project's reference, read from and never written to, and runs the fact-detecting tool on it | Answer, Tool | Verdict | C5, C12 | code | Guard, Tool runner |  |
| 4 | Orc | Asks what only a person can say: is this the whole system or a slice, can it be built and run here, is anything off limits, and must behaviour match exactly, quirks included | Verdict |  | C3, C1 | judgement |  |  |
| 5 | User | Answers what they can, and says 'I don't know' to the rest |  | Answer | C1 | judgement |  |  |
| 6 | Orc | Pins the goal: the port does what the original does, to the exactness the user gave. Passes the answers on, the unknowns as unknowns | Answer | Goal | C2 | judgement |  |  |
| 7 | Gate | Has the original built and one small part of it run, and captures the raw result | Tool | Verdict | C5, C12, C13 | code | Tool runner |  |
| 8 | Orc | Tells the user what that showed about each thing they could not say | Verdict |  | C3, C1 | judgement |  |  |
| 9 | Gate | Records the reference, the answers, the unknowns and what running showed | Answer | Record |  | code | Every part |  |

Where the original needs outside tools to run, step 7 waits on [An outside tool the project needs](/stories/30-an-outside-tool.md) and on the user allowing them to be run, as in [Loosening a safety setting](/stories/08-loosening-a-setting.md). Where the original is a COPE project with a map, the port's project brings that map in and does not extract one from the original itself. Where it has none, the Orc suggests running COPE on the original first, or mapping it from outside, read only, where the original may only be read; without a map the port goes on, and is harder.

# Opens into lower stories

- Step 3, inside the Gate: a folder that can be read and never written.
- Step 7, inside the Gate: proving a build works on code nobody here wrote.

# Findings

- A port has two folders: the new one, which is the project, and the original, which is its reference. One project is still one folder and one map.
- 'I don't know' is an answer. It is recorded as unknown and found out by running, not guessed.
- Whether behaviour must match exactly, quirks included, is asked once here. It decides later how far the proof goes.
