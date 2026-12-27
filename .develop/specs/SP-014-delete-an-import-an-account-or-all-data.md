---
id: SP-014
title: Delete an import, an account or all data
type: feature
status: pending          # pending | in progress | accepted
order: 14
wave: 9
depends_on: [SP-007, SP-011, SP-012]
story: S-008
owners: [dev-backend, dev-frontend]
priority: 3
estimate: M
change:
version: 5
external:
date: 2026-12-26
---

# SP-014 Delete an import, an account or all data

## Goal

Marta stays in control: she can remove a file imported by mistake, remove an account, or wipe everything — each confirmed first, each real — and she is shown where her data is stored.

## Scope

Included: `DELETE /imports/{id}`, `DELETE /accounts/{id}`, `POST /data/deletion`, `GET /settings/storage`; the confirmations in "Histórico" and "Contas"; the screen "Definições".

Not included: undo; backup and restore; export before deleting; deleting single transactions.

## Behavior

Read [[architecture]] sections 1.2 (data control), 4.2, 7.4 (SR-3, SR-10, F8) and ADR [[0003-embedded-relational-store-money-in-cents]].

**1. Delete an import** — `DELETE /api/imports/{id}`: in one unit of work the import record, its transactions and their category assignments are removed for real (rows deleted and overwritten — `secure_delete`). Answer: `removed_transactions`. The import disappears from the history and nothing about it is kept — no "deleted" line. Rules are kept, including those created from corrections on its transactions. Since duplicates are counted against the transactions the account holds now (SP-004 Behavior 8), uploading the same file again imports its rows as new. Unknown import: `404`.

**2. Delete an account** — `DELETE /api/accounts/{id}`: removes the account, its remembered mapping, its imports and their transactions and assignments. Answer: `removed_transactions`.

**3. Delete all data** — `POST /api/data/deletion` `{"confirmed": true}` (anything else: `422 validation_failed`). The data-control service, in order: asks Importing and Categorization to purge everything of the owner (accounts, mappings, imports, transactions, assignments, categories, rules); loads the starting data again; compacts the store (`VACUUM`) so removed content is not left in free pages; deletes the pre-migration copy if one exists. Answer `204`. Afterwards the product is as on first start: no account, no transaction, only the starting categories and rules as delivered with the installed version, the rules in the order of the starting list. This is the **only** way an existing store receives a newer starting list: installing or starting a newer version never adds, changes or removes a category, a rule or the category of a transaction (SP-002 Behavior 6). The log records the event name and counts only.

**4. Storage location** — `GET /api/settings/storage`: `location` (the data folder's full path) and `folder_readable_by_others` (the start-up check of SP-002).

**5. Interface.**
- "Histórico de importações": each row has "Eliminar". Dialog: "Eliminar a importação do ficheiro «nome» na conta «conta»? Serão removidos N movimentos." with "Eliminar importação" and "Cancelar". Cancel changes nothing. Afterwards: "Importação eliminada. N movimentos removidos."
- "Contas": each row has "Eliminar conta". Dialog: "Eliminar a conta «nome»? Serão removidos N movimentos, as suas importações e o mapeamento guardado." Same pattern.
- New screen "Definições" (navigation entry):
  - "Onde estão os seus dados": the path, with "Os seus dados ficam apenas neste computador, nesta pasta. Para fazer uma cópia de segurança, copie esta pasta com a aplicação fechada." and "Não guarde esta pasta num serviço de sincronização (por exemplo, uma pasta partilhada na nuvem)." When `folder_readable_by_others` is true, a warning: "Esta pasta pode ser lida por outras contas deste computador."
  - "Eliminar todos os dados": the list of what is removed — contas, movimentos, histórico de importações, mapeamentos guardados, e as categorias e regras que criou ou alterou — and what remains (as categorias e regras iniciais). A text field "Para confirmar, escreva ELIMINAR"; the button "Eliminar todos os dados" is enabled only when the field holds exactly `ELIMINAR`. Afterwards the first-run screen of SP-002 is shown with the message "Todos os dados foram eliminados."
- The confirmation of a file that is mostly money in (SP-004 Behavior 9) loses its sentence "Uma importação não pode ser anulada."
- When a page of a list answers with a `total_count` different from the one of the page shown, because something was imported or deleted in another window, the list is read again from its first page: with deletions a row could otherwise be missed.
- After any deletion the lists, groups and reports are fetched again; nothing is cached in the interface.

## Acceptance criteria

- **S-008/AC-1** — Given the import history, When Marta deletes one import and confirms, Then every transaction added by that import disappears from lists, groups and reports, the totals are recalculated, and the import itself no longer appears in the import history: nothing about it is kept. *(Clarified 2026-12-27.)*
- **S-008/AC-2** — Given an import was deleted, When Marta uploads the same file again, Then its transactions are imported as new (they are not skipped as duplicates).
- **S-008/AC-3** — Given Marta asks to delete one import, When the confirmation is shown, Then it states the file name, the account and how many transactions will be removed, and nothing is deleted if she cancels.
- **S-008/AC-4** — Given the settings screen, When Marta chooses to delete all data, Then she is told exactly what will be removed (accounts, transactions, import history, remembered mappings, and her own categories and rules) and must type a confirmation word before it proceeds.
- **S-008/AC-5** — Given Marta confirmed the deletion of all data, When it completes, Then the product is as on first start: no accounts, no transactions, only the starting categories and rules, as delivered with the version of the product that is installed. This is the only way a store that already exists receives a newer version of the starting categories and rules: installing or starting a newer version of the product never adds, changes or removes categories, rules or the category of any transaction. *(Clarified 2026-12-27.)*
- **S-008/AC-6** — Given all data was deleted, When the product's storage location is inspected, Then no transaction, description, amount, account name or rule created by Marta remains, in the data or in the logs.
- **S-008/AC-7** — Given the settings screen, When Marta opens it, Then she is shown where on her computer the data is stored.
- **S-008/AC-8** — Given an account, When Marta deletes it and confirms, Then its transactions, imports and mapping are removed, and the confirmation states how many transactions that is.
- **SP-014/TC-1** — Given one import or one account was deleted (not everything), When the raw bytes of the store file are searched, Then the deleted descriptions and account name are not found (`secure_delete`, F8).
- **SP-014/TC-2** — Given a list of three pages, the first one shown, When an import is deleted in another window and she presses "Seguinte", Then the first page of the new list is shown, and going through the pages shows every movement once.

## Contracts and data

- Adds `deleteImport`, `deleteAccount`, `deleteAllData`, `getStorageLocation`, `RemovedCount`.
- Deletes from every table; rewrites the store file on "delete all"; removes `bank-classifier.sqlite.before-migration` (and its `.partial`, when one was left).

## Tasks

- [[T-035-deletion-use-cases-purge-and-storage-location]] — dev-backend
- [[T-036-delete-confirmations-and-settings-screen]] — dev-frontend

## Tests

- Unit: purge order; confirmation flag.
- Business: AC-1 (summary, groups, list and import history before and after), AC-2, AC-5 (also: a store with data started with a different starting data file keeps its categories, rules and assignments untouched, and receives the new list only after the deletion of all data), AC-6 (after importing a synthetic file with recognisable marker texts and creating a rule and a category with marker names: every file in the data folder and the captured standard output and standard error are searched for the markers — none found), AC-7, AC-8, TC-1. All on a temporary data folder — the harness guard of SP-001 makes a run against the real store impossible.
- UI: TC-2; AC-3 (dialog content; cancel), AC-4 (button disabled until the word is typed), AC-5 (first-run screen afterwards), AC-7, AC-8 — three engines.
- Accessibility: axe on "Definições" and on each dialog; dialogs by keyboard with focus returned; the destructive button's state announced.

## Depends on

- SP-007: the import history where an import is deleted. The duplicate rule that AC-2 relies on is in SP-004, which SP-007 depends on.
- SP-011: the "Contas" screen where an account is deleted.
- SP-012: groups and reports must exist for AC-1 ("disappears from lists, groups and reports") to be checked.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-008/AC-1 and AC-5 copied again as clarified — nothing about a deleted import is kept in the history; only "delete all data" brings a newer starting list to an existing store. Behavior 1 and 3 say so explicitly and the business tests prove both. The behaviour is the one of version 1; no contract or schema change. Why: the PO confirmed readings R3 and R4. Task updated: T-035. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 14 to 15, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: references only — duplicates are now in SP-004 — and one sentence of the import screen that stops being true. Task updated: T-036.

- **Version 5 — 2026-12-27.** What changed: order 14; a list that changed between two pages starts again (Behavior 5, TC-2; review suggestion 4 of cycle 04). Until here imports only add, so a row can be seen twice and never missed, and only with two windows. Task updated: T-036. Change record: to be opened by the orchestrator. The spec had not started.
