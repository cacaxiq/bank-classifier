---
id: T-059
title: Import history and deletion API
spec: SP-016
story: S-008
owner: dev-backend
status: done
depends_on: [T-058]
date: 2026-12-27
---

# T-059 Import history and deletion API

Spec: [[SP-016-import-history-and-delete-an-import]] · Story: [[S-008-delete-my-data]]

## What to do

`ListImports` and `DeleteImport` with their routes, complete, and the contract of [[SP-016-import-history-and-delete-an-import]] (Behavior 1 to 3); then the generated types. The same agent does it right after T-058, whose dependency is only about `contracts/openapi.yaml`, `platform/http.rs` and the generated types.

## Contracts and boundaries

- Creates: `GET /api/imports`, `DELETE /api/imports/{id}`; `Import`, `ImportPage`, `RemovedCount`. No migration: the foreign keys of migration 0001 remove the transactions and their assignments.
- Works in `importing` (`core`, `app/importing/store.rs`, a file of its own for the routes). Does not touch `categorization` or `reporting`.

## Acceptance criteria covered

S-002/AC-10, S-008/AC-1, AC-2 (API side); SP-016/TC-1, TC-3.

## Required tests

- Business: one per criterion; AC-10 with added, skipped and rejected rows, order, pages, an import that added nothing; AC-1 on list, summary, history and account count; TC-1 on the raw bytes of every file in the data folder and on the captured output; TC-3 with a rule taught before; an import of another owner; a failure in the middle removes nothing.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### The contract is ready (front end, read this)

`contracts/openapi.yaml` holds the whole contract of SP-010 and SP-016, generated from the code. Run `pnpm --dir web api:types`: this cycle the back end generates nothing in `web/`. If anything changes it is said here, under "Contract changed".

- `GET /imports` (`listImports`): `limit`, `offset`; `ImportPage` of the `Import` that exists, newest first. `transaction_count` is the number to show in the confirmation: what exists now, not `added_count`.
- `DELETE /imports/{importId}` (`deleteImport`): `RemovedCount { removed_transactions }`; `404 not_found` when it is not there.
- No new error code. Until this task is done the list is empty and a deletion answers `404`.

### Done

- `ListImports` and `DeleteImport` (`core/importing/import.rs`), the store, `importing/history_http.rs`. The contract is the one announced above. No migration.
- The deletion counts the transactions and deletes the import; its transactions and assignments follow by their foreign keys, in one unit of work.

### Tests

- `sp016_imports.rs` (9): AC-10; AC-1 by comparing every row of every table before and after, for each of three imports, with two accounts, files that overlap, a correction by hand in each import and a rule taught; AC-1 as seen in list, summary, history and accounts; AC-2; TC-3; another owner; a failure provoked in each of the three tables, with what the statement had already removed kept until the unit of work brings it back; 80 random imports, deletions and imports again on two accounts, compared with a model after each.
- `sp016_private.rs` (1): TC-1 on the real process, for four sizes from 1 to 1 500 rows, among other imports; the log line.
- `real_samples`: each checking import deleted in turn and all files imported again.
- Seen to fail: `secure_delete` off, the owner left out of the deletion, ties without the id.
- `cargo llvm-cov --manifest-path backend/Cargo.toml --workspace --fail-under-lines 80`, with the private samples: 72 + 192 + 81 passed, 1 ignored (the writer of the contract file), 0 failed; 98.9% of lines. Clippy with `-D warnings`, format and `scripts/secret-scan` clean.

### Measured

- Release build, real process, 20 000 invented movements: history 1 ms, deletion of an import of 5 000 movements 49 ms.
- The shipped release program, four checking exports: 398 movements; one import deleted, 152 removed, 246 left; the same file again, 152 added and 45 skipped, 398.

### Open, for the architect
- The copy made before a migration (`.before-migration`) will hold an import deleted afterwards. There is no such copy today, because there is one migration only; the first spec that adds a second one breaks TC-1 unless the deletion takes care of the copy.

### Not verified
- Windows and macOS. TC-1 looks at the files, not at the free blocks of the disk, where the journal was.

### Skipped or deviated
- The generated types: see T-058.

### Only the user can do
- None.

### Changed after review and security (cycle 06)

- **C13.** `cache_spill` is off for the whole connection (`platform/store.rs`), and the function that switched it for the migrations is gone. That alone does not hold: when the commit itself fails, as on a full disk, or is killed, SQLite does not restore pages that were free, and the test found 20 412 occurrences of the marker. So the store now keeps **no free pages**: `auto_vacuum = FULL`, set once at the first start with this version by rewriting the store (`keep_no_free_pages`), which also cleans what an earlier failure left. If the rewriting fails, the store stays as it was, a `warning` is logged and the next start tries again. No migration, no change of schema; it is a setting of the file, **for the architect to record in 4.2**.
- **Killed during the commit.** Until the next start the store file and its journal hold part of the work. The next start undoes it: nothing of an import that was cut is left, in the store or beside it.
- **Killed during a deletion.** Hit in the middle in two ways: a test build stopped with the changed pages written (the store already had no marker), and the product alone with 25 000 movements, killed when the file began to change. Both times the next start gave back the store byte for byte as before the deletion: the import is whole and in the history, and deleting it again leaves nothing.
- **Same second.** The later import comes first, by the row number SQLite already keeps (`rowid`). SP-016 Behavior 1 says "ties by id": **for the architect to correct**. A later migration that rebuilds `imports` must copy it in the order of `rowid`.
- **`transaction_count`.** No route can make it differ from `added_count`, so the test removes one movement in the store: 4 added, 3 there, 3 removed.
- Tests: `store.rs` (2 more), `sp016_private.rs` (3 more, and the process of one of them), `sp016_imports.rs` (1 more; the one about ties changed with the rule). Changed: `sp015_tc11` starts from a store with a deletion behind it, searches for what was cut off, and tries the kill until it comes in the middle, because the file is now written only by the commit; the child process of `sp002_work_cut_off...` switches `cache_spill` on for itself, to stop half-way. Each seen to fail on the earlier code, or, for what is always equal today and for C13 with `cache_spill` alone, with the code changed in a copy.
- Largest import allowed (10 MB, 49 990 rows), shipped release program, before and now: 1.59 s and 1.59 s; peak memory 72 and 130 MB; the third one, into a store of 100 MB, 1.80 and 1.76 s, 137 and 200 MB. Deleting one of the three: 0.68 and 0.67 s, 10 and 71 MB; the store goes from 156 to 109 MB (before, it stayed at 156). First start on that store of 156 MB: 0.68 s and 313 MB, once.
- `cargo llvm-cov --workspace --fail-under-lines 80`, with the private samples, twice: 74 + 198 + 82 passed, 1 ignored, 0 failed; 98.9% of lines. Clippy, format and secret scan clean. The contract did not change.
- Not verified: a power cut; Windows and macOS. Skipped or deviated: the two points for the architect. Only the user can do: none. C14 is untouched, for the architect and the PO.
