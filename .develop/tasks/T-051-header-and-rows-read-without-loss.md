---
id: T-051
title: Header and rows read without wrong or lost data
spec: SP-005
story: S-002
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-051 Header and rows read without wrong or lost data

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

SP-005 Behavior 4a, 4b, 4c and 5b, test-first, in `core/importing/table.rs` and `row.rs`; `readable_row_count` in the preview; the code `header_missing`. **First, and say so:** the contract of the whole spec ("Contracts and data") and the generated types, after T-024 has done its own; the fields that T-016 fills are absent until then. These functions are the base of the spreadsheet rows, the header choice and the separator detection of T-016.

## Contracts and boundaries

- Changes: header detection by position, comparison of names, rejection of moved rows. No library, no store.

## Acceptance criteria covered

SP-005/TC-3 to TC-6, TC-8, TC-10 (API side).

## Required tests

- Unit: each rule with the lines of the criteria; usual width with a tie, with extra separators in every row and in one row.
- Business: TC-3 to TC-6 and TC-8 through the API; TC-5 also searches the captured output.
- The tests of SP-003 on files with known names stay as they are; the optional `real_samples` still gives the same counts.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
