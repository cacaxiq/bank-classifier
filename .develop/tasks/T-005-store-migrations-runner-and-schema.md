---
id: T-005
title: Store, migrations runner and schema
spec: SP-002
story: S-001
owner: dev-database
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-005 Store, migrations runner and schema

Spec: [[SP-002-store-starting-data-shell-and-first-account]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Store adapter: open or create `bank-classifier.sqlite` in the data folder with owner-only permissions; per connection foreign keys on, `secure_delete` on, rollback journal. Report a data folder readable by others as the code `data_folder_readable_by_others`.
- Migrations runner: embedded numbered SQL files, forward-only, each in a transaction, applied versions recorded; the pre-migration copy when the store existed and a migration is pending; a failing migration rolls back, logs `migration_failed` and stops the start.
- Migration 0001: the seven tables of [[architecture]] §4.1 under the plural names given in SP-002 Behavior 3, the constraints and indexes listed there, and the view `categorized_transactions` (§4.3).
- `UnitOfWork` over one connection; errors of rusqlite mapped to cause codes, never logged as text.

## Contracts and boundaries

- Creates: tables `accounts`, `column_mappings`, `imports`, `transactions`, `categories`, `rules`, `category_assignments`; view `categorized_transactions`; files `bank-classifier.sqlite`, `…before-migration`.
- Provides to T-006: connection handling and `UnitOfWork`. Repositories themselves belong to the back-end tasks of each context.

## Acceptance criteria covered

SP-002/TC-1 (store part), SP-002/TC-2.

## Required tests

- Business: fresh folder → file permissions, migration recorded; pending migration on an existing store → copy exists before it runs; failing migration → store unchanged, non-zero exit.
- Constraint tests in SQL: unique normalized names, one `uncategorized` category per owner, fixed commitment only on spending, cascade from account to assignment.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
