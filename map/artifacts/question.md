---
type: Artifact
title: "Question"
description: "Something a Runner cannot settle itself and asks the Orc: a gap in the spec, or a request for more room."
state: sketched
part_of: /cope.md
produced_by: [/runner.md]
read_by: [/gate.md, /orc.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Stop a Runner guessing where the answer belongs to the user, without stopping it where code can answer.

# Produced by

The [Runner](/runner.md), on a Runner's behalf. The Runner states the kind of question and its recommended answer, so code can route it without judging it.

# Read by

The [Gate](/gate.md) passes it to the [Orc](/orc.md). The Orc answers when what is already decided answers it, and otherwise takes it to the user. A lookup is not a question: a Runner reads the map and the record through tools.
