---
id: C-004
type: feature
title: Store, starting data and first account
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-002
story: S-001
cycles: [02]
commits: [e61bf36]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ e61bf36
---

# C-004 Store, starting data and first account

## Request
<!-- what was asked, in the user's own words, and by whom -->

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A person opens the program, creates their first account and finds it there after closing and reopening. The data lives in one local file, with starting categories and rules for Portugal. Bank statements can no longer enter the repository by accident.

## Trace
- Spec: [[SP-002-store-starting-data-shell-and-first-account]]
- Tasks: T-005, T-006, T-007, T-008, T-038, T-039, T-040
- Reports: cycles/02/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 372 product tests, 179 scan tests |
| review | approved |
| security | approved: 4 low |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a screen reader.

## Skipped or deviated

## Only the user can do
