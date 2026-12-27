---
id: C-008
type: feature
title: Safe updates and explained refusals
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-015
story: 
cycles: [05]
commits: [73cd8cf]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 73cd8cf
---

# C-008 Safe updates and explained refusals

## Request
Added by the team from the findings of cycles 02 to 04: no update may lose movements, and every refusal is explained in plain Portuguese.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
An update of the data applies whole or not at all, and the safety copy is never lost. A program older than the data refuses to open it. Every refusal to start is explained in plain Portuguese, and the home screen is finished.

## Trace
- Spec: [[SP-015-safe-updates-explained-refusals-and-home-screen]]
- Tasks: T-044, T-045, T-046
- Reports: cycles/05/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 300 Rust and 337 web unit tests, 44 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved: 1 low, fixed in the cycle |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader. A real power cut.

## Skipped or deviated

## Only the user can do
