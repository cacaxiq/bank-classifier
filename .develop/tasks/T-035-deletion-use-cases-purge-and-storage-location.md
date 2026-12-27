---
id: T-035
title: Deletion use cases, purge and storage location
spec: SP-014
story: S-008
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
