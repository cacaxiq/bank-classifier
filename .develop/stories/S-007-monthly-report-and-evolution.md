---
id: S-007
title: Monthly report and evolution over time
status: pending          # pending | in progress | accepted
priority: 7
mvp: true
change:
date: 2026-12-26
---

# S-007 Monthly report and evolution over time

As Marta, I want a report for each month and a view of how the months compare, covering what came in and what went out, so that I know where I spend most, how much is already committed and whether things are getting better or worse.

## Acceptance criteria

- **AC-1** — Given transactions imported for several months, When Marta opens the report, Then the most recent month with data is shown and she can move to any other month that has data.
- **AC-2** — Given March has income of 1 500,00 € and spending of 1 000,00 € (internal transfers aside), When the March report is shown, Then it displays "Receitas 1 500,00 €", "Despesas 1 000,00 €" and "Receitas menos despesas 500,00 €"; with spending above income, that figure is shown as negative. *(Revised 2026-12-27.)*
- **AC-3** — Given the month's report, When Marta looks at spending, Then she sees every spending category that has transactions with its total and its share of the month's spending, ordered from largest to smallest, as a chart and as a table with the same figures; the shares add up to 100%.
- **AC-4** — Given the month's report, When Marta looks at income, Then she sees the same breakdown for income categories.
- **AC-5** — Given categories marked as fixed commitment, When the month's report is shown, Then it displays the total of fixed commitments, the total of other spending, and the fixed commitments as a percentage of the month's income, with the fixed-commitment categories listed.
- **AC-6** — Given the month's report, When it is shown, Then it lists the 10 groups with the highest spending in the month (as defined in [[S-006-group-transactions-by-merchant]]), each with count and total.
- **AC-7** — Given transactions still in "Por categorizar" in the month, When the report is shown, Then it states how many there are and their total, with a link to the list filtered to them.
- **AC-8** — Given any category, group or total in the report, When Marta selects it, Then she sees the transactions that make up that figure, and their sum equals the figure to the cent.
- **AC-9** — Given data for at least two months, When Marta opens the evolution view, Then she sees, per month, income, spending and balance for the last 12 months with data (or a range she chooses), as a chart and as a table. "The last 12 months with data" is the twelve calendar months that end at the most recent month with data — or, when the data covers fewer than twelve months, the months from the earliest month with data to the most recent; months without transactions inside that range appear with zero (AC-11). *(Clarified 2026-12-27.)*
- **AC-10** — Given the evolution view, When Marta picks one category, Then she sees that category's total per month over the same range, and for each month the difference from the previous month in euros and in percent.
- **AC-11** — Given a month inside the range with no transactions, When the evolution view is shown, Then the month appears with zero rather than being left out.
- **AC-12** — Given several accounts, When Marta filters the report or the evolution by one account, Then all figures reflect that account only; without a filter they cover all accounts, with internal transfers not counted.
- **AC-13** — Given any report screen, When it is used with the keyboard only and with a screen reader, Then every figure is reachable and readable, and no information depends on colour alone.

## Out of scope

- Export or printing of the report; yearly summary; forecasts, budgets, alerts, advice or comparisons with other people.

## Notes

- The month of a transaction is that of its movement date (assumption A6 in the PRD).
- A refund in a spending category reduces that category ([[S-005-checking-and-card-without-double-counting]] AC-8).
- Depends on [[S-004-manage-categories-and-rules]], [[S-005-checking-and-card-without-double-counting]] and [[S-006-group-transactions-by-merchant]].

## Revisions

- **Version 2 — 2026-12-27.** AC-2: "Saldo 500,00 €" becomes "Receitas menos despesas 500,00 €". The figure and its calculation are the same. Reason: QA finding 1 of cycle 04 — "Saldo" is taken for the balance of the bank, which the person sees under that name in her own file, and the two never match; SP-004 already shows the new name, and one figure has one name. Decided by the team under the owner's autonomy grant; alternative: keep "Saldo" with an explanation beside it. Version 1 is the text approved with the backlog.
