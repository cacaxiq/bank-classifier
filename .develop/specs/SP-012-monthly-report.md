---
id: SP-012
title: Monthly report
type: feature
status: pending          # pending | in progress | accepted
order: 15
wave: 9
depends_on: [SP-008, SP-009, SP-011]
story: S-007
owners: [dev-backend, dev-ux, dev-frontend]
priority: 2
estimate: L
change:
version: 5
external:
date: 2026-12-26
---

# SP-012 Monthly report

## Goal

For any month with data Marta sees income, spending and balance; spending and income by category as a chart and a table; fixed commitments against the rest; the ten places where she spent most; what is still uncategorized — and from every figure she reaches the transactions that make it up, to the cent.

## Scope

Included: `GET /reports/months`; the summary for one month; the screen "Relatório" with its charts; drill-down from every figure to the filtered transaction list.

Not included: the evolution view, the account filter of the report and the keyboard and screen-reader pass of the report screens (SP-013); export or printing; yearly summary; budgets, forecasts, alerts.

## Behavior

Read [[architecture]] sections 3.2 (`Summary`, `CategoryTotal`, `listMonthsWithData`), 5 (Accessibility), 5.2 and [[prd]] assumption A6 (the month is that of the movement date).

**1. `GET /api/reports/months`** (optional `account_id`): the months that have at least one transaction, newest first.

**2. Monthly figures** come from `GET /api/reports/summary?from=M&to=M` (SP-004, with top groups since SP-009): income, spending, balance; `income_by_category` and `spending_by_category` with totals and shares in basis points adding up to exactly 10 000 per side (the "Por categorizar" line included on the side its transactions fall); `fixed_commitments_cents`, `other_spending_cents`, the fixed commitments' share of income (absent when income is zero); `internal_transfers`; `uncategorized` (count, in, out); `top_spending_groups` (10). Back-end work here is `reports/months`, anything the summary still lacks for these figures, and the drill-down filters of `GET /transactions` (`category_id`, `fixed_commitment`, `counted_as`, `group_id`, `direction`, month).

**3. Screen "Relatório"** (navigation entry; address carries the month as `YYYY-MM`).
- Month: opens on the most recent month with data. "Mês anterior" and "Mês seguinte" move between months **that have data** (disabled at the ends), and a select lists all of them by name ("março de 2026"). No data at all: "Ainda não há movimentos. Importe um ficheiro de extrato."
- Headline figures: "Receitas 1 500,00 €", "Despesas 1 000,00 €", "Receitas menos despesas 500,00 €"; a negative one is written with a minus sign ("Receitas menos despesas -200,00 €") and never signalled by colour alone.
- "Despesas por categoria": a horizontal bar chart and, beside or below it, a table with the same figures — Categoria, Total, Percentagem (one decimal, `45,5 %`) — largest first. Only categories with transactions in the month. The percentages shown add up to exactly 100 %: they are rounded from the basis points by largest remainder, in one function of the interface, which "Movimentos" uses too for its whole percentages.
- "Receitas por categoria": the same for income.
- "Compromissos fixos": "Compromissos fixos X €", "Outras despesas Y €", "Compromissos fixos em percentagem das receitas Z %" ("—" when the month has no income), and the list of fixed-commitment categories with their totals.
- "Onde gastou mais": the 10 groups with the highest spending in the month — Grupo, N.º de movimentos, Total.
- "Por categorizar": when the month has uncategorized transactions, "N movimentos por categorizar, no total de X € de saídas e Y € de entradas." with the link "Ver estes movimentos".
- Every figure is a link to "Movimentos" filtered to the transactions behind it, for that month: a category line → `category_id`; Receitas → `counted_as=income`; Despesas → `counted_as=spending`; Receitas menos despesas → `counted_as=counted`; Compromissos fixos → `fixed_commitment=true`; Outras despesas → `counted_as=spending` with `fixed_commitment=false`; a group → `group_id` with `direction=out`; Por categorizar → the system category's id. Addresses carry only ids, months and enumerated values.
- The figure is never called "Saldo": that word is the balance of the bank, in the person's own file.
- "Movimentos" already filters by `category_id` and `account_id` in the address (SP-006, SP-011); it gains the other filters and shows the active ones as text ("março de 2026 · Supermercado"), a way to clear them, and "Total destes movimentos" from the API's `sum_cents` — written in the sense of the figure it came from (spending as a positive amount) — which equals the figure to the cent.

**4. Charts** (designed by dev-ux, drawn as SVG from the same data as the table; no chart library). Each chart has a text alternative naming what it shows and is followed by its table; bars are labelled with category and value in text; categories are never told apart by colour alone; contrast meets AA.

## Acceptance criteria

- **S-007/AC-1** — Given transactions imported for several months, When Marta opens the report, Then the most recent month with data is shown and she can move to any other month that has data.
- **S-007/AC-2** — Given March has income of 1 500,00 € and spending of 1 000,00 € (internal transfers aside), When the March report is shown, Then it displays "Receitas 1 500,00 €", "Despesas 1 000,00 €" and "Receitas menos despesas 500,00 €"; with spending above income, that figure is shown as negative. *(Revised 2026-12-27.)*
- **S-007/AC-3** — Given the month's report, When Marta looks at spending, Then she sees every spending category that has transactions with its total and its share of the month's spending, ordered from largest to smallest, as a chart and as a table with the same figures; the shares add up to 100%.
- **S-007/AC-4** — Given the month's report, When Marta looks at income, Then she sees the same breakdown for income categories.
- **S-007/AC-5** — Given categories marked as fixed commitment, When the month's report is shown, Then it displays the total of fixed commitments, the total of other spending, and the fixed commitments as a percentage of the month's income, with the fixed-commitment categories listed.
- **S-007/AC-6** — Given the month's report, When it is shown, Then it lists the 10 groups with the highest spending in the month (as defined in [[S-006-group-transactions-by-merchant]]), each with count and total.
- **S-007/AC-7** — Given transactions still in "Por categorizar" in the month, When the report is shown, Then it states how many there are and their total, with a link to the list filtered to them.
- **S-007/AC-8** — Given any category, group or total in the report, When Marta selects it, Then she sees the transactions that make up that figure, and their sum equals the figure to the cent.
- **SP-012/TC-1** — Given the report screen, When the automated accessibility scan runs, Then it reports no serious violation, and each chart has a table with the same figures.
- **SP-012/TC-2** — Given 20 000 transactions over 24 months, When the report for a month is requested, Then it answers in under 2 seconds (measured and reported).

## Contracts and data

- Adds `listMonthsWithData`; uses `getSummary` and `listTransactions` with `counted_as`, `fixed_commitment`, `group_id`.
- Reads `categorized_transactions` only.

## Tasks

- [[T-030-months-with-data-and-drill-down-filters]] — dev-backend
- [[T-031-report-layout-and-accessible-charts]] — dev-ux
- [[T-032-monthly-report-screen-and-drill-down]] — dev-frontend

## Tests

- Unit: percentages from basis points, adding up to 100 with one decimal and with none; month names; chart geometry from data.
- Business: AC-2 and AC-5 with the story's figures; AC-3/AC-4 shares; AC-6 against the groups endpoint; AC-8 as a property — for every figure of a generated month, the `sum_cents` of its drill-down equals it; after an import is deleted (SP-016) the figures and the months no longer count it; TC-2.
- UI: AC-1 (navigation between months with data), AC-2 to AC-8 on synthetic data spanning three months — three engines.
- Accessibility: TC-1.

## Depends on

- SP-008: the fixed-commitment mark the person can change (AC-5) and renamed categories.
- SP-009: groups for the top ten (AC-6) and the `group_id` drill-down.
- SP-011: internal transfers and several accounts shown correctly in the figures and in the list reached by drill-down.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: only the place in the sequence, from 12 to 13, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 3 — 2026-12-27.** What changed: "Saldo" becomes "Receitas menos despesas", the name the figure has in "Movimentos" since SP-004; S-007/AC-2 copied again as revised. The percentages shown add up to 100 here and in "Movimentos" (QA finding 8 of cycle 04). Order 12, wave the same. Why: QA finding 1 of cycle 04: the word is taken for the bank balance. The code keeps `balance_cents`. Tasks updated: T-030, T-032. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 4 — 2026-12-27.** What changed: order 13, wave 9; the report after an import is deleted is tested here. Task updated: T-030. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 5 — 2026-12-27.** What changed: only the place in the sequence (order 15): SP-017 and SP-018 come first ([[plan]]). Wave, dependencies and content are the same.
