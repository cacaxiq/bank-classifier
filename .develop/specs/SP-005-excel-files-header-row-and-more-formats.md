---
id: SP-005
title: Excel files, header row, debit and credit columns, more CSV formats
type: feature
status: in progress
order: 21
wave: 14
depends_on: [SP-003, SP-004, SP-007, SP-011]
story: S-002
owners: [dev-backend, dev-frontend, infra]
priority: 3
estimate: L
change: C-023
version: 12
external:
date: 2026-12-26
---

# SP-005 Excel files, header row, debit and credit columns, more CSV formats

## Goal

Marta can upload what her bank offers: `.xlsx` or `.xls` as well as CSV, with separate "Débito" and "Crédito" columns, with `,` or tab as separator and with ISO dates, and can correct the header row the product found — and a hostile spreadsheet cannot run anything or take the product down by lying about its size.

## Scope

Included: the spreadsheet adapter of `StatementReader` with the measured limits of [[architecture]] §5.1; type decided from content; choosing another header row; `amount_mode: debit_credit` and its proposal; separator detection; date `aaaa-mm-dd`; the readings of cycle 03 that gave wrong or lost data, corrected; the changes to the import screen.

Already delivered by SP-003 and reused here: finding the header row and the lines outside the table, the proposed mapping, UTF-16, the decimal convention per file.

Not included: remembering a mapping, history (SP-007) and positive amounts as spending (SP-011), built before and extended here to the new columns; worksheets other than the first; PDF, OFX and other formats ([[prd]] §5).

Open requirement point 6 is **resolved** (PO, 2026-12-27 — see "Revisions" and [[plan]]): a formula cell gives its stored value, or is empty. This spec is no longer blocked.

## Behavior

Read [[architecture]] sections 5.1, 7.4 (SR-5, SR-7), 9.3 (R6, R7, R19), 10.1 and ADR [[0008-technology-stack]]. calamine is a 0.x library: read the installed source, do not trust memory.

**1. What the file is** (content, not extension): zip signature → `xlsx`; old-Office signature → `xls`; otherwise the steps of SP-003 Behavior 2 → `csv`. A zip that is not a workbook, any other binary, or a text whose first character is `<` (a web page or XML with the name of an Excel file): `422 file_type_not_accepted`.

**2. Spreadsheet limits — measured, not believed.** Before the parser sees an `.xlsx`, the adapter walks the archive with the `zip` crate: more than 1 000 entries → `413 file_too_large`; each entry is decompressed through a counting reader and the total stops at 100 MB uncompressed → `file_too_large`, whatever sizes the archive declares. Only the first worksheet that is visible is read. Rows (50 000), columns (100) and cell length (2 000) are enforced as cells are read, before any table of the declared range is allocated — use calamine's cell-by-cell reader, which 0.41.0 has for `.xlsx` (`worksheet_cells_reader`, read in its source on 2026-12-27). For `.xls` it has none: every sheet is loaded when the file is opened. There, `XlsOptions.max_cells` is set to 5 000 000 (50 000 rows of 100 columns): it is checked before each sheet is allocated and counts empty cells and all sheets, formulas too. Past it: `file_too_large`; the limits of rows, columns and length are checked on the sheet read. The parse runs on a blocking thread with a 20-second limit: past it the request fails with `422 file_not_readable`. A panic inside the parser is caught and becomes `file_not_readable`; the process keeps answering. The thread of the parse has a stack of a size written in the code, the same on every system, because the default is not. The limit of time is a setting, so that its test does not wait 20 seconds nor depend on the speed of the machine. The release profile must still say `panic = "unwind"` (a test reads the manifest). Memory exhaustion and stack overflow are not contained in the MVP (architecture §5.1): say so in the delivery notes if a test file reaches them. Measure and report the peak memory of a file at every limit, CSV and `.xlsx`: a CSV of 49 000 rejected rows took the process to 827 MB in cycle 03.

**3. Cells become text or values, never actions.** Macros are never loaded, formulas never calculated, external links never followed, nothing is fetched. A text cell is its text, including text that starts with `=`, `+`, `-` or `@`. A number cell used as an amount: its shortest round-trip decimal text is parsed by the amount parser; when it has more than two decimals it is rounded to cents only if it is within 0,000001 of a cent value, otherwise `amount_unreadable`. A date cell is its date (time of day dropped), read with calamine's own `ExcelDateTime::to_ymd_hms_milli`, which needs neither its `dates` feature nor `chrono`, also in a workbook that counts from 1904, as old ones made on a Mac do. Empty, boolean and error cells are empty text. **Formula cells:** the value stored in the file for the cell is used when there is one; without a stored value the cell is empty; the formula's own text is never shown or imported, and never evaluated. A row left without a date or an amount for that reason is rejected like any other unreadable row — `date_unreadable` or `amount_unreadable`, listed with its row number — and never dropped silently.

**4. Header row.** The table is found and the mapping proposed by the functions of SP-003 Behavior 4, over the cells of a spreadsheet as over the fields of a CSV. New here: the person can choose another row.
- The preview also returns `header_candidates`: up to 20 entries, each with its row number and its cells as text, for the candidate lines of SP-003 (at least three non-empty cells among the first 50 lines with content). **In these cells every digit is replaced by "•"**, and a line that looks like a movement or that has a cell with four or more digits (Behavior 4a) is not in the list; lines with one or two filled cells — where files keep the title, the holder, the account number and the balances — are not in the list at all, so S-001/AC-14 keeps holding.
- A preview request with `header_row` (a row number of that list; any other: `422 mapping_invalid`) uses that row instead of the one found, and proposes a mapping from its names if it can. `columns` come from the chosen row and `sample_rows` are the 10 data rows after it. Rows above it are ignored at import. The mapping carries `header_row`.

**4a. Header without known names.** Replaces the second half of "Header row" of SP-003 Behavior 4 (*the first candidate whose next line has the same number of fields*); a header with known names is found as before, first.
- A line *looks like a movement* when it has at least three non-empty fields, one of them a readable date and another a readable amount in either decimal convention.
- Among the first 50 lines with content, take the first that looks like a movement. The header is the line with content **right above it**, when it has at least three non-empty fields and no field with four or more digits. Otherwise: `422 header_missing`, and no text of the file in the answer. So a file without a header is refused instead of losing its first movement, and a line with an account number or a balance is never taken for the header.
- No line looks like a movement: `422 file_not_readable`.
- A `header_row` that points to a line that is not in `header_candidates`: `422 mapping_invalid`, as before.

**4b. Names that say more than the role.** Refines the comparison of header names of SP-003 Behavior 4. A date text whose parentheses hold the word `valor` matches no date name: `Data (valor)` is the value date. When two or more columns match the name that would be used for a role, as `Montante (USD)` and `Montante (EUR)` do, that role is ambiguous: the header is still found, but no mapping is proposed and the person chooses.

**4c. Rows whose columns moved.** Refines SP-003 Behavior 6. The *usual width* of a table is the larger of the number of fields of its header and the most common number of fields of its data rows (the smaller one in a tie). A row with more fields than that, **empty ones included**, is rejected with `amount_unreadable`, before any other check, and its value takes no part in the decimal convention; so is, as today, a row with text beyond the last column of the header. Files in which most rows end with extra separators stay accepted. **Since version 12 also left out:** a separator inside a value that moves the rest one column and still leaves a believable figure (`-1,20` read as `-1`, `-1,234.56` as `-1`, `LOJA; 12;-5,00` as `+12`). Two rules, row by row. *A cut amount, only when the separator is the comma:* a row is in doubt when its amount has no cents and the field beside it could be the rest of it (one or two digits, or three with or without cents). It is cleared only when the other rows always have two separate numbers there, one of them with a whole amount. *A cut description, with any separator, also when the amount has its cents:* a row is in doubt when it is longer than most and has one more amount further on, where most of the others have none. In doubt it is left out with `amount_unreadable`, and never stored. *Limits:* whole amounts always followed by a category number or a small balance of one to three digits are left out too, with their reason; so are the rows with a balance in a file that leaves out its empty last cells and has the balance in a few rows only; a description cut in the same way in every row, or in a file of one row, cannot be seen from the file. A spreadsheet cannot have moved rows; its reader gives each line without the empty cells at its end.

**5. Debit and credit columns.** `amount_mode: debit_credit` with `debit_column` and `credit_column` (different from each other and from the other two; otherwise `mapping_invalid`). A value only in the debit column is money out — its absolute value, negated; a value only in the credit column is money in. A zero counts as empty. Both filled: rejected with `debit_and_credit_both_filled`. Both empty or unreadable: `amount_unreadable`. The mapping is proposed in this mode when the header has a date and a description name, no amount name, and both a debit name (`debito`, `debitos`, `valor a debito`) and a credit name (`credito`, `creditos`, `valor a credito`). In such a header, a mapping in mode `signed` whose amount column is one of those two is refused with `422 debit_credit_columns`: it would read spending as money in and leave out the other half. The confirmation of SP-004 Behavior 9 applies to both modes. `positive_is_spending: true` with `debit_credit` is `mapping_invalid`, and the interface does not offer that option in this mode.

**5a. Remembered.** A mapping with debit and credit columns, or with a header row chosen by the person, is remembered as any other (SP-007 Behavior 1 to 3): the header is found again by its names, and `layout_changed` is true when "Débito" or "Crédito" is missing. The mapping in words shows "Débito" and "Crédito" in the place of "Montante".

**5b. Not remembered when no name is known.** A mapping none of whose names is one of the known names of its role (`column-names.pt-PT.json`) is used and not remembered, with the reason `column_name_like_data` of SP-007. Behavior 4a keeps lines with four or more digits from being the header; a line such as `Titular;<name of a person>;Euro` has none, and its words would be stored as names of columns and stay after the import is deleted. Accepted: a bank whose columns all have unknown names is mapped every time.

**6. More CSV formats.**
- Separator: the text is split with `;`, with tab and with `,`, in that order, outside quotes, and the table is looked for in each. The first one whose header has names for all the roles (SP-003 Behavior 4, debit and credit included) is used; when none has, the one whose header line splits into the most fields and gives the same count on most of the next 20 lines, ties in that order.
- Dates: `aaaa-mm-dd` is accepted as well.
- Amounts: the per-file convention of SP-003 Behavior 6 applies to whichever separator and to the values of both debit and credit columns together; nothing new is built, S-002/AC-8 is proved here.

**7. Screen "Importar".** The file field accepts `.csv`, `.xlsx`, `.xls` and is labelled "Ficheiro de extrato (CSV ou Excel)". Step *Colunas* gains "O cabeçalho não está certo?", which opens the list of candidate rows with their line numbers (the current one marked), under "Linha de cabeçalho"; digits are shown as "•"; choosing another row reloads the preview. Amount: a choice "Uma coluna de montante" / "Colunas separadas de débito e crédito"; the second shows "Coluna de débito" and "Coluna de crédito". New rejection reason in pt-PT: "Débito e crédito preenchidos na mesma linha". The file-error message now says "CSV ou Excel", and for `file_type_not_accepted` also: "Se o Excel abre este ficheiro, use «Guardar como», escolha «Livro do Excel (.xlsx)» e importe esse." New messages:
- `header_missing` — "Não encontrámos a linha com os nomes das colunas. Acrescente-a por cima do primeiro movimento, por exemplo Data;Descrição;Montante, e tente de novo."
- `debit_credit_columns` — "Este ficheiro tem os débitos e os créditos em colunas separadas. Escolha «Colunas separadas de débito e crédito»."
- When `readable_row_count` is 0, "Importar" is disabled, the sentence "Reconhecemos as colunas…" is not shown, and in its place: "Nenhuma linha pôde ser lida com estas colunas." followed by the most common reason — for dates, "As datas têm de estar como 05-03-2026, 05/03/2026 ou 2026-03-05."; for amounts, "Os montantes têm de estar como 1.234,56 ou 1234.56."; for descriptions, "A coluna da descrição está vazia."

## Acceptance criteria

- **S-002/AC-1** — Given an account exists, When Marta uploads an Excel file (`.xlsx` or `.xls`), Then it is read like a CSV: the first rows are shown, she maps the columns and the rows are imported as transactions.
- **S-002/AC-2** — Given a file whose first rows are a title, the account holder's name and blank lines before the header, When Marta uploads it, Then the product proposes the header row, she can indicate another one when it is not right, and the rows above it are ignored and their text is not shown. *(Revised 2026-12-27.)*
- **S-002/AC-3** — Given a file with separate "Débito" and "Crédito" columns instead of one amount column, When Marta maps both, Then a value in the debit column is imported as money out and a value in the credit column as money in.
- **S-002/AC-8** — Given CSV files separated by `,` or by tab, dates written `2026-03-05`, and amounts written `1234.56` or `1234,56`, When each is imported, Then separators, dates and amounts are read correctly.
- **S-002/AC-9** — Given an Excel file that contains a macro, a formula cell and a link to an external file, When it is imported, Then nothing is executed, evaluated or fetched, and a cell whose text starts with `=` is treated as plain text. A formula cell shows the value the file stores for it, or is empty when the file stores none; the formula's own text is never shown or imported. A row whose mapped date or amount cell is empty for that reason is left out and reported with its reason, as in [[S-001-import-csv-and-see-totals-by-category]] AC-7. *(Clarified 2026-12-27.)*
- **SP-005/TC-1** — Given an archive that declares a small size and inflates past the limit, a sheet with a cell at the last possible row and column, deeply nested XML, a file that makes the parser panic, and an `.xls` with cells far apart on several sheets, When each is uploaded, Then the answer is `file_too_large` or `file_not_readable`, nothing is stored and `GET /api/health` still answers.
- **SP-005/TC-2** — Given every binary fixture in the repository, Then none carries an author, "last saved by", company or computer name (a test reads the document properties).
- **SP-005/TC-3** — Given the header `Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo`, rows of six fields and the row `05-03-2026;05-03-2026;LOJA;12;-5.00;Débito;`, When the file is imported, Then that row is left out with `amount_unreadable` and no movement of 12,00 € exists; given the same table with an extra `;` at the end of every row, Then every row is imported.
- **SP-005/TC-4** — Given a file whose first line is `05-03-2026;CAFE;-1,20`, followed by two more such lines, When it is previewed, Then the answer is `header_missing` and nothing is imported; given the line `Quando;O quê;Quanto` above them, Then that is the header and the three movements are imported.
- **SP-005/TC-5** — Given the lines `EXTRATO;<invented account number>;EUR;;` and `Conta;0000MARCA;EUR;;`, a header of unknown names with five fields and movements, When the file is previewed, Then the header is the right one and neither the number nor `0000MARCA` is in the answer or in the log; given the same file without the header line, Then the answer is `header_missing`, without them.
- **SP-005/TC-6** — Given the header `Data (valor);Data (lançamento);Descrição;Montante`, Then the second column is proposed as the date; given `Data;Descrição;Montante (USD);Montante (EUR)`, Then the header is found and no mapping is proposed.
- **SP-005/TC-7** — Given the header `Data;Descrição;Débito;Crédito`, When "Débito" or "Crédito" is sent as the one amount column, Then the answer is `debit_credit_columns` and nothing is imported.
- **SP-005/TC-8** — Given a file with known column names in which no date can be read, When it is previewed, Then `readable_row_count` is 0, "Importar" is disabled and the message names the date formats, not the columns.
- **SP-005/TC-9** — Given an account whose last import used debit and credit columns below a header row she chose, When another file with the same columns is uploaded, with the header on another line, Then no mapping is asked and the signs are right; given a file without the column "Crédito", Then `layout_changed` is true and nothing is imported; given debit and credit columns with `positive_is_spending: true`, Then the answer is `mapping_invalid`.
- **SP-005/TC-10** — Given the line `Titular;<invented name>;Euro` right above the first movement, When she imports with it as the header and then deletes the import, Then the invented name was never in the store nor in the log, and the answer said that the columns are not kept; given the header `Data;Coisa;Quanto`, Then the mapping is remembered.
- **SP-005/TC-11** — Given a web page saved with the name `extrato.xls`, When it is uploaded, Then nothing is read and the message says how to save it as `.xlsx`; and the guide says the same, and that CSV is the format tried with real files.
- **SP-005/TC-12** — Given an `.xlsx` with 5 000 movements, When it is imported beside 20 000, Then it takes under 10 seconds; given one with 50 000 rows, Then it is read within the limit of time (both measured and reported, in the build that is delivered); given a workbook that counts its dates from 1904, Then the dates are those that Excel shows.

## Contracts and data

- Written by [[T-086-contract-of-cycle-10]] (SP-021), before this spec starts.
- `ImportPreview.readable_row_count`, of the whole file, present with `interpreted_rows`; problem codes `header_missing` and `debit_credit_columns` (422).
- `ImportPreview.file_kind` gains `xlsx`, `xls`; `ImportPreview.header_candidates`; `StatementUpload.header_row`; `column-names.pt-PT.json` gains the lists of debit and credit names; `ColumnMapping.amount_mode: debit_credit` with `debit_column`, `credit_column`; reject reason `debit_and_credit_both_filled`.
- Second adapter of `StatementReader` (spreadsheets, calamine). Settings for the new limits.

## Tasks

1. At the same time: [[T-051-header-and-rows-read-without-loss]] — dev-backend, after T-086 · [[T-015-spreadsheet-reader-with-measured-limits]] — another dev-backend, needs nothing · [[T-017-import-screen-excel-header-row-and-amount-mode]] — dev-frontend, after T-086
2. [[T-016-header-row-debit-credit-and-csv-format-detection]] — dev-backend
3. [[T-085-guide-for-excel-and-groups]] — infra

## Tests

- Unit: separator detection; number cell to cents; debit/credit rules; header candidates (at least three non-empty cells, digits masked, an invented account number above the header never present in the answer).
- Business: AC-1 (`.xlsx` built with rust_xlsxwriter; `.xls` from `tests/fixtures`), AC-2, AC-3, AC-8 (four synthetic files), AC-9 (workbook with a macro part, a formula cell and an external link; the test asserts no outbound connection is attempted and the `=` text arrives as text; formula cells with a stored value in the amount column are imported with that value; a formula cell without one in the date column and another in the amount column give rejected rows with their reasons; the formula text appears in no answer), TC-1 to TC-12.
- UI: Excel upload, header-row choice, debit/credit mapping, the messages of TC-4, TC-7 and TC-8, in three engines, on Linux and on the machines of [[SP-017-a-program-the-owner-can-open]]: a fixture is read as bytes, and no test counts on `/`, on the end of a line or on the speed of the machine.
- Accessibility: axe on the changed step, light and dark, 1280 and 320 px; the new controls by keyboard, with labels.

## Depends on

- SP-004: the confirmation of a file that is mostly money in, and the import screen as it leaves it.
- SP-007 and SP-011: the remembered mapping and the choice of sign, which must hold with the new columns.
- SP-003: the import routes, the CSV reader, row parsing and the import screen this spec extends.

**What is built on invented files, and what waits for a real one.**

| | What | Why |
|---|---|---|
| **Built now** | The readings that give wrong or lost data (4a, 4b, 4c, 5b) | They protect from a wrong figure in silence, whatever the bank; they are rules about our own reader |
| | `,`, tab, `aaaa-mm-dd` (6) | Asked by the PRD; a text says all there is to know, nothing is guessed |
| | "Débito" and "Crédito" (5), the header chosen by hand (4) | The person sees the reading and corrects it before importing |
| | `.xlsx` and `.xls` (1 to 3) | Asked by S-002/AC-1; the formats are of Microsoft and not of the bank, and Excel or LibreOffice write true ones |
| **Waits for a real file** | More names of columns than those of today and of Behavior 5 | A name nobody saw is a guess; without it the person chooses once |
| | Another worksheet than the first visible one, merged cells, tables side by side, a web page named `.xls` | Refused or seen in the preview; reading them would be guessing the habit of a bank |
| | Ready-made mappings for a bank | Out of the MVP ([[prd]] §5) |
| | "It works with the bank X" | Nobody says it, in the product or in the guide, before a file of that bank was read |

When a real file arrives and is not read: its structure goes to [[bank-export-formats]], as was done for the first bank, and a small spec corrects it.

**Depends on real files (assumption A1).** The real exports that arrived on 2026-12-27 are CSV and are read by SP-003; this spec adds nothing they need. **Not seen in any real file:** an `.xls` or `.xlsx` export; whether amounts are number cells or text; whether debits are written as positive or negative; whether dates are date cells or text; whether the first worksheet is the right one; separate debit and credit columns; `,` or tab as separator. All fixtures are **synthetic** (`synthetic-*`), built in code where a library can write the format and hand-made otherwise (document properties removed), modelled on the layout features the stories describe.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-002/AC-9 copied again as clarified (formula cells; a row left without date or amount is reported with its reason); Behavior 3 states that rejection explicitly; the business test covers formula cells with and without a stored value; the "Blocked by open requirement point 6" note is withdrawn — the PO confirmed the working assumption. No contract or schema change. Task updated: T-015. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: moved to SP-003, because the owner's real CSV needs them — finding the header row below other lines, ignoring the lines above it, and the decimal convention per file with the decimal point. Stays here: Excel, choosing another header row (now from a list of candidate rows with digits masked, instead of the first 20 rows as they are, so that the account number is never shown), debit and credit columns, `,` and tab, `aaaa-mm-dd`. Added: the proposal of debit and credit columns; separator detection reuses the table detection. calamine is used **without** its `dates` feature, which would bring back the unmaintained `chrono`. Criterion S-002/AC-2 copied again as revised; the set of criteria is the same. Tasks updated: T-015, T-016, T-017. Design: [[0013-date-library-time-instead-of-chrono]], [[0014-text-encoding-and-table-found-by-content]]. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence, from 5 to 6, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 5 — 2026-12-27.** What changed: four readings that gave wrong or lost data are corrected before the new formats are built on them — moved columns with an empty last cell (4c, TC-3), a file without a header (4a, TC-4), a line of account data taken for the header (4a, TC-5), `Data (valor)` and columns per currency (4b, TC-6); a "Débito" or "Crédito" column alone is refused when both exist (5, TC-7); a file with no readable row says why (7, TC-8). A CSV with `,` or tab, refused today with a message that asks for a CSV, is read by Behavior 6. Now depends on SP-004. Why: review suggestions 1 to 4, security C10 and its observation on memory, QA findings 3, 4, 7 and 8 of cycle 03. None happens with the exports of the owner's bank. Design: [[0014-text-encoding-and-table-found-by-content]], "Amendments". Tasks: T-051 new; T-015, T-016, T-017 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed: comes last (order 15, wave 9), after the card and the reports; depends on SP-007 and SP-011, and proves with its own columns what they built (5a, TC-9). Content otherwise the same; no story criterion changed. Why: nothing here is needed by the files of the owner, whose bank exports CSV; the readings it corrects do not happen with them. Tasks updated: T-016, T-017. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 7 — 2026-12-27.** What changed: only the place in the sequence (order 16, wave 10). It is still the last.

- **Version 8 — 2026-12-27.** What changed: only the place in the sequence (order 18): SP-017 and SP-018 come first ([[plan]]). Wave, dependencies and content are the same.

- **Version 9 — 2026-12-27.** What changed: order 19, wave 11, still the last; Behavior 5b and TC-10, the rest of security C10 and C16 of cycle 07 (names without digits). Low: it needs a wrong header and a choice of its columns, and it does not happen with the files of the owner. Tasks updated: T-051, T-016. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 10 — 2026-12-27.** What changed: order 20, wave 14 (cycle 10); what is built on invented files and what waits is written down, and nothing of the stories is left out; the limit for `.xls` comes from `XlsOptions.max_cells`, because calamine has no cell-by-cell reader for it (its source was read), so the blocker foreseen in Behavior 2 does not exist; a web page named `.xls` is refused with the way out; a hidden first sheet is not read. TC-11 new. The alternative, to refuse `.xls` until a real one is seen, would leave part of S-002/AC-1 undone. Tasks: T-085 new; T-015, T-016, T-017, T-051 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 11 — 2026-12-27.** What changed: ready to build. Order 21, in cycle 10, the last; the contract is written by T-086 instead of by T-051, so that the screen starts with the readings; the size of the stack and the limit of time do not depend on the system; dates counted from 1904; TC-12, because PRD §6 asks it of a file and not only of a CSV; both themes and the systems where the tests run. Where the open findings are closed: board 16 in 4c (TC-3), board 18 in 4a and 4b (TC-4, TC-6), board 20 and security C10 in 4a and 5b (TC-5, TC-10), board 22 in 4a and 5 (TC-4, TC-7). No story criterion changed. Tasks updated: T-015, T-016, T-017, T-051, T-085. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 12 — 2026-12-27.** What changed, from the findings of QA in cycle 10: before importing, the screen tells how many rows are left out, which and why (`rejected_row_count`, `rejected_rows`), and which sheet was read and how many others have content (`sheet`); the refusals of a file with a password and of a table on another sheet give an advice that works; amounts with a comma for thousands are read when the column proves it (see SP-003 Behavior 6). A comma file that would lose the cents is refused (4c, suggestion 3 of the review). A dated closing line that enters as a movement is accepted, in [[plan]].
