---
id: T-037
title: Table detection and mapping proposal
spec: SP-003
story: S-001
owner: dev-backend
status: done
depends_on: [T-041]
date: 2026-12-27
---

# T-037 Table detection and mapping proposal

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Pure functions in `core/importing`, test-first, over lines of text fields: candidate lines, header row, lines outside the table, header naming, proposed mapping (SP-003 Behavior 4).
- The data file `backend/app/starting_data/column-names.pt-PT.json` with the names listed there, behind a small port; a test fails on a name that is not already normalized or that is in two lists.
- The text of a line outside the table never leaves this function: its result carries their number only.

## Contracts and boundaries

- Consumes: `StatementLine` (T-041); its tests build lines directly, so it does not wait for the CSV reader (T-009). Provides to T-010: header row, columns, data rows, `ignored_line_count`, `proposed_mapping`.
- No knowledge of CSV or of a bank: SP-005 calls the same functions for spreadsheets.

## Acceptance criteria covered

S-001/AC-12, AC-13, AC-14 (detection and proposal); SP-003/TC-4.

## Required tests

- Unit: header on line 1, 11 and 13; names with a trailing space, a final `:` and "(EUR)"; `Data valor` never proposed; names not recognised; no table; footer sentence ignored, "Saldo final" with an amount kept as a data row; a single-field line between rows kept as a data row.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `backend/core/src/importing/table.rs`: `find_table` gives the header row, the unique column names, the data rows, `ignored_line_count` and the proposed mapping. Of the lines outside the table only their number leaves it.
- `backend/app/starting_data/column-names.pt-PT.json`, read by `EmbeddedColumnNames` behind the port `ColumnNameSource`.
- A header chosen by a mapping must be one of the candidate lines, so the line with the account number cannot be used as one.

### Tests

- Header on lines 1, 11 and 13, at the 50th and 51st line with content, known and unknown names, no table, no data row, footer, "Saldo final", single-field line between rows, column naming, the data file. Counts for the whole suite are in T-010.

### Not verified
- None.

### Skipped or deviated
- A repeated or very long column name stays within 200 characters with its ` (2)`, because the contract limits the names in a mapping to 200.

### Only the user can do
- None.
