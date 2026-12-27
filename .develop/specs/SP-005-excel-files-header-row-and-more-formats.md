---
id: SP-005
title: Excel files, header row, debit and credit columns, more CSV formats
type: feature
status: pending          # pending | in progress | accepted
order: 6
wave: 5
depends_on: [SP-003]
story: S-002
owners: [dev-backend, dev-frontend]
priority: 2
estimate: L
change:
version: 4
external:
date: 2026-12-26
---

# SP-005 Excel files, header row, debit and credit columns, more CSV formats

## Goal

Marta can upload what her bank offers: `.xlsx` or `.xls` as well as CSV, with separate "Débito" and "Crédito" columns, with `,` or tab as separator and with ISO dates, and can correct the header row the product found — and a hostile spreadsheet cannot run anything or take the product down by lying about its size.

## Scope

Included: the spreadsheet adapter of `StatementReader` with the measured limits of [[architecture]] §5.1; type decided from content; choosing another header row; `amount_mode: debit_credit` and its proposal; separator detection; date `aaaa-mm-dd`; the changes to the import screen.

Already delivered by SP-003 and reused here: finding the header row and the lines outside the table, the proposed mapping, UTF-16, the decimal convention per file.

Not included: remembering the mapping, duplicates, history (SP-007); positive amounts as spending (SP-011); worksheets other than the first; PDF, OFX and other formats ([[prd]] §5).

Open requirement point 6 is **resolved** (PO, 2026-12-27 — see "Revisions" and [[plan]]): a formula cell gives its stored value, or is empty. This spec is no longer blocked.

## Behavior

Read [[architecture]] sections 5.1, 7.4 (SR-5, SR-7), 9.3 (R6, R7, R19), 10.1 and ADR [[0008-technology-stack]]. calamine is a 0.x library: read the installed source, do not trust memory.

**1. What the file is** (content, not extension): zip signature → `xlsx`; old-Office signature → `xls`; otherwise the steps of SP-003 Behavior 2 → `csv`. A zip that is not a workbook, or any other binary: `422 file_type_not_accepted`.

**2. Spreadsheet limits — measured, not believed.** Before the parser sees an `.xlsx`, the adapter walks the archive with the `zip` crate: more than 1 000 entries → `413 file_too_large`; each entry is decompressed through a counting reader and the total stops at 100 MB uncompressed → `file_too_large`, whatever sizes the archive declares. Only the first worksheet is read. Rows (50 000), columns (100) and cell length (2 000) are enforced as cells are read, before any table of the declared range is allocated — use calamine's cell-by-cell reader if the installed version has one; if it only offers a whole-range load, stop and report it as a blocker. The parse runs on a blocking thread with a 20-second limit: past it the request fails with `422 file_not_readable`. A panic inside the parser is caught and becomes `file_not_readable`; the process keeps answering. The release profile must still say `panic = "unwind"` (a test reads the manifest). Memory exhaustion and stack overflow are not contained in the MVP (architecture §5.1): say so in the delivery notes if a test file reaches them.

**3. Cells become text or values, never actions.** Macros are never loaded, formulas never calculated, external links never followed, nothing is fetched. A text cell is its text, including text that starts with `=`, `+`, `-` or `@`. A number cell used as an amount: its shortest round-trip decimal text is parsed by the amount parser; when it has more than two decimals it is rounded to cents only if it is within 0,000001 of a cent value, otherwise `amount_unreadable`. A date cell is its date (time of day dropped), read with calamine's own `ExcelDateTime::to_ymd_hms_milli`, which needs neither its `dates` feature nor `chrono`. Empty, boolean and error cells are empty text. **Formula cells:** the value stored in the file for the cell is used when there is one; without a stored value the cell is empty; the formula's own text is never shown or imported, and never evaluated. A row left without a date or an amount for that reason is rejected like any other unreadable row — `date_unreadable` or `amount_unreadable`, listed with its row number — and never dropped silently.

**4. Header row.** The table is found and the mapping proposed by the functions of SP-003 Behavior 4, over the cells of a spreadsheet as over the fields of a CSV. New here: the person can choose another row.
- The preview also returns `header_candidates`: up to 20 entries, each with its row number and its cells as text, for the candidate lines of SP-003 (at least three non-empty cells among the first 50 lines with content). **In these cells every digit is replaced by "•"**, and lines with one or two filled cells — where files keep the title, the holder, the account number and the balances — are not in the list at all, so S-001/AC-14 keeps holding.
- A preview request with `header_row` (a row number of that list; any other: `422 mapping_invalid`) uses that row instead of the one found, and proposes a mapping from its names if it can. `columns` come from the chosen row and `sample_rows` are the 10 data rows after it. Rows above it are ignored at import. The mapping carries `header_row`.

**5. Debit and credit columns.** `amount_mode: debit_credit` with `debit_column` and `credit_column` (different from each other and from the other two; otherwise `mapping_invalid`). A value only in the debit column is money out — its absolute value, negated; a value only in the credit column is money in. A zero counts as empty. Both filled: rejected with `debit_and_credit_both_filled`. Both empty or unreadable: `amount_unreadable`. The mapping is proposed in this mode when the header has a date and a description name, no amount name, and both a debit name (`debito`, `debitos`, `valor a debito`) and a credit name (`credito`, `creditos`, `valor a credito`).

**6. More CSV formats.**
- Separator: the text is split with `;`, with tab and with `,`, in that order, outside quotes, and the table is looked for in each. The first one whose header has names for all the roles (SP-003 Behavior 4, debit and credit included) is used; when none has, the one whose header line splits into the most fields and gives the same count on most of the next 20 lines, ties in that order.
- Dates: `aaaa-mm-dd` is accepted as well.
- Amounts: the per-file convention of SP-003 Behavior 6 applies to whichever separator and to the values of both debit and credit columns together; nothing new is built, S-002/AC-8 is proved here.

**7. Screen "Importar".** The file field accepts `.csv`, `.xlsx`, `.xls` and is labelled "Ficheiro de extrato (CSV ou Excel)". Step *Colunas* gains "O cabeçalho não está certo?", which opens the list of candidate rows with their line numbers (the current one marked), under "Linha de cabeçalho"; digits are shown as "•"; choosing another row reloads the preview. Amount: a choice "Uma coluna de montante" / "Colunas separadas de débito e crédito"; the second shows "Coluna de débito" and "Coluna de crédito". New rejection reason in pt-PT: "Débito e crédito preenchidos na mesma linha". The file-error message now says "CSV ou Excel".

## Acceptance criteria

- **S-002/AC-1** — Given an account exists, When Marta uploads an Excel file (`.xlsx` or `.xls`), Then it is read like a CSV: the first rows are shown, she maps the columns and the rows are imported as transactions.
- **S-002/AC-2** — Given a file whose first rows are a title, the account holder's name and blank lines before the header, When Marta uploads it, Then the product proposes the header row, she can indicate another one when it is not right, and the rows above it are ignored and their text is not shown. *(Revised 2026-12-27.)*
- **S-002/AC-3** — Given a file with separate "Débito" and "Crédito" columns instead of one amount column, When Marta maps both, Then a value in the debit column is imported as money out and a value in the credit column as money in.
- **S-002/AC-8** — Given CSV files separated by `,` or by tab, dates written `2026-03-05`, and amounts written `1234.56` or `1234,56`, When each is imported, Then separators, dates and amounts are read correctly.
- **S-002/AC-9** — Given an Excel file that contains a macro, a formula cell and a link to an external file, When it is imported, Then nothing is executed, evaluated or fetched, and a cell whose text starts with `=` is treated as plain text. A formula cell shows the value the file stores for it, or is empty when the file stores none; the formula's own text is never shown or imported. A row whose mapped date or amount cell is empty for that reason is left out and reported with its reason, as in [[S-001-import-csv-and-see-totals-by-category]] AC-7. *(Clarified 2026-12-27.)*
- **SP-005/TC-1** — Given an archive that declares a small size and inflates past the limit, a sheet with a cell at the last possible row and column, deeply nested XML, and a file that makes the parser panic, When each is uploaded, Then the answer is `file_too_large` or `file_not_readable`, nothing is stored and `GET /api/health` still answers.
- **SP-005/TC-2** — Given every binary fixture in the repository, Then none carries an author, "last saved by", company or computer name (a test reads the document properties).

## Contracts and data

- `ImportPreview.file_kind` gains `xlsx`, `xls`; `ImportPreview.header_candidates`; `StatementUpload.header_row`; `column-names.pt-PT.json` gains the lists of debit and credit names; `ColumnMapping.amount_mode: debit_credit` with `debit_column`, `credit_column`; reject reason `debit_and_credit_both_filled`.
- Second adapter of `StatementReader` (spreadsheets, calamine). Settings for the new limits.

## Tasks

- [[T-015-spreadsheet-reader-with-measured-limits]] — dev-backend
- [[T-016-header-row-debit-credit-and-csv-format-detection]] — dev-backend
- [[T-017-import-screen-excel-header-row-and-amount-mode]] — dev-frontend

## Tests

- Unit: separator detection; number cell to cents; debit/credit rules; header candidates (at least three non-empty cells, digits masked, an invented account number above the header never present in the answer).
- Business: AC-1 (`.xlsx` built with rust_xlsxwriter; `.xls` from `tests/fixtures`), AC-2, AC-3, AC-8 (four synthetic files), AC-9 (workbook with a macro part, a formula cell and an external link; the test asserts no outbound connection is attempted and the `=` text arrives as text; formula cells with a stored value in the amount column are imported with that value; a formula cell without one in the date column and another in the amount column give rejected rows with their reasons; the formula text appears in no answer), TC-1, TC-2.
- UI: Excel upload, header-row choice and debit/credit mapping in three engines.
- Accessibility: axe on the changed step; the new controls by keyboard, with labels.

## Depends on

- SP-003: the import routes, the CSV reader, row parsing and the import screen this spec extends.

**Depends on real files (assumption A1).** The real exports that arrived on 2026-12-27 are CSV and are read by SP-003; this spec adds nothing they need. **Not seen in any real file:** an `.xls` or `.xlsx` export; whether amounts are number cells or text; whether debits are written as positive or negative; whether dates are date cells or text; whether the first worksheet is the right one; separate debit and credit columns; `,` or tab as separator. All fixtures are **synthetic** (`synthetic-*`), built in code where a library can write the format and hand-made otherwise (document properties removed), modelled on the layout features the stories describe.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-002/AC-9 copied again as clarified (formula cells; a row left without date or amount is reported with its reason); Behavior 3 states that rejection explicitly; the business test covers formula cells with and without a stored value; the "Blocked by open requirement point 6" note is withdrawn — the PO confirmed the working assumption. No contract or schema change. Task updated: T-015. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: moved to SP-003, because the owner's real CSV needs them — finding the header row below other lines, ignoring the lines above it, and the decimal convention per file with the decimal point. Stays here: Excel, choosing another header row (now from a list of candidate rows with digits masked, instead of the first 20 rows as they are, so that the account number is never shown), debit and credit columns, `,` and tab, `aaaa-mm-dd`. Added: the proposal of debit and credit columns; separator detection reuses the table detection. calamine is used **without** its `dates` feature, which would bring back the unmaintained `chrono`. Criterion S-002/AC-2 copied again as revised; the set of criteria is the same. Tasks updated: T-015, T-016, T-017. Design: [[0013-date-library-time-instead-of-chrono]], [[0014-text-encoding-and-table-found-by-content]]. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence, from 5 to 6, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.
