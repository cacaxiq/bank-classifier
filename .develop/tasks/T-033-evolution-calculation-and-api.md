---
id: T-033
title: Evolution calculation and API
spec: SP-013
story: S-007
owner: dev-backend
status: done
depends_on: [T-030]
date: 2026-12-26
---

# T-033 Evolution calculation and API

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

`GetEvolution` as SP-013 Behavior 1, test-first: the range, every month of it, the category with its changes, the dates covered and the card payments without purchases (calculation of T-076). One reading of the store grouped by month, category and direction, and the same functions of the summary for each month.

## Contracts and boundaries

- The contract is there since T-073 and does not change. Works in `core/reporting` (new `evolution.rs`), `shared/month.rs` (the month before and after), `app/reporting`. After T-030, by the same dev-backend.

## Acceptance criteria covered

S-007/AC-9, AC-10, AC-11, AC-12 (API side); SP-013/TC-2 (API side), TC-3.

## Required tests

- Unit: the range in each case of the spec, with only one end given too; months at zero; changes from a negative total and absent on zero.
- Business: 14 synthetic months, two accounts, and a short history with a gap; each point equals the summary of its month, as a property; a range of 61 months, `from` after `to`, a category of internal transfers: `422`; TC-3.

## Delivery notes

Done (2026-12-27), as SP-013 Behavior 1. `GET /reports/evolution` answers for real: one reading of the store by month, category and direction, and the calculation of the summary for each month.

What the spec leaves open, decided here:

- **Only one end asked, outside the data.** The end nobody asked for never puts the range upside down: `from` later than the last month with data, or `to` earlier than the first, gives that one month at zero, and not `422`.
- **No data, one end asked.** Only `to`: twelve months at zero. Only `from`: that month at zero.
- The change in basis points is rounded to the nearest, against the size of the total before, so spending more is positive also from a negative total.

### Files
- `backend/core/src`: `reporting/{evolution,summary,mod}.rs`, `shared/month.rs`; `backend/app/src/reporting/{store,http}.rs`.
- Tests: `sp013_evolution.rs` (new); `sp003_real_samples.rs`: the reports of the private files, on the real process.

### Tests (whole cycle, back end)
- `cargo llvm-cov --workspace --fail-under-lines 80`, with `BANK_CLASSIFIER_SAMPLES_DIR`: 94 + 291 + 101 = 486 passed, 0 failed, 1 ignored on purpose (it writes the contract file); lines 98.99%. Clippy with warnings as errors, format and `sh scripts/secret-scan` pass.
- All the tests of `sp013_evolution.rs` were seen to fail before the calculation existed.
- Property: 3 random ledgers of 60 to 500 movements with a card, refunds, internal transfers, uncategorized and months without data; every point against the movements and against the summary of its month, all accounts and each, with and without a category.
- Six faults put on purpose in a copy (transfers in the groups, the tie of the newest, the account lost in the evolution, the last month left out, a group that takes another, refunds as income): each made a property test fail.
- Real files, release program, temporary folder, counts only: 465 movements in 12 months with data (checking 398 in 12, card 67 in 4). Every month equal to its movements: pass, for all accounts and each. Every point equal to its month: pass (12, 12, 4). Groups told for each month: 10 in every one, but 6 in one month of the card.
- Times, release program, 20 000 invented movements over 60 months, slowest of four runs: months 0.10 s; summary of a month 0.09 s, of everything 0.24 s; evolution of 60 months 0.22 s, with a category 0.20 s; first page of the list 0.15 s; list of a group 0.12 s, most repeated 0.11 s. The target is 2 s. To repeat: `cargo test --release --test business sp013_tc3 -- --nocapture`.

### Not verified
- The screens on these answers: T-032, T-034 and T-080.

### Skipped or deviated
- None.

### Only the user can do
- None.
