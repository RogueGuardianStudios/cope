---
type: Artifact
title: "Companion rule"
description: "A WorkBook's statement that one file travels with another, such as a Unity .meta file with its asset."
state: sketched
part_of: /cope.md
produced_by: [/library.md]
read_by: [/gate.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Purpose

Let a file that no agent wrote, and that the project is broken without, go wherever its file goes. In Unity each asset has a .meta file holding the asset's GUID, and everything that refers to the asset refers to that GUID. An asset that lands without it gets a new GUID on the next machine, and every reference to it is lost.

# What it does

No agent reads or writes a companion, and none is part of a task's state. By code:

- When a file lands, its companion lands with it.
- When a Runner moves or renames a file, its companion moves with it.
- When a Runner deletes a file, its companion goes too.
- A Runner's own call to write a companion is refused, except in a kind of task the WorkBook names, such as changing import settings or repairing a GUID.

# What goes with it

The same WorkBook says what is never landed and never in a [Token](/artifacts/token.md), such as Unity's Library, Temp, Obj, Logs and UserSettings folders, and gives a check that every asset has its companion and no companion is left without its asset. The Gate knows nothing of Unity. It knows that a file may have companions, and reads the rule.

# Produced by

People, as part of a WorkBook kept in the [Library](/library.md).

# Read by

The [Gate](/gate.md): the Guard for moves, deletes and refusals, and Landing for what lands. With this, what lands is what a Runner wrote and its companions as the project's WorkBooks define them.
