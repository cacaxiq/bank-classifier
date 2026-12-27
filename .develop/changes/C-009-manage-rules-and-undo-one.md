---
id: C-009
type: feature
title: Manage rules and undo one
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-010
story: S-004
cycles: [06]
commits: [7be7f93]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 7be7f93
---

# C-009 Manage rules and undo one

## Request
Part of the approved plan, brought forward by the team: a wrong rule must be undone before the owner corrects real movements.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A person sees, searches, changes and deletes every rule, undoes one right after creating it, and starts with the movements that repeat most. Going to another page never skips a movement in silence.

## Trace
- Spec: [[SP-010-manage-rules]]
- Tasks: T-026, T-027, T-058, T-060, T-061, T-062
- Reports: cycles/06/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 354 Rust and 396 web unit tests, 60 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader, a power cut.

## Skipped or deviated

## Only the user can do
