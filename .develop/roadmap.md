---
id: roadmap
title: Roadmap — Bank Classifier
status: awaiting-approval
date: 2026-12-26
author: po
---

# Roadmap — Bank Classifier

The product at a glance. "Now" is the MVP and is detailed in [[prd]] and [[backlog]]. "Next" and "Later" are directions, not commitments; each needs the user's yes before it becomes scope.

## Now — MVP: from the bank's file to a monthly report, on your own computer

| Capability | What the person can do | Stories |
|---|---|---|
| Bring statements in | Upload a CSV or Excel file from any Portuguese bank, say once which column is what, and never be asked again for that bank; re-importing the same period does not duplicate anything | [[S-001-import-csv-and-see-totals-by-category]], [[S-002-excel-import-and-remembered-mapping]] |
| Automatic categories that learn | Every transaction, money in or money out, gets a category from rules; correcting one teaches a rule that fixes the others and the future | [[S-001-import-csv-and-see-totals-by-category]], [[S-003-correct-a-category-and-teach-a-rule]] |
| Your own categories and rules | See, add, rename, delete categories and rules; mark which categories are fixed commitments (bills, installments, loans) | [[S-004-manage-categories-and-rules]] |
| Checking account and card together | Keep both without the card bill being counted twice | [[S-005-checking-and-card-without-double-counting]] |
| Same place, one line | See payments grouped by merchant or description: how many times, how much | [[S-006-group-transactions-by-merchant]] |
| Monthly report | Income, spending and balance per month; where the money goes by category; fixed commitments against the rest; how each month compares with the others | [[S-007-monthly-report-and-evolution]] |
| Your data, your control | Delete an import or everything | [[S-008-delete-my-data]] |

## Next — make it less work and more complete

- Automatic detection of recurring payments (subscriptions, installments) with a review screen.
- Ready-made column mappings for the main Portuguese banks.
- Export of the report to PDF and Excel.
- Backup and restore of all data to a single file.
- Split one transaction across categories.

## Later — only if the product proves its value

- Import of PDF statements.
- Password and encryption of the local data.
- Budgets per category with warnings.
- Publication as an online service: accounts and sign-in, hosting in the EU, the full GDPR obligations of an operator. Its own go/no-go.
- Automatic bank connection through Open Banking (PSD2), with a regulated provider.
- More than one person (couple or family), more languages, savings and investment accounts.
