---
id: T-009
title: CSV reader and row parsing
spec: SP-003
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-009 CSV reader and row parsing

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Pure functions in `core/importing`, test-first: date parsing, amount parsing from text to integer cents (no floating point) with the decimal convention decided per file, description rule, file-name cleaning (SP-003 Behavior 6).
- Port `StatementReader` (bytes → lines of text fields with their line number) and its CSV adapter in `app`: bytes to text exactly by the five steps of Behavior 2, `;` separator with quoted fields, limits (Behavior 3).
- Map every error of `csv` and `encoding_rs` to a cause code.
- Build the synthetic builders used by this spec, with values that cannot be real: one that writes the structure of the checking-account export and one for the card export ([[bank-export-formats]]) in any of the seven encodings; UTF-16 files are never committed.

## Contracts and boundaries

- Creates: port `StatementReader`; reject reasons `date_unreadable`, `amount_unreadable`, `description_missing`.
- Limits come from `Settings`, not from code.

## Acceptance criteria covered

S-001/AC-3 (reading), S-001/AC-9, S-001/AC-12 (reading); SP-003/TC-3.

## Required tests

- Unit: tables of accepted and refused dates and amounts, both decimal conventions; encoding choice, with the seven forms of TC-3 and the property test; quoted fields; limits.
- A test that fails if any fixture file name lacks the `synthetic-` prefix.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
