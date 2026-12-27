---
id: C-006
type: feature
title: Categories, movements and safe import
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-004
story: S-001
cycles: [04]
commits: [e121754]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ e121754
---

# C-006 Categories, movements and safe import

## Request
Part of the approved plan. The owner wants to load the CSV, see it classified and see the totals. Safe import was added by the team after QA of SP-003, under the owner's autonomy grant.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
Imported movements get a category by themselves and appear with income, spending, totals by category and the full list. The same movement never enters twice, and a file that looks like a card export is stored only after confirmation. With the owner's four checking exports: 398 stored, 78 repeats skipped, 49% categorized without help.

## Trace
- Spec: [[SP-004-categorize-on-import-and-totals-by-category]]
- Tasks: T-012, T-013, T-014, T-047, T-048, T-049, T-050
- Reports: cycles/04/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 234 Rust and 302 web unit tests, 34 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved: 1 low, placed in a later spec; C5 and C9 closed |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader.

## Skipped or deviated

## Only the user can do
