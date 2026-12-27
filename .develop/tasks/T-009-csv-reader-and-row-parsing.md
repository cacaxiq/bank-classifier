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

- Pure functions in `core/importing`, test-first: date parsing, amount parsing from text to integer cents (no floating point), description rule, file-name cleaning, header naming (SP-003 Behavior 3 and 6).
- Port `StatementReader` (bytes → rows of text cells) and its CSV adapter in `app`: content check (Behavior 2), byte-order mark, UTF-8 or Windows-1252, `;` separator with quoted fields, limits on rows, columns and cell length.
- Map every error of `csv` and `encoding_rs` to a cause code.
- Build the synthetic CSV fixtures/builders used by this spec (`synthetic-*`), with values that cannot be real.

## Contracts and boundaries

- Creates: port `StatementReader`; reject reasons `date_unreadable`, `amount_unreadable`, `description_missing`.
- Limits come from `Settings`, not from code.

## Acceptance criteria covered

S-001/AC-3 (reading), S-001/AC-9.

## Required tests

- Unit: tables of accepted and refused dates and amounts; encoding choice; quoted fields; limits.
- A test that fails if any fixture file name lacks the `synthetic-` prefix.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
