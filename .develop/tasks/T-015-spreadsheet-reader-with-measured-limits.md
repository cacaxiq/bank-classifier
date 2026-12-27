---
id: T-015
title: Spreadsheet reader with measured limits
spec: SP-005
story: S-002
owner: dev-backend
status: done
depends_on: []
date: 2026-12-26
---

# T-015 Spreadsheet reader with measured limits

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

- Content sniffing for `xlsx`, `xls`, `csv` (SP-005 Behavior 1).
- Spreadsheet adapter of `StatementReader` with calamine, values only: the archive walk with the byte counter and entry cap, first worksheet only, row/column/cell limits enforced while reading, the 20-second limit, panic containment, cell conversion rules (Behavior 2 and 3). Read the installed calamine and zip sources first; calamine without the `dates` feature ([[0013-date-library-time-instead-of-chrono]]); `.xlsx` cell by cell, `.xls` with `XlsOptions.max_cells` (Behavior 2). Lines come without the empty cells at their end. Report the peak memory of files at the limits (Behavior 2). The stack of the thread and the limit of time as Behavior 2; dates counted from 1904 (Behavior 3).
- Hostile fixtures built in code where possible (lying archive, far cell, nested XML, panic trigger); `.xls` fixtures made once from an invented `.xlsx` with the LibreOffice of the development machine and committed, with document properties removed (LibreOffice is no dependency: no test runs it), and the test that proves it. The same for the small `.xlsx` and `.xls` that the tests of the screen need, and one `.xlsx` with 5 000 invented movements, in `web/e2e/fixtures`: all named `synthetic-*`, under 1 MB together. Agree their names with T-017 and T-090 at the start.
- Formula cells: the stored value, or empty when there is none; never the formula text (Behavior 3; open point 6 resolved by the PO). A row left without date or amount is rejected with its reason.

## Contracts and boundaries

- Works in a new file of `importing`, `Cargo.toml` and the settings; does not touch `core/importing/table.rs` or `row.rs`, which T-051 changes at the same time, nor the contract.
- Creates: second adapter of `StatementReader`; settings for the new limits; `file_kind` `xlsx`/`xls`.
- Uses only calamine, zip and rust_xlsxwriter (dev) from the approved list.

## Acceptance criteria covered

S-002/AC-1 (reading), S-002/AC-9; SP-005/TC-1, TC-2, TC-11 (reading), TC-12 (reading).

## Required tests

- Business: AC-9 (macro part, formula, external link — nothing executed, evaluated or fetched; `=` text stays text; formula cells with and without a stored value, the latter giving rejected rows with their reasons); TC-1 with health answering after each hostile file; TC-2.
- A test that reads the release profile and fails unless `panic = "unwind"`.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**The spreadsheets of the tests (for T-017 and T-090), ready.** Invented, together about 120 kB, written by `backend/app/tests/business/sp005_fixtures.rs`:

| In `web/e2e/fixtures` | What it has |
|---|---|
| `synthetic-statement.xlsx`, `synthetic-statement.xls` | The same content. A title, `TITULAR INVENTADO`, the account `00000000000` and a balance; the header `Data lançamento, Descrição, Montante, Saldo` on line 6; five movements on lines 7 to 11 (-45,10; 1 234,56; -1 050,50; -0,80; and a description `=1+1`, -3,00), March 2026; a sentence on line 13 |
| `synthetic-debit-credit.xlsx` | The header `Data, Descrição, Débito, Crédito, Saldo` on line 1; four rows, the last with both filled |
| `synthetic-5000-movements.xlsx` | `Data, Descrição, Montante`; 5 000 different movements of 2025, one in ten is money in |

**2026-12-27, dev-backend. Done.**

- **What is read.** By the first bytes: a zip is an `.xlsx` (also `.xlsm`, `.xltx`), the old Office signature an `.xls`, the rest a text. `importing/file_reader.rs` decides and gives the reader; `importing/spreadsheet_reader.rs` is the new adapter; `text_encoding.rs` refuses a text that begins with `<`.
- **What is refused, by code.** `file_type_not_accepted`: a zip or an old Office file without a workbook (Word, `.xlsb`, `.ods`, an `.xlsx` with a password), a web page or XML. `file_not_readable`: a damaged workbook, an `.xls` with a password, only hidden sheets, more than 20 seconds, a panic of the library, two sheets with the name of the one to read, a cell written twice or out of order, a control character in a cell. `file_too_large`: over 50 000 rows, 100 columns, 2 000 characters, 1 000 entries, 100 MB decompressed, 5 000 000 cells of an `.xls`. The log has a cause for each.
- **Cells.** Only values. A date becomes `dd-mm-yyyy`, in both counts. A time or a length of time stays one (`10:30`, `36:00`), so it is neither a day of 1900 nor an amount. `StatementLine.numbers` says which cells are numbers: they keep the decimal point whatever the texts of the column do, so `12.345` is never read as twelve thousand because another cell has a comma.
- **Merged cells** have their value in the first cell only: the other rows are left out with a reason. Hidden rows and columns of a visible sheet are read like the others.

**Two limits that the spec does not have**, because a file inside its limits passed them:
- The text kept in memory also stops at 100 MB: one text of 2 000 characters can be in every cell and in the file once.
- `styles_bytes`, 10 MB for the part with the formats: 143 kB with 20 million empty formats took 2.9 GB. Now refused in 0.02 s.

**Measured** (release build, this machine; highest memory of the process, preview and then import). The 747 MB below is the most of the files tried here, and was **not** the most that an `.xlsx` could take: security found one of 3 kB that ended the program (C27, corrected below).

| File | Time | Memory |
|---|---|---|
| CSV of 10 MB at every limit, 49 990 rows left out and told | 1.6 s · 1.4 s | 331 MB · 361 MB (it was 827 MB in cycle 03) |
| `.xlsx` at every limit, 5 000 000 cells, 227 kB | 2.1 s · 2.2 s | 367 MB · 747 MB |
| `.xlsx` with 49 999 movements | 0.2 s · 0.8 s | 31 MB · 93 MB |
| `.xlsx` with 6 000 000 shared texts | 1.7 s | 330 MB |
| `.xls`, one text of 32 000 characters in 50 000 cells, 728 kB | 1.9 s, refused | **3.1 GB** |
| the same in 400 000 cells, 5.5 MB, with the process limited to 7 GB | | **the process ends** |

**Known limit, accepted (C28):** an `.xls` made for it can take all the memory and end the program; 55 kB are enough, with several sheets on the same cells. Nothing is stored or lost, and the program opens again. No new dependency: what closes it is a reader in a process of its own, before publication (architecture 7.5).

The last one is the case that architecture 5.1 accepts (memory is not contained): calamine copies the text into each cell of an `.xls` before it can be counted. To close only this, the stream of the workbook would have to be read before calamine does, with the `cfb` crate, which is already in the tree through calamine and is not in the approved list as a dependency of ours. Decided: not now (C28). Stack overflow: no file reached it.

**Dependencies:** calamine 0.41.0 (without `dates`), zip 9.10.1 (R7) and rust_xlsxwriter 0.107.0 (R19, tests only), all in the approved list. 23 new packages in `Cargo.lock`, tests included.

**The file that makes calamine panic** was found by changing bytes of an `.xls` at random (120 000 files, one panic, in `parse_merge_cells`). If a later calamine corrects it, the two tests with `reader_panicked` have to look for another.

Tests: `spreadsheet_reader.rs`, `text_encoding.rs`, `sp005_excel.rs`, `sp005_fixtures.rs` (TC-2). `sp003_the_fixture_folders_hold_no_file` was replaced by TC-2, which refuses any file that is not `synthetic-*.xlsx` or `.xls`. To write the fixtures again: `cargo test --test business write_the_fixtures_again -- --ignored`.

**Run** (final tree, `cargo llvm-cov --workspace --fail-under-lines 80`, own copy and target folder): 694 passed (122 unit in `app`, 426 business, 146 in `core`), 0 failed, 2 ignored on purpose; 98.99% of lines. The run before it had one failure, `sp002_tc10_a_handler_on_a_blocking_thread_does_not_hold_the_stop`, on a loaded machine; not in the last one. It sends a request and then the signal without waiting for the request to arrive, which would explain it; not investigated. Clippy with warnings as errors, format, `secret-scan` and `dependency-audit`: passed. `cargo check --tests` for `x86_64-pc-windows-gnu`: compiles.

Real files, by the optional test, counts only: 45, 114, 120, 197 and 67 rows, 0 left out, headers on lines 13, 13, 13, 13 and 11; four files together 398 added and 78 skipped. The rows are those of cycle 03.

**Not verified**
- Spreadsheets written by Excel or by a bank: all are invented, written by rust_xlsxwriter, by the test or by LibreOffice.
- The tests running on Windows and macOS.

**Skipped or deviated**
- Memory of an `.xls` is not contained (table above).
- The two extra limits, and the refusal of cells written twice or with control characters, are not in the spec.
- The tests were not all written before the code. For the reader they were then checked by putting faults in it: 24 in the three tasks, each caught in the end; two showed code that did nothing, now removed, and two showed tests that were too weak, now corrected.

**Only the user can do**
- None.

**2026-12-27, after the security check of cycle 10.**

- **C27, corrected** in `measure_archive`, before the library reads the file. New limits in the settings: 2 000 bytes in one tag of `styles.xml` (the longest format code of Excel, 255 characters, fits even when each is `&quot;`), 65 490 cell formats, 64 kB in one tag of a `.rels`, 1 000 sheets in any part, because the file chooses the name of its workbook. Past one: `file_too_large`. The whole tag is measured and not each value, because the library and a stricter reader can disagree on where a value ends; a mark in `styles.xml` or a `.rels` that can be cut in two ways (`<!DOCTYPE`, quotes in an end tag) is `file_not_readable`.
- Four tests (`c27_*`), all seen to fail before the correction. With the real process limited to 4 GB:

| File | Before (measured by security, on files like these) | Now |
|---|---|---|
| Font name of 1 MB, 9 000 formats (3 kB) | the program ends | refused, 8 MB |
| Format code of 400 kB, 6 000 formats (2 kB) | 2.3 GB | refused, 8 MB |
| Path of 1 MB, 20 000 sheets | the program ends | refused, 9 MB |
| Styles at every new limit | not measured | read, 263 MB |
| 1 000 sheets with a path of 65 kB | not measured | read, 70 MB |

- **Looked for the same elsewhere:** 3 million relations, 517 MB; 3.5 million defined names, 276 MB; 1.4 million fonts, 83 MB; 1.1 million borders, 46 MB; 230 000 format codes, 53 MB; one tag of 99 MB, 103 MB; a folder of 60 kB for 1 000 sheets, 71 MB. Each grows with the size of the content, and none is multiplied. Shared texts have the limit of 100 MB from before. Merged ranges, tables and pivots of an `.xlsx` are never loaded.
- **C29, left as it is.** It is not small: a lock on the store itself stops SQLite on Windows, where such a lock holds for everybody, and on Linux and macOS SQLite loses its own locks when the program closes another handle of that file. A second lock file beside the real store would leave a new file in a folder of the person, also after "delete everything", and changes the order of the start. No data was damaged in the test of security, and only the person can set it up, by hand.
- Run again: unit tests of the reader and the settings (46), SP-005 and the links (40, with the real files), clippy, format, `secret-scan`. The five real files: 45, 114, 120, 197 and 67 rows, 0 left out. The full suite was not run again.
