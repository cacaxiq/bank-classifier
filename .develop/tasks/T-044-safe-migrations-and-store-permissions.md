---
id: T-044
title: Safe migrations and store permissions
spec: SP-015
story:
owner: dev-database
status: done
depends_on: []
date: 2026-12-27
---

# T-044 Safe migrations and store permissions

Spec: [[SP-015-safe-updates-explained-refusals-and-home-screen]]

## What to do

SP-015 Behavior 1 and 2, test-first, in `platform/migrations.rs` and `platform/store.rs`: newer store refused, one transaction for all pending migrations, foreign keys off around it and checked before the commit, the failure behind a refused update in the log, a copy that is whole or absent, owner-only permissions at every opening. State the rule at the top of `migrations.rs`, with a pointer to [[architecture]] §4.2. The tests of SP-002/TC-2 follow the new rule.

## Contracts and boundaries

- Creates the causes `store_newer_than_program`, `migration_copy_failed`, `store_readable_by_others` and the log field `failure` (a value of the closed set, not text).
- Adds no migration to the product.
- In a cycle with SP-006: start after T-052 has finished `platform/logging.rs` and `platform/http.rs`.

## Acceptance criteria covered

SP-015/TC-1 to TC-6.

## Required tests

- One per criterion. TC-1 counts the rows of every table and adds up the amounts before and after; it must be seen to fail with the foreign keys left on.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `platform/migrations.rs`: the rule at the top; a store with an unknown version refused before anything is written; one transaction for all that is pending; foreign keys off around it, checked after each migration, on again and read back; a copy that is whole or removed; the failure behind the refusal.
- `platform/store.rs`, `files.rs`: store, journal and copy set to 600 before SQLite opens them (the journal because architecture 4.2 names it); `set_foreign_keys` reads the setting back, because SQLite ignores a change inside a transaction without an error.
- `platform/logging.rs`: causes `store_newer_than_program`, `migration_copy_failed`, `store_readable_by_others`; field `failure`. `startup.rs`: they reach the log line.
- No migration, no dependency, no contract change.

### The two rules, tried on the bundled SQLite 3.55.0

- **Foreign keys: holds.** On, a rebuild of `accounts` commits with 0 of 100 transactions left and no error; `PRAGMA foreign_keys` inside the transaction changes nothing. Off, all 100 stay.
- **One transaction, "byte for byte the same": did not hold as written.** When the changes do not fit SQLite's cache, part of them is written to the file before the commit. Pages freed by an earlier deletion are not in the journal, so after the rollback the rows were right but the file was not the same: copies of the person's data stayed in free pages, where `secure_delete` does not reach. The runner now sets `cache_spill` off during the update, so nothing reaches the store before the commit. Test: `sp015_tc3_a_failure_leaves_no_trace_in_the_free_pages`. This is an addition to Behavior 1; the architect may want it in architecture 4.2.
- **A `COMMIT` inside a migration file** would keep what came before it, whatever the runner does. A test applies the product's migrations followed by a broken one and requires the store unchanged, so such a file cannot pass the suite.

### Tests

- `migrations.rs`: TC-1 to TC-5 on a store with 12 000 transactions, their assignments, a mapping and a rule; every row of every table that is not rebuilt is compared, not only counted. `sp015_store.rs`: TC-4, TC-5 (a file-size limit cuts the copy in the middle), TC-6 with the real process.
- Each seen to fail without its rule: foreign keys left on (TC-1: 0 transactions; TC-2), no check, spill on, newer store accepted, copy error ignored, one transaction per migration, partial copy kept, no change of permissions.
- `sp002_tc2_*` follow the new rule: the log line has `failure`.
- By hand, with a throwaway release build that has a second migration rebuilding `accounts` and `imports`, on 60 000 transactions: killed 160 times, 75 of them with the update in progress (its journal was there). Every time the next start had every row and the same sum, and the program without that migration found the old store whole or refused the new one. On a disk with too little room for the copy: `migration_copy_failed`; with room for the copy only: `migration_failed`; the store identical in both.

### Open items

- The foreign-key check says nothing of a table that refers to a parent that no longer exists while that table is empty (a rebuild that renames the old table first). The test with movements that every migration must bring finds it.
- A store that already has an orphan row, made by another program, can never be updated: it is refused with `migration_failed`. Nothing is lost.
- If the disk fills or another program holds the store at the commit itself, the cause is `store_unavailable`, not `migration_failed`: no single migration failed. The store is as it was.

### Not verified
- macOS and Windows; a real power cut.

### Skipped or deviated
- `cache_spill` off, as above.

### Only the user can do
- None.

### Corrected at verification (cycle 05)

- TC-5 failed under `cargo llvm-cov` only: the file-size limit that simulates a full disk also stopped the coverage profile, and its tool wrote to the error output. The limited process now writes no profile, and the assertion shows the text when it fails. The product was right.

### Changed after review (cycle 05)

- The new copy is written to `bank-classifier.sqlite.before-migration.partial` and takes the name `.before-migration` when it is whole and on the disk. A file with that name is always whole, and the copy of an earlier update survives a copy that fails.
- What a killed copy leaves is removed at the next start, with or without something to update; not when the store is of a newer program, where nothing is touched. If it cannot be removed, only an update is refused.
- Tests: `sp015_tc5_*`, two new in `migrations.rs`, and the one with the file-size limit now starts with an earlier copy. Seen to fail: earlier copy removed first; leftover not removed. Run also under `cargo llvm-cov`.
- "Delete all" (SP-014) has to remove this file too, if it is ever there.
- Not verified: the replacement of an existing file by the rename on Windows was not run (the standard library documents it).
