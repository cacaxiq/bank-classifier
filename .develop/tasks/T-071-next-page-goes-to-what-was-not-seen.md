---
id: T-071
title: Next page goes to what was not seen
spec: SP-018
story:
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-071 Next page goes to what was not seen

Spec: [[SP-018-corrections-before-daily-use]]

## What to do

SP-018 Behavior 1 to 3.

## Contracts and boundaries

- Works in `screens/transactions/walk.ts`, `TransactionsScreen.tsx` and `components/Pages.tsx` (the position). `Pages` is also used by "Histórico", which must say what it says today.
- Uses `limit` and `offset` as they are; the contract does not change.
- T-029 continues in `TransactionsScreen.tsx` when this task is finished: leave the change of filter in one place, for the account to join.

## Acceptance criteria covered

SP-018/TC-1 to TC-5.

## Required tests

- Unit: the walks of TC-2 against a model of the server; run once with the rule taken out, to see them fail.
- UI, three engines: TC-1, TC-4; double click on "Eliminar importação", "Eliminar regra" and "Anular regra": one request.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
