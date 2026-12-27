---
id: T-005
title: Store, migrations runner and schema
spec: SP-002
story: S-001
owner: dev-database
status: done
depends_on: [T-038]
date: 2026-12-26
---

# T-005 Store, migrations runner and schema

Spec: [[SP-002-store-starting-data-shell-and-first-account]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Store adapter: open or create `bank-classifier.sqlite` in the data folder with owner-only permissions; per connection foreign keys on, `secure_delete` on, rollback journal.
- Migrations runner: embedded numbered SQL files, forward-only, each in a transaction, applied versions recorded; the pre-migration copy when the store existed and a migration is pending; a failing migration rolls back, logs `migration_failed` and stops the start.
- Migration 0001: the seven tables of [[architecture]] §4.1 under the plural names given in SP-002 Behavior 3, `rules.sequence` included (the rule's age, [[0011-rule-precedence-the-oldest-rule-wins]]), the constraints and indexes listed there, and the view `categorized_transactions` (§4.3).
- `UnitOfWork` over one connection; errors of rusqlite mapped to cause codes, never logged as text.

- Step 6 of the start-up order (SP-002 Behavior 1a), in the place T-038 leaves for it: open the store and run the migrations after the lock and the bind, before the session files. The lock, the port, the session files, the folder check and the stop belong to T-038.

## Contracts and boundaries

- Creates: tables `accounts`, `column_mappings`, `imports`, `transactions`, `categories`, `rules`, `category_assignments`; view `categorized_transactions`; files `bank-classifier.sqlite`, `…before-migration`.
- Provides to T-006: connection handling and `UnitOfWork`. Repositories themselves belong to the back-end tasks of each context.

## Acceptance criteria covered

SP-002/TC-1 (store part), SP-002/TC-2, SP-002/TC-7 (store unchanged).

## Required tests

- Business: fresh folder → file permissions, migration recorded; pending migration on an existing store → copy exists before it runs; failing migration → store unchanged, non-zero exit.
- TC-7: the second process does not open, copy or migrate the store, and neither does a start on a taken port; a start that fails in a migration leaves no session file and releases the lock.
- A process ended in the middle of a unit of work leaves a store that opens with that work rolled back (Behavior 1b).
- Constraint tests in SQL: unique normalized names, one `uncategorized` category per owner, fixed commitment only on spending, `rules.sequence` at least 1 and unique per owner, cascade from account to assignment.

## Delivery notes

### Done

- `backend/app/migrations/0001_initial_schema.sql`: the seven tables, their constraints and indexes, and the view `categorized_transactions`. Tables are `STRICT`, so the store itself refuses a fraction of a cent or text in a number.
- `platform/migrations.rs` (runner, copy before a migration), `platform/store.rs` (`Store`: one connection; `Store::unit_of_work`; errors of rusqlite reduced to `StoreFailure`, defined in `core/src/ports.rs`), step 6 in `platform/startup.rs`. New dependency from the approved list: rusqlite 0.44.0 `bundled`.
- For T-006 and later contexts: `store.unit_of_work(|unit| …)` keeps the change when the closure returns `Ok` and undoes it on `Err` or a panic. Repositories are implemented on `UnitOfWork`; map errors with `store::failure`.
- To add a migration: a new numbered file and a new line in `MIGRATIONS`. A published one is never edited.

### Impact on existing data

None: the version published so far keeps no store. The first start of this version creates `bank-classifier.sqlite` in the data folder. There is no way back in the schema by design (forward-only); the way back is the copy `bank-classifier.sqlite.before-migration`, made only when the store existed and something is pending.

### Tests

`cargo test --manifest-path backend/Cargo.toml --workspace`: 38 unit and 47 business tests pass, 1 ignored on purpose. fmt and clippy with `-D warnings` clean. New: `tests/business/sp002_store.rs` (TC-1 store part, TC-2, TC-7, work cut off by a kill and by a double interrupt with the journal on disk, constraints in SQL, the view) and unit tests in `store.rs` and `migrations.rs`. Query plans read with `EXPLAIN QUERY PLAN`: the list, the totals and the two cascades use the indexes.

### Not verified
- Windows and macOS. A disk that fills up during a migration.

### Skipped or deviated
- "Exactly one uncategorized category per owner": the schema guarantees **at most** one. That there is one comes from loading the starting data in one unit of work; a constraint against removing it would stop "delete all data" (SP-014).
- When several migrations are pending and a later one fails, the earlier ones stay applied (each has its own transaction, as the spec says); the copy has the state before all of them.
- New log causes the spec does not list, needed to say why the store failed: `store_unavailable`, `store_constraint_failed`, `store_failed`. `migration_failed` carries the field `migration`.
- `temp_store = MEMORY` on the connection, not asked for: otherwise SQLite may write rows to the system's temporary folder while sorting.
- For the architect: publishing an older version over a newer store (`scripts/pipeline <commit>`) is not detected; the older program would run on the newer schema. Nothing to do while there is one migration.

### Only the user can do
- None.
