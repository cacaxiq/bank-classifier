---
id: T-016
title: Header row, debit and credit columns, CSV format detection
spec: SP-005
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-015]
date: 2026-12-26
---

# T-016 Header row, debit and credit columns, CSV format detection

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Preview and import honour `header_row`; the preview returns the first 20 rows numbered (SP-005 Behavior 4).
- `amount_mode: debit_credit` with its rules and the reject reason `debit_and_credit_both_filled` (Behavior 5).
- CSV: separator detection, `aaaa-mm-dd`, the per-file decimal convention (Behavior 6).
- Extend the contract file.

## Contracts and boundaries

- Changes: `StatementUpload.header_row`, `ColumnMapping` (debit/credit), `ImportPreview`.
- Pure parsing stays in `core/importing`.

## Acceptance criteria covered

S-002/AC-1 (import), AC-2, AC-3, AC-8.

## Required tests

- Unit: separator detection, decimal convention, debit/credit, number cell to cents.
- Business: AC-1 (`.xlsx` and `.xls`), AC-2, AC-3, AC-8 with four synthetic files.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
