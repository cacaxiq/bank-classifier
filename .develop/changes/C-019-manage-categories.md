---
id: C-019
type: feature
title: Manage categories
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-008
story: S-004
cycles: [09]
commits: [61cabb1, 3cab093]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 3cab093
---

# C-019 Manage categories

## Request
Part of the approved plan.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A person creates, renames, joins and deletes categories, seeing first what moves and where. Joining two keeps the rules of both. After every change the reports still equal their movements.

## Trace
- Spec: [[SP-008-manage-categories]]
- Tasks: T-022, T-023, T-078, T-079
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
