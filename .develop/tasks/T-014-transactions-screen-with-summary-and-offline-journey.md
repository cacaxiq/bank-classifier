---
id: T-014
title: Transactions screen with summary; the offline first journey
spec: SP-004
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-013]
date: 2026-12-26
---

# T-014 Transactions screen with summary; the offline first journey

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

Screen "Movimentos" as SP-004 Behavior 5: the summary ("Despesas por categoria", "Receitas por categoria", the three totals) and the paginated list; empty state; the home screen once transactions exist; "Ver movimentos" as the main action of the import result. Then the end-to-end test of the whole first journey with the network blocked (Behavior 6).

## Contracts and boundaries

- Consumes: `GET /api/transactions`, `GET /api/reports/summary`.
- Adds the navigation entry "Movimentos".

## Acceptance criteria covered

S-001/AC-4, AC-5, AC-6 (as seen), S-001/AC-10.

## Required tests

- UI: journey J1 from a fresh data folder to list and summary, network blocked, three engines; the figures on screen equal the synthetic file's sums.
- Accessibility: axe; table captions; pagination by keyboard; negative balance not by colour alone.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
