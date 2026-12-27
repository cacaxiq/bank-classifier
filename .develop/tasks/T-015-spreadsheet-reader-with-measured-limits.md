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
- Spreadsheet adapter of `StatementReader` with calamine, values only: the archive walk with the byte counter and entry cap, first worksheet only, row/column/cell limits enforced while reading, the 20-second limit, panic containment, cell conversion rules (Behavior 2 and 3). Read the installed calamine and zip sources first; calamine without the `dates` feature ([[0013-date-library-time-instead-of-chrono]]); if calamine cannot be driven cell by cell, stop and report a blocker. Lines come without the empty cells at their end. Report the peak memory of files at the limits (Behavior 2).
- Hostile fixtures built in code where possible (lying archive, far cell, nested XML, panic trigger); `.xls` fixtures hand-made with document properties removed, and the test that proves it.
- Formula cells: the stored value, or empty when there is none; never the formula text (Behavior 3; open point 6 resolved by the PO). A row left without date or amount is rejected with its reason.

## Contracts and boundaries

- Creates: second adapter of `StatementReader`; settings for the new limits; `file_kind` `xlsx`/`xls`.
- Uses only calamine, zip and rust_xlsxwriter (dev) from the approved list.

## Acceptance criteria covered

S-002/AC-1 (reading), S-002/AC-9; SP-005/TC-1, TC-2.

## Required tests

- Business: AC-9 (macro part, formula, external link — nothing executed, evaluated or fetched; `=` text stays text; formula cells with and without a stored value, the latter giving rejected rows with their reasons); TC-1 with health answering after each hostile file; TC-2.
- A test that reads the release profile and fails unless `panic = "unwind"`.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
