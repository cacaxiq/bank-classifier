---
id: T-032
title: Monthly report screen and drill-down
spec: SP-012
story: S-007
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-075, T-077, T-031]
date: 2026-12-26
---

# T-032 Monthly report screen and drill-down

Spec: [[SP-012-monthly-report]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

The screen "Relatório" as SP-012 Behavior 3 and 4: the month and the account in the address, months with data, the figures, what to know about the month, the four blocks, and each figure as a link (Behavior 6). "Receitas menos despesas" by that name, never "Saldo".

## Contracts and boundaries

- Consumes `listMonthsWithData` and `getSummary`; can start on the contract, before T-030 ends.
- Uses the links, the lines of `CategoryTotals` and the percentages of T-077, the components of T-031, the note of T-075 and `AccountFilter`. Changes none of them.
- Works in the new `screens/report`, `messages.report`, and adds the entry "Relatório" (`navigation.ts`, `App.tsx`: its own lines).

## Acceptance criteria covered

S-007/AC-1 to AC-8 (as seen); SP-012/TC-1, TC-3, TC-4.

## Required tests

- Unit: which month is shown and where the buttons lead, with gaps, with another account and with a month without data; an answer that arrives late.
- UI: AC-1 to AC-8 on synthetic data over three months; **every** line of Behavior 6 followed, and its total compared — three engines.
- Accessibility: axe in both themes, 320 and 1280 px.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
