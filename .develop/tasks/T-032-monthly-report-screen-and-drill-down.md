---
id: T-032
title: Monthly report screen and drill-down
spec: SP-012
story: S-007
owner: dev-frontend
status: done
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

**Done**
- `screens/ReportScreen.tsx`, `screens/report/` (`MonthReport.tsx`, `months.ts`), `screens/Announced.tsx`, `messages.report`, the entry in `navigation.ts` and `App.tsx`. Behavior 3 and 4 in the order of the spec; every figure is a link of Behavior 6.
- One question for each choice: months with data, then `getSummary` of the month. An answer to an earlier choice is dropped, and the figures of another month never stay beside a failure.
- Another account whose data does not have the month goes to its most recent; the choice is kept with the visit, so that a link to an empty month still says that it is empty.
- "Onde gastou mais" has a line, "O que saiu para cada sítio, sem descontar os reembolsos.", because the total of a place is money out only and can differ from its category.
- **In a file of T-077**, asked by the coordinator: `TransactionsPanel.tsx` also offers "Voltar ao relatório" when a place is gone (`404`) and the address has a month.

**Tests:** `months.test.ts` 5, `ReportScreen.test.tsx` 13; `e2e/reports.spec.ts` (5 in all with T-034): AC-1 to AC-8 over three months and a gap, with each of the 19 links of the report of all accounts and the 9 of the card followed and its total compared; TC-3; a place whose import was deleted; axe in both themes at 320 and 1280 px.

**Results** (own copy of the tree, release program built there with the back end of T-030 and T-033, Chromium only): `pnpm --dir web test --coverage` 574 passed, 98.7% of lines; `playwright test` 87 passed; `gallery:test` 42 passed; `lint` and `typecheck` (with `api:check`) clean; `sh scripts/secret-scan` passes. **Not steady:** with others building at the same time (load 11 to 13), 2 of 4 later unit runs in the shared tree had 1 and 3 failures, all long tests of SP-018 in `TransactionsScreen.test.tsx` that went over the 5 s limit of a test (SP-018/TC-1, TC-4, TC-5); the other two passed 574. TC-4 alone passes in 2.4 to 2.9 s. They are of another task and were not changed: they need a longer limit or less work.

**Seen, not changed:** `formatShare` (T-077) does not group thousands: fixed commitments of 1740 times the income read "174005%".

- **Not verified:** Firefox and WebKit (not installed here); a real screen reader.
- **Skipped or deviated:** the block "what to know" has its heading only for a screen reader; the line about refunds is not in the spec; the edit in `TransactionsPanel.tsx` above.
- **Only the user can do:** none.
