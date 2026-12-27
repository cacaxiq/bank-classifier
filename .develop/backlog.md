---
id: backlog
title: Backlog — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: po
---

# Backlog — Bank Classifier

Stories in priority order. Requirements: [[prd]]. The first story is the thinnest end-to-end slice: one CSV file in, categories and totals on screen.

## MVP

| # | Story | MVP | Status | Depends on | Introduced by |
|---|---|---|---|---|---|
| 1 | [[S-001-import-csv-and-see-totals-by-category]] — Import a CSV statement and see totals by category | yes | pending | — | initial scope |
| 2 | [[S-002-excel-import-and-remembered-mapping]] — Import Excel files, remember the mapping and skip duplicates | yes | pending | S-001 | initial scope |
| 3 | [[S-003-correct-a-category-and-teach-a-rule]] — Correct a category and teach a rule | yes | pending | S-001 | initial scope |
| 4 | [[S-004-manage-categories-and-rules]] — Manage categories and rules | yes | pending | S-003 | initial scope |
| 5 | [[S-005-checking-and-card-without-double-counting]] — Checking account and credit card without double counting | yes | pending | S-002 | initial scope |
| 6 | [[S-006-group-transactions-by-merchant]] — Group transactions by merchant or description | yes | pending | S-001 | initial scope |
| 7 | [[S-007-monthly-report-and-evolution]] — Monthly report and evolution over time | yes | pending | S-004, S-005, S-006 | initial scope |
| 8 | [[S-008-delete-my-data]] — Delete an import or all my data | yes | pending | S-002 | initial scope |

## Later (no story files yet)

Listed in [[prd]] section 5 and in [[roadmap]] under "Next" and "Later"; suggestions with benefit and cost are in [[pitch]]. A story file is written when the user accepts an item, and the change record (`C-NNN`) that introduced it is named here.

## Waiting on the user

- Approval of the pitch, including the three changes attached to the recommendation.
- One real export file per bank and account type (checking, card), to confirm assumption A1 before S-001 and S-002 are specified.
