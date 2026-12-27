---
id: T-075
title: One warning at a time on the import screen
spec: SP-019
story: 
owner: dev-frontend
status: done
depends_on: [T-073]
date: 2026-12-27
---

# T-075 One warning at a time on the import screen

Spec: [[SP-019-corrections-after-the-card]]

## What to do

- SP-019 Behavior 3, 4 and 5 on "Importar", in the step with columns and in the one with a remembered mapping.
- The note about card payments as one component of its own, with the two texts of Behavior 6 (`components/MissingPurchases.tsx`), used by `InternalTransfers`. **Do this first and say so:** T-032 and T-034 use it.

## Contracts and boundaries

- Works in `screens/import`, `screens/transactions/InternalTransfers.tsx`, the new component, `messages.import` and the texts `older` of `messages.transactions`, its own lines of `components.css` and of the gallery ([[design-system]]: the lines of the components it changes).
- Not in `SummaryPanel`, `TransactionsScreen` nor `address.ts`, which are of T-077.
- The same dev-frontend goes on to T-023.

## Acceptance criteria covered

SP-019/TC-1, TC-4, TC-5, TC-6 (as seen).

## Required tests

- Unit: each text, singular and plural; a warning that arrives with the first reading, with another column and with the answer `409`.
- UI: TC-1 whole, TC-4, TC-5 — three engines. Accessibility: axe with the warning alone and with the rest; focus and announcements.

## Delivery notes

**The note about the card is ready** (for T-032 and T-034): `<MissingPurchases payments={summary.older_card_payments} />` in `web/src/components/MissingPurchases.tsx`. A paragraph with the text for one or many, with or without the name of the card; nothing when the field is absent. It has no heading and no block of its own: the screen gives them.

### What was done
- **One thing at a time** (Behavior 4), in the step with columns and in the one with a remembered mapping: when the first reading asks for the confirmation, the step has the warning, its box and "Importar" disabled. Ticking the box brings the rest, announced, with the focus on the box; clearing it hides nothing. With the columns in sight (another column, or the answer `409`) the warning is the first thing of the step and hides nothing. The bar of actions counts only the warnings in sight.
- **The message** (Behavior 3) with the texts of the spec, names inside `<bdi>`, the link to "Histórico"; without `confirmation_required`, an *info* message without a box, after what is asked.
- **The sign** (Behavior 5): the sentence comes into a region that is always there, so it is announced; it waits for the new reading, because the file may propose a sign and say so.
- **`MissingPurchases`** (Behavior 6 and 8), used by `InternalTransfers`.

### Files
- `web/src`: `components/MissingPurchases.tsx`, `screens/ImportScreen.tsx`, `screens/import/{Confirmation,ColumnsStep,RememberedStep}.tsx`, `screens/import/useImport.ts`, `screens/transactions/InternalTransfers.tsx`, `messages/pt-PT.ts`, `format/index.ts` (`formatDayOf`), `styles/components.css`, with their tests.
- `web/e2e/mapping.spec.ts`; `web/gallery` (import samples); [[design-system]].

### Tests
- Unit: `pnpm --dir web test`, `ImportScreen.test.tsx` and `MissingPurchases.test.tsx`.
- UI, on the real program with T-074: SP-019/TC-1 with the deletion in between, TC-4 and TC-5 in `mapping.spec.ts`, with axe in both themes at 1280 and 320 px. They pass in Chromium. The test "QA 1" of cycle 07 gave way to TC-4, because its message no longer exists.

### Not verified
- Firefox and WebKit are not installed here. A real screen reader.

### Skipped or deviated
- `FoundInOtherAccount.import_row_count` was asked for during the task and added by T-073: "A maior parte delas entrou…" depends on it.
- After "Mapear de novo" the confirmation already given stays given for the same import; the spec does not say it.

### Only the user can do
- None.

### Afterwards, asked by the coordinator
- **A confirmation is of one import.** When another column makes the file match another account, or another import of the same one, the box is clear and the new warning is shown (`useImport.ts`; 4 tests in `ImportScreen.test.tsx`, 3 seen to fail before).
- **The unit suite under load.** The tests near their 5 s were not the random walks, which run without the screen with a limit of 60 s, but the walks on the screen: each draws 50 whole rows about 20 times. Four of them now draw each row as its description and its category; two tests that repeated the whole screen for each case are one test for each case. The random walks sort their list once: the same 6 800 walks, in the same order. No seed and no case dropped, no limit raised.
- Whole unit suite five times with eight busy processes on four processors: 582 passed each time. The slowest test with the 5 s limit took 2.2 s, against 4.9 s before; the slowest random walks 9 s of 60, against 23.
- Browser suite again with a program built from this tree: 87 passed in 1.2 minutes, Chromium.

### After QA and review (cycle 08), by the dev of T-034

- `OtherAccountNote`: without a confirmation it says that it can be chance and to go on; "contados duas vezes" is said only of the same movements. One row alone no longer reads "1 das 1 linhas". With more than one import (`import_count`) it says how many, how many rows the largest brought, and that all are to be deleted.
- `MissingPurchases`: one sentence, and the rest behind "Porquê?".
