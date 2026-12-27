---
id: T-044
title: Safe migrations and store permissions
spec: SP-015
story:
owner: dev-database
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-044 Safe migrations and store permissions

Spec: [[SP-015-safe-updates-explained-refusals-and-home-screen]]

## What to do

SP-015 Behavior 1 and 2, test-first, in `platform/migrations.rs` and `platform/store.rs`: newer store refused, one transaction for all pending migrations, foreign keys off around it and checked before the commit, the failure behind a refused update in the log, a copy that is whole or absent, owner-only permissions at every opening. State the rule at the top of `migrations.rs`, with a pointer to [[architecture]] §4.2. The tests of SP-002/TC-2 follow the new rule.

## Contracts and boundaries

- Creates the causes `store_newer_than_program`, `migration_copy_failed`, `store_readable_by_others` and the log field `failure` (a value of the closed set, not text).
- Adds no migration to the product.
- In a cycle with SP-006: start after T-052 has finished `platform/logging.rs` and `platform/http.rs`.

## Acceptance criteria covered

SP-015/TC-1 to TC-6.

## Required tests

- One per criterion. TC-1 counts the rows of every table and adds up the amounts before and after; it must be seen to fail with the foreign keys left on.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
