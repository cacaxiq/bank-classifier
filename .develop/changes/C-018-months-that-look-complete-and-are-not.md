---
id: C-018
type: feature
title: Months that look complete and are not
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-020
story: 
cycles: [09]
commits: [61cabb1]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 3cab093
---

# C-018 Months that look complete and are not

## Request
Findings of cycle 08: when the card statement ends before the checking account, the last months look cheaper than they were.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
When a statement is missing, the months it leaves incomplete are drawn as such, the account is named and the way to complete it is one click away. A card that was replaced or is no longer used is not asked for.

## Trace
- Spec: [[SP-020-months-that-look-complete]]
- Tasks: T-081, T-082, T-083
- Reports: cycles/09/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 577 Rust and 677 web unit tests, 109 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A real phone, a screen reader, a power cut. Firefox, WebKit, Windows and macOS run on GitHub (SP-017).

## Skipped or deviated

## Only the user can do


## Correction of the record (2026-12-27)

The orchestrator closed this change with the commit that was published (3cab093) as if it were the one that built it (61cabb1). The audit found it. `commits` now names the commits that did the work; `published` is still the version that was put to run.
