---
type: Vocabulary
title: "Map vocabulary"
description: "The few terms the map is written in, and the open standard each one follows where there is one."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-19T00:00:00Z }
---

# Rule for adding a term

A term is added only when its absence caused a mistake we can point to. The first such case: the record was drafted as a part, when it is something a part produces. That gave us "artifact". The second: "the Gate produces tickets" stood unchallenged until one question walked through it. That gave us "story". The third: asked to list the types of guidance, the Orc listed the kinds of entry inside a WorkBook, and the user said: "no guideance is Workbooks, playbooks, Domian ontologies, Lawbooks". That gave us "guidance". The fourth: the Orc asked whether a project should hold its own version of a role, as if COPE had a set of roles of its own, and the user said: "roles can not be standardized becasue they are a dynamic part of playbooks and anyone could write a playbook with random roles that make sence to them". That gave us "role". Both were on 2026-11-22, and both were added on the user's word in [the grilling of the Grilling PlayBook](/grillings/2026-11-22-the-grilling-playbook.md).

# Terms

| Term | Means | Follows |
|---|---|---|
| Part | Something that acts and bears responsibility for what it does. | PROV `prov:Agent`. A software part is a `prov:SoftwareAgent`; the user is a `prov:Person`. |
| Artifact | Something produced, kept or passed along, with a shape that can be checked. | PROV `prov:Entity`. |
| Behaviour | A statement of how a part should act. It reads and produces artifacts. | No direct match. See the note below. |
| Connection | A statement that one part passes artifacts to another. Owned by the level where both ends exist. | Ours. |
| Purpose | Why a part or artifact exists. Flows down: a child's purpose serves its parent's. | Ours. PROV and SKOS define nothing for purpose. |
| Kind | What sort of thing something is. | SKOS `skos:Concept`, with one preferred label, other labels and a definition. |
| Kind of | One kind is a narrower sort of another. | SKOS `skos:broader` for the direct link, `skos:broaderTransitive` for the chain. |
| Part of | One part or artifact sits inside another. Chains. | Ours. Neither standard defines it. |
| Match | How closely a project's kind corresponds to one in a Domain ontology. | SKOS `skos:exactMatch`, `skos:closeMatch`, `skos:broadMatch`. |
| Story | A walk through the map: steps saying who acts, what is read and produced, and which connection carries each hand-off. It tests the map, and predicts what the record of a real run should look like. Stories nest like the map: a step opens into a lower story that starts and ends with the same artifacts. | A story is a hypothetical PROV trace: a chain of activities, the entities each used and generated, and the agents responsible. |
| Guidance | What an agent is given that takes judgement to use. It comes in four kinds of unit: PlayBooks, LawBooks, WorkBooks and Domain ontologies. A standard, a skill, a gotcha or a rule for mapping is a kind of entry inside a WorkBook, one level down, and is not a kind of guidance. | Ours. See [Guidance unit](/artifacts/guidance-unit.md) and [the Library](/library.md). |
| Role | What one agent is for in one piece of work, as one PlayBook defines it: what it is told, what it may use, and what it hands back. A role is a part of the PlayBook that defines it. COPE has no set of roles of its own, and anyone may write a PlayBook with roles of their own. | Ours. See [Guidance unit](/artifacts/guidance-unit.md). |
| Bringing in a map | Copying another project's whole map into a project with no parts yet. | Ours. |
| Brought in | The mark on a card that came from another project's map, with the project, the day and the commit. | Ours. |
| Reference tie | Where a part lives in the original's code; it is not counted as the project's own tie. | Ours. |

# The nature of a part

Every part states what it is: an agent, code, or storage.

| Nature | What it does | Who |
|---|---|---|
| Agent | Decides. It has judgement, and is responsible for the tasks it is given. | The Orc; every Runner |
| Code | Enforces. It compares a result with a condition somebody already agreed, and allows or refuses. | The Gate; the Frontend |
| Storage | Keeps. It returns what matches the conditions things declare. | The Library |

A decision is a choice between options where more than one is defensible. Only an agent or the user decides. Code never does: where no rule covers a case, it refuses and hands the question to an agent.

So some verbs belong only to agents and the user: decides, approves, chooses, judges, proposes. Code checks, compares, allows, refuses, records, assembles, carries out. A story step by a part that is code or storage is never marked judgement.

This rule came from three mistakes in a row: "the Gate scopes work", "the Gate produces tickets" and "the Gate decides whether work lands". Each put judgement inside code.

Running deterministic code and reporting on it is an agent's job. A Runner or the Orc asks for a tool to be run and reports what it showed. The Gate carries out the run and records the raw result at that moment, so the result that counts never passes through an agent's words.

# Links between parts, behaviours and artifacts

| Link | Between | Follows |
|---|---|---|
| produces | A behaviour and an artifact | PROV `prov:wasGeneratedBy`, read from the artifact's side. |
| reads | A behaviour and an artifact | PROV `prov:used`. |
| acts for | A part and the part or person it works on behalf of | PROV `prov:actedOnBehalfOf`. |
| derived from | An artifact and an earlier artifact | PROV `prov:wasDerivedFrom`; a new version is `prov:wasRevisionOf`. |

# Note: should against did

PROV describes what happened. Its `prov:Activity` is "something that occurs over a period of time and acts upon or with entities", which is one actual run. A behaviour in the map is not that. It is the statement of what should happen, closer to what PROV calls a `prov:Plan`: "an entity that represents a set of actions or steps intended by one or more agents to achieve some goals".

So the two halves of COPE use the standard differently:

- The map says what should be. It borrows PROV's names for parts and artifacts and the links between them.
- The record says what was. Each entry is a `prov:Activity` in the full sense: which part did it, what it read, what it produced, and when. The record can follow PROV closely.

This is the same split as a node and its realisation.

# What is deliberately not used

OWL itself, as a storage format or a reasoner. It infers under the assumption that anything unstated may still be true, so it cannot report a missing purpose as an error. The map's checks treat missing as wrong and are run by the Runner's tools. Ids are kept in a form that could be exported to OWL later.

# Sources

- PROV-O: The PROV Ontology, W3C Recommendation, 30 April 2013. https://www.w3.org/TR/prov-o/
- SKOS Reference, W3C Recommendation, 18 August 2009. https://www.w3.org/TR/skos-reference/

The definitions of `prov:Entity`, `prov:Activity`, `prov:Agent` and `prov:Plan` quoted here were read from the Recommendation. The property and SKOS details were read from a summary of it and should be checked against the text before anything depends on their exact wording.
