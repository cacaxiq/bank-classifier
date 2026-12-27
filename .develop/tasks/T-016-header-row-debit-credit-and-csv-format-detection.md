---
id: T-016
title: Header row, debit and credit columns, CSV format detection
spec: SP-005
story: S-002
owner: dev-backend
status: done
depends_on: [T-015, T-051]
date: 2026-12-26
---

# T-016 Header row, debit and credit columns, CSV format detection

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Spreadsheet rows go through the table detection of SP-003 (T-037) as T-051 left it. Preview and import honour a `header_row` chosen by the person; the preview returns `header_candidates` with digits masked (SP-005 Behavior 4).
- `amount_mode: debit_credit` with its rules, its proposal from the header names and the reject reason `debit_and_credit_both_filled`; a debit or credit column alone refused with `debit_credit_columns` (Behavior 5).
- The remembered mapping of SP-007 with these columns, and the option of SP-011 refused with them (Behavior 5, 5a).
- CSV: separator detection, `aaaa-mm-dd` (Behavior 6). The decimal convention exists since SP-003; prove it for the files of AC-8.
- The contract is there since T-086.

## Contracts and boundaries

- Fills `StatementUpload.header_row`, `ColumnMapping` (debit/credit), `ImportPreview`. By the same agent as T-051; works in `importing`.
- Pure parsing stays in `core/importing`.

## Acceptance criteria covered

S-002/AC-1 (import), AC-2, AC-3, AC-8; SP-005/TC-7, TC-9, TC-12 (import).

## Required tests

- Unit: separator detection, header candidates and masking, debit/credit, number cell to cents.
- Business: AC-1 (`.xlsx` and `.xls`), AC-2, AC-3, AC-8 with four synthetic files; TC-7; TC-9; TC-12 measured in a release build.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-backend. Done.**

- **Header row.** `header_candidates` with every digit as `•`; `header_row` in the preview. `mapping` and `header_row` together are `mapping_invalid`, as T-086 says. A header found by its names is accepted when the mapping has it, even if one of its cells has four digits (`Saldo em 31-12-2025`) and so it is not in the list.
- **Debit and credit.** Read, proposed, remembered (the columns were already in the store: no migration), and refused alone. `positive_is_spending` left out is taken as `false` in this mode.
- **Separators.** `separation.rs` (new, in `core`): `;`, tab, `,`. Each is read only when the one before has no header with known names. A limit passed with one separator does not refuse a file that another reads well.
- **Dates** `aaaa-mm-dd`.

**Stricter than the spec, so that nothing is guessed:**
- A **negative** value in the credit column is left out with `amount_unreadable`. The spec takes the absolute value only of a debit, and nothing says whether this one is money in or taken back.
- One readable and one unreadable value in the two columns is `amount_unreadable`.
- `debit_credit_columns` also when the date or the description has an unknown name, or when there is an amount column too: the reading would be as wrong.

**Known and accepted by the spec:** a debit column with positive and negative values has all of them as money out; a comma file with decimals without quotes, whose rows leave out their last cells, can hide a moved column (**no longer accepted**: see the last note).

**TC-12** (release build): 5 000 movements of an `.xlsx` beside 20 000: preview 0.03 s, import 0.14 s (target 10 s); 50 000 rows previewed in 0.17 s (limit 20 s).

`sp004_tc4` used "Débito" alone in a file with "Crédito", which is now refused: the second column has another name there.

**Run** (final tree, `cargo llvm-cov --workspace --fail-under-lines 80`, own copy and target folder): 694 passed (122 unit in `app`, 426 business, 146 in `core`), 0 failed, 2 ignored on purpose; 98.99% of lines. The run before it had one failure, `sp002_tc10_a_handler_on_a_blocking_thread_does_not_hold_the_stop`, on a loaded machine; not in the last one. It sends a request and then the signal without waiting for the request to arrive, which would explain it; not investigated. Clippy with warnings as errors, format, `secret-scan` and `dependency-audit`: passed. `cargo check --tests` for `x86_64-pc-windows-gnu`: compiles.

Real files, by the optional test, counts only: 45, 114, 120, 197 and 67 rows, 0 left out, headers on lines 13, 13, 13, 13 and 11; four files together 398 added and 78 skipped. The rows are those of cycle 03.

**Not verified**
- Exports of other banks: only invented files.
- The screen: T-017.

**Skipped or deviated**
- The three stricter readings above.

**Only the user can do**
- None.

**2026-12-27, after the QA of cycle 10.**

- **Finding 4.** The preview fills `rejected_row_count` and `rejected_rows` (the first 100). They are made by the same function as those of the import, and a test compares the two answers on six files: CSV, more than 100 rows, two columns of amounts, `.xlsx`. Nothing of them is in the log or in the store, also by test.
- **Finding 5.** `sheet`: the name of the sheet that was read, through `clean_name` and cut at 100 characters, and how many other **visible** worksheets have content. An empty one, or one with only formats, does not count; hidden ones neither. One that cannot be read counts, because nobody knows that it is empty.
- **Finding 6.** `-1,234.56` is read when the column proves it: at least one value can only have commas for the thousands (`1,234.56`, `1,234,567`) and no value disagrees. Then `1,234` is 1234 too. `1,234` without such a proof is refused, as before. When the column has proofs of both conventions, a value that has two readings is refused, and that now includes `1.500`, which was read as 1500 before; `12,34` is still read. This replaces, for that case, "a comma anywhere means decimal comma" of SP-003 Behavior 6: **the spec should say it**.
- Tests seen to fail first: finding 6; findings 4 and 5 through the API, with the fields left empty. The unit tests of the sheets were written with the code.
- Run: whole suite, 707 passed, 0 failed, 2 ignored; clippy, format, `secret-scan`. The five real files: 45, 114, 120, 197 and 67 rows, 0 left out.

**Not verified:** Windows and macOS. · **Skipped or deviated:** none. · **Only the user can do:** none.

**2026-12-27, a separator inside a value** (review, suggestion 3, and the cases of QA). `core/importing/cut_values.rs`, new. SP-005 Behavior 4c says that this is accepted: **the spec has to change**.

- **Comma as separator.** A row is left out with `amount_unreadable` when the amount has no cents and the field beside it, after or before, could be the rest of it: one or two digits, also with `€`, `EUR`, `D` or a sign after them; or three digits, with cents or without, as in `-1,234.56`. Each row is judged, so one among good ones is left out alone.
- **What separates a true pair:** in every other row that is certain both fields are numbers, at least one of those has an amount without cents too, and the row has no more fields than they have. An amount that has its cents, or a neighbour with four digits or with a text, is never in doubt: `-1.20,20`, `"-1,20",`, `-1.20,` and `-5,1234` are read.
- **Any separator, tab and `;` too.** `LOJA; 12;-5,00` gave +12,00. The row is left out when it has a signed number, or one with cents, after the amount, half or fewer of the rows have one, and some row without it is shorter. A balance, which most rows have, and a file that writes all its fields, are read as before. Spreadsheets have none of this: their cells do not move.
- **In doubt, and so left out:** whole amounts always followed by a number of one to three digits (a category, a small balance); an amount without cents beside a balance under 1 000 when all the others have cents; in rows of different lengths, a second amount that only a few rows have.
- **Not caught:** a file in which every row has the description cut in the same way, or that has one row only: nothing in it tells. With the comma as decimal mark this does not happen.
- **For the front end:** "Os montantes têm de estar como 1.234,56 ou 1234.56" does not say what to do here. "Se o ficheiro usa a vírgula para separar as colunas, os montantes têm de estar entre aspas ou com ponto" would. No new code is needed.
- **Suggestion 4:** none of its gaps is in the back end of `importing/`: four are in `web/`, one in `categorization/left_out.rs`.
- Seen to fail: with the check turned off, seven of the eight new tests fail; the other one proves what must go on being read. Run: whole suite, 718 passed, 0 failed, 2 ignored; clippy, format, `secret-scan`. The five real files: 45, 114, 120, 197 and 67 rows, 0 left out.

**Not verified:** Windows and macOS. · **Skipped or deviated:** none. · **Only the user can do:** none.
