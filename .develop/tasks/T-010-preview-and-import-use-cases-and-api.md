---
id: T-010
title: Preview and import use cases and API
spec: SP-003
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-009, T-037]
date: 2026-12-26
---

# T-010 Preview and import use cases and API

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- `PreviewStatementFile` and `ImportStatementFile` behind the routes that T-041 left receiving the file, as SP-003 Behavior 4a, 5, 7 and 7a. Reading and parsing run on a blocking thread, outside the unit of work.
- Import in one unit of work: import record, transactions, and — through `TransactionsImported`, handled in the same unit of work — a `default` assignment to "Por categorizar" for each. All or nothing.
- Rejected rows returned, never stored. `no_readable_rows` when nothing can be read.
- Log events of Behavior 8, with codes only.

## Contracts and boundaries

- Completes the routes of T-041; the contract does not change. Creates the event `TransactionsImported` and its handler `AssignCategories` in Categorization, here only with source `default`.
- Ports: `ImportRepository`, `EventPublisher`, `AssignmentRepository`. (`TransactionLookup` comes with SP-004, its first user.)

## Acceptance criteria covered

S-001/AC-2, AC-3, AC-7, AC-8, AC-11 to AC-14 (API side); SP-003/TC-1, TC-2, TC-4, TC-7.

## Required tests

- Business, one per criterion, with synthetic files built by the test; AC-11 lists the data folder and the system temporary folder before and after and searches captured standard output and standard error for marker texts.
- TC-1 with a provoked failure inside the unit of work.
- AC-14: the invented account number and balances appear in no answer, not in the store file and not in the output.
- The optional test `real_samples` (SP-003 "Tests"), which prints no content and is skipped without `BANK_CLASSIFIER_SAMPLES_DIR`; say in the delivery notes whether it ran, with counts only.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
