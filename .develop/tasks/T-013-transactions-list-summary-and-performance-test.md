---
id: T-013
title: Transactions list, summary and performance test
spec: SP-004
story: S-001
owner: dev-backend
status: done
depends_on: [T-047]
date: 2026-12-26
---

# T-013 Transactions list, summary and performance test

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- `ListTransactions` and `GetSummary` in `reporting`, reading only `categorized_transactions`, exactly as SP-004 Behavior 3 and 4 and [[architecture]] §5.2 (all kinds, refunds, uncategorized by sign, shares by largest remainder, fixed commitments). `top_spending_groups` is an empty list until SP-009.
- The measured performance test of Behavior 7 for the summary and the list; report the times. (The import is measured in T-048.)
- The contract is ready since T-047. The tests write assignments straight to the store, so this task does not wait for T-012.

## Contracts and boundaries

- Fills the routes `GET /api/transactions` and `GET /api/reports/summary` that T-047 registered.
- Port: `CategorizedTransactionReader`. Reporting writes nothing.

## Acceptance criteria covered

S-001/AC-6 (figures); SP-004/TC-1.

## Required tests

- Unit: every calculation of §5.2; rounding.
- Business: AC-6 to the cent; TC-1 over several generated sets.
- Performance: summary and list under 2 s with 20 000 transactions — reported, not a gate.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `core/reporting`: `ListTransactions`; `GetSummary` with every calculation of 5.2 as pure functions over the amounts by category and direction. `CountedAs::includes` is the one place that says what is behind a total; the summary and the filter of the list both use it. `app/reporting/store.rs`: the queries, always limited to the owner.
- Equal totals are ordered by name. The share of fixed commitments in the income is rounded to the nearest.

### Tests

- Unit: `summary.rs` (8) and `transactions.rs` (1). Business: `sp004_figures.rs`: AC-6, order and pages, every filter, TC-1 over 12 generated sets and four scopes each, another owner.
- Times, release program over HTTP with **50 000** invented movements (median of 5): first page of the list 0.52 s (first call 0.67 s), last page 0.55 s, summary 0.21 s, summary of one month 0.02 s. With 20 000 (`sp004_performance.rs`, release): list 0.15 s, summary 0.06 s (target 2 s).
- With the real files and with the 50 000, the totals of the summary equal the sum of the rows of the list.

### Checks of the whole back end (T-012, T-013, T-047 and T-048 together)

- `cargo test --workspace`, on a clean build, three times: **60 + 55 unit** and **118 business** tests passed, 0 failed, 1 ignored on purpose (it writes the contract file). `cargo llvm-cov`: 98.80% of lines. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `sh scripts/secret-scan` clean. No new dependency, no migration.
- Shown to fail first: 18 of the new business tests before the code; then ten faults put in a copy, one at a time, each caught. That copy shared my build folder and left a stale build, so two tests of `sp004_figures.rs` failed in the real folder until a clean build. The source was compared and had no fault.

### Not verified
- Windows and macOS.

### Skipped or deviated
- **Reporting reads one column outside the read model.** The spec orders the list by date and then row number, but `categorized_transactions` has no row number and no migration is allowed here. `app/reporting/store.rs` takes `row_number` from `transactions`, for the order only. For the architect: add it to the view with the next migration (SP-015 or later) and to 4.3.
- `share_basis_points` is 0 for the lines of a side whose total is zero: the spec says "no shares", the contract requires the field.
- `from` later than `to` gives an empty answer; no document says what it should give.

### Only the user can do
- None.

### After the review of cycle 04 (added by dev-frontend)

- `sp004_rows_that_tie_on_date_and_row_number_are_ordered_by_id` in `sp004_figures.rs`: four movements of four files with the same date and row number, written out of order; the whole list and pages of one follow the id. Without `transaction_id` in the order it fails (tie-3, tie-1, tie-4, tie-2). No other back-end code changed.
- `cargo test --workspace`: **60 + 55 unit** and **119 business** passed, 1 ignored on purpose; `fmt` and `clippy` clean.
- **Not verified:** Windows and macOS.
- **Skipped or deviated:** none.
- **Only the user can do:** none.
