---
id: T-049
title: Import screen — confirmation, order and result
spec: SP-004
story: S-002
owner: dev-frontend
status: done
depends_on: [T-047]
date: 2026-12-27
---

# T-049 Import screen — confirmation, order and result

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Stories: [[S-001-import-csv-and-see-totals-by-category]], [[S-002-excel-import-and-remembered-mapping]]

## What to do

SP-004 Behavior 10, except its last point (T-050); wording in [[flows]], "Import":
- "Como vai ser lido" before the raw table; the warning and its checkbox when `mostly_money_in`; `money_in_confirmed` sent with the import. The checkbox is a new component of the design system, `CheckboxField`, also in the gallery (SP-011 uses it again).
- The result: number added, account and file, number that already existed, "Nenhum movimento novo."; "Ver movimentos", to `/movimentos`, takes the place of "Ver contas".
- `money_in_unconfirmed`, should it arrive, shows the same warning.

## Contracts and boundaries

- Consumes the preview and the import as T-047 left them. Changes `web/src/screens/import/` and the block `import` of the messages only.

## Acceptance criteria covered

SP-004/TC-4, TC-7, TC-9 (as seen); S-002/AC-6, AC-11 (the numbers in the result).

## Required tests

- Unit, with answers made by the test: disabled until confirmed, cleared by a change of column; the result with skipped rows and with none added, singular and plural.
- Accessibility: axe on the changed steps; the warning is announced; the checkbox by keyboard, with its label.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `web/src/screens/import/ColumnsStep.tsx` and `ResultStep.tsx`: the reading before the raw table; the warning with its checkbox; `money_in_confirmed` sent only when confirmed; the result with account, file and what already existed; "Nenhum movimento novo."; "Ver movimentos".
- `CheckboxField` (new, in the gallery and in [[design-system]]). It is described by the whole warning, so who arrives by keyboard hears it.
- A change of column clears the confirmation at once, and the box stays blocked until the new reading arrives. A `409 money_in_unconfirmed` shows the same warning and puts the focus on the box, because the button that had it is disabled.

### Tests

- `ImportScreen.test.tsx`: 32 tests, 8 of them new; whole suite **297 passed**. Shown to fail with the check of the confirmation, and then its clearing, taken out.
- Gallery: `import-money-in`, `import-nothing-new`, `import-result`, axe in both themes at 1280 and 320 px. On the real program: T-050.

### Not verified
- Firefox and WebKit: not installed here, so the "three engines" of the spec are met only in Chromium.
- A real screen reader and a real phone.

### Skipped or deviated
- The text of the warning is the one of the spec, in three short paragraphs. Added beside the disabled button: "Para importar, leia primeiro o aviso e confirme.", because the warning can be out of sight.
- Changed outside `screens/import/`: `api/client.ts` and `Message` (a name for its text).
- Noticed, not done: with the result shown, "Importar" in the navigation does nothing, because the address is the same; "Importar outro ficheiro" works.

### Only the user can do
- None.

### After review and QA of cycle 04

- The import sends what she confirmed (`confirmed`), no longer what the file needs. `ColumnsStep.test.tsx` presses a button that lost its `disabled`; it fails on the old code.
- The warning, title and checkbox unchanged: "Não importe se for um extrato de cartão de crédito: ainda não é possível lê-lo corretamente e as compras seriam contadas como receitas." · "Não importe se escolheu só a coluna dos débitos: as despesas seriam contadas como receitas." · "Confirme só se for mesmo dinheiro que entrou nesta conta, como um ordenado. Uma importação não pode ser anulada."
- "Importar" in the menu, with a result shown, starts a new import; in the first two steps it changes nothing, so nothing chosen is lost. In a narrow window it also closes the menu (`Shell`).
- End to end: a file with a salary only is imported once confirmed; the menu starts the second import. Counts: see T-014.
- **Not verified:** Firefox and WebKit; a real screen reader and a real phone.
- **Skipped or deviated:** none.
- **Only the user can do:** none.
