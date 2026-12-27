---
id: T-016
title: Header row, debit and credit columns, CSV format detection
spec: SP-005
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-015, T-051]
date: 2026-12-26
---

# T-016 Header row, debit and credit columns, CSV format detection

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Spreadsheet rows go through the table detection of SP-003 (T-037) as T-051 left it. Preview and import honour a `header_row` chosen by the person; the preview returns `header_candidates` with digits masked (SP-005 Behavior 4).
- `amount_mode: debit_credit` with its rules, its proposal from the header names and the reject reason `debit_and_credit_both_filled`; a debit or credit column alone refused with `debit_credit_columns` (Behavior 5).
- The remembered mapping of SP-007 with these columns, and the option of SP-011 refused with them (Behavior 5, 5a).
- CSV: separator detection, `aaaa-mm-dd` (Behavior 6). The decimal convention exists since SP-003; prove it for the files of AC-8.
- The contract is there since T-086.

## Contracts and boundaries

- Fills `StatementUpload.header_row`, `ColumnMapping` (debit/credit), `ImportPreview`. By the same agent as T-051; works in `importing`.
- Pure parsing stays in `core/importing`.

## Acceptance criteria covered

S-002/AC-1 (import), AC-2, AC-3, AC-8; SP-005/TC-7, TC-9, TC-12 (import).

## Required tests

- Unit: separator detection, header candidates and masking, debit/credit, number cell to cents.
- Business: AC-1 (`.xlsx` and `.xls`), AC-2, AC-3, AC-8 with four synthetic files; TC-7; TC-9; TC-12 measured in a release build.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
