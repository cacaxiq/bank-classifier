---
id: C-022
type: feature
title: Group movements by merchant
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-009
story: S-006
cycles: [10]
commits: [d8f3ed4]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ d8f3ed4
---

# C-022 Group movements by merchant

## Request
Part of the approved plan. The owner asked at the start to group the movements.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
Movements of the same place are together, with what they cost, and a whole group gets its category in one go, after seeing what changes, what stays out and what else is taken. Every group equals its movements to the cent.

## Trace
- Spec: [[SP-009-group-transactions-by-merchant]]
- Tasks: T-024, T-025
- Reports: cycles/10/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 718 Rust and 731 web unit tests, 148 end-to-end in Chromium, 179 scan and 87 workflow tests, 86 of 86 criteria named by a test |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A spreadsheet from a real bank, a real phone, a screen reader, a power cut. Firefox, WebKit, Windows and macOS run on GitHub (SP-017).

## Skipped or deviated

## Only the user can do
