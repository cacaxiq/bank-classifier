---
id: T-019
title: Category control and list of what is uncategorized
spec: SP-006
story: S-003
owner: dev-frontend
status: done
depends_on: [T-052]
date: 2026-12-26
---

# T-019 Category control and list of what is uncategorized

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

In "Movimentos":
- the category select of each row, saving at once, busy while saving, back to the earlier category with a message when it fails; the "Definida manualmente" mark (SP-006 Behavior 6). When a change was saved, it hands the answer (`Correction`) to one callback, where T-054 opens the dialog;
- the link of the note, the filter `category_id` in the address, its line above the table and its empty states (Behavior 7);
- the kinds and the dates taken from the summary, and the extra readings of the list removed (Behavior 8).

## Contracts and boundaries

- Consumes: `correctCategory`, `GET /api/categories`, `GET /api/transactions?category_id=`, the summary of T-052.
- Works in `TransactionsScreen`, `screens/transactions` and `api/client.ts`. The dialog, the preview block and the held-back message are T-053. Built with answers made by the tests.
- In `messages/pt-PT.ts`: only the block `transactions`.

## Acceptance criteria covered

S-003/AC-1, AC-6 (as seen); SP-006/TC-1, TC-2, TC-3 (the correction), proved on the real program by T-054.

## Required tests

- Unit: change, failure, mark; the filter with one page, several, a last page that disappears, none; one request for the list on opening; a category line with a negative total.
- Accessibility: axe in the gallery; every select named by its movement; focus after the filter goes on and off.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `CategorySelect`: the select of each row, four groups, named by the movement; saved at once, busy, back to the earlier category with a message above the list; "Definida manualmente".
- `TransactionsScreen`, `TransactionsPanel`, `address.ts`: `category_id` in the address, the line above the table, the empty states, the last page that disappears. `useAnswer` always asks the latest question and can change its answer in place.
- `SummaryPanel`: the link of the note; kinds, id of the uncategorized line and dates from the summary. The extra readings are gone: one request for the list, one for the summary, one for the categories.

### Tests

- `TransactionsScreen.test.tsx`: 26 (13 new). Seen to fail with a fault put in: closed list saving at once, last page gone, no new reading after a correction, Tab after a correction. Results of the whole suite in T-054.
- Changed: the stand-in of the API now gives the dates in the summary, so two expected periods begin on 02/03/2026, the oldest date of its own data.

### Not verified
- Firefox and WebKit: not installed here, so the "three engines" are met only in Chromium.
- A real screen reader, a real phone, and the native list of macOS.

### Skipped or deviated
- **With the list closed, a letter or an arrow does not save.** The browser reports a change at each one, so "saves at once" would have saved every category passed on the way. It shows "Prima Enter para guardar": Enter or leaving the field saves, Escape goes back. A choice in the open list is saved at once. It is told apart by the time since the last key (100 ms).
- When the row has left the list the focus is on the heading, as the spec says, and the first Tab from there goes to the movement that took its place, not to the link above the table (Shift+Tab reaches it).
- For the architect: [[flows]] does not have these two; it is not my file.

### Only the user can do
- None.

### After review and QA of cycle 05

- Back to "Por categorizar": the correction is saved and no dialog opens, because the API sends no proposal. The movement stays "Definida manualmente", as the API decides.
- Test first in `TransactionsScreen.test.tsx`, and on the real program in `correction.spec.ts`; seen to fail with the condition taken out. Results in T-054.
