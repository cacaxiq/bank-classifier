---
id: T-070
title: Nothing left after a deletion
spec: SP-018
story:
owner: dev-database
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-070 Nothing left after a deletion

Spec: [[SP-018-corrections-before-daily-use]]

## What to do

SP-018 Behavior 4 (cut the store at its size, at each start) and 5 (the copy goes before the import).

## Contracts and boundaries

- Works in `platform/store.rs`, `platform/migrations.rs` (names of the copy) and, in `importing`, only what deletes an import: T-020 writes the rest of `importing/store.rs` at the same time.
- The size comes from SQLite after it has read the store. Never cut before that: with a journal still there the size is the wrong one.
- It must work on Windows, where the store is open while it is cut. No migration.

## Acceptance criteria covered

SP-018/TC-6, TC-7.

## Required tests

- Business: bytes after the end, with and without a journal; the same bytes for a whole store; the copy removed, and one that cannot be; a program killed during a deletion of a large import and started again.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
