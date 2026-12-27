---
id: T-032
title: Monthly report screen and drill-down
spec: SP-012
story: S-007
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-030, T-031]
date: 2026-12-26
---

# T-032 Monthly report screen and drill-down

Spec: [[SP-012-monthly-report]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

Screen "Relatório" as SP-012 Behavior 3 and 4: month navigation over months with data, headline figures, spending and income by category (SVG chart plus table), fixed commitments, top ten groups, uncategorized notice, "Receitas menos despesas" by that name, never "Saldo"; the shown percentages adding up to 100, here and in "Movimentos" (Behavior 3); and every figure linking to "Movimentos" with the filters in the address; "Movimentos" shows the active filters and "Total destes movimentos".

## Contracts and boundaries

- Consumes: `listMonthsWithData`, `getSummary`, `listTransactions` with the drill-down filters.
- Adds the navigation entry "Relatório".

## Acceptance criteria covered

S-007/AC-1 to AC-8 (as seen); SP-012/TC-1.

## Required tests

- Unit: percentages adding up to 100; chart geometry.
- UI: AC-1 to AC-8 on synthetic data over three months — three engines; each drill-down total equals its figure.
- Accessibility: axe; each chart followed by its table.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
