---
id: T-017
title: Import screen — Excel, header row and amount mode
spec: SP-005
story: S-002
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
