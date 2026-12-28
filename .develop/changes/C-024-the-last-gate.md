---
id: C-024
type: feature
title: The last gate
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-022
story: 
cycles: [10]
commits: [b1eeca8]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ b1eeca8
---

# C-024 The last gate

## Request
The owner, on 2026-12-27: go on until the product is ready.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
The product was proved once more as a whole by somebody who had not built or checked it: the 86 criteria, the six journeys, every figure of real files, the limits, and the guide, used by two people who had nothing else.

## Trace
- Spec: [[SP-022-the-last-gate]]
- Tasks: T-090, T-091, T-092
- Reports: cycles/10/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 718 Rust and 731 web unit tests, 148 end-to-end tests in each engine, 17 of 17 measures, on Windows and both Macs (run 52180550106) |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A real screen reader; a spreadsheet from Excel or from another bank; the owner's own files, and the update of the owner's data, on Windows or a Mac. The full list is in cycles/10/last-gate.md

## Skipped or deviated

## Only the user can do
