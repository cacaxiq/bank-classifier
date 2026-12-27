---
id: T-055
title: Contract of the remembered mapping
spec: SP-007
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-055 Contract of the remembered mapping

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- `contracts/openapi.yaml`, from the code, for the whole spec: `ImportPreview.remembered_mapping`, `mapping` optional on import, the code `layout_changed` with `409`. Then the generated types.
- The history is built by T-059 (SP-016).

## Contracts and boundaries

- Creates: code `layout_changed`. No migration. The remembered mapping itself is T-020.
- `web/src/api/schema.gen.ts` belongs to this task; nothing else in `web/` does. It is the only task of cycle 07 that changes the contract, and it comes first: it also adds the `Cause` of `layout_changed` to `platform/logging.rs` and `refusal_text.rs`, which T-065 and T-066 write afterwards.

## Acceptance criteria covered

None alone: the base of S-002/AC-4 and AC-5.

## Required tests

- Contract test; an import without a mapping, for an account that has none, is `422 mapping_required`.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
