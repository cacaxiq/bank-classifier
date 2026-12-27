---
id: T-009
title: CSV reader and row parsing
spec: SP-003
story: S-001
owner: dev-backend
status: done
depends_on: [T-041]
date: 2026-12-26
---

# T-009 CSV reader and row parsing

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Pure functions in `core/importing`, test-first: date parsing, amount parsing from text to integer cents (no floating point) with the decimal convention decided per file, description rule, file-name cleaning (SP-003 Behavior 6).
- The CSV adapter of the port `StatementReader` (declared by T-041) in `app/importing`: bytes to text exactly by the five steps of Behavior 2; lines read one by one, `;` separator, quoted fields, limits (Behavior 3).
- Map every error of `csv` and `encoding_rs` to a cause code.
- Build the synthetic builders used by this spec, with values that cannot be real: one that writes the structure of the checking-account export and one for the card export ([[bank-export-formats]]) in any of the seven encodings. They join separate values; no statement file is committed (SP-003, "Depends on").

## Contracts and boundaries

- Implements: port `StatementReader`. Creates: reject reasons `date_unreadable`, `amount_unreadable`, `description_missing`.
- Limits come from `Settings`, not from code.

## Acceptance criteria covered

S-001/AC-3 (reading), S-001/AC-9, S-001/AC-12 (reading); SP-003/TC-3, TC-7 (reading).

## Required tests

- Unit: tables of accepted and refused dates and amounts, both decimal conventions; encoding choice, with the seven forms of TC-3 and the property test; quoted fields, a lone quote, a row with a field beyond the header; limits.
- A test that fails if `backend/app/tests/fixtures` or `web/e2e/fixtures` holds a file other than a placeholder (`.gitkeep`).

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `backend/core/src/importing/row.rs`: date, amount (text to cents, one decimal convention per file), description, the order of the checks, `RejectReason`. The file name was cleaned in T-041 (`file_name.rs`).
- `backend/app/src/importing/text_encoding.rs` (the five steps of Behavior 2) and `csv_reader.rs` (`CsvReader`, the adapter of `StatementReader`). Reasons are the closed set `StatementUnreadable`, mapped to log causes in `imports_http.rs`.
- `backend/app/src/testing/statements.rs` (compiled only with `test-support`): `Statement::checking()` and `Statement::card()`, in the seven encodings, joined from separate invented values.
- An open quote makes the line be read again with quotes as plain characters, which is what lets the row itself be imported (TC-7). The `csv` crate alone reads to the end of the line and rejects it.

### Tests

- Tables of accepted and refused dates and amounts, limits, quotes, seven encodings, two property tests of 3 000 cases each with a repeatable generator (no new dependency), and the fixture-folder test (seen failing with a file placed there). Counts and commands for the whole suite are in T-010.

### Not verified
- None.

### Skipped or deviated
- A row whose columns moved (text beyond the header) takes no part in deciding the decimal convention: its cell under the amount is not an amount.
- The research file says "blank lines" before the footer; the five real files have none there, and the card export has a footer too. The builders keep blank lines for the checking account (the harder case) and have a footer in both. For the owner of [[bank-export-formats]].

### Only the user can do
- None.
