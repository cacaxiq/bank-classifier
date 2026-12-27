---
id: S-001
title: Import a CSV statement and see totals by category
status: pending          # pending | in progress | accepted
priority: 1
mvp: true
change:                  # the change record that introduced it, e.g. C-001
date: 2026-12-26
---

# S-001 Import a CSV statement and see totals by category

As Marta, the account holder, I want to upload the CSV file my bank gives me and see my transactions categorized with a total per category, so that I get a first picture of where my money goes without typing anything.

This is the thinnest end-to-end slice: file in → categories → totals on screen. Everything else builds on it. See [[prd]] sections 4, 6, 7 and 9.

## Acceptance criteria

- **AC-1** — Given the product has just been started for the first time, When Marta opens it, Then the whole interface is in Portuguese of Portugal and she is invited to create an account entry by giving it a name (for example "Conta à ordem CGD") of type "Conta à ordem".
- **AC-2** — Given an account exists, When Marta uploads a CSV file separated by `;` with a header row, Then the product shows the first rows of the file and asks which column is the date, which is the description and which is the amount.
- **AC-3** — Given Marta has chosen the three columns, When she confirms, Then every row is imported as one transaction, with dates such as `05-03-2026` or `05/03/2026` read as 5 March 2026 and amounts such as `-1.234,56` read as minus one thousand two hundred thirty-four euros and fifty-six cents.
- **AC-4** — Given the starting rules delivered with the product, When a file is imported that contains the descriptions "COMPRA CONTINENTE MATOSINHOS" with amount `-45,10` and "TRF ORDENADO EMPRESA X" with amount `1.500,00`, Then the first is shown in a spending category ("Supermercado") and the second in an income category ("Salário").
- **AC-5** — Given an imported transaction whose description matches no rule, When the list is shown, Then it appears in the category "Por categorizar".
- **AC-6** — Given the import has finished, When Marta looks at the result, Then she sees the list of transactions (date as `dd/mm/aaaa`, description, amount as `1 234,56 €`, category) and a summary with the total per category, total income, total spending and their difference, and the sum of the category totals equals the sum of the amounts in the file to the cent.
- **AC-7** — Given a file where some rows have an unreadable date or amount (for example a "Saldo final" footer row), When it is imported, Then the readable rows are imported, the others are not, and Marta is told how many rows were left out and sees them with the reason for each. A line outside the table — above the header, or after the last row with text in one field only — is ignored and is not counted as left out. *(Clarified 2026-12-27.)*
- **AC-8** — Given a file that is not a readable CSV (for example an image renamed to `.csv`) or is larger than the size limit, When Marta uploads it, Then nothing is imported and a message in pt-PT says what is wrong and what to do.
- **AC-9** — Given a file saved in Windows-1252 encoding with the description "FARMÁCIA SÃO JOÃO", When it is imported, Then the description is shown with its accents intact.
- **AC-10** — Given the computer has no internet connection, When Marta performs all the steps above, Then everything works and the product makes no request to any external address.
- **AC-11** — Given an import has finished, When the product's storage and temporary folders are inspected, Then no copy of the uploaded file exists, and the logs contain no description, amount or name from the file.
- **AC-12** — Given a bank export saved as UTF-16 without a byte-order mark, with twelve lines of account data above the header `Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo`, dates such as `05-03-2026`, amounts such as `-1234.56`, descriptions with trailing or repeated spaces, and a sentence after the last row, When Marta uploads it and confirms, Then the header is found without her indicating it, every row of the table is imported once with its date, amount, accents and a description without the extra spaces, and the lines above and below the table are ignored. *(Added 2026-12-27.)*
- **AC-13** — Given a file whose header names are recognised (for example `Data lançamento`, `Descrição` and `Montante`), When Marta uploads it, Then the date, description and amount columns are already chosen, she sees how the first rows will be read and can import at once, and she can change any of the three choices before importing. *(Added 2026-12-27.)*
- **AC-14** — Given a file whose lines above the header hold the account number and the account's balances, When it is previewed and imported, Then none of those lines is shown, stored or logged, and the balance of each row is not stored or logged. *(Added 2026-12-27.)*

## Out of scope

- Excel files, separate debit and credit columns, remembering the mapping, skipping duplicates — [[S-002-excel-import-and-remembered-mapping]].
- Choosing another header row when the proposed one is wrong — [[S-002-excel-import-and-remembered-mapping]].
- Changing a category — [[S-003-correct-a-category-and-teach-a-rule]].
- Credit card accounts — [[S-005-checking-and-card-without-double-counting]].
- Totals per month — [[S-007-monthly-report-and-evolution]]. Here the totals cover the whole of what was imported.

## Notes

- The starting categories and rules are data ([[prd]] section 9), not code. The descriptions in AC-4 are examples. Real exports of one bank arrived on 2026-12-27; AC-12 to AC-14 and the starting rules follow their structure ([[bank-export-formats]]).
- Size limit: 10 MB (assumption A8).
