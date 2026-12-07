---
type: Artifact
title: "Reference case"
description: "One input and what the original code produced for it, recorded so a port can be compared against it."
state: sketched
part_of: /cope.md
produced_by: [/runner.md, /gate.md]
read_by: [/gate.md, /library.md, /runner.md, /orc.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Say what "does the same as the original" means in values, so nobody has to understand the original to know whether the port matches it.

# What it is

An input with literal values, and the output the original produced when it was run on that input. It belongs to a node. A small output is written on the card. A large or binary one is stored as a file beside the card, and the card points to it, so the card stays readable.

The original is the oracle. If it computes 19.27 and a document says 19.28, the case holds 19.27 and the disagreement is flagged for the user. Proving the port matches comes first; fixing what the original got wrong is a separate decision.

A case also says which fields may differ between two runs, such as a timestamp or a generated id, and why. Numbers that another compiler prints slightly differently can be given a tolerance, with a reason; one above 1% is refused, because that is a different result and not rounding. Every field left out of the comparison and every tolerance is listed in the result. Any secret in a recorded output is replaced with a fixed fake value before it is kept.

Where the original cannot be run, a case can be built from an output that was recorded elsewhere. A port checked only against such cases can be partly proven at best.

# Produced by

A [Runner](/runner.md) writes the input, from the original's code and not from its comments. The [Gate](/gate.md) has the original run on it and captures the output, so no agent types a result in.

# Read by

The [Library](/library.md) keeps it with its node. The [Gate](/gate.md) runs the port on the same input and has a tool compare the two. A [Runner](/runner.md) reads the cases already written so that the fresh ones it adds are different. The [Orc](/orc.md) tells the user what was pinned.
