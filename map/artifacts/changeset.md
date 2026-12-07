---
type: Artifact
title: "Changeset"
description: "The commits one Runner made for one ticket, on that ticket's branch."
state: sketched
part_of: /cope.md
produced_by: [/runner.md]
read_by: [/runner.md, /gate.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Be the realisation: the point where an abstract behaviour becomes code in one workspace. It is the thing every check is run against.

# Produced by

A [Runner](/runner.md), inside its ticket's paths.

# Read by

The [Gate](/gate.md), by running a tool, to run the checks, confirm it stays in its paths, and refresh bindings. The [Gate](/gate.md), to bind an approval to it. A failed changeset's branch is kept.
