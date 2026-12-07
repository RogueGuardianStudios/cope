---
type: Binding
title: "Ledger, in the Gate's crate"
description: "The files that realise the Ledger in this repository."
node: /gate/ledger.md
realisation: own
files: [gate/src/ledger.rs, gate/src/past.rs]
state: verified
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-20T00:00:00Z }
---

# Realises

[Ledger](/gate/ledger.md): The record.

# Files

- `gate/src/ledger.rs`: The log, its chain, reading it, and pairing each call with its result.
- `gate/src/past.rs`: What a Runner may read of the record: an overview, one session, one kind of entry, one entry, and the memory a session was started with.

# State

The checks of spec 01 for the chain and for a broken last entry are tests in `gate/src/ledger.rs` and are met.
