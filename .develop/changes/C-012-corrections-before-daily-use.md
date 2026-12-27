---
id: C-012
type: feature
title: Corrections before daily use
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-018
story: 
cycles: [07]
commits: [bcdd754]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ bcdd754
---

# C-012 Corrections before daily use

## Request
Findings of the checks of cycle 06, taken before the owner starts using the product.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
Going to the next page leads to the first movement not yet seen and never skips one, even when a reading is late or fails. Nothing deleted stays in the data file.

## Trace
- Spec: [[SP-018-corrections-before-daily-use]]
- Tasks: T-070, T-071
- Reports: cycles/07/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 445 Rust and 453 web unit tests, 75 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader, a power cut.

## Skipped or deviated

## Only the user can do
