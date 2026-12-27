---
id: T-048
title: Duplicates by count and money-in check
spec: SP-004
story: S-002
owner: dev-backend
status: done
depends_on: [T-047]
date: 2026-12-27
---

# T-048 Duplicates by count and money-in check

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Stories: [[S-001-import-csv-and-see-totals-by-category]], [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Duplicate judgement **by count** as a pure function of `core/importing`, plus the grouped count of the account's transactions within the dates of the file, inside the unit of work of the import; `skipped_count` filled (SP-004 Behavior 8). The row balance is not used ([[0012-duplicates-by-count-without-the-row-balance]]).
- *Mostly money in* as a pure function over the rows read; `mostly_money_in` in the preview, from the whole file; the refusal of the import without the confirmation (Behavior 9, [[0016-a-file-that-is-mostly-money-in-is-confirmed]]).
- The tests of SP-003 that import a card file, or the same file twice, follow the new rules.

## Contracts and boundaries

- Works only in `importing` (core and app). No migration: `skipped_count` and the index by owner, account and date exist.

## Acceptance criteria covered

S-002/AC-6, AC-7, AC-11, AC-12 (API side); SP-004/TC-4 (API), TC-5, TC-6.

## Required tests

- Unit: the (*m*, *n*) cases of the spec; majority, exactly half, zeros, one row.
- Business: one per criterion with synthetic files; AC-12 in the six orders. The refusal stores nothing. The optional `real_samples` gains the assertions of the spec; say whether it ran, with counts only.
- Performance: a 5 000-row import into an account with 20 000 transactions, reported.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `core/importing/duplicates.rs` (`rows_to_add`) and `money_in.rs` (`is_mostly_money_in`), both pure. `ImportRepository::held`: one grouped count within the dates of the file, inside the unit of work. `skipped_count` is filled.
- `mostly_money_in` in the preview, from the whole file. Without the confirmation the import answers `409 money_in_unconfirmed`, after `no_readable_rows`, with nothing stored; log cause `money_in_unconfirmed`.

### Tests

- Unit: the (*m*, *n*) cases, sets apart, majority, half, zeros, one row. Business: `sp004_safe_import.rs`: S-002/AC-6, AC-7, AC-11, AC-12 (six orders), TC-4 to TC-7, three imports at the same moment.
- Two tests of SP-003 follow the new rules: the equal rows are money out, and the import with "Saldo" as the amount is confirmed.
- `real_samples` **ran**: 45, 114, 120, 197 and 67 rows, 0 rejected. The four checking files together, in the order of the folder and in reverse: 398 added, 78 skipped, 398 different movements; any of them again adds nothing. Only the card asks for the confirmation: refused without it, 67 added with it, 0 the second time.
- Release program on a temporary folder: the same 398 / 78 / 0 in **all 24 orders**, and the first file sent again adds nothing.
- 5 000 rows imported beside 20 000 transactions: 0.17 s in release, 0.93 s in debug (target 10 s).
- Checks of the whole back end: see T-013.

### Not verified
- Windows and macOS.

### Skipped or deviated
- None.

### Only the user can do
- None.
