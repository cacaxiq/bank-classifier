---
id: SP-013
title: Evolution over time and account filter on the reports
type: feature
status: pending          # pending | in progress | accepted
order: 13
wave: 9
depends_on: [SP-012]
story: S-007
owners: [dev-backend, dev-frontend]
priority: 3
estimate: M
change:
version: 1
external:
date: 2026-12-26
---

# SP-013 Evolution over time and account filter on the reports

## Goal

Marta compares months: income, spending and balance over the last twelve months as a chart and a table, one category followed month by month with its change, either for all accounts or for one — and both report screens work with the keyboard and a screen reader alone.

## Scope

Included: `GET /reports/evolution`; the screen "Evolução"; the account filter on "Relatório" and "Evolução"; the keyboard and screen-reader pass of both.

Not included: forecasts, yearly summary, comparisons with other people, export.

## Behavior

Read [[architecture]] sections 3.2 (`Evolution`), 5.2.

**1. `GET /api/reports/evolution`** — optional `from`, `to`, `account_id`, `category_id`.
- Range: when given, `from`–`to` inclusive (at most 60 months, otherwise `422 validation_failed`). Default: `to` is the most recent month with data and `from` is eleven months before it, or the earliest month with data if that is later. No data: an empty list.
- One point per month of the range, **every month included** — a month without transactions has zeros. Each point: income, spending, balance, calculated exactly as the monthly summary (internal transfers not counted).
- With `category_id`: each point also has `category_total_cents` (in the sense of the category's kind: spending positive for a spending category), `category_change_cents` against the previous point and `category_change_basis_points`, which is absent when the previous month's total is zero. The first point has no change.

**2. Screen "Evolução"** (navigation entry; address carries months, account id, category id).
- Controls: "De" and "Até" (months; default as above), "Conta" ("Todas as contas" or one), "Categoria" ("Nenhuma" or one category).
- Chart: per month, Receitas and Despesas as paired bars and Saldo as a labelled value; then the table Mês, Receitas, Despesas, Saldo. Months with zero are shown.
- With a category chosen: a second chart and table — Mês, Total da categoria, Diferença para o mês anterior (`+12,00 €` / `-5,50 €`), Variação (`+10,0 %`; "—" when the previous month is zero or for the first month).
- Fewer than two months with data: the screen says "São precisos pelo menos dois meses com movimentos para comparar." and still shows the table for what exists.
- A month in the table links to its monthly report.

**3. Account filter on the reports.** "Relatório" gains the control "Conta" with the same options; chosen account applies to every figure, to the months offered, to the top groups and to the drill-down links. Without a filter the figures cover all accounts, internal transfers not counted.

**4. Keyboard and screen reader, both report screens.** Every control is reachable in a logical order with visible focus; every figure is text in the page (not only inside a chart); charts have a text alternative and their table; month navigation and filters announce the change (the page heading or a live region states the month and account shown); differences use `+`/`-` signs and words, never colour alone.

## Acceptance criteria

- **S-007/AC-9** — Given data for at least two months, When Marta opens the evolution view, Then she sees, per month, income, spending and balance for the last 12 months with data (or a range she chooses), as a chart and as a table.
- **S-007/AC-10** — Given the evolution view, When Marta picks one category, Then she sees that category's total per month over the same range, and for each month the difference from the previous month in euros and in percent.
- **S-007/AC-11** — Given a month inside the range with no transactions, When the evolution view is shown, Then the month appears with zero rather than being left out.
- **S-007/AC-12** — Given several accounts, When Marta filters the report or the evolution by one account, Then all figures reflect that account only; without a filter they cover all accounts, with internal transfers not counted.
- **S-007/AC-13** — Given any report screen, When it is used with the keyboard only and with a screen reader, Then every figure is reachable and readable, and no information depends on colour alone.

## Contracts and data

- Adds `getEvolution`, `Evolution`. Uses `account_id` on `getSummary`, `listMonthsWithData`, `listGroups`.
- Reads `categorized_transactions` only.

## Tasks

- [[T-033-evolution-calculation-and-api]] — dev-backend
- [[T-034-evolution-screen-account-filter-and-accessibility-pass]] — dev-frontend

## Tests

- Unit: default range; zero months filled; change in cents and basis points, absent on zero.
- Business: AC-9, AC-10, AC-11, AC-12 at the API with synthetic data over 14 months and two accounts; each point equals the monthly summary of that month.
- UI: AC-9 to AC-12 — three engines.
- Accessibility: AC-13 — axe on both screens, a scripted keyboard-only pass of both (every control and figure reached), and assertions on accessible names, table captions and live announcements. A manual screen-reader pass is listed for QA.

## Depends on

- SP-012: the monthly report screen that receives the account filter and the accessibility pass; the charts' design.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
