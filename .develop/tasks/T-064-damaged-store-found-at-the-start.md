---
id: T-064
title: Damaged store found at the start
spec: SP-014
story: S-008
owner: dev-database
status: in-review
depends_on: []
date: 2026-12-27
---

# T-064 Damaged store found at the start

Spec: [[SP-014-delete-an-import-an-account-or-all-data]] · Story: [[S-008-delete-my-data]]

## What to do

The check of the store at each start, before the copy and the migrations, and the refusal `store_damaged` with its text (SP-014 Behavior 6). Then the default data folder taken back from other accounts (Behavior 7).

## Contracts and boundaries

- Works in `platform/store.rs`, `migrations.rs`, `startup.rs`, `files.rs`, `settings.rs`, `logging.rs`, `refusal_text.rs`. First of the cycle, beside T-081; T-035 and T-022 write `logging.rs` after it. No migration, no change in the contract.
- The tests of the default folder run with a home folder of their own: the real one is never opened (the guard of the harness stays).

## Acceptance criteria covered

SP-014/TC-3, TC-4.

## Required tests

- Business, real process: a store overwritten from 40% to 80%, with and without a pending migration; store and earlier copy unchanged; no path or message of a library in the log; a store cut short and one damaged at the beginning are refused as today or with the new cause, never opened.
- TC-4 in a real process, with the order: the folder is taken back before any session file is written.
- Each test seen to fail on the code of today.
- The time of the check with 20 000 transactions, release build.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-database.** SP-014 Behavior 6 and 7.

**The store**
- An existing store is checked whole (`quick_check`) as the first thing after it is opened: before the settings of the connection, the cut at the end, the copy and the migrations. Not whole: `start_refused`, `store_damaged`, exit code 2, nothing written, and the text of the spec with the folder and the code.
- Also refused with `store_damaged`: a file shorter than its pages (SQLite takes what is missing for zeros and finds it "ok") and a file of 0 bytes (until now: a new, empty store, and an empty file in the place of the good copy). For that a new store gets its name only when it has its first page, so a first start that was killed never looks like a loss. A first page that is not one goes on being `store_unavailable`, with the text of today.
- **A journal left by a killed process.** SQLite undoes it in the store as soon as it reads it, before anything can see the damage. So, only when there is a journal, both are first tried on a copy (the name of the partial copy, removed at once and at every start). Whole: opened as always. Damaged: store and journal stay byte for byte. Whole only without the journal, which is a backup put in the place of the damaged store as the text says: the journal belongs to another store and goes, with a `store_damaged` warning in the log. With a full disk this trial cannot be done and the start is refused with `store_unavailable`, whose text speaks of the space.
- Not found by the check: a change inside a text or a number that leaves the structure whole. It is what `quick_check` can see, as the spec says.

**The folder**
- `Settings.is_default_folder`; right after the folder is made or found, before the lock: when it is the default one, a real folder and open to others, it becomes `700`. Afterwards the check of today reports what could not be taken back.

**Tests**: `sp014_store.rs`, `sp014_folder.rs`, one in `sp015_refusals.rs`. All seen to fail on the code of before (7 of 10; the other 3 are the chosen folder and the link, a whole store with a journal, and the time, which must stay as they were); without the trial on a copy the test of the journal fails too. The harness accepts a run without a data folder only when the default one is inside the temporary folder; the real one stays out of reach.
**Two earlier tests changed, because the behaviour did:** `sp018_a_store_in_doubt_is_not_cut` (a store that says it is smaller than it is: before, a warning and a start; now refused, still byte for byte the same) and, in `migrations.rs`, an "empty store" that was a file of 0 bytes and is now a real empty store.
**Time** with 20 000 movements, release: check 75 ms, whole start 111 ms (target 1 s).

- **Not verified:** the refusal with a disk that has no permissions (as today by construction); Windows and macOS, until the run on GitHub. The real-process tests are Unix only, like the others.
- **Skipped or deviated:** none.
- **Only the user can do:** none.

**2026-12-27, dev-database — the journal beside the store** (C23, C24, C25; findings 1 and 2 of the review of cycle 09). It replaces what is said above about "a journal left by a killed process", which was wrong: a mixture of two stores often passes `quick_check`.

**The rule** (`platform/journal.rs`): the journal is undone only when its original first page and the store have the same run and the store has the same change counter or the next one.
- *The run* is a random number (`application_id`, 31 bits) that each start writes in the store before anybody can change it. The counter alone, as proposed, does not prove it: two copies of one backup, each used for as many changes, have the same counter. The trial has such a pair.
- What SQLite does was read in its source: page 1 is in every journal and is the first page written in the store; the journal gets its first bytes only when all of it is on the disk.
- Every record is checked before, because SQLite stops at the first bad one and leaves the rest undone.

| Journal | What is done |
|---|---|
| Of this store | tried on a copy, then undone as always; damaged also after that: refused |
| Of another run or count, never used (first bytes zero, nothing to undo), or a link | the store opens as it is, after it is checked alone; then the journal is removed, with `journal_not_needed` in the log. It has movements of another store that no deletion would reach |
| Cut, a bad record, damaged first bytes, without page 1, of several stores | refused: `journal_uncertain`, nothing changed |
| Half written by an earlier version of the product, without a run | the same refusal; its text says to open the earlier version once |
| No store at all | the journal is removed before the new store is made |

**Consequence:** each start now changes the store (12 bytes of its header, one small commit). Six earlier tests compared the whole file after a start; they now compare all but those bytes (`is_same_data`). `allow_writing_before_the_commit`, a tool of the tests, also changes page 1, as every commit of the product does.

**C25:** permissions are not changed through a link (`make_owner_only`: store, copy, journal, logs).

**Texts:** `store_damaged` and `store_unavailable` ask for the whole folder, as the guide; `journal_uncertain` is new. SP-014 Behavior 6 has the old text and needs the new one.

**Tests:** 4 unit in `journal.rs`; `sp014_journal.rs` with the real program. On the code of before, 6 of its 7 tests failed; the seventh, the story of the review with other data, passed there too. The random trial is one of them, 60 in the suite: 6 000 by hand in release (`TRIALS=6000 SEED=7`), 0 wrong. In 1 460 the store was half written when it was killed, 60 of them during the rewriting of "delete everything". Afterwards, all kills and those half written: nothing 1 526 and 383; the file of a backup 1 503 and 346; the folder of a backup 743 and 199; a backup, and then the cut folder again 763 and 180; damaged, refused, and then the file 730 and 170; the store taken away 735 and 182.
**Full suite** (`cargo llvm-cov`, shared tree with the work of the other back-end dev): 98 + 362 + 116 passed, 0 failed, 1 ignored; 98.8% of the lines. `fmt`, clippy with warnings as errors, `secret-scan`: pass.

- **Not verified:** a real power cut; Windows and macOS until the run on GitHub.
- **Not covered:** a store file copied **alone** out of a folder that was cut, and put back later without its journal: nothing in the file says that it is half written. That is why the texts ask for the folder. The same for a store taken away after a cut and put back after a start without it.
- **Skipped or deviated:** the text of the spec was changed, as asked. · **Only the user can do:** none.

