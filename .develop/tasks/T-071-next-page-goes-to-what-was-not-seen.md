---
id: T-071
title: Next page goes to what was not seen
spec: SP-018
story:
owner: dev-frontend
status: done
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
- `walk.ts` rewritten. The page shown keeps the movements met since the list started (`met`); `goOn`, `goBack`, `readAgain` and `startList` replace `turnPage`. After a change of hers "Seguinte" opens the page at the first movement not met. By date the page follows its rows, so a rule that takes earlier ones moves nothing under her.
- The changes are an append-only log, noted when a request is sent and again when it ends; each page knows how many came before it. That closes TC-5: a reading that sees a rule before the screen knows of it no longer blames somebody else.
- `Pages` counts from the place shown; "Histórico" says what it said. The reasons are in `transactions.takenBack` (was `startedAgain`): being taken back is now to "movimentos que ainda não viu", not always to the first page.
- Files: `screens/transactions/walk.ts`, `TransactionsScreen.tsx`, `TransactionsPanel.tsx`, `components/Pages.tsx`, `rules/RuleCreatedMessage.tsx` (`onUndoing`), `messages/pt-PT.ts`, tests, `e2e/rules.spec.ts`.

### Tests
Real program (release build of the tree with T-020, T-028, T-065 and T-066 in review, own `CARGO_TARGET_DIR`), Chromium only.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 70 passed, 71 s for the whole suite (61 tests before the new files).
- `pnpm --dir web test --coverage`: 434 passed, 99% of lines. `gallery:test`: 36 passed, every new view in both themes, 1280 and 320 px.
- `pnpm --dir web typecheck`, `lint`, `api:check` and `sh scripts/secret-scan`: pass.
- Unit: 3 000 walks in each order, checked by the test and not by the module; with the rule taken out, four tests fail, both walks among them. Five pages, TC-3 with 30, 70 and 100 movements taken, lists over 1 000.
- UI: TC-1 in both orders, TC-4, and the three double clicks: one request each.

### Not verified
- Firefox and WebKit (not installed here), Windows, macOS, a real screen reader. T-068 runs the three engines.

### Skipped or deviated
- The tests that required the return to the first page (SP-010 version 6) were replaced: SP-018 changes that behavior. In a list she has changed, a new reading asks for 200 at a time instead of 50.
- "Every correction" is taken literally: in the whole list too, after a correction, "Seguinte" goes to what was not seen.

### Only the user can do
- None.

### After review, security and QA (cycle 07)
- **Review 1.** Over 1 000 movements, "Seguinte" after a change reads the page again first and begins at the first row that was never on the screen. When that reading fails she stays, is told, and "Tentar de novo" goes on. The test that expected the skipping place now compares movements.
- Random walks over 1 000 movements, one reading in three late or failed, in both orders: 400 in the suite, and 8 000 in each order run once: nothing missed. A longer run also showed the reason of the long list in a list that had become short; corrected.
- Each new test was seen to fail: on the code before the fix, or with its rule taken out.
- Results: end to end 75 passed in 47 s (Chromium only, real program with the back end in review); unit 453 passed; gallery 36 passed; typecheck, lint, `api:check` and secret scan pass. Not verified: as above.
