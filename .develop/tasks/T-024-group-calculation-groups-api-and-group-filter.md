---
id: T-024
title: Group calculation, groups API and group filter
spec: SP-009
story: S-006
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-024 Group calculation, groups API and group filter

Spec: [[SP-009-group-transactions-by-merchant]] · Story: [[S-006-group-transactions-by-merchant]]

## What to do

- Group key as a pure function; `rule_text` of each group with the function of SP-006; `ListGroups`; the `group_id` filter of `ListTransactions`; `top_spending_groups` in the summary — SP-009 Behavior 1 to 4. Internal transfers excluded.
- The group key never leaves the server; the contract test gains the rule "no free-text query parameter".
- Extend the contract file.

## Contracts and boundaries

- Creates: `GET /api/reports/groups`, `Group`, `GroupPage`; parameter `group_id` on `listTransactions`.

## Acceptance criteria covered

S-006/AC-1 to AC-6 (API side); SP-009/TC-1.

## Required tests

- Unit: key, totals, average rounding, single or mixed category.
- Business: AC-1 to AC-6; a group's list sums to its total; no group counts the movements of a deleted import; TC-1.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
