---
id: C-014
type: feature
title: Credit card without double counting
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-011
story: S-005
cycles: [07]
commits: [bcdd754]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ bcdd754
---

# C-014 Credit card without double counting

## Request
Part of the approved plan. The owner has a card export and asked for card and checking account together.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A credit card has its own account and its own sign. Purchases count once and card payments count in neither total. On the owner's five real files every total matched, overall and in each of 12 months.

## Trace
- Spec: [[SP-011-credit-card-accounts-and-internal-transfers]]
- Tasks: T-028, T-029, T-057, T-072
- Reports: cycles/07/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 445 Rust and 453 web unit tests, 75 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader, a power cut.

## Skipped or deviated

## Only the user can do
