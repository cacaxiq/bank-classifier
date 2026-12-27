---
id: T-059
title: Import history and deletion API
spec: SP-016
story: S-008
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-058]
date: 2026-12-27
---

# T-059 Import history and deletion API

Spec: [[SP-016-import-history-and-delete-an-import]] · Story: [[S-008-delete-my-data]]

## What to do

`ListImports` and `DeleteImport` with their routes, complete, and the contract of [[SP-016-import-history-and-delete-an-import]] (Behavior 1 to 3); then the generated types. The same agent does it right after T-058, whose dependency is only about `contracts/openapi.yaml`, `platform/http.rs` and the generated types.

## Contracts and boundaries

- Creates: `GET /api/imports`, `DELETE /api/imports/{id}`; `Import`, `ImportPage`, `RemovedCount`. No migration: the foreign keys of migration 0001 remove the transactions and their assignments.
- Works in `importing` (`core`, `app/importing/store.rs`, a file of its own for the routes). Does not touch `categorization` or `reporting`.

## Acceptance criteria covered

S-002/AC-10, S-008/AC-1, AC-2 (API side); SP-016/TC-1, TC-3.

## Required tests

- Business: one per criterion; AC-10 with added, skipped and rejected rows, order, pages, an import that added nothing; AC-1 on list, summary, history and account count; TC-1 on the raw bytes of every file in the data folder and on the captured output; TC-3 with a rule taught before; an import of another owner; a failure in the middle removes nothing.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
