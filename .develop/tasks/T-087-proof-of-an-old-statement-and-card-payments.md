---
id: T-087
title: A bill that proves an old statement, which movements are card payments, a month without the checking account
spec: SP-021
story:
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-086]
date: 2026-12-27
---

# T-087 A bill that proves an old statement, which movements are card payments, a month without the checking account

Spec: [[SP-021-last-corrections]]

## What to do

SP-021 Behavior 1, 2 and 3, test-first.
- **1** in `core/reporting/accounts_behind.rs`: the silence of "as new" gives way to the proof. The rule of the replaced card does not change.
- **2** in `core/categorization/card_payments.rs`, its port, and the reading of the payments in `reporting/store.rs`: the texts limit only what leaves a checking account.
- **3** in `core/reporting/evolution.rs`, with the number of movements of the checking accounts for each month, read once.

## Contracts and boundaries

- Fills `unmatched_payment_date` and `months_without_checking`. Works only in `reporting` and `categorization/card_payments.rs`. When it ends, the same agent goes on with T-024, in the same files.

## Acceptance criteria covered

SP-021/TC-1 to TC-5 (API side).

## Required tests

- Unit and business as in the spec. `sp020_model.rs` gets the new rule in its own words, not a copy of the code. SP-008/TC-3 and SP-019/TC-7 pass **unchanged**; if one does not, stop and say so.
- Summary and evolution with 20 000 movements, measured again (SP-020/TC-10).

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
