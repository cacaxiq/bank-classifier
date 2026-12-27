---
id: S-002
title: Import Excel files, remember the mapping and skip duplicates
status: pending          # pending | in progress | accepted
priority: 2
mvp: true
change:
date: 2026-12-26
---

# S-002 Import Excel files, remember the mapping and skip duplicates

As Marta, I want to upload whatever file my bank offers — CSV or Excel, in its own layout — and be asked how to read it only once, so that the monthly import takes a minute and never duplicates what I already have.

## Acceptance criteria

- **AC-1** — Given an account exists, When Marta uploads an Excel file (`.xlsx` or `.xls`), Then it is read like a CSV: the first rows are shown, she maps the columns and the rows are imported as transactions.
- **AC-2** — Given a file whose first rows are a title, the account holder's name and blank lines before the header, When Marta uploads it, Then she can indicate which row is the header and the rows above it are ignored.
- **AC-3** — Given a file with separate "Débito" and "Crédito" columns instead of one amount column, When Marta maps both, Then a value in the debit column is imported as money out and a value in the credit column as money in.
- **AC-4** — Given Marta has imported a file into the account "Conta à ordem CGD", When she later uploads another file with the same columns to the same account, Then no mapping is asked, she is shown which mapping is being used and the import proceeds.
- **AC-5** — Given a remembered mapping, When Marta uploads to that account a file whose columns no longer fit it (a mapped column is missing), Then nothing is imported, she is told the layout changed and she is asked to map again; the new mapping replaces the old one.
- **AC-6** — Given the file for 1–31 March was imported, When Marta imports a file for 15 March–15 April into the same account, Then the transactions of 15–31 March already present (same date, amount and description) are not added again, and she is told how many were added and how many were skipped as already present.
- **AC-7** — Given one file contains two rows with the same date, amount and description (two coffees on the same day), When it is imported for the first time, Then both are kept.
- **AC-8** — Given CSV files separated by `,` or by tab, dates written `2026-03-05`, and amounts written `1234.56` or `1234,56`, When each is imported, Then separators, dates and amounts are read correctly.
- **AC-9** — Given an Excel file that contains a macro, a formula cell and a link to an external file, When it is imported, Then nothing is executed, evaluated or fetched, and a cell whose text starts with `=` is treated as plain text.
- **AC-10** — Given several imports were made, When Marta opens the import history, Then she sees for each one the date and time, the file name, the account, and the number of transactions added, skipped and rejected.

## Out of scope

- Ready-made mappings per bank; PDF, OFX and other formats ([[prd]] section 5).
- Editing a remembered mapping without uploading a file.

## Notes

- Duplicate recognition follows assumption A5 in the PRD.
- Depends on [[S-001-import-csv-and-see-totals-by-category]].
