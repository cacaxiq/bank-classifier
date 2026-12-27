---
id: T-031
title: Report layout and accessible charts
spec: SP-012
story: S-007
owner: dev-ux
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-031 Report layout and accessible charts

Spec: [[SP-012-monthly-report]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

Add to `.develop/ux/design-system.md`: the layout of "Relatório" (month navigation, headline figures, the five blocks), the horizontal bar chart and the paired-bar chart used later by "Evolução" — drawn as SVG from table data, with text labels, text alternative, patterns or labels instead of colour alone, AA contrast — the percentage and signed-difference formats, the drill-down affordance (figures as links) and the filter summary on "Movimentos". Copy in pt-PT.

## Contracts and boundaries

- No chart library ([[architecture]] §9.1). Implemented by T-032 and reused by T-034.

## Acceptance criteria covered

S-007/AC-3, AC-4 (chart and table), SP-012/TC-1.

## Required tests

- Contrast pairs listed; reading order of the report written out; what a screen reader hears for one chart.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
