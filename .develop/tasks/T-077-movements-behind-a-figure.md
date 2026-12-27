---
id: T-077
title: Movements behind a figure
spec: SP-012
story: S-007
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-073]
date: 2026-12-27
---

# T-077 Movements behind a figure

Spec: [[SP-012-monthly-report]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

- **First, and say so:** `screens/transactions/address.ts` with every filter of SP-012 Behavior 6 and 7 (T-032 and T-034 build their links with it), and the lines of `CategoryTotals` made from `CategoryTotal` moved out of `SummaryPanel` to a module of their own, with the links limited to a month, an account and, for what is uncategorized, a direction.
- The filters of "Movimentos", what is said above the list, the total in its sense, "Voltar ao relatório", "Resumo" out of the way, the group that is gone (Behavior 7).
- The percentages (Behavior 5): one function in `web/src/format`, used by the panel "Resumo"; T-032 uses it too.

## Contracts and boundaries

- Works in `TransactionsScreen`, `screens/transactions` (not `InternalTransfers`), `format`, `messages.transactions`, its own lines of `components.css` and of the gallery.
- `walk.ts`: the filters become part of what identifies a list. Its rules do not change.
- The same dev-frontend goes on to T-032.

## Acceptance criteria covered

S-007/AC-8 (the list); SP-012/TC-3 (in "Movimentos"), TC-4.

## Required tests

- Unit: percentages (99, 101, negative lines, "<1%", one line); the words of every filter; the sense of the total; an address with values that are not accepted.
- UI: each kind of link opened by its address; a correction that takes a movement out of the list changes the total; the walk of SP-018 with a month — three engines. Accessibility: axe.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
