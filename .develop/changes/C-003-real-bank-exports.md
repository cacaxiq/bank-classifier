---
id: C-003
type: change-request
title: Import specs matched to real bank exports
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec:
story:
cycles: []
commits: []
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published:               # environment and version, once live
---

# C-003 Import specs matched to real bank exports

## Request
The project owner sent real Millennium bcp exports of the checking account and the credit card.

## Why
The plan could not have read them until SP-005, and the card's sign is the opposite of the account's. Loading the owner's own CSV is the finish line of the product.

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
SP-002, 003, 004, 005, 006, 007, 009 and 011 revised; T-037 added; ADRs 0012 to 0014. 85 of 85 criteria covered. The reading rules read all five files with no rejected row. Accepted under the owner's autonomy grant; nothing built was affected.

## Trace
- Spec: [[SP-000-title]]
- Story: [[S-000-title]]
- Tasks: [[T-000-title]]
- Decisions: [[0000-title]]
- Reports: cycles/NN/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | |
| review | |
| security | |
| QA in the running product | |
| published and smoke-tested | |

## Not verified

## Skipped or deviated

## Only the user can do
