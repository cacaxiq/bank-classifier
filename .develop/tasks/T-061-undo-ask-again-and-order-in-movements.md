---
id: T-061
title: Undo, ask again and order in "Movimentos"
spec: SP-010
story: S-003
owner: dev-frontend
status: done
depends_on: [T-058]
date: 2026-12-27
---

# T-061 Undo, ask again and order in "Movimentos"

Spec: [[SP-010-manage-rules]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

In "Movimentos", as SP-010 Behavior 7 to 9:
- after "Anular regra", read the list and the summary again and put the focus on the heading of the list. The button, its request and its texts are inside `RuleCreatedMessage` (T-027), with this agreed property: `onUndone?: () => void`, called when the rule is gone; without it there is no button;
- "Criar regra" on a row marked "Definida manualmente", which sends the category the row already has and opens the dialog that exists;
- nothing to do after "Por categorizar" but to show what the API answers: no dialog, and no mark on a movement without a category, whatever its source;
- the select "Ordenar por" in the list of what is uncategorized, "Mais repetidos primeiro" chosen at first.

## Contracts and boundaries

- Consumes: `correctCategory`, `listTransactions` with `order`.
- Works in `TransactionsScreen`, `screens/transactions`, and in `api/client.ts` only on `listTransactions`. Does not touch `screens/rules` (T-027).
- In `messages/pt-PT.ts`: only the block `transactions`.

## Acceptance criteria covered

S-003/AC-12, SP-010/TC-3, TC-4, TC-5 (as seen), proved on the real program by T-062.

## Required tests

- Unit: `order` sent only for the uncategorized list, and back to the first page when it changes; "Criar regra" only on rows set by hand, failure of its request; list and summary read again after the undo; the focus.
- Accessibility: axe in the gallery; the button named by its movement; after a correction the first Tab still goes to the next movement.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done
- `TransactionsScreen`, `TransactionsPanel`, `CategorySelect`: list and summary read again after the undo, focus on the heading and the first Tab back to where she was; "Criar regra" on what was set by hand; no mark on a movement without a category; "Ordenar por".
- The list of a category waits for the categories, to know whether it is the uncategorized one. If they cannot be read it is shown newest first, without the select, and gets it when they arrive.

### Tests run

| Command | Result |
|---|---|
| `pnpm --dir web lint`, `typecheck` (with `api:check`) | clean |
| `pnpm --dir web test --coverage` | 381 passed, 99% of lines |
| `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 55 passed, Chromium only, on the release program built from a copy of the tree in a folder of its own |
| `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 15 passed, Chromium only; axe in both themes at 1280 and 320 px |
| `sh scripts/secret-scan` | passed |

Screenshots, with invented data: `.develop/cycles/06/evidence/`.

### Not verified
- Firefox and WebKit: not installed here. macOS, Windows, a real phone, a real screen reader.

### Skipped or deviated
- When the proposal cannot be read: "Não foi possível preparar a regra. Tente de novo." The spec has no text for it, and the category was not what failed.
- Three tests changed because the criterion or the order is new: the uncategorized list asks for `most_repeated`.

### Only the user can do
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

### After the review and QA of cycle 06
- `screens/transactions/walk.ts` holds what "Seguinte" and "Anterior" do in a list that changes (review 1), with a test that walks 60 invented lists in each order. In "Mais repetidos primeiro" the rows stay in their places after a correction. If the order did not change, nothing starts again; if it did, going on starts at the first page and says why. To know which rows a rule took, up to 1 000 movements are read, 200 at a time; a longer list is read again in its place and still starts at the first page.
- By date: a rule that took movements from the pages before, or going on before the list was read again or after that failed, starts at the first page too. The exception `outdated` is gone.
- Going on right after a correction, before the new reading arrives, starts again instead of waiting and moving: rows that had just passed to the page before would not have been shown.
- A movement that no longer exists (`404`): "Este movimento já foi eliminado. A lista foi lida de novo."

Now: 396 unit tests, 60 end to end and 36 of the gallery pass, Chromium only; lint, typecheck and secret scan clean.
