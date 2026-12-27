---
id: T-020
title: Remembered mapping, duplicate check and import history API
spec: SP-007
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-020 Remembered mapping, duplicate check and import history API

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Store the mapping with a successful import; preview and import without a mapping use the remembered one; the header found by its names; `layout_changed` with a new proposal (SP-007 Behavior 1 to 3).
- Duplicate judgement **by count** as a pure function — of *m* equal rows in the file, min(*m*, *n*) are skipped, *n* being what the account holds — plus the grouped count lookup in the same account (Behavior 4). The row balance is not used ([[0012-duplicates-by-count-without-the-row-balance]]).
- `ListImports` (Behavior 5). Extend the contract file.

## Contracts and boundaries

- Creates: `GET /api/imports`, `ImportPage`; codes `layout_changed`, `mapping_required`.
- Writes `column_mappings`.

## Acceptance criteria covered

S-002/AC-4, AC-5, AC-6, AC-7, AC-10, AC-11, AC-12 (API side); SP-007/TC-1, TC-2, TC-3.

## Required tests

- Unit: duplicate judgement for the (*m*, *n*) cases listed in the spec; layout check.
- Business: one per criterion with synthetic overlapping files; AC-11 with the same file imported a second time; AC-12 in the six orders; TC-1 with two accounts; TC-2; TC-3. The optional `real_samples` gains the overlap assertions.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
