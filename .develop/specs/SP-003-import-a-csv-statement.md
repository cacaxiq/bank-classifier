---
id: SP-003
title: Import a CSV statement — preview, column mapping and import
type: feature
status: pending          # pending | in progress | accepted
order: 3
wave: 3
depends_on: [SP-002]
story: S-001
owners: [dev-backend, dev-frontend]
priority: 1
estimate: L
change:
version: 1
external:
date: 2026-12-26
---

# SP-003 Import a CSV statement — preview, column mapping and import

## Goal

Marta uploads a `;`-separated CSV file to her account, says which column is the date, the description and the amount, and the readable rows become transactions; unreadable rows and unreadable files are explained. The file is never kept.

## Scope

Included: `POST /imports/preview` and `POST /imports` for CSV separated by `;` with the header on the first row and one signed amount column; UTF-8 and Windows-1252; dates `dd-mm-aaaa` and `dd/mm/aaaa`; amounts with decimal comma; rejected rows; file errors; the import screen. Each imported transaction is placed in "Por categorizar" (the simplest form of the category assignment).

Not included: Excel, other separators, `aaaa-mm-dd`, decimal point, header on a later row, debit and credit columns (SP-005); categorizing by rules, the transaction list and totals (SP-004); remembering the mapping, duplicates, import history (SP-007); card accounts (SP-011).

## Behavior

Read [[architecture]] sections 1.3 (Importing), 3.1, 3.2 (`StatementUpload`, `ColumnMapping`, `ImportPreview`, `ImportResult`), 5.1, 7.4 (SR-2, SR-5, SR-8) and ADR [[0005-statement-file-read-in-memory-and-sent-twice]].

**1. Receiving the file.** Both routes take `multipart/form-data` with `account_id`, `file` and optionally `mapping` (JSON text of a `ColumnMapping`, at most 4 kB). Limits: whole request 10 MB + 64 kB, at most 4 parts, measured while receiving — over it, `413 file_too_large` and nothing is read further. The file is held in memory only and dropped when the request ends; it is never written to disk, not even to a temporary folder. `file_name` is reduced to its base name, control characters removed, cut at 255 characters. Unknown account: `404 not_found`.

**2. Deciding what the file is** (from content, not the extension). Bytes starting with the zip or the old-Office signature, or containing a NUL byte, or that are not text: `422 file_type_not_accepted` (Excel is accepted from SP-005). Empty file, or no row after the header: `422 file_not_readable`. More than 50 000 rows, more than 100 columns or a cell over 2 000 characters: `413 file_too_large`.

**3. Reading text.** A UTF-8 byte-order mark is removed. Valid UTF-8 is read as UTF-8; anything else as Windows-1252. Fields are separated by `;`; a field may be enclosed in double quotes, with `""` for a quote inside. Line ends `\n` or `\r\n`. Lines with no content are ignored and not counted. The first row is the header: column names are its texts, trimmed; an empty name becomes `Coluna N`; a repeated name gets ` (2)`, ` (3)`.

**4. Preview** (`POST /api/imports/preview`, stores nothing). Returns `file_kind: csv`, `header_row: 1`, `columns`, `sample_rows` (the first 10 data rows as text, exactly as in the file), `layout_changed: false`. When a `mapping` is sent and valid, also `interpreted_rows` for the same 10 rows: row number, movement date, description, amount in cents and direction — or the `reject_reason`.

**5. Mapping** accepted in this spec: `header_row: 1`, `date_column`, `description_column`, `amount_mode: signed`, `amount_column`, `positive_is_spending: false`. The three columns must exist in the header and be different: otherwise `422 mapping_invalid`. `POST /imports` without a mapping: `422 mapping_required`.

**6. Reading one row.**
- Date: `dd-mm-aaaa` or `dd/mm/aaaa`, four-digit year, a real calendar date. Otherwise the row is rejected with `date_unreadable`.
- Amount: surrounding spaces, a `€` sign and inner spaces are ignored; optional leading `-` or `+`; digits with `.` as thousands separator and `,` as decimal separator, at most two decimals (`-1.234,56` → -123456; `45,1` → 4510; `1500` → 150000). Anything else — empty, text, three decimals — is `amount_unreadable`. Parsing goes from text to integer cents with no floating point.
- Description: the cell text with surrounding white space removed, otherwise exactly as in the file. Empty: `description_missing`.
- The first failing check, in the order date, amount, description, gives the reason.

**7. Import** (`POST /api/imports`). Every data row is read as above. In one unit of work: the import record (account, file name, time from the `Clock` port, `added_count`, `skipped_count: 0`, `rejected_count`), one transaction per readable row (row number in the file, movement date, description, normalized description, amount in cents), and — through the `TransactionsImported` event, handled in the same unit of work — one category assignment per transaction: the owner's "Por categorizar" category with source `default`. Either all of it is stored or none. Rows equal to each other are all kept. When no row is readable nothing is stored: `422 no_readable_rows`. Answer `201` with the import, the mapping used and the rejected rows (row number, reason, the row's cells as text). Rejected rows are returned once and never stored. The mapping is not remembered yet (SP-007).

**8. Logs.** `import_previewed`, `import_stored`, `import_refused` with account id, import id, counts, duration and a cause code. Never a cell, a header text, the file name, the mapping or a library message: the errors of the `csv` and `encoding_rs` crates and of JSON parsing are mapped to codes in the adapter.

**9. Screen "Importar"** (navigation entry "Importar"; reached also from the home screen's "Importar ficheiro" action).
1. *Ficheiro*: select "Conta" (her accounts; preselected when there is one), file field "Ficheiro de extrato (CSV)", button "Continuar". The file stays in the browser's memory and is sent again at each step.
2. *Colunas*: a table with the header and the first 10 rows as in the file, and three selects — "Coluna da data", "Coluna da descrição", "Coluna do montante" — listing the file's columns. When the three are chosen the screen shows "Como vai ser lido": the same rows with Data (`dd/mm/aaaa`), Descrição, Montante (`1 234,56 €`), or the reason a row will be left out. Button "Importar".
3. *Resultado*: "N movimentos importados." and, when rows were rejected, "M linhas não foram importadas:" with a table — Linha, Motivo, Conteúdo — the reasons in pt-PT: "Data ilegível", "Montante ilegível", "Descrição em falta".

Messages by code: `file_too_large` — "O ficheiro tem mais de 10 MB ou demasiadas linhas. Exporte um período mais curto no seu banco e tente de novo."; `file_type_not_accepted` and `file_not_readable` — "Não foi possível ler este ficheiro como CSV. No seu banco, exporte os movimentos em formato CSV e tente de novo."; `no_readable_rows` — "Nenhuma linha pôde ser lida com estas colunas. Verifique a escolha das colunas."; `mapping_invalid` — "Escolha três colunas diferentes." Errors are shown next to the step, announced, and nothing is imported.

## Acceptance criteria

- **S-001/AC-2** — Given an account exists, When Marta uploads a CSV file separated by `;` with a header row, Then the product shows the first rows of the file and asks which column is the date, which is the description and which is the amount.
- **S-001/AC-3** — Given Marta has chosen the three columns, When she confirms, Then every row is imported as one transaction, with dates such as `05-03-2026` or `05/03/2026` read as 5 March 2026 and amounts such as `-1.234,56` read as minus one thousand two hundred thirty-four euros and fifty-six cents.
- **S-001/AC-7** — Given a file where some rows have an unreadable date or amount (for example a "Saldo final" footer row), When it is imported, Then the readable rows are imported, the others are not, and Marta is told how many rows were left out and sees them with the reason for each.
- **S-001/AC-8** — Given a file that is not a readable CSV (for example an image renamed to `.csv`) or is larger than the size limit, When Marta uploads it, Then nothing is imported and a message in pt-PT says what is wrong and what to do.
- **S-001/AC-9** — Given a file saved in Windows-1252 encoding with the description "FARMÁCIA SÃO JOÃO", When it is imported, Then the description is shown with its accents intact.
- **S-001/AC-11** — Given an import has finished, When the product's storage and temporary folders are inspected, Then no copy of the uploaded file exists, and the logs contain no description, amount or name from the file.
- **SP-003/TC-1** — Given an import whose storing fails half-way (provoked), Then no import, transaction or assignment of it exists.
- **SP-003/TC-2** — Given a valid file, a file with rejected rows, an unreadable file and an invalid `mapping`, When standard output and standard error are captured, Then no byte sequence of a cell, the file name or the account name appears (architecture §5, F3).

## Contracts and data

- Adds `previewStatementFile`, `importStatementFile` and the schemas `StatementUpload`, `ColumnMapping`, `ImportPreview`, `ImportResult`, `Import`; error codes `file_too_large`, `file_not_readable`, `file_type_not_accepted`, `mapping_required`, `mapping_invalid`, `no_readable_rows`.
- Writes `imports`, `transactions`, `category_assignments`. Event `TransactionsImported` (architecture §3.3).
- Port `StatementReader` (bytes → rows of text cells) with its first adapter, CSV.

## Tasks

- [[T-009-csv-reader-and-row-parsing]] — dev-backend
- [[T-010-preview-and-import-use-cases-and-api]] — dev-backend
- [[T-011-import-screen-file-columns-result]] — dev-frontend

## Tests

- Unit: date parsing; amount parsing (table of accepted and refused texts); encoding choice; CSV fields with quotes; header naming; file-name cleaning.
- Business, one per criterion, with **synthetic** files built by the test: AC-2, AC-3, AC-7 (a "Saldo final" footer row and a row with text in the amount), AC-8 (PNG bytes named `.csv`; a file over the limit), AC-9 (Windows-1252 bytes), AC-11 (data folder and system temporary folder listed before and after; captured output), TC-1, TC-2.
- UI: the three steps in three engines with a synthetic file; each error message; AC-9 seen on the result.
- Accessibility: axe on each step; keyboard-only import; tables with captions and header cells; errors announced.

## Depends on

- SP-002: accounts, the store and its schema, "Por categorizar", the shell and components.

**Depends on real files (assumption A1) — to be revisited when the user's files arrive.** No real export has been seen. Assumed and possibly wrong: that the header is the first row; that one row is one transaction; the header texts; `;` as separator; where the sign of the amount is written; that footer rows fail the date or amount check; the encoding. Fixtures are synthetic, named `synthetic-*.csv`, with invented values that cannot be real, and follow the layout features [[prd]] §6 and the stories describe for Portuguese banks; none claims to be a particular bank's format. When real files arrive the architect compares their **structure** (never their rows) with this spec and revises it; the files stay outside the repository (`BANK_CLASSIFIER_SAMPLES_DIR`).

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
