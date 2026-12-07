---
type: Concept
title: "Bindings"
description: "Which files realise each node of the map in this repository, and how the code graph is laid over the map by them."
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

The map says what parts there are and how they connect. The code is what was built. A [Binding](/artifacts/binding.md) ties the two: it says which files are a node. With bindings, what the code is can be held up against what the map says it should be, by a tool and not by someone noticing.

# The code graph

`tools/code-graph/build.mjs` reads the code, works out which file depends on which, and lifts that to the nodes the files are bound to. That is the code graph, drawn in the map's terms. It checks three things, and fails when one does not hold:

- Every file of the code belongs to exactly one node.
- Every file a binding names is there, and so is the node it is bound to.
- Where a node's card says what it uses, its files depend on nothing else.

# Why it was added

A review on 2026-11-20 found one file of 1,100 lines holding seven of the Gate's ten parts. The map had named the ten parts all along, and nothing compared the code with it. The files were then divided by part, and these bindings written, so that the next drift is caught by a check.

# Behaviours, and what shows them

A binding ties a file to a node. That is enough to say whose a file is, and not enough to say whether the system would do what a story asks of it. For that, the tie is made one level finer, and no list of it is kept by hand.

- A part's card says each thing it does as a behaviour, and gives it a name after the sentence, which no other behaviour has. The name is the part and a few words a person can read: `landing:raw-results-decide`. Letter codes were tried first and the user turned them down on 2026-11-20: nobody would know what LND-3 meant two weeks on.
- Code says which behaviour it carries out, in a line above the function: `// carries out: landing:raw-results-decide`.
- A test says which behaviour it shows, in a line above the test: `// shows: landing:raw-results-decide`.
- A story's step names the behaviours it uses, in its Behaviour column.

`tools/walk/build.mjs` reads those four and works out a state for each behaviour, which nobody asserts:

| State | Means |
|---|---|
| sketched | It is on the card. No code says it carries it out. |
| built | Code carries it out. No test shows it, or its tests were not run. |
| shown | A test shows it, and every such test passed. |
| failing | A test that shows it failed. |

A step is as far along as the least of the behaviours it uses. A step done by an agent or the user is judgement, and has no state. Walking a story prints each step with its state and what shows it, which is what the system would do if the story were run today.

It walks backwards as well: tests that show no behaviour, behaviours no step uses, and a behaviour carried out from a file bound to another part. It fails when a marker or a step names a behaviour no card has, when two cards give one name, and when a test that shows a behaviour failed or was not among the results.

This follows practice with a name. Holding a model of the system against its code is the reflexion model of Murphy, Notkin and Sullivan. Tying each requirement to code and to a test, both ways, is bidirectional traceability. Having the test carry the tie, so that no list can fall behind, is the living documentation of specification by example.

## Where it stands

Tried on one story, [A ticket to landing](/stories/03-ticket-to-landing.md), on 2026-11-20. The six parts that story touches have names on their behaviours. The other parts, and the other stories, do not yet.

Two limits, known:

- A step is judged by the behaviours it names. That a behaviour is shown does not show that this step's use of it is. Step 11 of that story has the binding tool run after a landing; running a tool is shown, and running that one there is not built.
- Which test shows which behaviour was read off the tests' names by the agent that added the markers, and has not been gone over by a person.
