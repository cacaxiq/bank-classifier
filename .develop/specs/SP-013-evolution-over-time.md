---
id: SP-013
title: Evolution over time and account filter on the reports
type: feature
status: in progress
order: 15
wave: 11
depends_on: [SP-012, SP-019]
story: S-007
owners: [dev-backend, dev-frontend]
priority: 1
estimate: M
change: C-017
version: 8
external:
date: 2026-12-26
---

# SP-013 Evolution over time and account filter on the reports

## Goal

Marta compares months: what came in, what went out and the difference over the last twelve months as a chart and a table, one category followed month by month with its change, for all accounts or for one — and both report screens work with the keyboard and a screen reader alone.

## Scope

Included: `GET /reports/evolution`; the screen "Evolução"; the proof of the account filter on "Relatório" and "Evolução"; the keyboard and screen-reader pass of both.

Not included: forecasts, yearly summary, averages and trends, two categories side by side, export.

## Behavior

Read [[architecture]] sections 3.2 (`Evolution`), 5.2 and [[0019-charts-are-plain-svg-beside-their-table]].

**1. `GET /api/reports/evolution`** — optional `from`, `to`, `account_id`, `category_id`.
- **Range**, both ends included. Without `to`: the most recent month with data. Without `from`: eleven months before `to` or, when it is later, the earliest month with data. Examples: data from January 2025 to March 2026 gives April 2025 to March 2026; data in November 2025 and February 2026 only gives November 2025 to February 2026, with December and January at zero. With `account_id`, "month with data" is of that account, as in `listMonthsWithData`; `category_id` never changes the range. `from` after `to`, or more than 60 months: `422 validation_failed`. No data and no range asked: an empty list.
- **One point for each month of the range**, the oldest first, those without transactions at zero. Each has `income_cents`, `spending_cents`, `balance_cents`, equal to those of the summary of that month.
- **With `category_id`**, of kind income or spending (another kind or unknown: `422 validation_failed`): `category_total_cents`, positive in the sense of its kind; `category_change_cents`, against the point before; `category_change_basis_points`, of that change against the size of the total before (its value without sign), absent when that is zero. The first point has no change.
- **What is needed to read it right:** `first_movement_date` and `last_movement_date` of the range and account, and `older_card_payments` for them, as in the summary.

**2. Screen "Evolução"** (navigation entry; `/evolucao` with `from`, `to`, `account_id`, `category_id`; without `from` and `to`, the default range).
- **Controls**, in one row above everything: "De" and "Até", selects with every month from the earliest to the most recent with data (the browser's own month field does not exist in Firefox nor in Safari); "Conta" (`AccountFilter`); "Categoria", "Nenhuma" or one, by kind, without internal transfers nor "Por categorizar". Another account goes back to the default range. `from` after `to`: the other end moves to the same month. More than 60 months: "Escolha no máximo 60 meses." under "De", and the figures stay.
- **"Receitas e despesas por mês"**: the chart of Behavior 3, then the table Mês, Receitas, Despesas, Receitas menos despesas, the most recent month first. The month is a link to its report, with the account.
- **With a category**, first a panel with its name: its chart, then the table Mês, Total, Diferença para o mês anterior (`+12,00 €`, `-5,50 €`), Variação (`+10%`, `-3%`; "—" when there is none). The total is a link to its movements of that month.
- **What is missing**, in a note under the first heading and only when it applies: "Os movimentos vão de 03/04/2025 a 14/03/2026: o primeiro e o último mês podem não estar completos." when the first date is not the first day of its month or the last is not the last day of its; and the note about card payments without purchases (SP-019 Behavior 8), for the range. Without them, spending that seems to rise when the card file begins would be read as true.
- **One month only with data:** "São precisos pelo menos dois meses com movimentos para comparar." in place of the chart; the table stays. No data: as "Relatório".

**3. The chart of months** (`MonthColumns`, built by T-031 in SP-012).

| | |
|---|---|
| **Questions it answers at a glance** | In which months did more go out than came in? Which month was the most expensive? With a category: is it going up or down? |
| **Form** | Two columns for each month, income on the left and spending on the right, from one zero line and on one scale. Under them, on the same months and the same scale, a low strip with "Receitas menos despesas": up from its line when positive, down when negative. With a category: one column for each month and no strip |
| **Without colour** | Income is an outline and spending is full, always in this order; the strip tells by the side of the line. A legend with the same marks and the words. The colours are `chart-2`, `chart-1` and `chart-3`, checked for both themes |
| **Numbers at hand** | The table is right under it with every value. In the chart, a line of text above the columns has the three values of one month: the most recent at first, the one under the pointer or touched after. It is text that keeps its height, not a floating box. Nothing is only there |
| **Scale** | From zero; three or four lines at round values ("0", "1 000 €", "2 000 €"). A total below zero goes under the line. All at zero: the lines and no columns |
| **Months** | Short names, "abr", with the year under the first one and under each January. When they do not fit, every second or third |
| **At 320 px** | Twelve months fit without scrolling: each at least 16 px wide, with the values of the scale over the lines and not beside them. With more months than fit, the drawing scrolls sideways inside its own frame, which takes the focus and starts at the most recent; the page never scrolls sideways |
| **For a screen reader** | One image, named "Receitas e despesas por mês, de abril de 2025 a março de 2026. Os valores estão na tabela a seguir."; nothing inside it is read |
| **Forced colours, print** | The marks take the colours of the system: outline against full still tells them apart |

**4. Account filter on the reports.** Built in "Relatório" by SP-012 and here in "Evolução"; proved here in both, with every link they lead to.

**5. Keyboard and screen reader, both report screens.** Every control and link is reached in the order of reading, with visible focus; every figure is text in the page; each table has a caption and row headers; a change of month, range, account or category is announced with what is shown now; differences have `+` or `-`, never only colour.

## Acceptance criteria

- **S-007/AC-9** — Given data for at least two months, When Marta opens the evolution view, Then she sees, per month, income, spending and balance for the last 12 months with data (or a range she chooses), as a chart and as a table. "The last 12 months with data" is the twelve calendar months that end at the most recent month with data — or, when the data covers fewer than twelve months, the months from the earliest month with data to the most recent; months without transactions inside that range appear with zero (AC-11). *(Clarified 2026-12-27.)*
- **S-007/AC-10** — Given the evolution view, When Marta picks one category, Then she sees that category's total per month over the same range, and for each month the difference from the previous month in euros and in percent.
- **S-007/AC-11** — Given a month inside the range with no transactions, When the evolution view is shown, Then the month appears with zero rather than being left out.
- **S-007/AC-12** — Given several accounts, When Marta filters the report or the evolution by one account, Then all figures reflect that account only; without a filter they cover all accounts, with internal transfers not counted.
- **S-007/AC-13** — Given any report screen, When it is used with the keyboard only and with a screen reader, Then every figure is reachable and readable, and no information depends on colour alone.
- **SP-013/TC-1** — Given both report screens in both themes and at 320 and 1280 px, with 1, 2, 12 and 60 months, Then the page never scrolls sideways, no label is over another, and axe reports no serious violation.
- **SP-013/TC-2** — Given a range whose last movement is on the 14th, and card payments without purchases inside it, When "Evolução" is shown, Then it says that the month may not be complete and how many payments have no purchases here; given whole months and none of those payments, Then neither is said.
- **SP-013/TC-3** — Given 20 000 transactions over 60 months, When the evolution is requested, with and without a category, Then it answers in under 2 seconds (measured and reported).

## Contracts and data

- `getEvolution`, `Evolution`, `EvolutionPoint`, written by T-073 (SP-019). Uses `listMonthsWithData`, and `account_id` on it and on `getSummary`.
- Reads `categorized_transactions` only.

## Tasks

1. At the same time: [[T-033-evolution-calculation-and-api]] — dev-backend · [[T-034-evolution-screen-account-filter-and-accessibility-pass]] — dev-frontend
2. [[T-080-a-year-of-two-accounts-end-to-end]] — dev-frontend

## Tests

- Unit: the range — more than twelve months of data, exactly twelve, fewer, a gap in a short history, one month, none, only one end given; months at zero; change in cents and in basis points, from a negative total, absent on zero. The scale of the chart (round values, all at zero, below zero) and which months have a label.
- Business: AC-9 to AC-12 at the API with synthetic data of 14 months and two accounts, and AC-9 again with four calendar months and a gap; each point equals the summary of its month, as a property; TC-3.
- UI: AC-9 to AC-12, TC-2 — three engines.
- Accessibility: AC-13 — axe on both screens, a scripted pass of both with the keyboard only (every control and figure reached), names, captions and announcements; TC-1. The pass with a real screen reader is listed for QA.

## Depends on

- SP-012: the report that receives the pass, the months with data, the movements of a month and the chart.
- SP-019: the note about card payments without purchases.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-007/AC-9 copied again as clarified; the default range spelled out for a history shorter than twelve months — it starts at the earliest month with data — with examples and tests, and what "month with data" means when an account or a category is chosen. The calculation is the one of version 1; no contract or schema change. Why: the PO confirmed reading R2 and added the short-history case. Tasks updated: T-033, T-034. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 13 to 14, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: "Saldo" becomes "Receitas menos despesas", one name for one figure ([[SP-012-monthly-report]] version 3); order 13. No criterion changed: S-007/AC-9 names no label. Task updated: T-034. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 5 — 2026-12-27.** What changed: only the place in the sequence (order 14, wave 10).

- **Version 6 — 2026-12-27.** What changed: only the place in the sequence (order 16): SP-017 and SP-018 come first ([[plan]]). Wave, dependencies and content are the same.

- **Version 7 — 2026-12-27.** Prepared for cycle 08, which it shares with SP-012 (its tasks that need another of SP-012 name it). What changed: order 15; the chart is defined, with a strip for the difference instead of twelve labels that do not fit in 320 px; "De" and "Até" are lists, because two of the three browsers have no month field; the answer says which dates it covers and which card payments have no purchases, so that months without the card are not read as cheap months; a category of internal transfers or "Por categorizar" cannot be followed; changes are whole percentages. TC-1 to TC-3 new. No story criterion changed. Tasks: T-080 new; T-033, T-034 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 8 — 2026-12-27.** After the checks of cycle 08, where this differs from the behavior above, this wins: the place where a card begins is marked whenever its movements start inside the range (`Account.first_movement_date`), whatever is known of older bills; the months before it, and a month that is not over, are shown as incomplete in the drawing and in the table; a category followed says how much is still uncategorized in the period; the card note is one sentence. Why: the figures were right and could still lead to a wrong conclusion. Decided by the team under the owner's autonomy grant.
