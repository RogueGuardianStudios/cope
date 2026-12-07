---
type: View
title: "Code graph"
description: "The code as it is: every file, function and test, each of a kind, and what uses what."
state: sketched
part_of: /cope.md
produced_by: [/frontend.md]
read_by: [user]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

Show what is actually there, so that it can be held up against what the map says should be there.

# What it is

The things in the workspace and what uses what: files, the functions and tests in them, and for a PlayBook its roles and patterns. It is worked out by a tool that reads the workspace, each time it is asked for. Nobody writes it, so it cannot fall behind the code.

Each thing in it is of a kind: a module, a function, a test, a role file, a pattern. The kinds are the **taxonomy**: [Taxonomy of the code](/taxonomy.md). They are kept as cards, they say how a thing is drawn and which rules hold for it, and a project adds its own: a Unity project has scenes, prefabs and assets, and a rule that an asset's .meta file travels with it is a rule about a kind. The taxonomy is the code graph's legend, and the legend is headed with its name. It has no graph of its own.

It was first called the taxonomy graph. The user renamed it on 2026-11-20: a taxonomy is the kinds of thing there are, and this graph is the things.

# Laid over the ontology

The code graph alone says what is there. Its use is with the [Ontology graph](/views/ontology-graph.md), which says what should be, and the [Bindings](/artifacts/binding.md), which say which code is which node. Opening a node of the ontology shows the code bound to it. A thing in the code shows the node it belongs to and the behaviour it carries out. Where the two do not agree is what `tools/code-graph/build.mjs` reports: code that belongs to no node, and a node whose code depends on what its card does not say it uses.

# Produced by

The [Frontend](/frontend.md), from what a tool the [Gate](/gate.md) runs has read from the workspace.

# Read by

The user.
