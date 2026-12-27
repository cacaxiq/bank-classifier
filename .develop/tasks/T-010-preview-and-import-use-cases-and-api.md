---
id: T-010
title: Preview and import use cases and API
spec: SP-003
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-009]
date: 2026-12-26
---

# T-010 Preview and import use cases and API

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- `PreviewStatementFile` and `ImportStatementFile` with their HTTP routes (multipart, per-route limits measured while receiving, in memory only), as SP-003 Behavior 1, 4, 5, 7.
- Import in one unit of work: import record, transactions, and — through `TransactionsImported`, handled in the same unit of work — a `default` assignment to "Por categorizar" for each. All or nothing.
- Rejected rows returned, never stored. `no_readable_rows` when nothing can be read.
- Log events of Behavior 8, with codes only.
- Extend the contract file.

## Contracts and boundaries

- Creates: `POST /api/imports/preview`, `POST /api/imports`; schemas `StatementUpload`, `ColumnMapping`, `ImportPreview`, `ImportResult`, `Import`; the event `TransactionsImported`.
- Ports: `ImportRepository`, `EventPublisher`, `TransactionLookup`.

## Acceptance criteria covered

S-001/AC-2, AC-3, AC-7, AC-8, AC-11 (API side); SP-003/TC-1, TC-2.

## Required tests

- Business, one per criterion, with synthetic files built by the test; AC-11 lists the data folder and the system temporary folder before and after and searches captured standard output and standard error for marker texts.
- TC-1 with a provoked failure inside the unit of work.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
