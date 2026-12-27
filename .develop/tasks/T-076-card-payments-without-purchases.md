---
id: T-076
title: Card payments without purchases
spec: SP-019
story: 
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
