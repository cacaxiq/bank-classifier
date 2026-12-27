---
id: SP-014
title: Delete an account or all data
type: feature
status: in progress
order: 18
wave: 13
depends_on: [SP-008, SP-011, SP-016]
story: S-008
owners: [dev-database, dev-backend, dev-frontend, infra]
priority: 3
estimate: M
change: C-020
version: 11
external:
date: 2026-12-26
---

# SP-014 Delete an account or all data

## Goal

Marta stays in control: she can remove an account or wipe everything — each confirmed first, each real —, she is shown where her data is stored, and she is told when that data is damaged.

## Scope

Included: `DELETE /accounts/{id}`, `POST /data/deletion`, `GET /settings/storage`; the confirmation in "Contas"; the screen "Definições"; the check of the store at each start; the data folder taken back from other accounts; the guide.

Not included: deleting an import (SP-016); repairing a damaged store; undo; backup and restore; export before deleting; deleting single transactions.

## Behavior

Read [[architecture]] sections 1.2 (data control), 4.2, 7.4 (SR-3, SR-10, F8) and ADR [[0003-embedded-relational-store-money-in-cents]].

**1. Delete an import** — built by [[SP-016-import-history-and-delete-an-import]].

**2. Delete an account** — `DELETE /api/accounts/{id}`: first removes the copy made before a migration, as SP-018 Behavior 5, then removes the account, its remembered mapping, its imports and their transactions and assignments. Answer: `removed_transactions`.

**3. Delete all data** — `POST /api/data/deletion` `{"confirmed": true}` (anything else: `422 validation_failed`). The data-control service, in order: asks Importing and Categorization to purge everything of the owner (accounts, mappings, imports, transactions, assignments, categories, rules); loads the starting data again; compacts the store (`VACUUM`) so removed content is not left in free pages; deletes the pre-migration copy if one exists. Answer `204`. Afterwards the product is as on first start: no account, no transaction, only the starting categories and rules as delivered with the installed version, the rules in the order of the starting list. This is the **only** way an existing store receives a newer starting list: installing or starting a newer version never adds, changes or removes a category, a rule or the category of a transaction (SP-002 Behavior 6). The log records the event name and counts only.

**4. Storage location** — `GET /api/settings/storage`: `location` (the data folder's full path) and `folder_readable_by_others` (the start-up check of SP-002).

**5. Interface.**
- "Contas": each row has "Eliminar conta". Dialog: "Eliminar a conta «nome»? Serão removidos N movimentos, as suas importações e o mapeamento guardado." with "Eliminar conta" and "Cancelar". Cancel changes nothing. Afterwards: "Conta eliminada. N movimentos removidos."
- New screen "Definições" (navigation entry):
  - "Onde estão os seus dados": the path, with "Os seus dados ficam apenas neste computador, nesta pasta. Para fazer uma cópia de segurança, copie esta pasta com a aplicação fechada." and "Não guarde esta pasta num serviço de sincronização (por exemplo, uma pasta partilhada na nuvem)." When `folder_readable_by_others` is true, a warning: "Esta pasta pode ser lida por outras contas deste computador."
  - "Eliminar todos os dados": the list of what is removed — contas, movimentos, histórico de importações, mapeamentos guardados, e as categorias e regras que criou ou alterou — and what remains (as categorias e regras iniciais). A text field "Para confirmar, escreva ELIMINAR"; the button "Eliminar todos os dados" is enabled only when the field holds exactly `ELIMINAR`. Afterwards the first-run screen of SP-002 is shown with the message "Todos os dados foram eliminados."
- After any deletion the lists, groups and reports are fetched again; nothing is cached in the interface.

**6. A damaged store is found at the start.** Today a store damaged in the middle passes the start, and the screen then advises to start again, which never helps. At each start, when the store existed, it is checked whole (`PRAGMA quick_check`) before anything else is done with it: before the pre-migration copy, so that a damaged store never replaces a good copy, and before any migration. Damaged: the start is refused with the cause `store_damaged`, the file untouched, exit code 2, and in a terminal: "Os seus dados estão danificados e a aplicação não os abriu. Nada foi alterado. Guarde uma cópia do ficheiro bank-classifier.sqlite e ponha no lugar dele uma cópia de segurança sua.", then the folder. A store damaged while the product runs still gives the generic failure, whose advice, close and start again, now leads to this text.

A store cut short, or whose first page is not one, is refused as today or with this cause, never opened. What must be seen to fail first: today such a store starts, and only then some screens show the generic error.

**7. The data folder is taken back.** On a Mac, a copy of the folder that comes back from a pen can be open to the other accounts of the computer. Then the page no longer opens by itself (SP-017), and the person cannot correct it without a terminal.
- At each start, before the lock, the log and the session files: when the folder is the **default** one, is a real folder and not a link, and others can read or write in it, the program gives it back the permissions with which it creates it (`700`). The files in it are already taken back (SP-015 Behavior 2).
- Done: the start goes on as always, the page opens, and nothing is told. Not possible (another owner, a disk without permissions): as today, a warning in the log, the address in the window, and the warning of Behavior 5.
- A folder chosen with `BANK_CLASSIFIER_DATA_DIR` is never changed: it may be shared on purpose. Windows: nothing to do, as in SP-017 Behavior 9.
- Accepted: what another account wrote in the folder while it was open is not looked for.

**8. The guide.** `docs/guia-de-utilizacao.md` follows the program: where the data is and how to copy it, with "Definições"; how to delete an account and everything, and that a copy in a pen and `bank-classifier-antiga` are not deleted by it; the paragraph about the page that does not open after a copy is put back on a Mac goes away; what a month marked as incomplete means (SP-020); the message `store_damaged` in the table of what can go wrong, with the way to put a copy back. `README.md` says what works.

## Acceptance criteria

- **S-008/AC-4** — Given the settings screen, When Marta chooses to delete all data, Then she is told exactly what will be removed (accounts, transactions, import history, remembered mappings, and her own categories and rules) and must type a confirmation word before it proceeds.
- **S-008/AC-5** — Given Marta confirmed the deletion of all data, When it completes, Then the product is as on first start: no accounts, no transactions, only the starting categories and rules, as delivered with the version of the product that is installed. This is the only way a store that already exists receives a newer version of the starting categories and rules: installing or starting a newer version of the product never adds, changes or removes categories, rules or the category of any transaction. *(Clarified 2026-12-27.)*
- **S-008/AC-6** — Given all data was deleted, When the product's storage location is inspected, Then no transaction, description, amount, account name or rule created by Marta remains, in the data or in the logs.
- **S-008/AC-7** — Given the settings screen, When Marta opens it, Then she is shown where on her computer the data is stored.
- **S-008/AC-8** — Given an account, When Marta deletes it and confirms, Then its transactions, imports and mapping are removed, and the confirmation states how many transactions that is.
- **SP-014/TC-1** — Given one account was deleted (not everything), When the raw bytes of the store file are searched, Then the deleted descriptions and account name are not found (`secure_delete`, F8).
- **SP-014/TC-2** — Moved to SP-016/TC-2.
- **SP-014/TC-3** — Given a store overwritten in the middle, after its first pages, When the program starts, with and without a migration pending, Then it is refused with `store_damaged` and the text of Behavior 6, the store and an earlier copy are byte for byte the same; a whole store with 20 000 transactions starts with a check whose time is measured and reported (target under 1 second).
- **SP-014/TC-4** — Given the default data folder open to the other accounts (`755`, and `777`), When the program starts, Then the folder is `700`, `folder_readable_by_others` is false and the page opens by itself; given a folder chosen with the setting, or a default one that is a link, Then its permissions stay and the warnings are those of today.
- **SP-014/TC-5** — Given the guide, When it is compared with the program, Then every screen, button and file it names exists with that name, and following it on a Mac with a copy from a pen needs no terminal.

## Contracts and data

- Adds `deleteAccount`, `deleteAllData`, `getStorageLocation`, written by T-035 as its first part; uses `RemovedCount` of SP-016. New cause of a refused start: `store_damaged`.
- Deletes from every table; rewrites the store file on "delete all"; removes `bank-classifier.sqlite.before-migration` (and its `.partial`, when one was left).

## Tasks

1. [[T-064-damaged-store-found-at-the-start]] — dev-database, first: it and T-035 both write `platform/logging.rs`
2. [[T-035-deletion-use-cases-purge-and-storage-location]] — dev-backend
3. [[T-036-delete-confirmations-and-settings-screen]] — dev-frontend, from the moment T-035 says that its contract is ready
4. [[T-084-guide-after-cycle-09]] — infra

## Tests

- Unit: purge order; confirmation flag.
- Business: TC-3; TC-4, in a real process with a home folder of its own; AC-5 (also: a store with data started with a different starting data file keeps its categories, rules and assignments untouched, and receives the new list only after the deletion of all data), AC-6 (after importing a synthetic file with recognisable marker texts and creating a rule and a category with marker names: every file in the data folder and the captured standard output and standard error are searched for the markers — none found), AC-7, AC-8, TC-1. All on a temporary data folder — the harness guard of SP-001 makes a run against the real store impossible.
- UI: AC-4 (button disabled until the word is typed), AC-5 (first-run screen afterwards), AC-7, AC-8 — three engines.
- Accessibility: axe on "Definições" and on each dialog; dialogs by keyboard with focus returned; the destructive button's state announced.

## Depends on

- SP-016: deletion that is real and overlapping files, which deleting an account repeats for a whole account.
- SP-008: categories of her own, which "delete all" must remove (AC-6).
- SP-011: the "Contas" screen where an account is deleted.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-008/AC-1 and AC-5 copied again as clarified — nothing about a deleted import is kept in the history; only "delete all data" brings a newer starting list to an existing store. Behavior 1 and 3 say so explicitly and the business tests prove both. The behaviour is the one of version 1; no contract or schema change. Why: the PO confirmed readings R3 and R4. Task updated: T-035. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 14 to 15, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: references only — duplicates are now in SP-004 — and one sentence of the import screen that stops being true. Task updated: T-036.

- **Version 5 — 2026-12-27.** What changed: order 14; a list that changed between two pages starts again (Behavior 5, TC-2; review suggestion 4 of cycle 04). Until here imports only add, so a row can be seen twice and never missed, and only with two windows. Task updated: T-036. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed: deleting an import, with S-008/AC-1, AC-2, AC-3, TC-2 and the sentence of the import screen, moves to SP-016, much earlier; this spec carries S-008/AC-4 to AC-8. Added: a damaged store is found at the start (Behavior 6, TC-3; QA finding 5 of cycle 05); a spec that adds a migration before this one takes T-064 with it. Order 15, wave 10; no longer depends on SP-007 and SP-012; depends on SP-008 for AC-6. The file keeps its name. Tasks: T-064 new; T-035, T-036 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 7 — 2026-12-27.** What changed: order 17; deleting an account also removes the copy made before a migration (security C14, whose rule SP-018 builds for an import). Task updated: T-035. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 8 — 2026-12-27.** What changed: only the place in the sequence (order 18, wave 11): the corrections after the card and the reports come first ([[plan]]). Dependencies and content are the same.

- **Version 9 — 2026-12-27.** Ready for cycle 09. What changed: wave 13; Behavior 7 and TC-4, the data folder that a restored copy leaves open (board 57, review of the workflow in cycle 07): the program takes back its own default folder, as it already does with the files; Behavior 8 and TC-5, the guide; what a store cut short does. The alternative for the folder, to tell her to copy only what is inside it, asks a person for a care that a program can have. It shares the cycle with SP-008, on which only its proof with a category of her own depends. No story criterion changed. Tasks: T-084 new; T-064, T-035, T-036 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 10 — 2026-12-27.** The copy made before a migration is removed before the deletion, not after: a request that fails deletes no data, but that copy may already be gone. Why: the other order could delete the data and leave a copy of them behind. Decided by the team under the owner's autonomy grant.

- **Version 11 — 2026-12-27.** After the review, security check and QA of cycle 09; where this differs from Behavior 6, this wins:
  - A journal left by a cut write is undone only when it is proven to be of the store that is there: every record passing the check SQLite itself makes (a sample of its bytes), and its original first page with the store's run number (random, written at each start) and the store's change counter or the one before it. Certainly of another store, or without a store: it is removed, because it holds movements that no deletion would reach, and the store opens as it is. In doubt: the start is refused (`journal_uncertain`) and nothing changes.
  - The texts ask for the whole folder to be replaced, not one file. `store_damaged` and `journal_uncertain` are in `refusal_text.rs`.
  - Permissions are never changed through a link.
  - Not covered, and why the texts ask for the folder: a store file copied alone out of a folder that a cut write left half done; nothing in the file shows it.
  Proof: 6 000 forced stops followed by nothing, a restored file, a restored folder or a removed store, and no state that had not existed. Decided by the team under the owner's autonomy grant.
