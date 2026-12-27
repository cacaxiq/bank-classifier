---
id: C-016
type: feature
title: Monthly report
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-012
story: S-007
cycles: [08]
commits: [e05724b]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ e05724b
---

# C-016 Monthly report

## Request
Part of the approved plan. The owner asked at the start to group, classify and see the reports.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
The report of a month says what came in, what went out, the difference, the categories, the fixed commitments and the places where most was spent. Every figure opens the movements behind it: on the owner's real files, 752 of 752 were equal to their lists.

## Trace
- Spec: [[SP-012-monthly-report]]
- Tasks: T-030, T-031, T-032, T-077
- Reports: cycles/08/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 491 Rust and 603 web unit tests, 88 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A real phone, a screen reader, a power cut. Firefox, WebKit, Windows and macOS run on GitHub (SP-017).

## Skipped or deviated

## Only the user can do
