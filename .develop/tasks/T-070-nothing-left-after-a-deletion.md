---
id: T-070
title: Nothing left after a deletion
spec: SP-018
story:
owner: dev-database
status: done
depends_on: []
date: 2026-12-27
---

# T-070 Nothing left after a deletion

Spec: [[SP-018-corrections-before-daily-use]]

## What to do

SP-018 Behavior 4 (cut the store at its size, at each start) and 5 (the copy goes before the import).

## Contracts and boundaries

- Works in `platform/store.rs`, `platform/migrations.rs` (names of the copy) and, in `importing`, only what deletes an import: T-020 writes the rest of `importing/store.rs` at the same time.
- The size comes from SQLite after it has read the store. Never cut before that: with a journal still there the size is the wrong one.
- It must work on Windows, where the store is open while it is cut. No migration.

## Acceptance criteria covered

SP-018/TC-6, TC-7.

## Required tests

- Business: bytes after the end, with and without a journal; the same bytes for a whole store; the copy removed, and one that cannot be; a program killed during a deletion of a large import and started again.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-database.** SP-018 Behavior 4 and 5.

- **The cut** (`cut_at_the_end` in `platform/store.rs`), at each start, between opening the store and the migrations. SQLite reads the store first, which undoes a journal; only when the file is longer than `page_count` x `page_size` does anything else happen. Then, with the store locked against other writers, it is cut only if: the size is not zero, the journal mode is `delete`, no journal file is left, and `PRAGMA quick_check` says `ok`. Otherwise the file stays as it is, with the warning `store_unavailable`, and the start goes on. A store that cannot be read is refused as before, with one line in the log.
- **The check of the pages is more than the spec asks**: a store whose header is damaged and says fewer pages than it has would lose good pages. It runs only when there is something to cut.
- **The copy** (`remove_copy_before_migration` in `migrations.rs`, reached by `UnitOfWork`): deleting an import removes `.partial`, then the copy, then the import. When one cannot be removed: 500, cause `store_unavailable`, the import stays. An import that does not exist (404) does not touch the copy. SP-014 must call the same function first.
- **Impact on existing data:** none, except the bytes after the end. No migration.
- Files: `platform/store.rs`, `platform/migrations.rs`, `importing/store.rs` (only `delete`), `tests/business/sp018_store.rs` (new), `sp016_private.rs` (`file` made public), `main.rs`.
- Tests: 4 in `store.rs`, 4 in `sp018_store.rs`. Each seen to fail before the code or with one condition removed in a copy, except the journal test: the result is the same when the cut comes too early, because the journal restores the pages. It is a guard, not a proof of the order.
- **Forced failures by hand** (`strace` injecting a kill or an I/O error in the real debug program, store of 4 400 movements): 48 during a deletion, in `ftruncate`, `unlink`, `fsync` and `pwrite64`; and the start repeated on a store with leftovers, 666 runs with the 1st to the 133rd call of seven kinds hit (many of the later numbers are past the last call, so nothing was hit in them). After each: every row kept or the deletion undone whole, `integrity_check` clean, and no marker after the next start. The kill at `ftruncate` is C15: 3 951 markers left, 0 after the start.
- `cargo llvm-cov --workspace --fail-under-lines 80` on the shared tree (with the unfinished work of T-020 and T-028), twice in a row at the end: 88 + 238 + 87 passed, 1 ignored, 0 failed; 98.8% of lines. One earlier run failed in `sp015_tc11`: under load the test client gave up after 10 s, which cancels the import it waits for. `post_statement` in `process.rs` now waits 60 s. Clippy with warnings as errors, format and secret scan clean.

**Not verified**
- Windows, where the store is open while it is cut, and macOS. The unit tests in `store.rs` run there and prove it (T-068). A power cut.

**Skipped or deviated**
- The check of the pages before the cut, above. The program killed during a large deletion is proved by the two tests of SP-016 that already existed, and by hand.

**Only the user can do**
- None.

**2026-12-27, two tests that failed on a busy computer.** No fault of the product.

- **Cause, the same in both: the test client gave up after 10 s** and closed the connection, and the product cancels an import whose client left (measured: left after 0.3, 1, 2.5 and 4 s, nothing stored). `sp015_tc11` sends 49 000 rows: 6 s alone in the coverage build, and in one run 41 s with the processors taken; then nothing was ever written, or `post_statement` failed. `sp016_a_large_deletion_killed_by_chance` failed in the import of 25 000 rows that prepares it (3 of 3 with the processors taken), before any deletion. The time grows in proportion to the rows. The 60 s of the earlier note only moved the limit: it still failed under load.
- `process.rs`: the client waits for the answer or for the end of the process, with no limit. A server that never answers now holds the suite instead of failing it.
- The kills are provoked: the process runs with a limit of file size (`ulimit -f`), and the system ends it (`SIGXFSZ`) at the first page written after a chosen place. The tests check that it was that signal, that the journal is there and that the store was half written. `sp015_tc11` is now two tests, one for the kill and one for the stop, where a reader holds the commit until the process takes no more connections. The one of the deletion is now `sp016_a_large_deletion_killed_half_way_is_undone_by_the_next_start`. `sp016_a_deletion_killed_in_the_middle...` waited 300 ms and now waits for a file its process makes.
- The two kill tests, and that last one, fail when the journal is turned off in a copy.
- No longer tried by chance: a kill after the journal is gone. `sp018_tc6` builds that state.
- Files: `tests/business/{process,sp015_store,sp016_private}.rs`. The code of the product did not change.
- Full suite with coverage, six times beside two release builds in a loop: see the counts in the reply of the task; every run 88 + 239 + 87 passed, 1 ignored, 0 failed.
- Not verified: macOS, where the same limit and signal exist. Skipped or deviated: none more. Only the user can do: none.
