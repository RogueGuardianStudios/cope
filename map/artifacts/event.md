---
type: Artifact
title: "Event"
description: "One thing that happened and needs attention, kept in the Gate's store until it is handled."
state: sketched
part_of: /cope.md
produced_by: [/gate.md, /frontend.md]
read_by: [/gate.md, /orc.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Let things happen while the user is not looking, without anything being lost or handled twice.

# What it is

One entry in the Gate's store. It holds:

| Field | Holds |
|---|---|
| Kind | A ticket landed; a ticket parked on a question; a ticket failed, with its class; a proposal is ready; a setting change awaits confirmation; a hand edit was found; a change was found outside a ticket; a report disagrees with a raw result |
| Concerns | The ticket, node or setting it is about |
| When | The time it happened |
| Detail | A pointer to the entry in the [Record](/artifacts/record.md) |
| Needs the user | Yes by rule for the kinds only the user can settle; otherwise set by the Orc when it cannot settle the event itself |
| Handled | Not yet; or by whom, when, and with which [Answer](/artifacts/answer.md) or [Answer](/artifacts/answer.md) |

The events not yet handled are the [Inbox](/views/inbox.md).

It is stored as an entry in the [Record](/artifacts/record.md), marked as needing attention. Handling it adds a second entry saying so; the first is never changed. The [Inbox](/views/inbox.md) is the entries marked and not yet handled.

# Produced by

The [Gate](/gate.md), when something it carries out or checks needs attention. The [Frontend](/frontend.md), when the user edits or clicks.

# Read by

The [Gate](/gate.md) keeps it. The [Orc](/orc.md) reads it through the inbox and marks it handled by acting on it.
