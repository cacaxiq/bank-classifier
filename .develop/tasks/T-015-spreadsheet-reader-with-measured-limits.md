---
id: T-015
title: Spreadsheet reader with measured limits
spec: SP-005
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
