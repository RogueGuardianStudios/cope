---
type: Note
title: "About this map"
description: "What this bundle holds, how it is checked, and where the PlayBooks and tools are."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# COPE map

The map of COPE itself, at the macro level. Everything here is abstract: it says what a thing is for and how it should behave and connect. Nothing is realised yet, and every entry is sketched.

Terms are defined in [the vocabulary](/vocabulary.md).

## Parts

| Node | Nature |
|---|---|
| [COPE](/cope.md) | the whole system |
| [Orc](/orc.md) | agent |
| [Gate](/gate.md) | code |
| [Library](/library.md) | storage |
| [Runner](/runner.md) | agent |
| [Frontend](/frontend.md) | code |

## Artifacts

[Project](/artifacts/project.md), [Goal](/artifacts/goal.md), [Map](/artifacts/map.md), [Map change](/artifacts/map-change.md), [Story](/artifacts/story.md), [Binding](/artifacts/binding.md), [Source](/artifacts/source.md), [Reference case](/artifacts/reference-case.md), [Chart](/artifacts/chart.md), [Decision ticket](/artifacts/decision-ticket.md), [Prototype](/artifacts/prototype.md), [Handoff](/artifacts/handoff.md), [Spec](/artifacts/spec.md), [Ticket](/artifacts/ticket.md), [Scoped task](/artifacts/scoped-task.md), [Changeset](/artifacts/changeset.md), [Demonstration](/artifacts/demonstration.md), [Report](/artifacts/report.md), [Question](/artifacts/question.md), [Answer](/artifacts/answer.md), [Verdict](/artifacts/verdict.md), [Tool](/artifacts/tool.md), [Guidance unit](/artifacts/guidance-unit.md), [Setting](/artifacts/setting.md), [Setting change](/artifacts/setting-change.md), [Preset](/artifacts/preset.md), [Event](/artifacts/event.md), [Record](/artifacts/record.md), [Proposal](/artifacts/proposal.md), [Benchmark](/artifacts/benchmark.md), [Capability](/artifacts/capability.md).

## Views

[Inbox](/views/inbox.md), [Plan](/views/plan.md), [Wiki](/views/wiki.md), [Code graph](/views/code-graph.md), [PlayBooks](/views/playbooks.md), [Ontology graph](/views/ontology-graph.md), [Knowledge graph](/views/knowledge-graph.md). Computed when asked for and kept nowhere.

## PlayBooks

The first one is written: the Runner PlayBook, in `/playbooks/runner`. It holds the roles a Runner can be started in. The Gate has no such list of its own.

## Connections

Seventeen, stated once, in [COPE](/cope.md).

## Stories and journeys

Thirty-eight [macro stories](/stories/index.md) and eight [journeys](/journeys/index.md) walk the map and test it. `tools/map-page/build.mjs` walks every story against the map and lists the journey steps that open into no story yet.
