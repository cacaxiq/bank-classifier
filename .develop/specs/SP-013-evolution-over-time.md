---
id: SP-013
title: Evolution over time and account filter on the reports
type: feature
status: pending          # pending | in progress | accepted
order: 16
wave: 10
depends_on: [SP-012]
story: S-007
owners: [dev-backend, dev-frontend]
priority: 3
estimate: M
change:
version: 6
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
- Range: when given, `from`–`to` inclusive (at most 60 months, otherwise `422 validation_failed`). Default: `to` is the most recent month with data and `from` is eleven months before it — twelve calendar months — or, when the data covers fewer than twelve months, the earliest month with data. Examples: data from January 2025 to March 2026 gives April 2025 to March 2026; data in November 2025 and February 2026 only gives November 2025 to February 2026, with December and January at zero. With `account_id`, "month with data" means of that account, as in `listMonthsWithData`; `category_id` never changes the range. No data: an empty list.
- One point per month of the range, **every month included** — a month without transactions has zeros. Each point: income, spending, balance, calculated exactly as the monthly summary (internal transfers not counted).
- With `category_id`: each point also has `category_total_cents` (in the sense of the category's kind: spending positive for a spending category), `category_change_cents` against the previous point and `category_change_basis_points`, which is absent when the previous month's total is zero. The first point has no change.

**2. Screen "Evolução"** (navigation entry; address carries months, account id, category id).
- Controls: "De" and "Até" (months; default as above), "Conta" ("Todas as contas" or one), "Categoria" ("Nenhuma" or one category).
- Chart: per month, Receitas and Despesas as paired bars and "Receitas menos despesas" as a labelled value; then the table Mês, Receitas, Despesas, Receitas menos despesas. Months with zero are shown.
- With a category chosen: a second chart and table — Mês, Total da categoria, Diferença para o mês anterior (`+12,00 €` / `-5,50 €`), Variação (`+10,0 %`; "—" when the previous month is zero or for the first month).
- Fewer than two months with data: the screen says "São precisos pelo menos dois meses com movimentos para comparar." and still shows the table for what exists.
- A month in the table links to its monthly report.

**3. Account filter on the reports.** "Relatório" gains the control "Conta" with the same options; chosen account applies to every figure, to the months offered, to the top groups and to the drill-down links. Without a filter the figures cover all accounts, internal transfers not counted.

**4. Keyboard and screen reader, both report screens.** Every control is reachable in a logical order with visible focus; every figure is text in the page (not only inside a chart); charts have a text alternative and their table; month navigation and filters announce the change (the page heading or a live region states the month and account shown); differences use `+`/`-` signs and words, never colour alone.

## Acceptance criteria

- **S-007/AC-9** — Given data for at least two months, When Marta opens the evolution view, Then she sees, per month, income, spending and balance for the last 12 months with data (or a range she chooses), as a chart and as a table. "The last 12 months with data" is the twelve calendar months that end at the most recent month with data — or, when the data covers fewer than twelve months, the months from the earliest month with data to the most recent; months without transactions inside that range appear with zero (AC-11). *(Clarified 2026-12-27.)*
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

- Unit: default range — more than twelve months of data, exactly twelve, fewer than twelve (starts at the earliest month with data), a gap inside a short history, one month, none; zero months filled; change in cents and basis points, absent on zero.
- Business: AC-9, AC-10, AC-11, AC-12 at the API with synthetic data over 14 months and two accounts, and AC-9 again with a history of four calendar months with a gap; each point equals the monthly summary of that month.
- UI: AC-9 to AC-12 — three engines.
- Accessibility: AC-13 — axe on both screens, a scripted keyboard-only pass of both (every control and figure reached), and assertions on accessible names, table captions and live announcements. A manual screen-reader pass is listed for QA.

## Depends on

- SP-012: the monthly report screen that receives the account filter and the accessibility pass; the charts' design.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-007/AC-9 copied again as clarified; the default range spelled out for a history shorter than twelve months — it starts at the earliest month with data — with examples and tests, and what "month with data" means when an account or a category is chosen. The calculation is the one of version 1; no contract or schema change. Why: the PO confirmed reading R2 and added the short-history case. Tasks updated: T-033, T-034. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 13 to 14, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: "Saldo" becomes "Receitas menos despesas", one name for one figure ([[SP-012-monthly-report]] version 3); order 13. No criterion changed: S-007/AC-9 names no label. Task updated: T-034. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 5 — 2026-12-27.** What changed: only the place in the sequence (order 14, wave 10).

- **Version 6 — 2026-12-27.** What changed: only the place in the sequence (order 16): SP-017 and SP-018 come first ([[plan]]). Wave, dependencies and content are the same.
