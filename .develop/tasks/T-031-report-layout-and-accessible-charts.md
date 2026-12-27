---
id: T-031
title: Report layout and accessible charts
spec: SP-012
story: S-007
owner: dev-ux
status: done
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

**The properties of `MonthColumns` are settled:** `label` (the name of the image), `columns` (`{ label, mark: 'in' | 'out' }`, one or two), `difference` (the name of the strip; without it there is none), `months` (oldest first: `month`, `name`, `values` as `{ cents, text }` in the order of `columns`, `difference`). Added later: `since` (`{ month, label }`), a dashed line where something starts; "Evolução" uses it for the card.

**Done**
- `web/src/components/MonthColumns.tsx`, `month-scale.ts` (scale, room, labels), `NoValue.tsx`; `CategoryTotals` without shares and for places (`headers.count`, `count`, a line without `kind`). Its smallest bar goes from 1.5% to 0.6% of the length: beside one very large total, the others all looked the same.
- `components.css` (its own part, colours of the system included, also for the bars that existed). Two corrections of what was there: a long label of a table in blocks takes two lines instead of pushing the amount out of the row; two figures beside a featured one share the width.
- Gallery: `gallery/report-samples.tsx`, `report-data.ts`, views `month-columns` and `report-totals`: 1, 2, 12 and 60 months, all at zero, below zero, seven digits, names of 60 characters. Design system: "Charts by month", "The reports", `CategoryTotals`.

**In shades of grey** (looked at): income is a white column with a grey line, spending is a dark full one, the difference is a mid grey on its own line, up or down. **In forced colours**: black outline, black full, and the strip black above or under its line; the month chosen has an outline. The three can be told apart in both.

**Order of reading of the report:** month and account; the three figures; what is missing; spending by category; places; fixed commitments; income. **What a screen reader hears for a chart:** the month shown and its values as a list, then one image, "Receitas e despesas por mês, de abril de 2025 a março de 2026. Os valores estão na tabela a seguir.", then the table.

**Tests:** `pnpm --dir web test` (`month-scale.test.ts` 15, `MonthColumns.test.tsx` 7) and `pnpm --dir web gallery:test` (`report.spec.ts` 6, and the scan with axe of every view in both themes at 320 and 1280 px). Results of the last full run: see [[T-034-evolution-screen-account-filter-and-accessibility-pass]].

- **Not verified:** Firefox and WebKit (not installed here); a real screen reader; print.
- **Skipped or deviated:** none.
- **Only the user can do:** none.

### After QA (cycle 08)

`MonthColumns`: `since` is now `{ months, label }`; new `partial` (the words for what is not whole), `note` of a month and `partial` of a value. What is not whole is told by a cut outline and by stripes, looked at in grey and in forced colours. See [[T-034-evolution-screen-account-filter-and-accessibility-pass]].
