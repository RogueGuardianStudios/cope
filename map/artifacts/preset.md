---
type: Artifact
title: "Preset"
description: "A starting set of settings for a kind of project, applied when a new project is set up."
state: sketched
part_of: /cope.md
produced_by: [user]
read_by: [/gate.md, /orc.md, /frontend.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Start a project of a known kind with the settings that kind needs, so the user does not have to find each one out the hard way.

# What it is

A named set of values for settings, such as a Unity preset: one Runner at a time, the test and recompile commands granted, the command that runs arbitrary code in the Editor refused, reads of the Editor's control token refused.

A preset works at the level of a project but is not part of any project. It is not a card and does not live in a project's folder: the Gate keeps it in its own store, and the same preset serves every project of that kind.

A preset also says what a project of its kind needs on the machine, such as the Unity Editor. The Gate checks for those at setup and reports anything missing.

It is applied once, when a new project is set up. For each setting it carries, it says whether that setting can be changed afterwards. One that cannot is irreversible, and the user confirms it before it is locked in.

# Produced by

People: it ships with COPE or is written by the user. A Retro may propose a change to one, and the user decides.

# Read by

The [Gate](/gate.md) keeps it and applies it. The [Orc](/orc.md) offers the ones that fit a new project, and answers when the user asks what a project's preset set. The [Frontend](/frontend.md) shows it, with which of its settings are locked.
