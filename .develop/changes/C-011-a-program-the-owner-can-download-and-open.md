---
id: C-011
type: feature
title: A program the owner can download and open
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-017
story: 
cycles: [07]
commits: [628c78e, 419c892, 3cab093, 7c70b3b]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 7c70b3b
---

# C-011 A program the owner can download and open

## Request
Added by the team: QA said the owner can start using the product, and the owner cannot run it on their own computer. The owner's finish line: a site that opens.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
The owner downloads one file for Windows or for a Mac and opens it with a double click. The file that is offered is the very one that passed every suite on Windows and on both kinds of Mac. The owner opened a first version on their own computer without trouble.

## Trace
- Spec: [[SP-017-a-program-the-owner-can-open]]
- Tasks: T-065, T-066, T-067, T-068, T-069
- Reports: cycles/10/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 718 Rust and 731 web unit tests, 148 end-to-end tests in each engine, 17 of 17 measures, on Windows and both Macs (run 52180550106) |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

A real screen reader; a spreadsheet from Excel or from another bank; the owner's own files, and the update of the owner's data, on Windows or a Mac. The full list is in cycles/10/last-gate.md

## Skipped or deviated

## Only the user can do

## Note on the evidence

`cycles/07/review-workflow.md` and `security-workflow.md` were sealed on 2026-12-27 at 12:54 and grew afterwards (commit 419c892): the reviewer's second look and security's third round were added, and the first verdict line of the review, REJECTED for one sentence of the guide, became a sentence so that the file has one verdict. The orchestrator did not seal them again; the pipeline of cycle 09 stopped for it, as it should. They are sealed again, and the ledger keeps both records.
