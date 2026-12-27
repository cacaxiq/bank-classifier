---
id: T-060
title: Most repeated first
spec: SP-010
story: S-003
owner: dev-backend
status: done
depends_on: [T-058]
date: 2026-12-27
---

# T-060 Most repeated first

Spec: [[SP-010-manage-rules]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

`order=most_repeated` of `ListTransactions`, as SP-010 Behavior 9. The order is a pure function in `core/reporting`, over the identifier, description and direction of the transactions that fit; it uses `rule_text_of`, already published by `categorization`. The page is then read by identifier.

## Contracts and boundaries

- Fills the parameter of T-058. Works only in `reporting` (`core` and `app`). `rule_text_of` is read, not changed: T-026 works in that file.

## Acceptance criteria covered

SP-010/TC-5 (API side).

## Required tests

- Unit: the largest set first; ties; the same text in both directions is two sets; inside a set, newest first.
- Business: TC-5 with reference numbers that change, over several pages, every movement once; together with each other filter; `total_count` and `sum_cents` as with `newest`; without the parameter, today's order. Time with 20 000 transactions, all without a category, release build.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `core/reporting/order.rs` (new): the order, a pure function. `ListTransactions` reads identifier, description and amount of all that fit, orders them, and reads the page by identifier. The direction comes from the amount.
- The reader port gained `listed`, and `find` takes several identifiers.

### Tests

- Unit (3): largest first, ties, two directions, order inside a set. Business, `sp010_order.rs` (2): TC-5 over pages of 1, 2 and 4; each other filter with the same items, count and sum as `newest`.
- `real_samples` now takes the next movement to correct from this order.
- Seen to fail: sets by the whole description instead of the rule text.
- `cargo llvm-cov --manifest-path backend/Cargo.toml --workspace --fail-under-lines 80`, with the private samples: 72 + 192 + 81 passed, 1 ignored (the writer of the contract file), 0 failed; 98.9% of lines. Clippy with `-D warnings`, format and `scripts/secret-scan` clean.

### Measured

- Release build, real process, 20 000 invented movements without a category: first and last page 87 ms (`newest` 66 ms; target 2 s).
- Four checking exports, correcting always the first of this list and accepting the rule proposed: 11 corrections to 25%, 48 to 10%, 87 to none.

### Not verified
- Windows and macOS. The select in "Movimentos".

### Skipped or deviated
- None.

### Only the user can do
- None.
