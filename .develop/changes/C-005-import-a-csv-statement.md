---
id: C-005
type: feature
title: Import a CSV statement
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-003
story: S-001
cycles: [03]
commits: [9fcfc42]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 9fcfc42
---

# C-005 Import a CSV statement

## Request
Part of the approved plan. The owner's finish line: open the site, load the CSV, classify, see the reports.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A person chooses the CSV their bank gives them, sees the columns already recognised and how each row will be read, and imports it. Rows that cannot be read are listed with the reason. The owner's five real exports were read in full: 543 rows, none rejected, every value equal to the file.

## Trace
- Spec: [[SP-003-import-a-csv-statement]]
- Tasks: T-009, T-010, T-011, T-037, T-041, T-042, T-043
- Reports: cycles/03/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 188 Rust and 276 web unit tests, end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved: 2 low, 1 fixed in the cycle |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader.

## Skipped or deviated

## Only the user can do
