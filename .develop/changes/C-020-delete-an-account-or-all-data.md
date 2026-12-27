---
id: C-020
type: feature
title: Delete an account or all data
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-014
story: S-008
cycles: [09]
commits: [61cabb1, 7c70b3b]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 3cab093
---

# C-020 Delete an account or all data

## Request
Part of the approved plan.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
An account or everything can be deleted, all or nothing, without leaving a trace. A damaged data file is refused and never made worse, and a backup put back opens exactly as it was, also after a write that was cut half way.

## Trace
- Spec: [[SP-014-delete-an-import-an-account-or-all-data]]
- Tasks: T-035, T-036, T-064, T-084
- Reports: cycles/09/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 577 Rust and 677 web unit tests, 109 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved: 1 low, placed in the last cycle |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A real phone, a screen reader, a power cut. Firefox, WebKit, Windows and macOS run on GitHub (SP-017).

## Skipped or deviated

## Only the user can do


## Correction of the record (2026-12-27)

The orchestrator closed this change with the commit that was published (3cab093) as if it were the one that built it (61cabb1). The audit found it. `commits` now names the commits that did the work; `published` is still the version that was put to run.
