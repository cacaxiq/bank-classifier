---
id: C-015
type: feature
title: Corrections after the card
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-019
story: 
cycles: [08]
commits: [e05724b]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ e05724b
---

# C-015 Corrections after the card

## Request
Findings of the checks of cycle 07; first of all, a file that went to the wrong account.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A file that went to the wrong account has one warning, which names the import and the way out, and nothing is counted twice. Absurd dates are refused.

## Trace
- Spec: [[SP-019-corrections-after-the-card]]
- Tasks: T-073, T-074, T-075, T-076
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
