---
id: SP-012
title: Monthly report
type: feature
status: in progress
order: 14
wave: 10
depends_on: [SP-006, SP-011, SP-019]
story: S-007
owners: [dev-backend, dev-ux, dev-frontend]
priority: 1
estimate: L
change: C-016
version: 6
external:
date: 2026-12-26
---

# SP-012 Monthly report

## Goal

For any month with data Marta sees what came in, what went out and the difference; where the money went by category; fixed commitments against the rest; the ten places where she spent most; what is still uncategorized — and from every figure she reaches the movements that make it up, to the cent.

## Scope

Included: `GET /reports/months`; the calculation of groups, `top_spending_groups` in the summary and `group_id` in `GET /transactions`; the screen "Relatório"; the filters of "Movimentos" that the report leads to; the components of the charts, also for SP-013.

Not included: the evolution view and the proof of the account filter and of the keyboard and screen reader (SP-013); the screen "Grupos", `GET /reports/groups` and categorizing a group (SP-009); export or printing; yearly summary; budgets, forecasts, alerts.

**Already built, not to be built again:** the summary for a period with every figure below but the groups (SP-004); `from`, `to`, `category_id`, `direction`, `fixed_commitment` and `counted_as` in `GET /transactions` (SP-004); the block `CategoryTotals`, a table whose rows have a bar (SP-004); `AccountFilter` (SP-011).

## Behavior

Read [[architecture]] sections 3.1 (nothing derived from a description in an address), 3.2, 5 (Accessibility), 5.2; [[0019-charts-are-plain-svg-beside-their-table]]; [[design-system]].

**1. `GET /api/reports/months`** (optional `account_id`): `{ "months": ["2026-03", …] }`, those that have at least one transaction, of any kind, newest first. No data: an empty list.

**2. Groups.** The group key is a pure function in `core`, calculated on read, never stored and never sent: the normalized description with every sequence of digits removed and spaces collapsed; the normalized description itself when no letter is left, so that rows that are only a number are not all put together. "COMPRA 1234 PINGO DOCE GAIA" and "Compra 5521 Pingo Doce Gaia" have the key `compra pingo doce gaia`.
- `Summary.top_spending_groups`: the 10 groups with the highest money-out total in the period and account of the summary, internal transfers excluded. Ordered by total, largest first, then name. Each `Group` has `group_id` (the id of its most recent transaction in that scope, ties by id; opaque), `name` (the original description of that transaction without its sequences of digits and with spaces collapsed; the whole description when no letter is left), `transaction_count` and `total_cents` (positive).
- `GET /api/transactions?group_id=<transaction id>`: only the transactions whose key equals that of this transaction, together with the other filters and both orders. Unknown or of another owner: `404 not_found`.

**3. Address of "Relatório".** `/relatorio`, with `month` (`YYYY-MM`) and `account_id`, both optional. Navigation entry "Relatório".
- Without `month`, or with something that is not a month: the most recent month with data, of that account when there is one.
- "Mês anterior" and "Mês seguinte" go to the nearest month **with data** (disabled at the ends); a select "Mês" lists all of them by name ("março de 2026"). A change of month keeps the account, goes into the browser history, keeps the focus where it is and announces "Relatório de março de 2026" with the account when there is one.
- The control "Conta" (`AccountFilter`), beside the month. Another account keeps the month when it has data there, otherwise goes to its most recent. It applies to every figure and link.
- A month without data in the address (a link from "Evolução"): "Não há movimentos em agosto de 2025." and the controls; the two buttons go to the nearest months on each side.
- No data at all: "Ainda não há movimentos. Importe um ficheiro de extrato." with "Importar ficheiro".
- While another month is on its way the one shown stays, dimmed. A reading that fails: `Failure`; an answer to an earlier choice is dropped.

**4. The report**, in this order. One reading of `getSummary` with `from` = `to` = the month.
1. **Figures:** "Receitas menos despesas" (featured, with the dates it covers as its note, so that a month not finished shows), "Receitas", "Despesas". A negative one has the minus sign. Never "Saldo", which is the balance of the bank.
2. **What to know about this month**, only when it applies: "N movimentos por categorizar: X € de saídas e Y € de entradas." with "Ver estes movimentos"; and the note about card payments without purchases (SP-019 Behavior 8), for this month.
3. **"Despesas por categoria"**: `CategoryTotals`, largest first, only categories with movements. It is the chart and the table in one: each row has name, bar, share and total.
4. **"Onde gastou mais"**: the 10 groups, in a table with the same bars: Grupo, N.º de movimentos, Total.
5. **"Compromissos fixos"**: "Compromissos fixos X €", "Outras despesas Y €", "Compromissos fixos em percentagem das receitas: Z%" ("—" without income), and the categories that are fixed commitments with their totals, in `CategoryTotals` without shares.
6. **"Receitas por categoria"**: as 3.

**5. Percentages.** Whole, in the report and in "Movimentos", so that the same figure has the same text in both: rounded from the basis points by largest remainder, in one function of `web/src/format`, and add up to exactly 100. A share above zero that gets 0 is written "<1%" and counts as 0 in that sum. The share of fixed commitments in the income is not part of a whole: rounded to the nearest, and can be above 100.

**6. Every figure is a link** to "Movimentos" with these parameters, always with `from` and `to` of the month and the `account_id` chosen. The test of Behavior 8 has one line for each.

| Figure | Parameters |
|---|---|
| Receitas · Despesas · Receitas menos despesas | `counted_as=income` · `spending` · `counted` |
| A category | `category_id` |
| "Por categorizar" on the side of spending · of income | `category_id` and `direction=out` · `in` |
| Por categorizar, in block 2: X € · Y € · "Ver estes movimentos" | `category_id` and `direction=out` · `in` · neither |
| Compromissos fixos · Outras despesas | `counted_as=spending` and `fixed_commitment=true` · `false` |
| A group | `group_id`, `direction=out` and `counted_as=counted` |

Addresses carry only ids, months and enumerated values.

**7. "Movimentos" gains the filters** `from`, `to`, `counted_as`, `fixed_commitment`, `direction` and `group_id` in the address, beside `category_id` and `account_id`. A value that is not accepted is ignored.
- With any of the new ones, the panel "Resumo" is not shown nor asked for: it speaks of everything, and beside a month it would be taken for that month. Above the list, in its place: what it is limited to, as text, "março de 2026 · Supermercado · Cartão"; "Total destes movimentos: 123,45 €"; "Voltar ao relatório" (the same month and account), when `from` equals `to`; and "Mostrar todos os movimentos", which keeps the account.
- The parts of that text: the month, or "de abril de 2025 a março de 2026"; the category; "Receitas", "Despesas" or "Receitas e despesas" for `counted_as`; "Compromissos fixos" or "Outras despesas" in place of "Despesas"; "Entradas" or "Saídas" for `direction`, without a group; "Movimentos como «{descrição do primeiro}»" for a group.
- The total is the `sum_cents` of the list, in the sense of the figure it came from: with the sign turned for spending (`counted_as=spending`, a category of kind spending, or `direction=out`). It changes when a correction takes a movement out.
- A list that a category alone limits is as today, summary included, plus the total.
- The walk of SP-018 holds: another value of any filter is another list and starts at its first page. "Mais repetidos primeiro" is offered, as today, when the category is "Por categorizar", also with a month.
- `404` for a group: "Este grupo já não existe: os movimentos dele foram eliminados." and "Mostrar todos os movimentos".

**8. A figure and its list cannot differ**: both are calculated from the same rows. Proved for every line of Behavior 6 on generated months.

**9. What each chart answers at a glance.** Plain SVG and CSS; no dependency.

| Chart | Question | How it is read without colour | At 320 px |
|---|---|---|---|
| Spending by category, income by category | Where did most of it go? | The order, the length on one common line, and the name, the share and the total written in each row. One colour for a side; the bar of what is uncategorized is only an outline | The bar goes under the name; nothing scrolls sideways |
| Where I spent most | Which places take most? | The same | The same; the number of movements goes under the name |
| Months (used by SP-013) | See SP-013 Behavior 3 | | |

No pie and no colour for each category: with twelve or more they cannot be told apart. The bars are hidden from a screen reader, because the row says everything they show. In both themes with the tokens `chart-1` and `chart-2`, already checked at 3:1 against the panel; in forced colours the bar takes the colour of text.

## Acceptance criteria

- **S-007/AC-1** — Given transactions imported for several months, When Marta opens the report, Then the most recent month with data is shown and she can move to any other month that has data.
- **S-007/AC-2** — Given March has income of 1 500,00 € and spending of 1 000,00 € (internal transfers aside), When the March report is shown, Then it displays "Receitas 1 500,00 €", "Despesas 1 000,00 €" and "Receitas menos despesas 500,00 €"; with spending above income, that figure is shown as negative. *(Revised 2026-12-27.)*
- **S-007/AC-3** — Given the month's report, When Marta looks at spending, Then she sees every spending category that has transactions with its total and its share of the month's spending, ordered from largest to smallest, as a chart and as a table with the same figures; the shares add up to 100%.
- **S-007/AC-4** — Given the month's report, When Marta looks at income, Then she sees the same breakdown for income categories.
- **S-007/AC-5** — Given categories marked as fixed commitment, When the month's report is shown, Then it displays the total of fixed commitments, the total of other spending, and the fixed commitments as a percentage of the month's income, with the fixed-commitment categories listed.
- **S-007/AC-6** — Given the month's report, When it is shown, Then it lists the 10 groups with the highest spending in the month (as defined in [[S-006-group-transactions-by-merchant]]), each with count and total.
- **S-007/AC-7** — Given transactions still in "Por categorizar" in the month, When the report is shown, Then it states how many there are and their total, with a link to the list filtered to them.
- **S-007/AC-8** — Given any category, group or total in the report, When Marta selects it, Then she sees the transactions that make up that figure, and their sum equals the figure to the cent.
- **SP-012/TC-1** — Given the report screen, in both themes and at 320 and 1280 px, When the automated accessibility scan runs, Then it reports no serious violation, nothing scrolls sideways, and each bar is in a row that has its name and its figure in text.
- **SP-012/TC-2** — Given 20 000 transactions over 24 months, When the report for a month is requested, and the summary of everything, Then each answers in under 2 seconds (measured and reported).
- **SP-012/TC-3** — Given shares that rounded one by one add up to 99 or 101, When they are shown in the report and in "Movimentos", Then both show the same percentages and they add up to 100.
- **SP-012/TC-4** — Given a list reached from the report, When it is shown, Then "Resumo" is not there, the filters are said in text, the total equals the figure followed, and "Voltar ao relatório" leads to the same month and account.
- **SP-012/TC-5** — Given a movement whose group has another in a category of kind internal transfer, Then the total of the group, its number and the list it leads to leave that one out.

## Contracts and data

- Written by [[T-073-contract-of-the-reports-and-of-the-corrections]] (SP-019), before this spec starts: `listMonthsWithData` (`MonthsWithData`), `Group`, `Summary.top_spending_groups`, `group_id` and `404` on `listTransactions`.
- Reads `categorized_transactions` only. No migration, no new dependency.

## Tasks

1. At the same time: [[T-031-report-layout-and-accessible-charts]] — dev-ux · [[T-030-months-with-data-and-drill-down-filters]] — dev-backend · [[T-077-movements-behind-a-figure]] — dev-frontend
2. [[T-032-monthly-report-screen-and-drill-down]] — dev-frontend

## Tests

- Unit: percentages that add up to 100, with negative lines and with "<1%"; the group key (case, accents, digits, spaces, a description of digits only); names of months; the words of the filters.
- Business: AC-2 and AC-5 with the figures of the story; AC-3 and AC-4 shares; AC-6 with the three descriptions of S-006/AC-1 as one group; AC-8 as a property, one case for each line of Behavior 6; after an import is deleted the months, the groups and the figures no longer count it; TC-2, TC-5; no free text in a query parameter (the contract test that exists).
- UI: AC-1 to AC-8 on synthetic data of three months, TC-3, TC-4 — three engines.
- Accessibility: TC-1.

## Depends on

- SP-006: the list with its category control and the uncategorized ones first by repetition, which the report leads to.
- SP-011: internal transfers, several accounts and the account filter.
- SP-019: the note about card payments without purchases, and the contract, written once for the three specs.

**Not dependencies.** SP-008: the starting categories already have the mark of fixed commitment, and names and kinds are read at each request, so whatever SP-008 changes shows here by itself. SP-009: this spec builds the calculation of groups that AC-6 needs, and SP-009 builds its screen on it.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: only the place in the sequence, from 12 to 13, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 3 — 2026-12-27.** What changed: "Saldo" becomes "Receitas menos despesas", the name the figure has in "Movimentos" since SP-004; S-007/AC-2 copied again as revised. The percentages shown add up to 100 here and in "Movimentos" (QA finding 8 of cycle 04). Order 12, wave the same. Why: QA finding 1 of cycle 04: the word is taken for the bank balance. The code keeps `balance_cents`. Tasks updated: T-030, T-032. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 4 — 2026-12-27.** What changed: order 13, wave 9; the report after an import is deleted is tested here. Task updated: T-030. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 5 — 2026-12-27.** What changed: only the place in the sequence (order 15): SP-017 and SP-018 come first ([[plan]]). Wave, dependencies and content are the same.

- **Version 6 — 2026-12-27.** Prepared for cycle 08. What changed: order 14, wave 10; no longer depends on SP-008 nor on SP-009, whose calculation of groups, `group_id` and top ten are built here (the criteria of S-006 stay there); depends on SP-006 and SP-019. The chart by category is the block with bars that "Movimentos" has since SP-004, instead of a drawing beside a table with the same rows; the percentages are whole in both screens; the links, their parameters and the filters of "Movimentos" are written out; "Resumo" gives its place to the total when a list comes from the report; the account filter is built here and proved in SP-013. TC-3 to TC-5 new. No story criterion changed. Tasks: T-077 new; T-030, T-031, T-032 updated. Change record: to be opened by the orchestrator. The spec had not started.
