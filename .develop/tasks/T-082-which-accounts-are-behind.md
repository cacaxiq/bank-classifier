---
id: T-082
title: Which accounts are behind
spec: SP-020
story:
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-081]
date: 2026-12-27
---

# T-082 Which accounts are behind

Spec: [[SP-020-months-that-look-complete]]

## What to do

SP-020 Behavior 1 to 3, test-first: a pure function in `core/reporting` that receives the accounts with their first and last dates and the card payments, and gives the accounts behind; used by the summary and by the evolution.

## Contracts and boundaries

- Works only in `core/reporting` (a new module; `card_payments.rs` shares its matching, whose results do not change) and `app/reporting`. The contract is there since T-081.
- The payments are read once for each request, for this and for `older_card_payments`.
- The same dev-backend goes on to T-035.

## Acceptance criteria covered

SP-020/TC-1 to TC-4 and TC-10 (API side).

## Required tests

- Unit: Behavior 1 and 2 at their limits.
- Business: as in the spec, with each figure of the summary and of the evolution unchanged by the new field. TC-10 in a release build, with the time reported.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
