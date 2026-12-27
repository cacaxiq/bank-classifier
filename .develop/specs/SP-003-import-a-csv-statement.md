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
version: 2
external:
date: 2026-12-26
---

# SP-003 Import a CSV statement — preview, column mapping and import

## Goal

Marta uploads the CSV file her bank gives her, exactly as it was exported. The product finds the table inside it, proposes which column is the date, the description and the amount, shows how the rows will be read, and turns the readable rows into transactions; unreadable rows and unreadable files are explained. The file is never kept.

## Scope

Included: `POST /imports/preview` and `POST /imports` for CSV separated by `;` with one signed amount column; UTF-8, Windows-1252 and UTF-16 with or without a byte-order mark; finding the header row below the account data, ignoring the lines outside the table; proposing the mapping from the header names; dates `dd-mm-aaaa` and `dd/mm/aaaa`; amounts with decimal comma or decimal point; rejected rows; file errors; the import screen. Each imported transaction is placed in "Por categorizar" (the simplest form of the category assignment).

Not included: Excel, other separators, `aaaa-mm-dd`, choosing another header row by hand, debit and credit columns (SP-005); categorizing by rules, the transaction list and totals (SP-004); remembering the mapping, duplicates, import history (SP-007); card accounts and files whose positive amounts are spending (SP-011).

## Behavior

Read [[architecture]] sections 1.3 (Importing), 3.1, 3.2 (`StatementUpload`, `ColumnMapping`, `ImportPreview`, `ImportResult`), 5.1, 7.4 (SR-2, SR-5, SR-8) and ADRs [[0005-statement-file-read-in-memory-and-sent-twice]], [[0014-text-encoding-and-table-found-by-content]]. The structure of the real files is in [[bank-export-formats]].

**1. Receiving the file.** Both routes take `multipart/form-data` with `account_id`, `file` and optionally `mapping` (JSON text of a `ColumnMapping`, at most 4 kB). Limits: whole request 10 MB + 64 kB, at most 4 parts, measured while receiving — over it, `413 file_too_large` and nothing is read further. The file is held in memory only and dropped when the request ends; it is never written to disk, not even to a temporary folder. `file_name` is reduced to its base name, control characters removed, cut at 255 characters. Unknown account: `404 not_found`.

**2. From bytes to text** (pure function; decided from content, never from the extension or a setting). In this order:
1. Empty file: `422 file_not_readable`. Zip or old-Office signature: `422 file_type_not_accepted` (Excel is accepted from SP-005).
2. A byte-order mark decides and is removed: `EF BB BF` UTF-8, `FF FE` UTF-16 little endian, `FE FF` UTF-16 big endian.
3. No mark and **no zero byte** anywhere: UTF-8 when all the bytes are valid UTF-8, otherwise Windows-1252. **UTF-16 is never considered here.**
4. No mark and at least one zero byte: UTF-8 and Windows-1252 are never considered. The number of bytes must be even. Count the zero bytes at odd positions (counting from 0) and at even positions, over the whole file: little endian when at least half of the byte pairs have the zero at the odd position and at most 1% have one at the even position; big endian when it is the reverse. Anything else is not text.
5. Decoding UTF-16 is strict: an unpaired surrogate means it is not text. After decoding by any route, a control character other than tab, carriage return and line feed (U+0000 included) means it is not text. Not text: `422 file_type_not_accepted`.

Why it is safe: a text file in UTF-8 or Windows-1252 never contains a zero byte, and a CSV in UTF-16 always does — its separators, digits and line ends each have one. So step 3 cannot see a UTF-16 file and step 4 cannot see the other two. Checked by script on the real files, as they are and re-encoded in all seven forms (UTF-16 LE and BE and UTF-8, each with and without a mark, and Windows-1252): the same text every time; 3 000 random binary inputs with zero bytes: none accepted.

**3. From text to lines.** Fields are separated by `;`; a field may be enclosed in double quotes, with `""` for a quote inside. Line ends `\n` or `\r\n`. Every field is trimmed. A line with no content in any field is ignored and not counted. **Row numbers are the line numbers of the file**, blank lines included, as a text editor shows them. More than 50 000 lines, more than 100 fields in a line or a field over 2 000 characters: `413 file_too_large`.

**4. Finding the table and proposing the mapping** (pure functions over lines of fields, so SP-005 reuses them for spreadsheets).
- *Candidates:* among the first 50 lines with content, those with at least three non-empty fields. A line of account data ("Saldo inicial: ; 0.00") has one or two and is never a candidate.
- *Known names:* the data file `backend/app/starting_data/column-names.pt-PT.json` lists, per role and in order of preference, the normalized header names it knows. Date: `data lancamento`, `data de lancamento`, `data do lancamento`, `data movimento`, `data do movimento`, `data mov`, `data operacao`, `data da operacao`, `data transacao`, `data da transacao`, `data`. Description: `descricao`, `descricao do movimento`, `descritivo`, `designacao`. Amount: `montante`, `valor`, `importancia`, `valor do movimento`. A header text matches a name when it is **equal** to it after `normalize` and after removing a final `.` or `:` and a final text in parentheses such as "(EUR)". `Data valor` is in no list: the value date is never proposed ([[prd]] A6).
- *Header row:* the first candidate that has a name for all three roles; without one, the first candidate whose next line with content has the same number of fields. None: `422 file_not_readable`.
- *Proposed mapping:* when all three roles are found, the first name of each list that is present, with `amount_mode: signed` and `positive_is_spending: false`. When any role is missing nothing is proposed and the person chooses the three.
- *Columns:* the header texts, trimmed; an empty one becomes `Coluna N`; a repeated one gets ` (2)`, ` (3)`. Columns not in the mapping (a value date, `Tipo`, `Saldo`, `Rede`) are not used.
- *Lines outside the table:* every line above the header; and, after the last line that has at least two non-empty fields, every line with a single non-empty field (a footer sentence). They are ignored: only their **number** leaves the reader. Every other line below the header is a data row — a "Saldo final" line with its amount in the amount column included, which is then rejected with its reason. No data row: `422 file_not_readable`.

**4a. Preview** (`POST /api/imports/preview`, stores nothing). Returns `file_kind: csv`, `header_row` (the line number found, 13 in the checking-account export, 11 in the card's), `columns`, `sample_rows` (the first 10 data rows as text), `ignored_line_count` (lines with content outside the table), `layout_changed: false`, `proposed_mapping` when there is one, and `interpreted_rows` for the same 10 rows when a mapping applies — the one sent, otherwise the proposed one: row number, movement date, description, amount in cents and direction, or the `reject_reason`.

**5. Mapping** accepted in this spec: `header_row` (a candidate line of Behavior 4), `date_column`, `description_column`, `amount_mode: signed`, `amount_column`, `positive_is_spending: false`. The three columns must exist in that header and be different: otherwise `422 mapping_invalid`. `POST /imports` without a mapping: `422 mapping_required`.

**6. Reading one row.**
- Date: `dd-mm-aaaa` or `dd/mm/aaaa`, four-digit year, a real calendar date. Otherwise the row is rejected with `date_unreadable`.
- Amount: surrounding spaces, a `€` sign and inner spaces are ignored; optional leading `-` or `+`. The decimal convention is decided **once per file** from all the values of the amount column: if any value that is otherwise only digits, points and sign has a comma, the comma is the decimal separator and points are thousands separators, accepted only in groups of three digits; otherwise the point is the decimal separator and there is no thousands separator. At most two decimals. With a comma in the file: `-1.234,56` → -123456, `45,1` → 4510, `1500` → 150000, `12.34` is refused. Without: `-1234.56` → -123456, `45.1` → 4510, `1.500` is refused (three decimals) rather than guessed. Anything else — empty, text — is `amount_unreadable`. Parsing goes from text to integer cents with no floating point.
- Description: the cell text with surrounding white space removed and every run of white space inside reduced to one space; case and accents as in the file. Empty: `description_missing`.
- A row with fewer fields than the header has its missing fields empty; a row with more non-empty fields than the header (an unquoted `;` inside a text) is rejected with `amount_unreadable`, because its columns cannot be trusted.
- The first failing check, in the order date, amount, description, gives the reason.

**7. Import** (`POST /api/imports`). Every data row is read as above. In one unit of work: the import record (account, file name, time from the `Clock` port, `added_count`, `skipped_count: 0`, `rejected_count`), one transaction per readable row (row number in the file, movement date, description, normalized description, amount in cents), and — through the `TransactionsImported` event, handled in the same unit of work — one category assignment per transaction: the owner's "Por categorizar" category with source `default`. Either all of it is stored or none. Rows equal to each other are all kept. When no row is readable nothing is stored: `422 no_readable_rows`. Answer `201` with the import, the mapping used and the rejected rows (row number, reason, the row's cells as text). Nothing of the columns that are not mapped is stored — **the row balance is not stored** — nor anything of the lines outside the table. Rejected rows are returned once and never stored. The mapping is not remembered yet (SP-007).

**7a. What is never shown, stored or logged** (S-001/AC-14). The lines above the header hold the account number and the balances. The reader drops them: they are in no answer of the API, no table, no log line and no error. The balance of each row is seen only as a column of the raw table of the step *Colunas*, which shows the person her own rows as the file has them; it is not in `interpreted_rows`, not stored and not logged, and nothing uses it ([[0012-duplicates-by-count-without-the-row-balance]]).

**8. Logs.** `import_previewed`, `import_stored`, `import_refused` with account id, import id, counts, duration and a cause code. Never a cell, a header text, the file name, the mapping or a library message: the errors of the `csv` and `encoding_rs` crates and of JSON parsing are mapped to codes in the adapter.

**9. Screen "Importar"** (navigation entry "Importar"; reached also from the home screen's "Importar ficheiro" action).
1. *Ficheiro*: select "Conta" (her accounts; preselected when there is one), file field "Ficheiro de extrato (CSV)", button "Continuar". The file stays in the browser's memory and is sent again at each step.
2. *Colunas*: a table with the header and the first 10 rows as in the file, and three selects — "Coluna da data", "Coluna da descrição", "Coluna do montante" — listing the file's columns. With a proposed mapping the three are already chosen, under the sentence "Reconhecemos as colunas deste ficheiro. Confirme ou altere antes de importar.", and "Importar" can be used at once; without one they start empty and the sentence is "Indique as colunas do ficheiro." When lines were ignored: "A tabela começa na linha N. M linhas fora da tabela (dados da conta e rodapé) foram ignoradas e não são guardadas." — the number only, never their text. When the three are chosen the screen shows "Como vai ser lido": the same rows with Data (`dd/mm/aaaa`), Descrição, Montante (`1 234,56 €`), or the reason a row will be left out. Button "Importar".
3. *Resultado*: "N movimentos importados." and, when rows were rejected, "M linhas não foram importadas:" with a table — Linha, Motivo, Conteúdo — the reasons in pt-PT: "Data ilegível", "Montante ilegível", "Descrição em falta".

Messages by code: `file_too_large` — "O ficheiro tem mais de 10 MB ou demasiadas linhas. Exporte um período mais curto no seu banco e tente de novo."; `file_type_not_accepted` and `file_not_readable` — "Não foi possível ler este ficheiro como CSV. No seu banco, exporte os movimentos em formato CSV e tente de novo."; `no_readable_rows` — "Nenhuma linha pôde ser lida com estas colunas. Verifique a escolha das colunas."; `mapping_invalid` — "Escolha três colunas diferentes." Errors are shown next to the step, announced, and nothing is imported.

## Acceptance criteria

- **S-001/AC-2** — Given an account exists, When Marta uploads a CSV file separated by `;` with a header row, Then the product shows the first rows of the file and asks which column is the date, which is the description and which is the amount.
- **S-001/AC-3** — Given Marta has chosen the three columns, When she confirms, Then every row is imported as one transaction, with dates such as `05-03-2026` or `05/03/2026` read as 5 March 2026 and amounts such as `-1.234,56` read as minus one thousand two hundred thirty-four euros and fifty-six cents.
- **S-001/AC-7** — Given a file where some rows have an unreadable date or amount (for example a "Saldo final" footer row), When it is imported, Then the readable rows are imported, the others are not, and Marta is told how many rows were left out and sees them with the reason for each. A line outside the table — above the header, or after the last row with text in one field only — is ignored and is not counted as left out. *(Clarified 2026-12-27.)*
- **S-001/AC-8** — Given a file that is not a readable CSV (for example an image renamed to `.csv`) or is larger than the size limit, When Marta uploads it, Then nothing is imported and a message in pt-PT says what is wrong and what to do.
- **S-001/AC-9** — Given a file saved in Windows-1252 encoding with the description "FARMÁCIA SÃO JOÃO", When it is imported, Then the description is shown with its accents intact.
- **S-001/AC-11** — Given an import has finished, When the product's storage and temporary folders are inspected, Then no copy of the uploaded file exists, and the logs contain no description, amount or name from the file.
- **S-001/AC-12** — Given a bank export saved as UTF-16 without a byte-order mark, with twelve lines of account data above the header `Data lançamento;Data valor;Descrição;Montante;Tipo;Saldo`, dates such as `05-03-2026`, amounts such as `-1234.56`, descriptions with trailing or repeated spaces, and a sentence after the last row, When Marta uploads it and confirms, Then the header is found without her indicating it, every row of the table is imported once with its date, amount, accents and a description without the extra spaces, and the lines above and below the table are ignored. *(Added 2026-12-27.)*
- **S-001/AC-13** — Given a file whose header names are recognised (for example `Data lançamento`, `Descrição` and `Montante`), When Marta uploads it, Then the date, description and amount columns are already chosen, she sees how the first rows will be read and can import at once, and she can change any of the three choices before importing. *(Added 2026-12-27.)*
- **S-001/AC-14** — Given a file whose lines above the header hold the account number and the account's balances, When it is previewed and imported, Then none of those lines is shown, stored or logged, and the balance of each row is not stored or logged. *(Added 2026-12-27.)*
- **SP-003/TC-1** — Given an import whose storing fails half-way (provoked), Then no import, transaction or assignment of it exists.
- **SP-003/TC-3** — Given the same synthetic statement written in UTF-8, UTF-16 little endian and UTF-16 big endian, each with and without a byte-order mark, and in Windows-1252, When each is previewed, Then the seven answers are equal; and given a PNG, a UTF-16 text cut to an odd number of bytes and a UTF-16 text whose byte order is mixed, Then each is refused with `file_type_not_accepted`.
- **SP-003/TC-4** — Given a synthetic file with the structure of the real credit card export (UTF-16 without a mark, ten lines above the header `Data de lançamento ;Data valor;Descrição;Rede;Montante`), When it is previewed, Then the header is found on line 11 and the three columns are proposed.
- **SP-003/TC-2** — Given a valid file, a file with rejected rows, an unreadable file and an invalid `mapping`, When standard output and standard error are captured, Then no byte sequence of a cell, the file name or the account name appears (architecture §5, F3).

## Contracts and data

- Adds `previewStatementFile`, `importStatementFile` and the schemas `StatementUpload`, `ColumnMapping`, `ImportPreview` (with `proposed_mapping` and `ignored_line_count`), `ImportResult`, `Import`; error codes `file_too_large`, `file_not_readable`, `file_type_not_accepted`, `mapping_required`, `mapping_invalid`, `no_readable_rows`.
- Writes `imports`, `transactions`, `category_assignments`. Event `TransactionsImported` (architecture §3.3).
- Port `StatementReader` (bytes → lines of text fields, each with its line number) with its first adapter, CSV. The adapter is the only code that sees the lines outside the table together with the function that finds the table.
- Data file `column-names.pt-PT.json` (embedded, read-only; not copied to the owner).

## Tasks

- [[T-009-csv-reader-and-row-parsing]] — dev-backend
- [[T-037-table-detection-and-mapping-proposal]] — dev-backend
- [[T-010-preview-and-import-use-cases-and-api]] — dev-backend
- [[T-011-import-screen-file-columns-result]] — dev-frontend

## Tests

- Unit: date parsing; amount parsing (table of accepted and refused texts, both decimal conventions); encoding choice (TC-3, plus a property test: any text without control characters, encoded in UTF-8 or Windows-1252, is never read as UTF-16); CSV fields with quotes; finding the header (recognised, not recognised, none) and the lines outside the table; proposal by name; header naming; file-name cleaning.
- Business, one per criterion, with **synthetic** files built by the test: AC-2, AC-3, AC-7 (a "Saldo final" footer row and a row with text in the amount), AC-8 (PNG bytes named `.csv`; a file over the limit), AC-9 (Windows-1252 bytes), AC-12, AC-13 (accepted as proposed; one choice changed), AC-14 (an invented account number and balances above the header, searched for in every answer, in the bytes of the store file and in the captured output; the row balances searched for in the store and the output), AC-11 (data folder and system temporary folder listed before and after; captured output), TC-1 to TC-4.
- **Optional, real files:** one business test, `real_samples`, that does nothing but print "skipped: BANK_CLASSIFIER_SAMPLES_DIR not set" when the variable is not set. When it is set it reads every `.csv` of that folder through the product's own reader and API, with a temporary store, and asserts for each file: a mapping is proposed; every data row is readable (added = data rows, rejected = 0); and, when the table has a column `Saldo`, that for every pair of neighbouring rows the newer balance equals the older balance plus the newer amount — which proves that no row was lost, repeated or misread. Its messages carry only the position of the file in the folder (1, 2 …), line numbers and counts: it uses plain boolean assertions, never one that prints the compared values, and prints no file name. It is not needed for acceptance on a machine without the files, and `pipeline` reports whether it ran. SP-007 and SP-011 add to it.
- UI: the three steps in three engines with a synthetic file of the real structure (columns proposed, one click to import) and with one whose names are not recognised; each error message; AC-9 seen on the result.
- Accessibility: axe on each step; keyboard-only import; tables with captions and header cells; errors announced.

## Depends on

- SP-002: accounts, the store and its schema, "Por categorizar", the shell and components.

**Real files (assumption A1) — checked on 2026-12-27.** The behavior above was run as a script over five real exports of one bank (four of a checking account, one of a credit card): the header, the lines outside the table and the number of data rows were found correctly in all, and every date and amount was readable. Fixtures stay **synthetic**: they reproduce the structure of [[bank-export-formats]] — lines above the header, header texts, column order, encoding, line ends, trailing and repeated spaces, footer sentence — with invented values that cannot be real (account number `00000000000`). UTF-16 fixtures are built in code by the tests, never committed as files, because the secret scan cannot read them. The real files stay outside the repository (`BANK_CLASSIFIER_SAMPLES_DIR`). Not seen: other banks, a file without a header row, a header with names outside the lists — the person maps those by hand.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: the spec now reads the real exports. Brought from SP-005: the header found below other lines, the decimal convention per file (decimal point included). New: UTF-16 with and without a mark, with a rule that cannot confuse it with the other encodings; lines outside the table ignored and never shown; the mapping proposed from the header names; repeated spaces inside a description collapsed; the row balance not stored. Criteria: S-001/AC-7 clarified; S-001/AC-12, AC-13, AC-14 and SP-003/TC-3, TC-4 added. Task T-037 added; T-009, T-010, T-011 updated. Why: version 1 read only a header on the first line in UTF-8 or Windows-1252 and would have refused the owner's file. Design: [[0014-text-encoding-and-table-found-by-content]], [[0012-duplicates-by-count-without-the-row-balance]], [[architecture]] revision 5. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.
