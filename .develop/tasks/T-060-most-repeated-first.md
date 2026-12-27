---
id: T-060
title: Most repeated first
spec: SP-010
story: S-003
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
