---
id: T-030
title: Months with data, groups and the list of a group
spec: SP-012
story: S-007
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
