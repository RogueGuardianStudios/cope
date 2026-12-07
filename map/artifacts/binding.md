---
type: Artifact
title: "Binding"
description: "The link from a node to the files and symbols that realise it in one workspace."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/library.md, /gate.md, /frontend.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Keep the abstract node and its realisation apart, so the node stays a statement of logic and a portable part of the map can be lifted out as a Domain ontology. The state of a realisation is kept here and not on the node: unverified, or verified by checks that were run and met. Code that exists and has not been proven is unverified, however long it has been there.

A binding says which realisation it belongs to. A project normally has one. A port has two for a while: the reference, which is the original and is never written to, and the project's own, which is being built. Each has its own state.

# Produced by

The [Gate](/gate.md), by running a tool, by parsing the workspace.

# Read by

The [Library](/library.md) keeps it. The [Gate](/gate.md) uses it for a ticket's scope. The [Frontend](/frontend.md) shows it.
