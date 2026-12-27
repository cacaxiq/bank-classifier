---
id: SP-016
title: Import history and delete an import
type: feature
status: in progress
order: 8
wave: 6
depends_on: [SP-004]
story: S-008
owners: [dev-backend, dev-frontend]
priority: 1
estimate: M
change: C-010
version: 2
external:
date: 2026-12-27
---

# SP-016 Import history and delete an import

## Goal

Marta sees every file she imported and can remove one that should not be there, without losing the rules she taught or the other files.

## Scope

Included: `GET /imports`, `DELETE /imports/{id}`; the screen "Histórico de importações" with "Eliminar"; a list of movements that changed while she turns its pages.

Not included: the remembered mapping (SP-007); deleting an account or all data (SP-014); deleting single movements; undoing a deletion.

## Behavior

Read [[architecture]] sections 1.3 (Import), 3.2 (`Import`, `ImportPage`, `RemovedCount`), 4.2 (deletion is real) and [[0012-duplicates-by-count-without-the-row-balance]].

**1. History** — `GET /api/imports`, paginated, newest first (of the same second, the later one first): time, file name, account id and name, `added_count`, `skipped_count`, `rejected_count` and `transaction_count` (those that exist now). An import that added nothing is listed too.

**2. Delete** — `DELETE /api/imports/{id}`: in one unit of work the import, its transactions and their assignments are removed, rows deleted and overwritten (`secure_delete`). Nothing about it is kept. Rules stay, including those created from its movements. Answer: `removed_transactions`. Unknown import: `404 not_found`. Log: `import_deleted`, identifiers and the count; no file name.

**3. Importing afterwards.** Duplicates are counted against what the account holds now, so the same file enters again as new, and its movements get their category from the rules. **Files that overlap:** a movement that is in two files entered with the first one and was skipped in the second. Deleting the first removes it; importing the second again brings it back, and only what is missing enters. The dialog says so.

**4. Screen "Histórico de importações"**, at `/historico` (navigation "Histórico").
- Table: Data e hora (`dd/mm/aaaa hh:mm`, local time), Ficheiro, Conta, Adicionados, Ignorados, Rejeitados, "Eliminar"; newest first; paginated. Empty: "Ainda não importou nenhum ficheiro.", with "Importar ficheiro".
- "Eliminar" opens a `ConfirmDialog`: "Eliminar a importação do ficheiro «nome» na conta «conta»? Serão removidos N movimentos." (`transaction_count`; "Será removido 1 movimento."; for none "Não há movimentos para remover."). Under it: "As regras ficam. As categorias que escolheu à mão nesses movimentos perdem-se." and "Se outro ficheiro tiver os mesmos movimentos, importe-o outra vez para os recuperar." Buttons "Eliminar importação" and "Cancelar"; the focus starts on "Cancelar"; cancelling changes nothing.
- Afterwards: "Importação eliminada. N movimentos removidos.", until she closes it; the table is read again, and the last page is shown when the one she was on is gone. The focus goes to the heading. A `404`: "Esta importação já não existe.", and the table is read again. Another failure: the dialog stays, with a message *danger*.
- File and account names are shown as text, isolated in direction.

**5. A list that changed between two pages.** In "Movimentos", when "Anterior" or "Seguinte" brings a `total_count` different from the one of the page shown, the list is read again from its first page: after a deletion in another window a row could otherwise be missed. Only there: a page read again after a correction stays where it is (SP-006 Behavior 7).

**6. The import screen** loses the sentence "Uma importação não pode ser anulada." In its place: "Se se enganar, pode eliminar a importação no Histórico."

## Acceptance criteria

Copied from [[S-002-excel-import-and-remembered-mapping]] and [[S-008-delete-my-data]].

- **S-002/AC-10** — Given several imports were made, When Marta opens the import history, Then she sees for each one the date and time, the file name, the account, and the number of transactions added, skipped and rejected.
- **S-008/AC-1** — Given the import history, When Marta deletes one import and confirms, Then every transaction added by that import disappears from lists, groups and reports, the totals are recalculated, and the import itself no longer appears in the import history: nothing about it is kept. *(Clarified 2026-12-27.)*
- **S-008/AC-2** — Given an import was deleted, When Marta uploads the same file again, Then its transactions are imported as new (they are not skipped as duplicates).
- **S-008/AC-3** — Given Marta asks to delete one import, When the confirmation is shown, Then it states the file name, the account and how many transactions will be removed, and nothing is deleted if she cancels.
- **SP-016/TC-1** — Given one import was deleted, When the raw bytes of every file in the data folder and the captured output are searched, Then its descriptions and its file name are not found.
- **SP-016/TC-2** — Given a list of three pages, the first one shown, When an import is deleted in another window and she presses "Seguinte", Then the first page of the new list is shown, and going through the pages shows every movement once.
- **SP-016/TC-3** — Given two files that overlap, imported one after the other, When the first import is deleted and the second file is imported again, Then the account holds every movement of the second file exactly once; a rule taught before still exists and decides them.

S-008/AC-1 is proved here on what exists: the list, the summary and the history. Groups and reports are calculated from the same rows; SP-009 and SP-012 repeat the check when they add them.

## Contracts and data

- Adds `listImports`, `deleteImport`, `Import`, `ImportPage`, `RemovedCount`. No new error code.
- Deletes from `imports`; `transactions` and `category_assignments` follow by their foreign keys. No migration, no new dependency.

## Tasks

1. [[T-059-import-history-and-deletion-api]] — dev-backend, after T-058 of [[SP-010-manage-rules]], because both write the contract
2. [[T-056-import-history-screen]] — dev-frontend, beside the tasks of SP-010
3. [[T-063-delete-an-import-end-to-end]] — dev-frontend, after T-062 of SP-010, because both can touch `TransactionsScreen`

The order between the tasks of the two specs is only about files: neither spec needs the other.

## Tests

- Business: AC-10 with added, skipped and rejected rows, order and pages; AC-1, AC-2; TC-1, TC-3; an import of another owner is `404` and stays; no request without the token; a failure in the middle removes nothing.
- UI, three engines: AC-3 (content of the dialog, cancel), AC-1 and AC-2 as seen, TC-2, the sentence of the import screen.
- Accessibility: axe on the screen and the dialog; keyboard only; the focus after deleting; the result announced.

## Depends on

- SP-004: the import that skips duplicates by count, the list and the summary.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** Made of the history of SP-007 (S-002/AC-10) and of the first part of SP-014 (S-008/AC-1, AC-2, AC-3 and its TC-2). Why: a wrong import and a wrong rule were the two things that could not be undone. Once the owner has taught rules, starting again with an empty folder would lose them; and it must exist before the card (SP-011), where a second account and the choice of sign make a wrong import more likely. New: what happens with files that overlap (Behavior 3, TC-3), which is the case of the owner's own exports. Change record: to be opened by the orchestrator.

- **Version 2 — 2026-12-27.** What changed, after the checks of cycle 06: the order of imports of the same second; an import that holds no movement is deleted with "Não há movimentos para remover." and no warning about categories. The store keeps no free pages ([[architecture]] §4.2).
