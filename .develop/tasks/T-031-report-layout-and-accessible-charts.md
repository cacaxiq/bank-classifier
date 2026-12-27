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

- In [[design-system]]: the layout of "Relatório" (SP-012 Behavior 4) and of "Evolução" (SP-013 Behavior 2), at 320 px and wide; the text that says to what a list is limited, with its total; signed differences; copy in pt-PT.
- **`MonthColumns`**, the chart of SP-013 Behavior 3, as a component with its styles: it receives months, texts already formatted and values, and knows nothing of the API. **Say when its properties are settled**: T-034 waits for it.
- `CategoryTotals` for the other two uses of the report: without shares, and for the groups (a name that is not a category, and a number of movements).
- All of it in the gallery, in both themes, with real lengths: 1, 2, 12 and 60 months; all at zero; a month below zero; amounts of seven digits; names of 60 characters.

## Contracts and boundaries

- [[0019-charts-are-plain-svg-beside-their-table]]: no chart library. Raw colours only in `tokens.css`; `chart-1` to `chart-3` stay as they are.
- Works in `web/src/components`, its own part of `components.css`, a new file of samples in `web/gallery`, [[design-system]]. No screen.

## Acceptance criteria covered

S-007/AC-3, AC-4 (chart and table), AC-13 (nothing by colour alone); SP-012/TC-1; SP-013/TC-1.

## Required tests

- Unit: the scale (round values, zero, below zero); which months have a label; the marks drawn for values known.
- Gallery: axe; no sideways scroll of the page at 320 px; no label over another; a picture in shades of grey and one in forced colours in which income, spending and the difference can still be told apart, looked at and described in the notes.
- In the notes: the order of reading of the report, and what a screen reader hears for one chart.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
