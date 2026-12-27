---
id: C-013
type: feature
title: Remembered mapping
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-007
story: S-002
cycles: [07]
commits: [bcdd754]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ bcdd754
---

# C-013 Remembered mapping

## Request
Part of the approved plan; the card needs it.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
After the first import of an account, later files need no columns to be chosen. Columns without a clear and distinct name are never remembered.

## Trace
- Spec: [[SP-007-remembered-mapping-duplicates-and-import-history]]
- Tasks: T-020, T-021, T-055
- Reports: cycles/07/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 445 Rust and 453 web unit tests, 75 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved: 1 low, placed in a later spec |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader, a power cut.

## Skipped or deviated

## Only the user can do
