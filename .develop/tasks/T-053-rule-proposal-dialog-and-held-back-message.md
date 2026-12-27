---
id: T-053
title: Rule proposal dialog, preview block and held-back message
spec: SP-006
story: S-003
owner: dev-frontend
status: done
depends_on: [T-052]
date: 2026-12-27
---

# T-053 Rule proposal dialog, preview block and held-back message

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

In `web/src/screens/rules/`, as SP-006 Behavior 6 and [[flows]], "Rule proposal":
- the dialog "Criar uma regra?": text, "Aplica-se a", preview block, the two buttons, the validation message, the failure that keeps what she typed. It receives the correction and the category, and tells whoever opened it how it ended: declined, or created with the outcome;
- the preview block, alone, because SP-010 uses it in its form;
- the held-back message, alone, because SP-010 uses it too: exact sentences, singular and plural, closed only by her;
- the choice between options that [[design-system]] leaves for this spec, as a component, with its entry there and in the gallery.

## Contracts and boundaries

- Consumes: `previewRule`, `createRule`. An answer to an earlier text or direction is dropped.
- Does not touch `TransactionsScreen` or `screens/transactions` (T-019). Built with answers made by the tests; T-054 puts both together on the real program.
- In `messages/pt-PT.ts`: a new block `rules`.

## Acceptance criteria covered

S-003/AC-2, AC-5, AC-8, AC-9, AC-10 (as seen); SP-006/TC-3 (rule), TC-4 (as seen).

## Required tests

- Unit: preview refreshed after typing stops, late answers dropped; validation; the message with one, several and no held-back rules, singular and plural; failure of the preview and of the creation.
- Accessibility: axe on the dialog and the message in the gallery; keyboard only; preview changes announced; focus starts in the text field.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `web/src/screens/rules/`: `RuleDialog`, `RulePreviewBlock`, `RuleCreatedMessage`. `ChoiceField` in `Field.tsx`, `FilledText` for texts with `<bdi>`. The numbers are asked for 250 ms after typing stops; late answers are dropped. The buttons of every `Dialog` stay in reach when it is taller than the window.
- `api/client.ts`: `correctCategory`, `previewRule`, `createRule`. Block `rules` in the catalogue. Gallery: five views of the dialog, two of the message.

### Tests

- `RuleDialog.test.tsx`: 15. Seen to fail with a fault put in: late answer kept, Enter held. Gallery: axe on each view, the dialog by keyboard. Results of the whole suite in T-054.

### Not verified
- Firefox and WebKit: not installed here, so the "three engines" are met only in Chromium.
- A real screen reader, a real phone, and the native list of macOS.

### Skipped or deviated
- Wording added, for states the spec does not word: "Aplica-se também aos movimentos que importar depois." (no other movement matches), "Escreva pelo menos 3 caracteres para ver que movimentos mudam.", "Não foi possível ver que movimentos mudam."; the singulars of every sentence.
- The message is of kind *warning* when something is held back, *success* otherwise.

### Only the user can do
- None.

### After review and QA of cycle 05

- The dialog shows "Movimento corrigido" with its description and, under the number that changes, up to five descriptions, how many of each when more than one, and "E mais N.". Two lines for each at most. "Criar regra" is always in sight, also at 320 by 568 px: the gallery test measures it.
- A rule that changes nothing now: "Regra guardada. Vai aplicar-se aos próximos movimentos que importar."; with movements held back, "Regra guardada. Nenhum movimento mudou." and the reason. The preview uses the same words when nothing matches.
- Held back: "Uma regra mais antiga tem sempre prioridade. Se quiser mudar esses movimentos, corrija-os um a um na lista." ("esse movimento, corrija-o na lista" for one). It takes the place of the sentence about the list of rules.
- A text of signs only, which the API now refuses: "O texto da regra tem de ter letras ou algarismos.", beside the field, without a request.
- **Deviates from the text of SP-006 Behavior 6 and S-003/AC-10** (the two sentences above), on the orchestrator's instruction after QA findings 1 and 4: the spec and [[flows]] need the new wording. SP-010 brings back the way to the list of rules.
- The optional `category_id` of the preview is not sent: no dialog opens for the category it would refuse.
- Tests first; seen to fail with the fault put back. Results in T-054.
