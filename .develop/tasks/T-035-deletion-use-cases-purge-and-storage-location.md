---
id: T-035
title: Deletion use cases, purge and storage location
spec: SP-014
story: S-008
owner: dev-backend
status: in-review
depends_on: [T-064, T-081, T-082]
date: 2026-12-26
---

# T-035 Deletion use cases, purge and storage location

Spec: [[SP-014-delete-an-import-an-account-or-all-data]] · Story: [[S-008-delete-my-data]]

## What to do

`DeleteAccount`, the two `PurgeOwner` ports, `DeleteAllData` in `datacontrol` (purge, reload starting data, compact, remove the pre-migration copy — the only way a store receives a newer starting list) and `GetStorageLocation` with `folder_readable_by_others` — SP-014 Behavior 2 to 4. `DeleteImport` exists since T-059, and since T-070 it removes the copy made before a migration first: `DeleteAccount` does the same. **First, and say so:** the contract of the three operations and the generated types; until the rest is done they answer `404 not_found` and delete nothing.

## Contracts and boundaries

- Creates: `DELETE /api/accounts/{id}`, `POST /api/data/deletion`, `GET /api/settings/storage`.
- Works in `importing`, a new module `datacontrol`, a file of its own for the purge in `categorization` (T-022 works in the others at the same time), and its own lines of `platform/logging.rs`. After T-081, the only one that changes the contract, `platform/http.rs`, `schema.gen.ts` and, in `api/client.ts`, its three functions.
- The proof of AC-6 with a category of her own needs T-022.

## Acceptance criteria covered

S-008/AC-5, AC-6, AC-7, AC-8 (API side); SP-014/TC-1.

## Required tests

- Business: one per criterion on a temporary data folder; a different starting data file leaves an existing store untouched until all data is deleted; AC-6 and TC-1 search the raw bytes of every file in the data folder and the captured output for marker texts.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**2026-12-27 — the contract is ready.** `contracts/openapi.yaml` has the three operations, with those of T-081 and T-022.

**`web/` was not touched**, by the brief of the orchestrator, as in T-081: whoever needs the types runs `pnpm --dir web api:types` and writes the three functions in `api/client.ts`.

What the front end needs to know:

- `deleteAccount`, `DELETE /accounts/{accountId}`: `200` with `RemovedCount` (`removed_transactions`), `404` when it does not exist.
- `deleteAllData`, `POST /data/deletion` with exactly `{"confirmed": true}`: `204` **without a body** (the `result` of `client.ts` reads one). Anything else: `422 validation_failed`, and nothing is deleted. `500` always means that nothing was deleted.
- `getStorageLocation`, `GET /settings/storage`: `location` and `folder_readable_by_others`, both always there.

**2026-12-27, dev-backend — the three operations work.** SP-014 Behavior 2 to 4.

**Delete an account.** `DeleteAccount`: the copy made before a migration goes first, and nothing is deleted when it cannot go; then the account with its mapping, imports, movements and assignments. Log: `account_deleted` with the identifier and the count.

**Delete everything.** `core/datacontrol.rs` asks Importing (`PurgeAccounts`) and Categorization (`StartAgain`: purge, then the starting data of the installed version), all in one unit of work.
- *A clear request:* only the exact body `{"confirmed": true}`, as JSON, with the token and the own origin.
- *All or nothing:* one commit. `500` means that nothing was deleted (copy that cannot go, full disk), except that the old copy may be gone already.
- *No trace:* overwritten as it goes, both copies removed, and the store rewritten (`VACUUM`). The commit also leaves a mark in the store (`user_version`, the number SQLite keeps for the application; no migration), and a process killed before the rewriting ends it at the next start. If the rewriting fails after the commit the answer is `204`, because everything is gone, with a warning in the log.
- Log: `all_data_deleted` with the number of movements.

**Where the data is.** `location` and `folder_readable_by_others`, read at the moment and not kept from the start.

**Tests:** `sp014_contract.rs` (2), `sp014_deletion.rs` (12, one of them the child process), 1 unit. AC-5: the content of the store, table by table, equals that of a first start, also after another start; a store with an older starting list is untouched by two starts and receives the new one only with the deletion. AC-6 and TC-1: every file of the folder and the output, searched for marker texts in names, descriptions, file names, a category of her own and rules, and for the bytes of a marked amount, with 1 to 2 500 movements. Killed half-way through the commit; killed between the commit and the rewriting; and killed at moments spread over the whole request (14 kills for all data and 20 for an account in the last run, 3 of each after the end): always all of it or nothing. Seen to fail: without removing the copy (3), without the rewriting (5), without overwriting (1), without the starting data (3).
**Full suite**, `cargo llvm-cov --workspace --fail-under-lines 80`, with the work of T-022 in the tree at that moment: 94 + 350 + 115 passed, 0 failed, 1 ignored (it writes the contract); 98.8% of the lines. `fmt`, clippy with warnings as errors and `sh scripts/secret-scan` pass. Deleting 20 000 movements: 0.35 s, release.

**Found on the way:** a process killed before SQLite touches the store leaves a journal with movements that SQLite does not remove at the next start. The store still has the same movements then, and the next change removes the journal; the test proves it for the deletion of everything.

- **Not verified:** a rewriting that fails after the commit was not provoked, only one that never ran. Windows and macOS until the run on GitHub: the code and its tests compile for Windows here, and the tests of deletion with the real process are Unix only. The bytes that the file system keeps of a removed file are out of reach of the product.
- **Skipped or deviated:** the copy is removed before the deletion and not after it, as SP-018 Behavior 5: a copy that stays would keep what was deleted. `folder_readable_by_others` is always there; architecture 3.2 has it as optional.
- **Only the user can do:** none.
