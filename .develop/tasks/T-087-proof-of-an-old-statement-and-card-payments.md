---
id: T-087
title: A bill that proves an old statement, which movements are card payments, a month without the checking account
spec: SP-021
story:
owner: dev-backend
status: done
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

**2026-12-27.** `unmatched_payment_date` and `months_without_checking` are real.

- **1** `core/reporting/accounts_behind.rs`: the proof is the latest payment without its other side after the last movement of the card and 15 days or more before the last one of the checking accounts. It ends the silence of a recent import and changes nothing else: 7 days, 90 days and the replaced card are as they were. So a card that stopped more than 90 days ago is not told by a bill paid soon after it stopped.
- **2** `core/categorization/card_payments.rs`: the port gives, for each category, the texts or none; `core/reporting/card_payments.rs` applies them only to what left a checking account.
- **3** `core/reporting/evolution.rs`: the months around are looked for in all the data, so the mark does not depend on the range asked.

**Tests**, seen to fail first: `sp021_corrections.rs` (TC-1 to TC-5, API side); units at the limits of the spec; `sp020_model.rs` says the new rules in its own words, over 1 200 random calendars instead of 800, made harder because the first ones almost never had a bill that proves something (21 cards told only by the bill, 157 months without the checking account). SP-008/TC-3 and SP-019/TC-7 pass **unchanged**. One expected answer of `sp020_behind.rs` (SP-020/TC-1) gained the new date. Eight faults put in on purpose, in a copy, are each found.

**Measured** (release, real process, 20 000 movements in four accounts): summary 166 ms, evolution of 60 months 174 ms.

**Run** on a copy of the shared tree with the work of T-015, T-016, T-051 and T-088 in it, with the private samples: `cargo llvm-cov --workspace --fail-under-lines 80`: 694 passed (146 core, 122 app, 426 business), 0 failed, 2 ignored (they write files, by hand), 99.04 % of lines. Clippy with warnings as errors and format clean; `sh scripts/secret-scan` passed; `criteria-check` 86 of 86. After it, others changed `process.rs` and `sp014_deletion.rs` of the tests: those two versions were not in this run. `real_samples`: 0 accounts behind and 8 of 12 months before the only card, as before.

**Not verified:** Windows and macOS; the screens (T-089). · **Skipped or deviated:** none. · **Only the user can do:** none.
