---
id: T-033
title: Evolution calculation and API
spec: SP-013
story: S-007
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-030]
date: 2026-12-26
---

# T-033 Evolution calculation and API

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

`GetEvolution` as SP-013 Behavior 1, test-first: the range, every month of it, the category with its changes, the dates covered and the card payments without purchases (calculation of T-076). One reading of the store grouped by month, category and direction, and the same functions of the summary for each month.

## Contracts and boundaries

- The contract is there since T-073 and does not change. Works in `core/reporting` (new `evolution.rs`), `shared/month.rs` (the month before and after), `app/reporting`. After T-030, by the same dev-backend.

## Acceptance criteria covered

S-007/AC-9, AC-10, AC-11, AC-12 (API side); SP-013/TC-2 (API side), TC-3.

## Required tests

- Unit: the range in each case of the spec, with only one end given too; months at zero; changes from a negative total and absent on zero.
- Business: 14 synthetic months, two accounts, and a short history with a gap; each point equals the summary of its month, as a property; a range of 61 months, `from` after `to`, a category of internal transfers: `422`; TC-3.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
