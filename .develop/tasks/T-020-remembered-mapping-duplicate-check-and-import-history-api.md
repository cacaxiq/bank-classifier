---
id: T-020
title: Remembered mapping and import history API
spec: SP-007
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-020 Remembered mapping and import history API

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Store the mapping with a successful import; preview and import without a mapping use the remembered one; the header found by its names; `layout_changed` with a new proposal (SP-007 Behavior 1 to 3).
- Skipping duplicates and the money-in confirmation exist since SP-004 (T-048): both must hold with a remembered mapping (Behavior 4).
- `ListImports` (Behavior 5). Extend the contract file.

## Contracts and boundaries

- Creates: `GET /api/imports`, `ImportPage`; codes `layout_changed`, `mapping_required`.
- Writes `column_mappings`.

## Acceptance criteria covered

S-002/AC-4, AC-5, AC-10 (API side); SP-007/TC-1, TC-2.

## Required tests

- Unit: layout check.
- Business: one per criterion with synthetic files; TC-1 with two accounts; TC-2; the money-in confirmation with a remembered mapping.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
