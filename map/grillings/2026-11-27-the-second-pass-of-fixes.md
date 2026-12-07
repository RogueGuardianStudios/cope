---
type: Note
title: "Grilling: the second pass of fixes"
description: "The user's answers of 2026-11-26 and 2026-11-27 on the second pass of fixes: the Gate's record, search with no cap, and five should-fix items from the review of the whole of the first pass, with what two agents found by reading the code and published pages. Copied word for word from the planning record they were settled in, so that one spec can be written from the map."
state: sketched
status: draft
generated: { by: claude/opus-5.5, at: 2026-11-27T00:00:00Z }
---

# What this is

A copy, word for word, of what was asked and answered in a planning record outside the map, which is temporary and which nothing in COPE may depend on. Nothing here was decided while copying. Where a text names another question of that record, or a file kept beside it, the name is given in quotation marks and has no link. The part worked with the user comes first, then the handoff it was asked from, then the two parts an agent worked alone.

# One spec

The user, on 2026-11-26, asked whether the second pass ends in one spec holding all seven items: "Yes, one spec (Recommended)". Asked whether the stop-gap for a live Gate stays inside the pass: "Yes, inside the pass (Recommended)".

# The second pass of fixes: what is still open before its spec

## Question

The whole of "the second pass of fixes", one spec by the user's word of 2026-11-26. Taken in rounds; each round is written here as it is answered. What the user has already decided is in the handoff and is not asked again.

What is still to be decided so that a spec-writer can write the one spec with nothing left to ask?

1. **The Gate's record.** How it is split; how the Gate finds an entry without reading everything; how the hash chain holds across parts; what stays in memory; large bodies kept once in side files; what each kind of entry needs to hold; what is done with the walk's existing record. The stop-gap (the overrun watcher's and the page's needless whole reads) is part of this item, not done ahead of it (the user, 2026-11-26).
2. **Search has no cap.** A cap per line and per result; skipping binary files and build output; a bound on a whole-drive search; how a cut result says so.
3. **A tie to a missing part blocks every change to the map.** An Orc act, on the user's word, to remove such a tie, or the refusal naming the card to delete.
4. **The remove-part card says the try writes nothing.** The exact wording, put to the user before the card is changed: it removes nothing and changes no card; it writes one numbered record entry, returned as `shown`.
5. **Decision tickets waiting on a withdrawn ticket wait for good.** List them, and withdraw them too or say they will wait for good.
6. **A never-read entry without `**/` matches nothing, unwarned.** Refuse or warn when the list is written with an entry that is neither a whole path nor begins with `**/`.
7. **Tests that need real programs beyond git.** Behind an opt-in, on stand-ins, or the user allows `bd`, python and node as git is allowed. `tracker_acts.rs` is the only proof that withdrawing, changing a ticket's words and putting a ticket back to ready work on real Beads.

What bears on it:

- "How the Gate's record can be split, and reached without reading it whole".
- "What search returns today, and how it could be capped".
- `.cope\by-hand\14-first-pass-of-fixes\review-of-the-whole.json`, for items 3 to 7.

When this question closes, the spec is written from its answer through the process, on the user's word.

## Answer

Answered 2026-11-27 with the user, in one round put three times (see "Rounds" below). Asked, after the pros and cons and the case against each, "Now after looking at both sides what do you think we should go", the agent gave thirteen recommendations; the user: "do it". Decided, not built, on no card; the spec waits for the user's word.

**The Gate's record (item 1)**

1. **Split by size.** Parts of 32 MB to start, a setting; one hash chain running on across the parts; a seal entry on each closed part naming its last link and its file's fingerprint. Only the newest part is written to. The spec tests the crash cases hardest: a stop while sealing, and a stop while the next part is opening.
2. **Large texts in side files.** A text over 8 KB is kept in a side file named by its fingerprint; the entry keeps the fingerprint, so the chain covers it; the audit checks every side file against its fingerprint; no side file is removed while an entry names it. The spec says what this does (keeps the record small and quick to read) and not more: it does not save disk and removes few repeats, since large texts are almost never exact repeats.
3. **An index beside the parts, made by the Gate, not SQLite.** The record stays the only truth; the index points into it and can always be rebuilt from it. It says how far it reaches, and the Gate catches it up from there at every start, so a stop can leave it behind and never wrong. Only the index is held in memory. Weighed and not taken: SQLite as the index (it handles stops and lookups itself, at the cost of a second store and a new building block); everything held in memory (about 8 GB at ten times the walk's size).
4. **No separate stop-gap.** The overrun watcher and the page read only the index; that is one behaviour of the spec.
5. **Records written before the change are kept byte for byte,** each as its own project's first closed part, indexed once, the chain going on from its last link; their large texts stay inside them, and old results are still paired by order. The walk's record included. Weighed and not taken: setting the walk's project aside, since every older project's record needs the old form read anyway.
6. **The kinds of entry stay as they are.** The two things written twice (a report, an overrun note) add up to a few MB: everything not a call or a result is 11.7 MB of 605. The two writings of an overrun note differ (the second adds a sentence).

**Search (item 2)**

7. **Search skips binary files, what `.gitignore` names, and build folders** (`build`, `target`, `node_modules`, `.git`, `.cope`, `.beads`). UTF-16 files are taken as text, not binary. Every answer says how many files were skipped and why.
8. **Caps.** A matching line is cut at 500 characters, around the match; an answer at 40,000 characters; both settings, looked at again after the first real run. Results come in a fixed order (by path), so asking again "from here" skips and repeats nothing. A closing line says the answer was cut, by which cap, how much was left out, and where to start again.
9. **A time limit of 2 minutes on each search call,** a setting; the answer says where it had got to. Checked: the Gate is let go of while a search runs (`gate/src/runner.rs`, integration branch), so a long search holds up no other session.
10. **`read` is capped the same way in this pass,** 40,000 characters with "start from line N" for the rest, since a larger read is already broken (the Claude program hands a Runner a saved file it cannot open). The other uncapped tools (`card`, `guidance`, `history file`, `history diff`, `record` with no `last`) are written on the route for later.

**The five smaller fixes (items 3 to 7)**

11. **A tie to a missing part.** The Gate's refusal names the tie card and its files. The Orc's instructions say to offer re-tying the files to the right part first, with `tie_files`; on the user's word, a new Orc act removes the dead tie card, and only a tie whose part is gone. The record keeps the user's words.
12. **The remove-part wording,** in the tool's text and in the Orc's instructions: "it removes nothing and changes no card; it writes one numbered record entry, which comes back as `shown`." Nothing else in those passages changes; the tests that pin the words change with them. The exact text is shown to the user again before the card is changed.
13. (a) **Decision tickets that wait on a withdrawn ticket are freed, not withdrawn:** the withdrawal's try lists them, and they stay open as questions that can be taken. (b) **A never-read entry that is neither a whole path nor begins with `**/` is refused,** with the hint to write `**/<entry>` or a whole path. (c) **The Gate's tests may run `bd`, python and node as they run git;** the rule's new wording is shown to the user before it is changed.

**Not asked:** the size of each index entry and which small fields it holds (for the spec-writer, from the readers listed in "How the Gate's record can be split, and reached without reading it whole"); the order the parts are built in inside the one spec.

## How it was asked

- **Round 1, first wording (2026-11-26):** thirteen questions, each with a recommendation but without each choice's gains and losses set side by side. The user: "I am not anexpert ta this, I need Pros and COns with your recomindations". Put again in the same order, each choice with its pros and cons.
- **Round 1, put again (2026-11-26):** the thirteen with pros and cons. The user: "ok now try and tell me why each one is a bad idea." The case against each recommendation was put, with what it changes.

# The handoff it was asked from

### 1. The Gate's record (ledger)

Already on the route as a pass of its own, with the user's words: "Yes cuse that could kill a run"; "I'd say we still need to do the splitting up, because this is a very small project, basically a demo, and it became too big. So we definitely need to think of a way to split up all the files and have the ledger be accessible by the gate, but not necessarily maintained in memory."; "We should also check into the record itself and see if we're repeating ourselves or double printing files or something like that. ... Because the record definitely needs to be auditable, definitely needs to be but it also needs to be maintainable."

- **The fault:** the walk's Gate stopped answering; its record was 415 MB in the morning and 605 MB by late afternoon.
- **The cause, read in the code:** nothing holds the record in memory; every reading (`Ledger::entries()`, `gate\src\ledger.rs:186`) reads and parses the whole file under the Gate's one lock: once a second while a Runner runs (`overrun::watch`), two or three times per 4-second page refresh, and, after the first pass, about 10 to 15 times per Runner of a build step and about 6 per wake of the Orc's wait.
- **What fills it:** search results 518 MB of 605 MB; 269 MB of the search text from the project's `build\` folder (binary files read as text). Large texts written a second time or more: about 102 MB. Whole entries repeated exactly: under 4 MB.
- **For the grilling to settle:** how the record is split (by size, day, plan or session); how the Gate finds an entry without reading everything (an index beside the parts); how the hash chain holds across parts; what stays in memory (perhaps only the index and the newest part, the user: "not necessarily maintained in memory"); large bodies kept once in side files by fingerprint, so the record stays auditable; what each kind of entry needs to hold.
- A stop-gap for a live Gate, found by the look: stop the overrun watcher's and the page's needless whole reads.

### 2. Search has no cap

- **The fault:** a content search returns each matching line whole, capped only at 500 results between files (`gate\src\files.rs`); binary build files are searched as text (one result was 29 MB) and reach a model and the record whole. The machine-reader's search can cover whole drives, with no limit on how far it goes.
- **For the grilling:** a cap per line and per result; skipping binary files and build output; a bound on a whole-drive search. Close to item 1 (what reaches the record).

### 3. A tie to a missing part blocks every change to the map

- **The fault:** the first pass's D5 refuses a tie card that names a part not there (`gate\src\ontology.rs:183-198`), and every map change must pass the whole map. A project that already has such a tie can no longer change its map, and no Orc tool removes the tie (`tie_files` refuses a missing part).
- **For the grilling:** an Orc act, on the user's word, to remove such a tie, or the refusal naming the card to delete.

### 4. The remove-part card says the try writes nothing

- **The fault:** `remove_part`'s tool text (`gate\src\orc.rs:116`) and `plugin\commands\cope.md` say the try "removes nothing and writes nothing"; it writes one record entry, numbered, which the yes must name (decision 48).
- **The fix is wording:** it removes nothing and changes no card; it writes one numbered record entry, returned as `shown`. The exact wording goes to the user before the card is changed.

### 5. Decision tickets waiting on a withdrawn ticket wait for good

- **The fault:** withdrawing lists only the tickets that build (`gate\src\withdraw.rs:39-104`); a decision ticket that waits on what goes is never freed and nobody is told.
- **For the grilling:** list such decision tickets, and withdraw them too or say they will wait for good.

### 6. A never-read entry without `**/` matches nothing, unwarned

- **The fault:** an entry such as `secrets/**` matches no place, since entries are matched against whole paths from the drive; `write_setting` takes it with no word.
- **For the grilling:** refuse or warn when the list is written with an entry that is neither a whole path nor begins with `**/`.

### 7. Tests that need real programs beyond git

- **The fault:** `gate\tests\tracker_acts.rs` runs the real `bd` (Beads); `gate\tests\research_card.rs` runs the real `where.exe`, python with yaml and node, as the older chart tests already did. The rule for the Gate's tests allows git only.
- `tracker_acts.rs` is also the only proof that withdrawing, changing a ticket's words and putting a ticket back to ready work on real Beads.
- **For the grilling:** put them behind an opt-in, rest them on stand-ins, or the user allows `bd`, python and node as git is allowed.

# How the Gate's record can be split, and reached without reading it whole

Worked by an agent alone, by reading the code on both branches, the walk's record read only, and published pages. Its full findings are kept outside the map.

Answered 2026-11-26 by an agent working alone. The findings in full, with the place in the code or the published page for each: "the research record".

- `main` was read at `39a60e0` and `cope/integration` at `49e4de2`; `ledger.rs` is the same on both.
- The walk's record was streamed once, read only. It is still being written: 787.5 MB and 55,275 entries at 23:50.
- Nothing was built or run. It recommends only where published practice agrees, and decides nothing.

**1. The readers.** There is one way to read the record: `entries()` reads, parses and clones the whole file each time (`gate/src/ledger.rs:186-188`, `87-89`). On `main` about 20 places call it, nearly all under the one Gate lock. The most frequent:

- the overrun watcher, every 1 s (`overrun.rs:22`, `53-58`);
- `situation` and `standing`, every 4 s from the page (`orc.rs:161`, `land.rs:245`, `api.rs:183-188`).

`cope/integration` adds several full reads on every wake of `wait_for` and `wait_for_step` (B `orc.rs:613-690`, `engine.rs:825-857`) and two every 200 ms for a held call (B `runner.rs:132-137`). Readers want:

- entries of one kind;
- one session's entries;
- one entry by its number;
- the newest 300;
- a count;
- a few small fields.

Only `past` and the page's short line use the large result bodies.

**2. What is written.** Results of `search` are 518 MB of 605 MB (`repeats-count.txt`); what is not a call or a result is 11.7 MB (measured). Written twice:

- every report: the call's arguments, then the REPORT entry (`dispatch.rs:625`);
- each overrun note: the note, then the event (`overrun.rs:31-32`);
- 101.7 MB of large texts copied inside other entries.

Whole bodies over 8 KB are almost never exact repeats: 3,281 distinct of 3,288.

**3. Splitting.**

- Kafka and KurrentDB split by size, keep one order, and only add to the newest part (kafka.apache.org/39/implementation/log; docs.kurrent.io/server/v25.1/configuration/db-config).
- With one chain running on across parts and a seal entry naming each sealed part's last link and file hash, an auditor walks the parts in order, as today. Only the open part can be torn, so rule 12.8 (`ledger.rs:167-176`) applies to it alone, as Kafka checks only its newest segment.
- By day gives 92 / 128 / 568 MB parts.
- By plan or by session (947 sessions) loses the single order that `ledger::number`, `last_writer` and `restore` rely on.

**4. An index.**

- SQLite, Kafka and KurrentDB keep an index beside the log as derived data. It records how far it reaches and is rebuilt by one pass from there (sqlite.org/walformat.html §3; docs.kurrent.io/server/v22.10/indexes).
- For the Gate: number, time, session, kind, part and offset, and the few fields readers filter on. About 4.4 MB as text at the walk's size (measured).

**5. Memory.** Estimates:

- the index alone: about 5 to 10 MB, or 50 to 100 MB at ten times the size;
- everything parsed: over 787 MB, or about 8 GB at ten times, which is not workable.

The 1 s watcher, the page and B's waits need only index fields.

**6. Side files.**

- `output/` already keeps command output by hash, with the hash in the entry (`ledger.rs:216-226`, `command.rs:25-30`).
- `verify` does not hash those files again (`ledger.rs:79-84`).
- Git names bodies by hash and removes only what nothing names, after `--expire` (git-scm.com/docs/git-prune).
- Bodies over 8 KB moved out would leave a 49.5 MB record; over 2 KB, 21.3 MB (measured).

**7. The existing record.**

- The chain is over the bytes as written (`ledger.rs:51-57`), so any rewrite breaks it.
- Old results without `of` must still be paired by order (`ledger.rs:113-116`).
- Published practice agrees on keeping the old file byte for byte as the first sealed part, indexed by one pass, with the chain going on from its last link. A copy into the new form would start a new chain from one entry naming the old file's hash (RFC 9162 §4.9-4.10), and the old file would have to be kept.

**Found on the way, not acted on.**

- `all_calls` clones every result body (`ledger.rs:142`), so the 1 s watcher copies the search results each second (`usual.rs:36`).
- `/api/record` serialises whole bodies only to keep 160 characters (`api.rs:213`).
- `runner.rs:122` says the record is read with the Gate let go of; the read happens before the drop.

**Not determined.** The size of a part and the size limit for keeping a body inline; whether running totals replace index lookups; whether the chain should become a Merkle tree; how much memory a parsed entry takes; which bodies `found_of` uses on B; whether to touch the running Gate's record.

# What search returns today, and how it could be capped

Worked by an agent alone, by reading the code on both branches and published pages. Its full findings are kept outside the map.

Answered 2026-11-26 by an agent working alone. The findings in full, with the place in the code or the page for each, are in "the research record". `main` was read as checked out, at `39a60e0`. `cope/integration` was read with `git show`, at `49e4de2`. Nothing was built, run or tried, so every "would" below comes from reading. It recommends nothing.

**1. The tools, and what reaches the record**

- Runners search with the Gate's `search` only. The Orc has the Claude program's own Read and Grep, and no Gate tool that searches. Runners start with the program's tools off (`dispatch.rs:506` main, `:895` integration).
- A content `search` returns every matching line whole. Its 500-result cap is checked only between files (`files.rs:47` main, `:60` integration), so one file adds all of its matching lines.
- Nothing caps line length, result size, file size, files visited or time. Each file is read whole into memory (`files.rs:71`).
- `read`, `record` with no `last`, `history file` and `history diff`, `card` and `guidance` are not capped either. `history log` is capped at 200 commits (`history.rs:51`). `past` cuts bodies and says so (`past.rs:24`).
- Every reply is written whole to the record as a `result` entry (`runner.rs:49-62`; Orc `orc.rs:585-590`).
- The Claude program saves a tool result over 50,000 characters to a file and hands the model its path (MCP page (https://code.claude.com/docs/en/mcp), "MCP output limits and warnings"). A Runner has no Read tool to open that file. This was not tried.

**2. Binary files and skipped folders**

- The Gate does not tell a binary file from text. Every file is read with bad bytes replaced (`files.rs:19, 71-72`).
- `main` skips only a top-level `.cope` and `.git` (`guard.rs:140-144`).
- `cope/integration` adds the never-read list (`guard.rs:56-84`), which is for secrets: `**/.git/**`, `**/.cope/**`, key stores, browser profiles, `**/.env`.
- On neither branch does anything skip `build/`, `target/`, `node_modules/` or `.beads/`, or read `.gitignore`.
- The Gate's own `files_under`, which `search` does not use, already skips `.git`, `.cope`, `target` and `node_modules` (`guidance.rs:328`).

**3. Claude program and ripgrep (published)**

- Read: at most 25,000 tokens a call, and a whole file over 256 KB is refused. Over the limit it gives a "PARTIAL view" notice. It refuses binary files by their extension (Tools reference (https://code.claude.com/docs/en/tools-reference)).
- Grep: built on ripgrep, it returns file paths by default and respects `.gitignore`. It has `head_limit` and `offset`.
- Glob: capped at 100 files, with "a truncation flag".
- Not published: a per-line cap for Grep, the default of `head_limit`, and what Grep does with binary or hidden files.
- ripgrep by default skips `.gitignore`, `.ignore` and `.rgignore` entries, hidden files, and binary files, which it takes to be "any file with a `NUL` byte". It does not follow links (GUIDE).
- Its caps: `-M/--max-columns`, `-m/--max-count` per file, `--max-filesize`, `--max-depth`, `--one-file-system`, and `--max-bytes` (GUIDE). It has no total-results cap and no time limit on the pages read.

**4. A whole-drive search, and spec 07**

- On `cope/integration` the machine-reader is given every fixed drive (`dispatch.rs:515`). `search` from `C:/` passes `check_folder` (`guard.rs:432-450`) and walks until 500 results or the end, with no other bound.
- Spec 07, B9 (line 68) and reading (3) (line 173): "where to look" is "words in its question and not a narrower limit the Guard holds".
- B11 (line 74): a 20-minute research limit on the session, not on one call. The Gate does not end the Runner at it. A search already running is not stopped. The Gate's own `search` calls are not among the "searches" it counts (`research.rs:480-490`).
- Out of scope in spec 07: time limits on the Gate's own tools (line 164).
- Kinds of bound seen: a time limit per call (as commands have, A5), a count of files or results, a depth, a byte total or a cap per file, not crossing drives, a start no higher than a named folder, and skipping build output, ignore-file entries and binary files.

**5. Saying a result was cut**

- Today `search` gives no word when it stops at 500.
- In the Gate already: `past` gives "[N more characters; ask for the entry by its number …]" and `more_from` (`past.rs:24, 46-47`). `record` takes `last`.
- Published elsewhere:
  - Glob's "truncation flag"
  - Read's "PARTIAL view" with `offset` and `limit`
  - Grep's `count` total that holds when the list is cut, and its `offset`
  - ripgrep printing "only the number of matches in that line" for a line too long, and warning that a search "stopped prematurely" at a binary file
- What such a word could carry: that the result was cut, by which cap, how much was left out, where to start again, and which files were skipped and why.

**Not determined**

- What the Claude program did with the walk's 29 MB result.
- Grep's unpublished limits.
- How long a whole-drive search takes on this PC.
- Whether anything in `exact_on_the_pc` (`guard.rs:621`, not read in full) refuses a drive's top.

# The spec-writer's open decisions, first report

On 2026-11-27 the spec-writer reported `not ready` with twelve open decisions and nine readings. Each was put to the user with its choices, their pros and cons, and a recommendation. The user: "yes to all". So the twelve are decided as recommended and the nine readings stand:

1. **The 8 KB limit applies to each long text inside an entry:** only that text moves out to a side file, the entry keeping its fingerprint in that text's place; the rest of the entry stays as it is.
2. **The page's list of the newest 300 entries:** the Gate keeps in memory the short line (160 characters) of only the newest 300 entries, so the page reads nothing from disk. The index does not hold a short line for every entry.
3. **Decision tickets already stuck on a ticket withdrawn before this pass are freed too:** a withdrawn ticket frees the decision tickets that wait on it whenever it was withdrawn.
4. **The audit checks every side file,** the command output files already kept by fingerprint included.
5. **A cut answer says "at least N more matches",** counted from the files already read, with no further searching.
6. **The old cap of 500 results is dropped;** the 40,000-character answer cap holds.
7. **A binary file is one with a zero byte in its first 8 KB,** as git has it; a UTF-16 file is known by its byte-order mark and read as text; a binary file can still be found by its name, and is only not searched inside. A UTF-16 file with no byte-order mark is skipped, logged as a rare edge case.
8. **The build folders are a project setting,** starting with `build`, `target`, `node_modules`, `.git`, `.cope` and `.beads`, so that the Gate names no language. A folder named as the place to search is searched.
9. **`.gitignore` is read by `ignore`, the building block ripgrep uses,** applying every `.gitignore` in the folders searched as git applies it, and not the user's global ignore list.
10. **A skipped folder is counted as one folder,** without walking inside it.
11. **One act removes every tie whose part is gone at once,** all listed first, on the user's one word, and it is written so long as it adds no fault the map did not already have.
12. **`where.exe` is allowed in the Gate's tests,** beside `bd`, python and node.

The nine readings confirmed:

1. The seal is the first entry of the next part, not the last entry of the closed part.
2. 32 MB is 33,554,432 bytes. 8 KB is 8,192 bytes of the text as written, and is not a setting.
3. A side file whose entry never reached the disk is left where it is, harmless.
4. The four new settings live in the project's settings file; the Orc's `write_setting` list is unchanged.
5. The never-read check is made when the list is written; a list put by hand into the settings file is not checked, logged as a rare edge case.
6. The answer cap counts the reply as the Runner gets it, closing line included; `read` uses the same answer-cap setting as search.
7. The skipped counts never count what the Guard keeps.
8. Tests that need `bd`, python or node fail where those are not installed, as tests needing git do.
9. A file whose single line is over 40,000 characters is cut inside that line, and the rest of that line cannot be reached by "start from line N", logged as a rare edge case.

# The user's word on the exact text of F3 and the rule of F6

On 2026-11-27, after the spec was agreed, the exact text of F3 and the new wording of the rule for the Gate's tests (F6) were put to the user before either is changed.

F3, the remove-part wording. In the tool's text, "Asked without the user's words it removes nothing and writes nothing, and returns what the removal would take" becomes "Asked without the user's words it removes nothing and changes no card; it writes one numbered record entry, which comes back as `shown`, and returns what the removal would take". In the Orc's instructions, "and it removes nothing and writes nothing." becomes "and it removes nothing and changes no card; it writes one numbered record entry, which comes back as `shown`."

F6, the rule for the Gate's tests. Today: tests "never need a real program of the machine they run on." The new wording: "...and never need a real program of the machine they run on, other than git, `bd`, python, node and `where.exe`, which a test may run as it runs git; a test that needs one of them fails where it is not installed."

The user: "yes to both".
