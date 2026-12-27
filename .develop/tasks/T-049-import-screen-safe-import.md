---
id: T-049
title: Import screen — confirmation, order and result
spec: SP-004
story: S-002
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
