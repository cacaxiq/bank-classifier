---
id: T-009
title: CSV reader and row parsing
spec: SP-003
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
