---
id: T-027
title: Rules screen, shared form and undo in the message
spec: SP-010
story: S-004
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-058]
date: 2026-12-26
---

# T-027 Rules screen, shared form and undo in the message

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

- The screen "Regras" at `/regras`, as SP-010 Behavior 6. The form shares with the dialog of SP-006 what is the same: text, direction, preview block, validation. The dialog keeps working as it does.
- In `RuleCreatedMessage` (Behavior 7): the sentence with the link to `/regras`, and "Anular regra" with its request, its texts and its failure. Agreed with T-061: the button exists only with the property `onUndone?: () => void`, called when the rule is gone.

## Contracts and boundaries

- Consumes: `listRules`, `changeRule`, `deleteRule`, `createRule`, `previewRule` with `rule_id`, `listCategories`. Built with answers made by the tests; T-062 proves it on the real program.
- Works in `screens/rules`, `RulesScreen`; one line in `App.tsx` and one in `navigation.ts`; its own functions in `api/client.ts`. Does not touch `TransactionsScreen` or `screens/transactions` (T-061).
- In `messages/pt-PT.ts`: only the block `rules`.

## Acceptance criteria covered

S-004/AC-7, AC-8, AC-9, AC-10; SP-010/TC-3 (as seen).

## Required tests

- Unit: more rules than one page; order and position kept while searching; create, change, delete, each with its failure and with a rule that is gone; held-back message present and absent; undo done, failed, and `404`; the search text in no address and no request.
- Accessibility: axe in the gallery on screen, form, message and dialog; keyboard only; focus after each action.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
