---
id: T-027
title: Rules screen, shared form and undo in the message
spec: SP-010
story: S-004
owner: dev-frontend
status: done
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

### Done
- `RulesScreen`, `screens/rules/RulesPanel`, `RuleEditor`, `RuleSavedMessage`, `HeldBackLines`, `address`. `RuleFormDialog` is the form shared by the rule offered, a new one and one that changes; `RuleDialog` keeps its behaviour.
- `RuleCreatedMessage`: link to `/regras`, "Anular regra" with `onUndone`. The button is beside the title (`Message` gained `action`): under the text it was out of sight at 320 px.
- Shared: `components/CategoryOptions`, `components/focus.ts`; `Table` (`hint`, `headerHidden`, `align` `actions` and `direction`), `Dialog` (title with elements). `listRules` reads 200 at a time.
- Gallery: `undo-samples.tsx`, the real screens over `fake-api.ts`.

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
- Added, for the PO to confirm: the mark "Criada por si", the checkbox "Só as que criei (N)" and, when she has none, a sentence saying that the rules came with the application. The product starts with 171 rules, so her own were at the end of a long list.
- Added: "Mostrar todas as regras" when the search finds nothing.
- The deletion says first how many movements the rule decides now, and at the end that those without a rule stay uncategorized and that what was chosen by hand does not change.
- The preview in "Regras" says "corresponde a N movimentos existentes", without "outros": there is no movement corrected to leave out. Before a category is chosen: "N passam para a categoria que escolher."
- With zero: "Nenhum movimento mudou" (deletion) and "Nenhum movimento foi alterado" (undo), never "0 movimentos", as the design system asks.

### Only the user can do
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

### After the review and QA of cycle 06
- "Neste momento decide N movimentos." is read when the question opens (`RuleDeletion`); until then "A contar os movimentos que decide…" and the button waits. It cannot be read: "Não foi possível contar os movimentos que esta regra decide.", with "Tentar de novo".
- The question says that it is final and, for a starting rule, that made again it counts as the newest; it and the message afterwards say that what was set by hand stays.
- Every message about a rule names it, «texto» → Categoria (`NamedRule`).
- `RuleCreatedMessage`: after "Anular regra" it names the movement corrected and its category, with "Devolver o movimento"; when another correction ended without a rule it says only "Regra criada antes: …".
- The preview of a change says how many movements leave the rule only when the answers tell: the new text decides none, or it is the old one made narrower (same direction or fewer) and the preview of the rule as it is equals its `decided_count`. For any other text the contract lacks a number: `RulePreview` would need, with `rule_id`, how many of the movements the rule decides now it would no longer decide (for example `released_count`).

Now: 396 unit tests, 60 end to end and 36 of the gallery pass, Chromium only; lint, typecheck and secret scan clean.
