---
id: T-061
title: Undo, ask again and order in "Movimentos"
spec: SP-010
story: S-003
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
