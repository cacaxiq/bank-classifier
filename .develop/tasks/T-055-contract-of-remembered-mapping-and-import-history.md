---
id: T-055
title: Contract of the remembered mapping; import history API
spec: SP-007
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-055 Contract of the remembered mapping; import history API

Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- `contracts/openapi.yaml`, from the code, for the whole spec: `ImportPreview.remembered_mapping`, `mapping` optional on import, the code `layout_changed` with `409`, `listImports`, `ImportPage`. Then the generated types.
- Complete here: `ListImports` and `GET /api/imports` (SP-007 Behavior 5).

## Contracts and boundaries

- Creates: `GET /api/imports`, `ImportPage`; code `layout_changed`. No migration. The remembered mapping itself is T-020.
- `web/src/api/schema.gen.ts` belongs to this task; nothing else in `web/` does.

## Acceptance criteria covered

S-002/AC-10 (API side).

## Required tests

- Contract test. Business: AC-10 with added, skipped and rejected rows; order and pages; another owner sees nothing; no request without the token.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
