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

- Store the mapping with a successful import; preview and import without a mapping use the remembered one; `layout_changed` (SP-007 Behavior 1 to 3).
- Duplicate judgement as a pure function plus the lookup of earlier imports of the same account (Behavior 4). Follows the working assumption of open point 5 — do not start before the PO has answered it.
- `ListImports` (Behavior 5). Extend the contract file.

## Contracts and boundaries

- Creates: `GET /api/imports`, `ImportPage`; codes `layout_changed`, `mapping_required`.
- Writes `column_mappings`.

## Acceptance criteria covered

S-002/AC-4, AC-5, AC-6, AC-7, AC-10 (API side); SP-007/TC-1.

## Required tests

- Unit: duplicate judgement; layout check.
- Business: one per criterion with synthetic overlapping files; TC-1 with two accounts.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
