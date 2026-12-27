---
id: S-008
title: Delete an import or all my data
status: pending          # pending | in progress | accepted
priority: 8
mvp: true
change:
date: 2026-12-26
---

# S-008 Delete an import or all my data

As Marta, I want to remove a file I imported by mistake, or wipe everything, so that I stay in control of my financial data.

## Acceptance criteria

- **AC-1** — Given the import history, When Marta deletes one import and confirms, Then every transaction added by that import disappears from lists, groups and reports, the totals are recalculated, and the import itself no longer appears in the import history: nothing about it is kept. *(Clarified 2026-12-27.)*
- **AC-2** — Given an import was deleted, When Marta uploads the same file again, Then its transactions are imported as new (they are not skipped as duplicates).
- **AC-3** — Given Marta asks to delete one import, When the confirmation is shown, Then it states the file name, the account and how many transactions will be removed, and nothing is deleted if she cancels.
- **AC-4** — Given the settings screen, When Marta chooses to delete all data, Then she is told exactly what will be removed (accounts, transactions, import history, remembered mappings, and her own categories and rules) and must type a confirmation word before it proceeds.
- **AC-5** — Given Marta confirmed the deletion of all data, When it completes, Then the product is as on first start: no accounts, no transactions, only the starting categories and rules, as delivered with the version of the product that is installed. This is the only way a store that already exists receives a newer version of the starting categories and rules: installing or starting a newer version of the product never adds, changes or removes categories, rules or the category of any transaction. *(Clarified 2026-12-27.)*
- **AC-6** — Given all data was deleted, When the product's storage location is inspected, Then no transaction, description, amount, account name or rule created by Marta remains, in the data or in the logs.
- **AC-7** — Given the settings screen, When Marta opens it, Then she is shown where on her computer the data is stored.
- **AC-8** — Given an account, When Marta deletes it and confirms, Then its transactions, imports and mapping are removed, and the confirmation states how many transactions that is.

## Out of scope

- Undo of a deletion; backup and restore; export of data before deleting ([[prd]] section 5).
- Deleting single transactions.

## Notes

- Rules created from corrections on a deleted import are kept; they are the person's and are managed in [[S-004-manage-categories-and-rules]].
- Covers security requirement SR-10 and SR-3 in [[prd]].
- Depends on [[S-002-excel-import-and-remembered-mapping]].
