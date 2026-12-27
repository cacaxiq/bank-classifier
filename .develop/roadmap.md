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

The MVP ends with cycle 10. When the last gate ([[SP-022-the-last-gate]]) has passed, the team stops. **Nothing below is built until the owner asks for it.**

## Next — make it less work and more complete

- Automatic detection of recurring payments (subscriptions, installments) with a review screen.
- Ready-made column mappings for the main Portuguese banks.
- Export of the report to PDF and Excel.
- Backup and restore of all data to a single file.
- Split one transaction across categories.

Left out on purpose while building, each with its reason in [[plan]] or in the ADR named:

- Create a category from the list of movements, without leaving the page.
- Read the period that a statement declares ("Data até"), or mark an account as no longer used, if the warnings about missing statements prove wrong in use ([[0020-an-account-that-stops-is-told-from-its-own-movements]]).
- Excel files with the movements in another worksheet, merged cells or tables side by side, and more names of columns: when a real file of another bank shows them.
- An installer, an icon and a button to stop; a notice of a new version; a file for Linux; a paid certificate, which removes the warnings of the system; a release to download without a GitHub account and without the limit of 90 days ([[0018-one-file-per-system-built-by-github-actions]]).
- Updates of the libraries and of the machines of GitHub: with the team stopped nobody follows them. The program does not go on the network, which lowers the risk; the files it reads are the way in.
- A pass with a real screen reader and a person who uses one.

**Left by the last gate (all low):** a test that sees a wrong bar in "Relatório"; tests that prove the whole of S-001/AC-1, S-001/AC-10, S-003/AC-6 and S-005/AC-7 under their own name; a watch on connections that sees one shorter than a second, on Windows and Mac; after a rule that is right, a message that does not advise to change the older one; the program saying which account has no movements in a month when two banks end on different days.

## Later — only if the product proves its value

- Import of PDF statements.
- Password and encryption of the local data.
- Budgets per category with warnings.
- Publication as an online service: accounts and sign-in, hosting in the EU, the full GDPR obligations of an operator. Its own go/no-go.
- Automatic bank connection through Open Banking (PSD2), with a regulated provider.
- More than one person (couple or family), more languages, savings and investment accounts.
