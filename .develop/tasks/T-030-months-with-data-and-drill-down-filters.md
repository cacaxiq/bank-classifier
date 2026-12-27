---
id: T-030
title: Months with data and drill-down filters
spec: SP-012
story: S-007
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-030 Months with data and drill-down filters

Spec: [[SP-012-monthly-report]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

`ListMonthsWithData`; whatever the monthly summary still lacks for SP-012 Behavior 2; the drill-down filters of `ListTransactions` in every combination the report uses (each exists since SP-004, the group since SP-009). Property test: for every figure of a generated month the drill-down's `sum_cents` equals it. Report-time measurement with 20 000 transactions. Extend the contract file.

## Contracts and boundaries

- Creates: `GET /api/reports/months`.

## Acceptance criteria covered

S-007/AC-2, AC-3, AC-4, AC-5, AC-6, AC-8 (figures); SP-012/TC-2.

## Required tests

- Business: AC-2 and AC-5 with the story's figures; shares; top ten against the groups endpoint; AC-8 property; figures and months after an import is deleted; TC-2.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
