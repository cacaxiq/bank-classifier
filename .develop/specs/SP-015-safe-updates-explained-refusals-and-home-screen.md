---
id: SP-015
title: Safe updates of the store, explained refusals and a finished home screen
type: feature
status: in progress
order: 6
wave: 5
depends_on: [SP-003]
story:
owners: [dev-database, dev-backend, dev-ux]
priority: 2
estimate: M
change: C-008
version: 4
external:
date: 2026-12-27
---

# SP-015 Safe updates of the store, explained refusals and a finished home screen

## Goal

An update of the product can never lose or half-change the person's data; when the product does not start, the terminal tells her why and what to do; account names can be told apart; and the screen after the first account looks like the rest of the product. All of it comes from the reports of cycles 02 and 04.

## Scope

Included: the migrations runner (one transaction, foreign keys, copy, newer store, causes in the log); owner-only permissions at every opening; the terminal text of every refused start; cleaning of account names; the home screen while there are no movements; the strip of tiles between 640 and 831 px; a lower limit for the size of an amount.

Not included: any migration of the product (the tests bring their own); automatic repair or restore of a damaged store; names of categories (SP-008); a screen for choosing among copies.

**It must be accepted before any spec adds migration 0002.** None planned today does; a spec that comes to need one adds SP-015 to its `depends_on`.

## Behavior

Read [[architecture]] sections 4.2, 5 (Errors, Observability), 7.2 to 7.4 and ADRs [[0003-embedded-relational-store-money-in-cents]] and [[0015-free-port-at-each-start-and-one-instance-per-data-folder]]. It changes code of SP-002 Behaviors 1, 1a, 2, 7 and 10.

**1. Updating the store** (`platform/migrations.rs`, `platform/store.rs`). After the versions applied are read, in this order:
1. *Newer store.* A recorded version that this program does not know: refuse with `store_newer_than_program`. No copy is made and nothing is written.
2. *Nothing pending:* no copy, nothing else.
3. *Copy*, when the store existed: to `bank-classifier.sqlite.before-migration`, as today. One that cannot be made whole is removed and the start is refused with the new cause `migration_copy_failed`.
4. *All pending migrations in **one** transaction*, with their records. The store is therefore either as it was or completely updated; a repeated start copies the same original again and the good copy is never lost. This replaces "each in one transaction" of SP-002 Behavior 2.
5. *Foreign keys.* The runner turns `foreign_keys` off on the connection before that transaction (inside one SQLite ignores it), runs `PRAGMA foreign_key_check` after each migration, treats any row it returns as a failure of that migration, and turns `foreign_keys` on again after the commit or the rollback. The store is handed over only when reading the setting gives "on".
6. *Log.* `start_refused` with `migration_failed` and `migration_copy_failed` also carries `failure`: `store_unavailable`, `store_constraint_failed` or `store_failed` (the codes of `StoreFailure`; `store_constraint_failed` for a foreign-key check that finds something). Never the text of the library.

**2. Permissions.** At every opening, before SQLite touches it, an existing store file, and an existing pre-migration copy, are set to owner-only on systems that have such permissions. When that cannot be done, the process logs the warning `store_readable_by_others`, without the path, and goes on, as it does for the folder.

**3. A refused start, explained.** After the log line, which stays as it is, and only when the output is a terminal, the process prints a text in pt-PT: what happened, that nothing was changed when that is so, and what to do. The texts live in one module, chosen by an exhaustive match on the cause, so a new cause does not compile without one. `already_running` keeps the text it has. Nothing from the store, no library message and no token is ever in a text. Where the table says *folder*, a last line "Pasta de dados: <path>" follows: she needs it to act. The path goes to the terminal only, never to the log.

| Cause | Text | Folder |
|---|---|---|
| `store_unavailable`, `store_failed`, `store_constraint_failed` | O Classificador Bancário não conseguiu abrir os seus dados. O ficheiro pode estar danificado ou a ser usado por outro programa, ou o disco pode estar cheio. O ficheiro não foi apagado. Feche os outros programas, confirme que há espaço no disco e tente de novo. Se continuar, guarde uma cópia do ficheiro bank-classifier.sqlite e substitua-o por uma cópia de segurança sua. | yes |
| `migration_failed` | Não foi possível atualizar os seus dados para esta versão. Ficaram como estavam antes. Volte a usar a versão anterior da aplicação e comunique o problema, com a última linha do registo mostrada acima. | no |
| `migration_copy_failed` | Antes de atualizar os seus dados, a aplicação faz uma cópia deles, e não o conseguiu. Nada foi alterado. Confirme que há espaço no disco e que pode escrever na pasta de dados e tente de novo. | yes |
| `store_newer_than_program` | Os seus dados foram gravados por uma versão mais recente da aplicação. Nada foi alterado. Use essa versão ou uma posterior. | no |
| `data_folder_unavailable`, `token_file_unavailable` | Não foi possível usar a pasta de dados. Confirme que a pasta existe, que pode escrever nela e que há espaço no disco e tente de novo. | yes |
| `port_unavailable` | A porta definida em BANK_CLASSIFIER_PORT está a ser usada por outro programa. Retire essa definição, para que seja escolhida uma porta livre, ou indique outra. *(Without the setting:* Não foi possível obter uma porta livre neste computador. Tente de novo.*)* | no |
| `listen_address_not_loopback` | A definição BANK_CLASSIFIER_ADDRESS só aceita 127.0.0.1: a aplicação só pode ser usada neste computador. Corrija-a ou retire-a. | no |
| `setting_invalid` | Uma definição não é válida. BANK_CLASSIFIER_PORT tem de ser um número entre 1 e 65535 e BANK_CLASSIFIER_DATA_DIR um caminho completo. Corrija-as ou retire-as. | no |
| `starting_data_invalid`, `server_failed`, and any cause that cannot stop a start | Não foi possível iniciar a aplicação. Tente de novo; se continuar, comunique o problema, com a última linha do registo mostrada acima. | no |

**4. Account names.** Cleaned, not refused: the person cannot see what she would be told to remove. A pure function of the shared kernel, `clean_name`, used by `AccountName` before every other rule:
- tab, line break and the other control characters (category Cc), U+2028 and U+2029 become a space;
- characters that show nothing or change the direction of text are removed: U+00AD, U+061C, U+115F, U+1160, U+180E, U+200B to U+200F, U+202A to U+202E, U+2060 to U+206F, U+2800, U+3164, U+FEFF, U+FFA0, U+FFF9 to U+FFFB, U+E0000 to U+E0FFF;
- runs of white space become one space, and the ends are trimmed.

What is left follows the rules that exist: empty after `normalize` is `422 validation_failed`, which the interface already shows as "Indique um nome para a conta."; 1 to 80 characters; unique by normalized text. So U+200B alone is refused and "cartão millennium" followed by U+200B is taken. The answer and the store hold the cleaned name. Names stored before this spec stay as they are; SP-003 already isolates their direction on the screen. An emoji joined by U+200D is split into its parts, which is accepted.

**5. Home screen without movements.** While no account has a movement, the screen "Contas" shows, under the table of accounts, the `EmptyState` of the design system with its tiles: "Ainda não há movimentos." and "Importe o extrato que descarregou do seu banco para ver para onde vai o dinheiro.", with "Importar ficheiro" as its action. The same action leaves the heading in this state, so that there is one main action. Once an account has a movement the start is "Movimentos" (SP-004), so the block is not seen again. Nothing else is added: no figure and no chart.

**6. The strip of tiles of `Welcome`**, from 640 to 831 px wide: tiles at most 56 px wide, whole in height and never cut in half; and a visible edge between the strip and the white panel in both themes, so that no white tile melts into it. Below 640 and from 832 px on nothing changes. The composition stays fixed and decorative.

**7. Size of an amount.** An amount has at most **9** digits before the decimals, thousands separators not counted; with more, the row is left out with `amount_unreadable`. It replaces the 12 of SP-003 Behavior 6. With 12, two crafted files overflow the 64-bit sums and every reading of the list and of the summary fails, with no way to undo it (security C11). With 9, more than 90 million rows would be needed. Amounts already stored stay as they are.

## Acceptance criteria

- **SP-015/TC-1** — Given a store at version 1 with two accounts, imports, transactions and category assignments, When a test migration rebuilds `accounts` and `imports` (new table, copy, drop, rename), Then the number of rows of every table and the sum of the amounts are the same before and after, foreign keys are on, and deleting an account still deletes its transactions.
- **SP-015/TC-2** — Given a test migration that leaves a transaction without its account, When the product starts, Then the start is refused with `migration_failed`, the number of the migration and `failure: store_constraint_failed`, and the store is byte for byte the same.
- **SP-015/TC-3** — Given versions 2 (good) and 3 (broken) pending, When the product is started twice, Then after each start the store and the copy `.before-migration` both equal the original at version 1; and given version 3 corrected, Then the third start applies both.
- **SP-015/TC-4** — Given a store that records a version this program does not know, When the product starts, Then it is refused with `store_newer_than_program`, and the store and an existing copy are unchanged.
- **SP-015/TC-5** — Given a copy that cannot be written, When a migration is pending, Then the start is refused with `migration_copy_failed` and its `failure`, the store is unchanged and no partial copy is left.
- **SP-015/TC-6** — Given a store file and a copy with permissions 644, When the product starts, Then both are 600.
- **SP-015/TC-7** — Given each cause of a refused start, When the output is a terminal, Then the text of Behavior 3 follows the log line; When the output is captured, Then only the log line is there. In no case does the log hold a path, or any output an account name, a token or a library message.
- **SP-015/TC-8** — Given the names U+200B alone, "Conta" with U+202E inside, "Conta" followed by a line break and "CGD", and an existing name followed by U+200B, When each is created, Then the answers are `422`, a name without the character, "Conta CGD" and `409 name_taken`.
- **SP-015/TC-9** — Given accounts without movements, When the home screen opens, Then it says that there are none and offers "Importar ficheiro" once; given an import, Then the block is no longer shown on the home screen.
- **SP-015/TC-10** — Given widths of 640, 768 and 831 px in both themes, When the first run is shown, Then the tiles follow Behavior 6, and at 639 and 832 px the screen is as before.
- **SP-015/TC-11** — Given an import of 49 000 rows running in the real process, When the process is killed, Then after the next start nothing of that import is stored and the store passes `PRAGMA integrity_check`; When it is interrupted with Ctrl-C instead, Then it ends with code 0 and the import is there whole or not at all.
- **SP-015/TC-12** — Given a file with `-999.999.999,99`, `-1000000000,00` and `-1.000.000.000,00`, When it is imported, Then the first is stored and the others are left out with `amount_unreadable`; given two files of 49 990 rows of `-999.999.999,99`, imported into two accounts, Then the list and the summary answer with the exact sum.

## Contracts and data

- No change to the API. No migration.
- New causes in the log: `store_newer_than_program`, `migration_copy_failed`, `store_readable_by_others`; new field `failure`.

## Tasks

1. [[T-044-safe-migrations-and-store-permissions]] — dev-database · beside it, [[T-046-home-screen-and-strip-of-tiles]] — dev-ux
2. [[T-045-explained-refusals-and-clean-names]] — dev-backend

In the same cycle as [[SP-006-correct-a-category-and-teach-a-rule]]: T-046 can start with T-052; T-044 starts after T-052, because both add lines to `platform/logging.rs`. If this spec is sent back, SP-006 does not wait: the files are separate and it is committed alone.

## Tests

- Unit: runner (TC-1 to TC-5) with migrations of the test; `clean_name`; every cause has a text.
- Business: TC-4, TC-6, TC-7 (real process in a pseudo-terminal and with captured output), TC-8, TC-12, TC-11 (the test waits until the store is being written, not for a fixed time).
- UI: TC-9; TC-10, by measuring the tiles; accessibility of the home screen in both states.

## Depends on

- SP-003: the import screen, to which the home screen leads, and imported movements, which make its block go away.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** New, from cycle 02: QA findings 2, 3, 4 (the look) and 5; security C6 and C7; review suggestions 1 to 5. Kept apart from SP-003 so that the import does not wait for it. Change record: to be opened by the orchestrator (type `change-request`).

- **Version 2 — 2026-12-27.** What changed: TC-11 added, a test for behavior that exists and that QA proved by hand in cycle 03. Task updated: T-045. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 3 — 2026-12-27.** What changed: built in the same cycle as SP-006, after it in the order (6, wave 5); Behavior 7 and TC-12 added, the lower limit of an amount (security C11, cycle 04); Behavior 5 no longer describes the case without SP-004, which is built. Not split: SP-006 needs nothing of it, and everything in it is small. Tasks updated: T-044, T-045. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 4 — 2026-12-27.** What changed, after the checks of cycle 05: Behavior 1, the safety copy is written as `bank-classifier.sqlite.before-migration.partial` and renamed when whole, so a failed copy never costs the earlier one, and a leftover is removed at the next start; `cache_spill` is off during an update ([[architecture]] §4.2). Behavior 4, the invisible characters include U+1BCA0–1BCA3 and U+1D173–1D17A.
