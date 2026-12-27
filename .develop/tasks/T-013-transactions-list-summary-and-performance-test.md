---
id: T-013
title: Transactions list, summary and performance test
spec: SP-004
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-047]
date: 2026-12-26
---

# T-013 Transactions list, summary and performance test

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- `ListTransactions` and `GetSummary` in `reporting`, reading only `categorized_transactions`, exactly as SP-004 Behavior 3 and 4 and [[architecture]] §5.2 (all kinds, refunds, uncategorized by sign, shares by largest remainder, fixed commitments). `top_spending_groups` is an empty list until SP-009.
- The measured performance test of Behavior 7 for the summary and the list; report the times. (The import is measured in T-048.)
- The contract is ready since T-047. The tests write assignments straight to the store, so this task does not wait for T-012.

## Contracts and boundaries

- Fills the routes `GET /api/transactions` and `GET /api/reports/summary` that T-047 registered.
- Port: `CategorizedTransactionReader`. Reporting writes nothing.

## Acceptance criteria covered

S-001/AC-6 (figures); SP-004/TC-1.

## Required tests

- Unit: every calculation of §5.2; rounding.
- Business: AC-6 to the cent; TC-1 over several generated sets.
- Performance: summary and list under 2 s with 20 000 transactions — reported, not a gate.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
