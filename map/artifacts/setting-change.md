---
type: Artifact
title: "Setting change"
description: "One proposed change to a setting: which setting, at which layer, the new value, and who asked for it."
state: sketched
part_of: /cope.md
produced_by: [user, /frontend.md, /orc.md]
read_by: [/gate.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Give a change to a setting the same path as every other change to what COPE keeps: proposed, checked by code, agreed where agreement is needed, applied, recorded.

# What it is

The setting, the layer, the new value, and who asked. It is the counterpart of a [Map change](/artifacts/map-change.md) for settings. The two were considered as one artifact, with the Retro's [Proposal](/artifacts/proposal.md), and kept apart: they follow one rule, and differ in where they come from, how often, and what agreeing to them takes.

# Produced by

The user, by editing a setting in the [Frontend](/frontend.md), which sends it to the Gate; or the [Orc](/orc.md), passing on what the user asked for in conversation.

# Read by

The [Gate](/gate.md), which compares it with the direction the setting declares as looser and with whether the setting is locked. Tightening is applied at once. Loosening a safety setting waits for the user to confirm it in the CLI. A change to a locked setting is refused.
