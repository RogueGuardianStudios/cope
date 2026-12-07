---
type: Artifact
title: "Source"
description: "A document that lives outside COPE, such as a wiki page, pointed at and never copied into the project."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/library.md, /gate.md, /runner.md, /orc.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Let a project start from what is already written down elsewhere, and keep every part of the map that came from a document able to say which one.

# What it is

One card per outside document. It holds where the document is, what it is, when it was last read, and a fingerprint of what was read, so a later change to the document can be noticed. The document itself stays where it is.

A node that was taken from a document cites its source. The cards are the source of truth. A document outside COPE is only ever a source that cards cite: a card does not change because the document did.

# Produced by

The [Gate](/gate.md), by running a tool that fetches from that kind of source, with credentials the Gate holds and no agent sees.

# Read by

The [Library](/library.md) keeps the card. The text that was fetched is itself an artifact while it is in use: the [Gate](/gate.md) serves it to a [Runner](/runner.md) whose task is to read it. When that use is done, what is wanted from it has become cards, and the text is discarded. It is never left lying in a store. The [Orc](/orc.md) reads what changed when a source is edited later.
