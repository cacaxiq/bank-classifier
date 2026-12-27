---
id: T-033
title: Evolution calculation and API
spec: SP-013
story: S-007
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-033 Evolution calculation and API

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

`GetEvolution` as SP-013 Behavior 1: default range, every month of the range present, category totals with change in cents and basis points, account filter. Each point must equal the monthly summary of its month. Extend the contract file.

## Contracts and boundaries

- Creates: `GET /api/reports/evolution`, `Evolution`.

## Acceptance criteria covered

S-007/AC-9, AC-10, AC-11, AC-12 (API side).

## Required tests

- Unit: default range; zero months; change absent on zero.
- Business: 14 synthetic months, two accounts; points equal monthly summaries.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
