---
id: T-017
title: Import screen — Excel, header row and amount mode
spec: SP-005
story: S-002
owner: dev-frontend
status: done
depends_on: [T-086]
date: 2026-12-26
---

# T-017 Import screen — Excel, header row and amount mode

Spec: [[SP-005-excel-files-header-row-and-more-formats]] · Story: [[S-002-excel-import-and-remembered-mapping]]

## What to do

Changes to "Importar" as SP-005 Behavior 7: accepted file types and label; "O cabeçalho não está certo?" with the list of candidate rows and the control "Linha de cabeçalho"; the choice between one amount column and debit/credit columns; the new rejection reason and the updated file-error message; the messages of `header_missing`, `debit_credit_columns` and of a file with no readable row; "Débito" and "Crédito" in the mapping in words, and the sign option hidden with them (Behavior 5a).

## Contracts and boundaries

- Consumes the changed preview and import contracts. Starts when T-086 says that the contract is ready; the message of TC-4 needs T-051; the end-to-end tests need T-015 and T-016.
- `SP-005` TC-11: the message for a file that Excel opens and the product does not read.

## Acceptance criteria covered

S-002/AC-1, AC-2, AC-3 (as seen); SP-005/TC-4, TC-7, TC-8 (as seen).

## Required tests

- UI: Excel upload, header-row choice, debit/credit mapping, TC-4, TC-7, TC-8 — three engines, synthetic fixtures.
- Accessibility: axe on the step; new controls labelled and usable by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27, dev-frontend. Done.**

- **File**: CSV or Excel in the label, the hint and what the browser offers. `file_type_not_accepted` says also how to save as `.xlsx`; `header_missing` has its own words; both beside the field.
- **Header** (`screens/import/HeaderRow.tsx`, new): "O cabeçalho não está certo?" opens the lines, digits as "•", the one in use marked. A choice reads the file again; the focus stays on the line and the columns wait. If it cannot be read, all is as it was and the reason is beside the list. Without another line it says what to do.
- **Amounts**: one column, or debit and credit. With two there is no sign to choose. "Débito" alone is refused beside its field.
- **No readable row**: a warning with the most common reason in place of "Reconhecemos as colunas…"; "Importar" disabled and said why. Also with the remembered columns.
- **Remembered**: "Débito" and "Crédito" in the place of "Montante", without the sign.
- The heading "Importar" is there while the accounts are read, so that going back shows where one is.

**Texts no spec gives** (all in `messages.import`): the hint, the empty list and the two states of the header; "Como estão os montantes neste ficheiro"; "Escolha quatro colunas diferentes."; the reason when all rows have debit and credit; the two warnings about swapped columns. Changed: `column_name_like_data` now also says that no name is a usual one, because of SP-005 Behavior 5b.

**Older tests changed, and why**: `import.spec.ts`: an image now has the longer message, and columns with which nothing can be read disable "Importar" instead of being refused after the press. `journey.spec.ts`: "Débito" beside "Crédito" is now refused, so that file calls the second column "Entradas". `ImportScreen.test.tsx`: one test looked at every radio button of the screen, and now at those of the sign.

Files: `screens/ImportScreen.tsx`, `screens/import/*`, my lines of `pt-PT.ts` and `components.css`, the gallery (five views), `design-system.md`, `e2e/formats.spec.ts` (new), `e2e/statement.*`.

**Run here, Chromium, on a release program built in a folder of its own:** the results are in the notes of T-090, with those of the whole suite. Gallery, "every component and composition": 24 of 24.

**Not verified**
- Firefox, WebKit, Windows and macOS: on GitHub.
- An Excel file of a real bank.

**Skipped or deviated**
- None.

**Only the user can do**
- None.

**2026-12-27, after the QA of cycle 10 (findings 3, 4 and 5).**

- **3.** A file named as one of Excel that is refused says also, each in its line, that a password has to be removed first, because «Guardar como» keeps it, and that only the first visible sheet is read. By the name and not by the code: no code tells a password. `header_missing` has only the line of the sheet; a CSV has neither.
- **4.** How many rows of the whole file stay out, after the reading and beside "Importar"; "Ver quais e porquê" opens them (the first 100). With the columns asked and with the remembered ones.
- **5.** Which sheet was read, how many others have content, and how to bring them.
- A file that is read whole, and a workbook with one sheet, show nothing new.
- Tests: `formats.spec.ts`, three, and `ImportScreen.test.tsx`; with the new parts taken out, the three and six of the others failed. `e2e/workbook.mjs` (new) builds a workbook with the sheets asked for. The file "with a password" of the test has only the first bytes of one: **not verified** with a file encrypted by Excel, nor the words of its menus.
- The guide: the line "O programa não consegue ler o ficheiro Excel".
