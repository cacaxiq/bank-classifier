---
id: T-064
title: Damaged store found at the start
spec: SP-014
story: S-008
owner: dev-database
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-27
---

# T-064 Damaged store found at the start

Spec: [[SP-014-delete-an-import-an-account-or-all-data]] · Story: [[S-008-delete-my-data]]

## What to do

The check of the store at each start, before the copy and the migrations, and the refusal `store_damaged` with its text (SP-014 Behavior 6). Then the default data folder taken back from other accounts (Behavior 7).

## Contracts and boundaries

- Works in `platform/store.rs`, `migrations.rs`, `startup.rs`, `files.rs`, `settings.rs`, `logging.rs`, `refusal_text.rs`. First of the cycle, beside T-081; T-035 and T-022 write `logging.rs` after it. No migration, no change in the contract.
- The tests of the default folder run with a home folder of their own: the real one is never opened (the guard of the harness stays).

## Acceptance criteria covered

SP-014/TC-3, TC-4.

## Required tests

- Business, real process: a store overwritten from 40% to 80%, with and without a pending migration; store and earlier copy unchanged; no path or message of a library in the log; a store cut short and one damaged at the beginning are refused as today or with the new cause, never opened.
- TC-4 in a real process, with the order: the folder is taken back before any session file is written.
- Each test seen to fail on the code of today.
- The time of the check with 20 000 transactions, release build.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
