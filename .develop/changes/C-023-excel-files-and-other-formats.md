---
id: C-023
type: feature
title: Excel files and other formats
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-005
story: S-002
cycles: [10]
commits: [d8f3ed4]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ d8f3ed4
---

# C-023 Excel files and other formats

## Request
Part of the approved plan. The owner asked for CSV and Excel.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
Excel files, other CSV shapes, a header further down and debit and credit apart can be imported. What is left out is told before anything is stored, and an amount in doubt is refused and never guessed.

## Trace
- Spec: [[SP-005-excel-files-header-row-and-more-formats]]
- Tasks: T-015, T-016, T-017, T-051, T-085
- Reports: cycles/10/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 718 Rust and 731 web unit tests, 148 end-to-end in Chromium, 179 scan and 87 workflow tests, 86 of 86 criteria named by a test |
| review | approved |
| security | approved: known limit with a crafted .xls, no data lost |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A spreadsheet from a real bank, a real phone, a screen reader, a power cut. Firefox, WebKit, Windows and macOS run on GitHub (SP-017).

## Skipped or deviated

## Only the user can do
