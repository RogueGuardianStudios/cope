---
type: Binding
title: "Librarian, in the Gate's crate"
description: "The files that realise the Librarian in this repository."
node: /gate/librarian.md
realisation: own
files: [gate/src/cards.rs, gate/src/mapchange.rs, gate/src/guidance.rs, gate/src/ontology.rs, gate/src/taxonomy.rs, gate/src/bindings.rs, gate/src/uses.rs, gate/src/conformance.rs, gate/src/scan.rs, gate/src/things.rs, gate/src/firstcontact.rs, gate/tests/first_contact.rs, gate/src/retro.rs, gate/tests/retro.rs, gate/tests/journeys.rs, gate/src/chart.rs]
state: unverified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Librarian](/gate/librarian.md): The Gate's dealings with the Library over cards.

# Files

- `gate/src/cards.rs`: Reading a card, and the links in one.
- `gate/src/mapchange.rs`: A change to the map: checked on a copy, then made.
- `gate/src/ontology.rs`: A project's map read as an ontology, and what that reading finds wrong or still open.
- `gate/src/taxonomy.rs`: A project's taxonomy: the WorkBooks it stands on, the kinds they bring, and the kind each file is of.
- `gate/src/bindings.rs`: The files each part of a project's map is tied to, written as tickets land.
- `gate/src/uses.rs`: What uses what among a project's files, read from the text of each by its WorkBook's way.
- `gate/src/conformance.rs`: The map compared with the code: what agrees, and what is on one and not the other.
- `gate/src/scan.rs`: Mapping what is already there: the facts and the code graph written as cards, and a proposed map, of the whole project or of one part, checked against them and written as extracted.
- `gate/src/things.rs`: The types a project's code declares, and what each says it is a kind of, read from the text of each file by its WorkBook's way.
- `gate/src/firstcontact.rs`: First Contact: the PlayBook's stages run to the end with nobody asked, each Runner's report held against the files, every claim checked by a second Runner, and a card that says how right it came out.
- `gate/src/retro.rs`: A Retro's proposals: held against the record, kept and counted by name, put to the user, and adopted only on the user's word.
- `gate/tests/retro.rs`: A Retro from start to end with no model, on the PlayBook's own Retro pattern.
- `gate/tests/first_contact.rs`: First Contact from start to end with no model, on a small project that holds code.
- `gate/tests/journeys.rs`: A journey kept as a card on a made-up project's map, read by the Gate's check of a map, and a step of one changed to open into its story.
- `gate/src/chart.rs`: The chart kept as a card on the project's map: made with its four parts, found as the one that is not finished, and given the line of a decision ticket that closes.

# State

Unverified. The code is there and has not been proven against a spec's checks. Code that exists and has not been proven is unverified, however long it has been there.
