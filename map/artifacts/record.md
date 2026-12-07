---
type: Artifact
title: "Record"
description: "The ordered account of every call, result, refusal, decision and guidance selection."
state: sketched
part_of: /cope.md
produced_by: [/gate.md]
read_by: [/frontend.md, /runner.md]
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Purpose

Make what happened auditable, and give the Retro and benchmarks something true to work from.

# What it is

The output of the Gate's behaviour "records every call, result, refusal and decision, in order". Each entry says which part acted, what it read, what it produced and when, so it can follow PROV closely (see [the vocabulary](/vocabulary.md)).

## How it is kept

The record is one ordered log, written to at the end and never changed. It is the one thing in the Gate's folder that must not be lost.

A [Verdict](/artifacts/verdict.md), a [Report](/artifacts/report.md), a [Question](/artifacts/question.md), an [Answer](/artifacts/answer.md) and an [Event](/artifacts/event.md) keep their own names, because what they hold differs, but each is stored once, as an entry here. Nothing keeps a second copy.

A large raw output, such as everything a test run printed, is a file the entry points to.

What is true now, such as the settings in force and the events not yet handled, is worked out from the log and held in small tables. Those are rebuilt from the log at every start, so they cannot come to disagree with it.

# Produced by

The [Gate](/gate.md). Nothing else writes it.

# Read by

The [Frontend](/frontend.md), to show it. A [Runner](/runner.md) running the Retro, to propose changes and isolate [Benchmarks](/artifacts/benchmark.md).
