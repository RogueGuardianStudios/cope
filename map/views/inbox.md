---
type: View
title: "Inbox"
description: "A view of the Gate's store: the events of one project that have not been handled yet, in the order they happened."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/orc.md, /frontend.md]
sources: [{ id: event, resource: /artifacts/event.md }, { id: record, resource: /artifacts/record.md }]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Make sure nothing that needs attention is lost or handled twice, whether COPE closed cleanly, crashed, or the user simply was not looking.

# What it is

A view, not a store. The Gate keeps events in its own store, and the inbox is the ones not yet marked handled. Nothing separate is kept between sessions: at the next start the same store gives the same inbox.

It is the Orc's. Every event arrives for the Orc, which is the one voice the user deals with. The Orc handles what it can, and what needs the user's word it puts to them.

A second, narrower view shows only what is waiting on the user: an approval, a question the Orc could not answer from what was already decided, a decision after a failure. Some kinds of event are in it by rule, because only the user can settle them: the final merge, and loosening a safety setting. The rest are there because the Orc put them there. The Orc reads it to the user, most blocking first. That reading is what was called the digest; it is not kept. The frontend shows the same view.

# Produced by

The [Gate](/gate.md), from the [Events](/artifacts/event.md) in its store.

# Read by

The [Orc](/orc.md), at the start of every session and whenever something arrives. The [Frontend](/frontend.md) shows the narrower view, what is waiting on the user.
