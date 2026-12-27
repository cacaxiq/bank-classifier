---
id: T-047
title: Contract of lists, summary and safe import
spec: SP-004
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-047 Contract of lists, summary and safe import

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Stories: [[S-001-import-csv-and-see-totals-by-category]], [[S-002-excel-import-and-remembered-mapping]]

## What to do

The contract of the whole spec first, so that the other tasks can run side by side.
- `contracts/openapi.yaml`, from the code: `listTransactions`, `getSummary` and their schemas; `ImportPreview.mostly_money_in`; `StatementUpload.money_in_confirmed`; the code `money_in_unconfirmed` with `409` on `importStatementFile` ([[architecture]] §3.2).
- The generated types of the interface (`web/src/api/schema.gen.ts`).
- The two read routes registered behind the protection that exists, with their parameters validated; until T-013 they answer an empty page and a summary of zeros. The reading of the part `money_in_confirmed` (SP-004 Behavior 9).
- The empty modules and the wiring in `platform/application.rs` that T-012, T-013 and T-048 fill, so that they do not meet in that file.

## Contracts and boundaries

- Creates the operations and schemas above. No behavior of the import changes here. No migration, no new dependency.

## Acceptance criteria covered

None alone; it is the base of all of them.

## Required tests

- Contract test; each parameter with a value that is not accepted gives `422 validation_failed`; `money_in_confirmed` with another value too; both routes refuse a request without the token.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
