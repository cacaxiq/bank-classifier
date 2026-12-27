---
id: T-020
title: Remembered mapping
spec: SP-007
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-055]
date: 2026-12-26
---

# T-020 Remembered mapping

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Store the mapping with a successful import; preview and import without a mapping use the remembered one; the header found by its names; `layout_changed` with a new proposal (SP-007 Behavior 1 to 3).
- Skipping duplicates and the money-in confirmation exist since SP-004 (T-048): both must hold with a remembered mapping (Behavior 4).
- The contract is in T-055; the history is T-059, of SP-016.

## Contracts and boundaries

- Fills `remembered_mapping` and `layout_changed`; answers `409 layout_changed` and `422 mapping_required`.
- Writes `column_mappings`. In `importing/store.rs`, not what deletes an import: T-070 does, at the same time.
- Before T-028, which works in the same files.

## Acceptance criteria covered

S-002/AC-4, AC-5 (API side); SP-007/TC-1, TC-2.

## Required tests

- Unit: layout check.
- Business: one per criterion with synthetic files; TC-1 with two accounts; TC-2; the money-in confirmation with a remembered mapping.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
