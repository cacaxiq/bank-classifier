---
id: C-017
type: feature
title: Evolution over time
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-013
story: S-007
cycles: [08]
commits: [e05724b]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ e05724b
---

# C-017 Evolution over time

## Request
Part of the approved plan.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
The evolution puts the months side by side, follows one category, and draws as incomplete the months without the card and the month that is not over.

## Trace
- Spec: [[SP-013-evolution-over-time]]
- Tasks: T-033, T-034, T-080
- Reports: cycles/08/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 491 Rust and 603 web unit tests, 88 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved: 1 low, fixed in the cycle |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A real phone, a screen reader, a power cut. Firefox, WebKit, Windows and macOS run on GitHub (SP-017).

## Skipped or deviated

## Only the user can do
