---
id: T-053
title: Rule proposal dialog, preview block and held-back message
spec: SP-006
story: S-003
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
