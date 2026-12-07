---
type: Artifact
title: "Verdict"
description: "The raw result of a tool, captured by the Gate the moment it runs. It is the result that counts. What a detecting tool finds about a project is one."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/gate.md, /runner.md, /orc.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Make "done" a matter of values. An agent runs a tool and reports on it, but the result that counts is the one captured here, which never passes through an agent's words.

A verdict need not be a pass or a fail. What a detecting tool finds, such as a workspace's language and build system, is a verdict too, and is what guidance is selected by. This was first drafted as a separate artifact, the fact, and merged: same source, same store, and the same rule that no agent types it in.

# Produced by

The [Gate](/gate.md), by running a tool: from a ticket's "done" checks, a WorkBook's checks, a diff against its paths, a map change against the rules, or a readiness test.

# Read by

The [Gate](/gate.md) and the [Runner](/runner.md).
