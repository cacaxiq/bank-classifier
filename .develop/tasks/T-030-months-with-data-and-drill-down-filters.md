---
id: T-030
title: Months with data, groups and the list of a group
spec: SP-012
story: S-007
owner: dev-backend
status: done
depends_on: [T-076]
date: 2026-12-26
---

# T-030 Months with data, groups and the list of a group

Spec: [[SP-012-monthly-report]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

SP-012 Behavior 1 and 2, test-first: `ListMonthsWithData`; the group key; `top_spending_groups`; the filter `group_id`. The other filters and the other figures exist since SP-004 and only need the proof: for every line of the table in Behavior 6, the `sum_cents` of the list equals the figure.

## Contracts and boundaries

- The contract is there since T-073 and does not change.
- Works in `core/reporting` (new `groups.rs`, `summary.rs`, `transactions.rs`), `app/reporting/store.rs` and `http.rs`. After T-076 and before T-033, by the same dev-backend, because the files are the same.
- The key never leaves the server.

## Acceptance criteria covered

S-007/AC-1 to AC-6 and AC-8 (figures); SP-012/TC-2, TC-5.

## Required tests

- Unit: the key (case, accents, digits, spaces, only digits); the name of a group.
- Business: AC-2 and AC-5 with the story's figures; shares; the ten largest groups, with more than ten and with ties; the property of AC-8, over all accounts and one; figures, months and groups after an import is deleted; an unknown `group_id` and one of another owner; both orders with a group; TC-2, for a month and for everything; TC-5.

## Delivery notes

Done (2026-12-27), as SP-012 Behavior 1 and 2. `GET /reports/months`, `Summary.top_spending_groups` and `group_id` in `GET /transactions` answer for real.

- The groups are calculated from the same reading as the list behind them (`listed`, money out, internal transfers left out), so a group and its list cannot differ. The key never leaves the server.
- A group has the money that went out; a refund of the same place is not taken from it, as its link (`direction=out`) says. It still reduces the category.
- `group_id` is the most recent movement of the group in the period and account asked; of the same day, the lowest id. When its import is deleted the address answers `404`.
- The key is made from the description with the same function that made `normalized_description`, as the order "most repeated" does.

### Files
- `backend/core/src/reporting/{groups,months,summary,transactions,order,mod}.rs`; `backend/app/src/reporting/{store,http}.rs`.
- Tests: `sp012_report.rs` and `report_model.rs` (new: random movements in two checking accounts and a card, and what every figure must be, added up without the product); `sp004_figures.rs`: the summary of S-001/AC-6 now has its three groups.

### Tests
- Seen to fail first: AC-1, AC-6, AC-8, TC-2, TC-5 and the deleted import. AC-2 to AC-5 passed at once: the figures exist since SP-004 and only needed the proof.
- The property of AC-8: 5 random ledgers of 0 to 400 movements, all accounts and each one, every month (those without data too), ranges and everything. Every figure and every line of the table in Behavior 6 against the model and against its list.
- The times are in T-033, with the full suite.

### Not verified
- None.

### Skipped or deviated
- None.

### Only the user can do
- None.
