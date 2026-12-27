---
id: T-019
title: Category control and list of what is uncategorized
spec: SP-006
story: S-003
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
