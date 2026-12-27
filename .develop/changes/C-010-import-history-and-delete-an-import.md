---
id: C-010
type: feature
title: Import history and delete an import
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-016
story: S-008
cycles: [06]
commits: [7be7f93]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 7be7f93
---

# C-010 Import history and delete an import

## Request
Part of the approved plan, split and brought forward by the team: a wrong import must be undone before the owner loads real files for good.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
The history lists every imported file, and deleting one removes its movements and nothing else. A program closed by force in the middle leaves everything as it was, without leftovers. On the owner's real files the totals matched at every step.

## Trace
- Spec: [[SP-016-import-history-and-delete-an-import]]
- Tasks: T-056, T-059, T-063
- Reports: cycles/06/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 354 Rust and 396 web unit tests, 60 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved: 2 low, placed in a later spec |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader, a power cut.

## Skipped or deviated

## Only the user can do
