---
id: T-024
title: Group calculation, groups API and group filter
spec: SP-009
story: S-006
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-030, T-086, T-087]
date: 2026-12-26
---

# T-024 Group calculation, groups API and group filter

Spec: [[SP-009-group-transactions-by-merchant]] · Story: [[S-006-group-transactions-by-merchant]]

## What to do

- `ListGroups` with the group key of T-030 (SP-012): SP-009 Behavior 2, internal transfers excluded; `rule_text` of each group with the function of SP-006; average and single category.
- The key as SP-009 Behavior 1a changes it, in `core/reporting/groups.rs`, for the summary too.
- The key, `group_id` in `ListTransactions` and `top_spending_groups` exist since T-030.
- The group key never leaves the server. The contract is there since T-086.

## Contracts and boundaries

- Fills `GET /api/reports/groups` and the new fields of `Group`. Works only in `reporting`, after T-087 and by the same agent; does not touch the contract. The rule text comes from the function of Categorization, through what Reporting already uses, not from a copy.

## Acceptance criteria covered

S-006/AC-1 to AC-6 (API side); SP-009/TC-1, TC-2, TC-3.

## Required tests

- Unit: average rounding, single or mixed category; Behavior 1a at its limits, with both ways of writing a payment of services.
- Business: AC-1 to AC-6; a group's list sums to its total; the ten largest groups are those of the summary; no group counts the movements of a deleted import; TC-1; TC-2. Numbers with nine digits are put together by the test (`format!`), never written whole: the secret scan refuses them, and its rule stays as it is. The optional `real_samples` prints how many places there are before and after, as counts.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
