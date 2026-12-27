---
id: SP-005
title: Excel files, header row, debit and credit columns, more CSV formats
type: feature
status: pending          # pending | in progress | accepted
order: 5
wave: 5
depends_on: [SP-003]
story: S-002
owners: [dev-backend, dev-frontend]
priority: 2
estimate: L
change:
version: 1
external:
date: 2026-12-26
---

# SP-005 Excel files, header row, debit and credit columns, more CSV formats

## Goal

Marta can upload what her bank offers: `.xlsx` or `.xls` as well as CSV, with title rows above the header, with separate "Débito" and "Crédito" columns, with `,` or tab as separator and with ISO dates and decimal points — and a hostile spreadsheet cannot run anything or take the product down by lying about its size.

## Scope

Included: the spreadsheet adapter of `StatementReader` with the measured limits of [[architecture]] §5.1; type decided from content; choosing the header row; `amount_mode: debit_credit`; separator detection; date `aaaa-mm-dd`; the per-file decimal convention; the changes to the import screen.

Not included: remembering the mapping, duplicates, history (SP-007); positive amounts as spending (SP-011); worksheets other than the first; PDF, OFX and other formats ([[prd]] §5).

**Blocked by open requirement point 6** (see [[plan]]): what a formula cell shows. The working assumption below is the design's; the spec does not start until the PO answers.

## Behavior

Read [[architecture]] sections 5.1, 7.4 (SR-5, SR-7), 9.3 (R6, R7, R19), 10.1 and ADR [[0008-technology-stack]]. calamine is a 0.x library: read the installed source, do not trust memory.

**1. What the file is** (content, not extension): zip signature → `xlsx`; old-Office signature → `xls`; otherwise text → `csv` as in SP-003. A zip that is not a workbook, or any other binary: `422 file_type_not_accepted`.

**2. Spreadsheet limits — measured, not believed.** Before the parser sees an `.xlsx`, the adapter walks the archive with the `zip` crate: more than 1 000 entries → `413 file_too_large`; each entry is decompressed through a counting reader and the total stops at 100 MB uncompressed → `file_too_large`, whatever sizes the archive declares. Only the first worksheet is read. Rows (50 000), columns (100) and cell length (2 000) are enforced as cells are read, before any table of the declared range is allocated — use calamine's cell-by-cell reader if the installed version has one; if it only offers a whole-range load, stop and report it as a blocker. The parse runs on a blocking thread with a 20-second limit: past it the request fails with `422 file_not_readable`. A panic inside the parser is caught and becomes `file_not_readable`; the process keeps answering. The release profile must still say `panic = "unwind"` (a test reads the manifest). Memory exhaustion and stack overflow are not contained in the MVP (architecture §5.1): say so in the delivery notes if a test file reaches them.

**3. Cells become text or values, never actions.** Macros are never loaded, formulas never calculated, external links never followed, nothing is fetched. A text cell is its text, including text that starts with `=`, `+`, `-` or `@`. A number cell used as an amount: its shortest round-trip decimal text is parsed by the amount parser; when it has more than two decimals it is rounded to cents only if it is within 0,000001 of a cent value, otherwise `amount_unreadable`. A date cell is its date (time of day dropped). Empty, boolean and error cells are empty text. **Formula cells — working assumption for open point 6:** the value stored in the file for the cell is used when there is one; without a stored value the cell is empty; the formula text is never shown and never evaluated.

**4. Header row.** The preview accepts `header_row` (1-based; default: the first row that has content). It returns the first 20 rows of the file with their row numbers so the person can pick; `columns` come from the chosen row and `sample_rows` are the 10 rows after it. Rows above the header are ignored at import. The mapping carries `header_row`.

**5. Debit and credit columns.** `amount_mode: debit_credit` with `debit_column` and `credit_column` (different from each other and from the other two; otherwise `mapping_invalid`). A value only in the debit column is money out — its absolute value, negated; a value only in the credit column is money in. A zero counts as empty. Both filled: rejected with `debit_and_credit_both_filled`. Both empty or unreadable: `amount_unreadable`.

**6. More CSV formats.**
- Separator: of `;`, tab and `,`, the one that splits the header row into the most fields and gives the same count on most of the next 20 lines, counted outside quotes; ties in that order of preference.
- Dates: `aaaa-mm-dd` is accepted as well.
- Decimal convention, decided once per file from all values of the amount column (or of both debit and credit columns): if any value contains a comma, the comma is the decimal separator and points are thousands separators; otherwise the point is the decimal separator. `1234.56`, `1234,56` and `1.234,56` are read correctly in their files. A value with more than two decimals is `amount_unreadable`. The preview's "Como vai ser lido" shows the result before anything is stored.

**7. Screen "Importar".** The file field accepts `.csv`, `.xlsx`, `.xls` and is labelled "Ficheiro de extrato (CSV ou Excel)". Step *Colunas* shows the first 20 rows numbered, with the control "Linha de cabeçalho" (the current one marked; choosing another reloads the preview). Amount: a choice "Uma coluna de montante" / "Colunas separadas de débito e crédito"; the second shows "Coluna de débito" and "Coluna de crédito". New rejection reason in pt-PT: "Débito e crédito preenchidos na mesma linha". The file-error message now says "CSV ou Excel".

## Acceptance criteria

- **S-002/AC-1** — Given an account exists, When Marta uploads an Excel file (`.xlsx` or `.xls`), Then it is read like a CSV: the first rows are shown, she maps the columns and the rows are imported as transactions.
- **S-002/AC-2** — Given a file whose first rows are a title, the account holder's name and blank lines before the header, When Marta uploads it, Then she can indicate which row is the header and the rows above it are ignored.
- **S-002/AC-3** — Given a file with separate "Débito" and "Crédito" columns instead of one amount column, When Marta maps both, Then a value in the debit column is imported as money out and a value in the credit column as money in.
- **S-002/AC-8** — Given CSV files separated by `,` or by tab, dates written `2026-03-05`, and amounts written `1234.56` or `1234,56`, When each is imported, Then separators, dates and amounts are read correctly.
- **S-002/AC-9** — Given an Excel file that contains a macro, a formula cell and a link to an external file, When it is imported, Then nothing is executed, evaluated or fetched, and a cell whose text starts with `=` is treated as plain text.
- **SP-005/TC-1** — Given an archive that declares a small size and inflates past the limit, a sheet with a cell at the last possible row and column, deeply nested XML, and a file that makes the parser panic, When each is uploaded, Then the answer is `file_too_large` or `file_not_readable`, nothing is stored and `GET /api/health` still answers.
- **SP-005/TC-2** — Given every binary fixture in the repository, Then none carries an author, "last saved by", company or computer name (a test reads the document properties).

## Contracts and data

- `ImportPreview.file_kind` gains `xlsx`, `xls`; `StatementUpload.header_row`; `ColumnMapping.amount_mode: debit_credit` with `debit_column`, `credit_column`; reject reason `debit_and_credit_both_filled`.
- Second adapter of `StatementReader` (spreadsheets, calamine). Settings for the new limits.

## Tasks

- [[T-015-spreadsheet-reader-with-measured-limits]] — dev-backend
- [[T-016-header-row-debit-credit-and-csv-format-detection]] — dev-backend
- [[T-017-import-screen-excel-header-row-and-amount-mode]] — dev-frontend

## Tests

- Unit: separator detection; decimal convention per file; number cell to cents; debit/credit rules; header-row handling.
- Business: AC-1 (`.xlsx` built with rust_xlsxwriter; `.xls` from `tests/fixtures`), AC-2, AC-3, AC-8 (four synthetic files), AC-9 (workbook with a macro part, a formula cell and an external link; the test asserts no outbound connection is attempted and the `=` text arrives as text), TC-1, TC-2.
- UI: Excel upload, header-row choice and debit/credit mapping in three engines.
- Accessibility: axe on the changed step; the new controls by keyboard, with labels.

## Depends on

- SP-003: the import routes, the CSV reader, row parsing and the import screen this spec extends.

**Depends on real files (assumption A1) — the part of the product most likely to change.** Not seen in any real file: whether Portuguese banks export `.xls`, `.xlsx` or both; how many title rows precede the header; whether amounts are number cells or text; whether debits are written as positive or negative; whether dates are date cells or text; whether the first worksheet is the right one; the per-file decimal heuristic. All fixtures are **synthetic** (`synthetic-*`), built in code where a library can write the format and hand-made otherwise (document properties removed), modelled on the layout features the stories describe. When the user's files arrive the architect compares their structure with sections 3 to 6 and revises this spec.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
