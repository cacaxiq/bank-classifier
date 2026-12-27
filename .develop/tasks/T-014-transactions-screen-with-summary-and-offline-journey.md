---
id: T-014
title: Transactions screen with summary
spec: SP-004
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-047]
date: 2026-12-26
---

# T-014 Transactions screen with summary

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

Screen "Movimentos" as SP-004 Behavior 5: the summary ("Despesas por categoria", "Receitas por categoria", the three totals) and the paginated list; empty state; the home screen once an account has a movement. Built against the contract of T-047, with answers made by the tests; the journey on the real process is T-050.

## Contracts and boundaries

- Consumes: `GET /api/transactions`, `GET /api/reports/summary`.
- Turns on the navigation entry "Movimentos" (`/movimentos`). Does not touch the import screen (T-049).

## Acceptance criteria covered

S-001/AC-4, AC-5, AC-6 (as seen; proved on the real process by T-050).

## Required tests

- Unit: summary, list, pages and empty state with answers made by the test; `/` with and without movements.
- Accessibility: axe; table captions; pagination by keyboard; negative balance not by colour alone.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
