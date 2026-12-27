---
id: T-085
title: The guide for Excel and groups
spec: SP-005
story: S-002
owner: infra
status: done
depends_on: [T-017, T-025, T-084, T-089]
date: 2026-12-27
---

# T-085 The guide for Excel and groups

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

`docs/guia-de-utilizacao.md` and `README.md`: CSV and Excel are both read; CSV first, when the bank offers both, because it was tried with real files; what to do with an Excel file that is refused (open it and save it as `.xlsx`); check "Como vai ser lido" the first time a new bank is used; "Grupos" in one sentence; the warning about a card statement that misses a payment, in the paragraph about exporting until the same day (SP-021 Behavior 1). Each file can be downloaded for 90 days: say to keep the program beside the copy of the data. Nothing "still to come" is left in either file.

## Contracts and boundaries

- Only those two files, with the rules of T-084.

## Acceptance criteria covered

SP-005/TC-11.

## Required tests

- No longer than today: what the program now says itself leaves the guide.
- `sh scripts/secret-scan`; every name compared with the messages of the program.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, infra.**
- Guide: CSV or Excel, CSV first and why; a table for what can be wrong before importing (columns, debit and credit, header, "Entrada", an Excel file that is not read); "Grupos"; the card statement that a payment shows to be missing; keep the program beside the copy. Section 7 no longer repeats what the window says by itself. `README.md`: nothing still to come, and "Not proven": no spreadsheet of a real bank, no other bank, no real file with debit and credit.
- The steps of section 4 were done on the running program, a release build of the tree of 18:55 UTC, with the words of the guide only and invented files: `.xlsx` with debit and credit, CSV, a second CSV with the columns remembered, an `.xls` that is refused, a group given a category by a rule, and its undo offered. Chromium. `scripts/secret-scan` passes.

**Not verified**
- Sections 1, 2 and 6, and the names of the buttons of Windows, macOS and Excel in Portuguese. Choosing another line as the header: the files of this pass had only one that could be it; `formats.spec.ts` does it.

**Skipped or deviated**
- "No longer than today": 1 667 words against 1 561, because of the table of the import.

**Only the user can do**
- None.
