---
id: T-076
title: Card payments without purchases
spec: SP-019
story: 
owner: dev-backend
status: done
depends_on: [T-073]
date: 2026-12-27
---

# T-076 Card payments without purchases

Spec: [[SP-019-corrections-after-the-card]]

## What to do

SP-019 Behavior 6 and 7, test-first: which payments are counted, when the card is named, and the category found through the starting rules, by a port of Categorization.

## Contracts and boundaries

- Works in `core/reporting/card_payments.rs`, `summary.rs`, `app/reporting/store.rs`, `reporting/http.rs`, `categorization/starting_data.rs`. The calculation takes a period and an account, so that T-033 uses it as it is.
- Reporting does not read the rules: it receives identifiers of categories. No migration.
- The same dev-backend goes on to T-030 and T-033, which are in the same files.

## Acceptance criteria covered

SP-019/TC-6, TC-7.

## Required tests

- Unit: one card, two, one without movements, one never registered; 14 and 15 days before the last movement.
- Business: TC-6; TC-7 with the name changed in the store, because the operation is of SP-008. The tests of `sp011_older_bills.rs` stay as they are where one card is sure.

## Delivery notes

Done (2026-12-27), as SP-019 Behavior 6 and 7. The note about card payments without purchases is told with a second card, an empty one and a card that was never registered; the card is named only when it is the only one and every counted payment, whatever the period and account asked, is older than its first movement.

- The calculation is one function of a period and an account (`older_card_payments` in `core/reporting/card_payments.rs`), used by the summary and by the evolution.
- The categories come from the port `CardPaymentCategories` of Categorization (`core/categorization/card_payments.rs`): those of kind internal transfer to which a starting rule for card payments points now, and the one with the starting name. Reporting receives identifiers only.
- What the front end must know: with a card account asked, the payments of every checking account are counted, also with several cards.

### Files
- `backend/core/src`: `reporting/{card_payments,summary,mod}.rs`, `categorization/{card_payments,mod}.rs`. `backend/app/src`: `reporting/{store,http}.rs`, `categorization/starting_data.rs`.
- Tests: `sp019_card_payments.rs` (new); in `sp011_older_bills.rs` only the last test changed, the one with two cards, which the spec changed.

### Tests
- TC-6 and TC-7 seen to fail first. Unit: no card, one, an empty one, two, a payment of a card never registered, 14 and 15 days before the last movement.
- The full suite is reported in T-033.

### Not verified
- The renaming with the real operation: it is of SP-008 (SP-008/TC-3).

### Skipped or deviated
- The logic of Behavior 7 is in a new file of `core/categorization`, not in `starting_data.rs`, which only gives it the starting data.

### Only the user can do
- None.
