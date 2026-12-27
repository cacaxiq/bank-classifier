---
id: T-080
title: A year of two accounts, end to end
spec: SP-013
story: S-007
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-032, T-034, T-075]
date: 2026-12-27
---

# T-080 A year of two accounts, end to end

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

The use that the owner will make, as one journey: a year of a checking account and nine months of a card, with invented data; correct some categories and teach a rule; "Relatório" from month to month; "Evolução", with one category and with one account; from a figure to its movements and back; correct one there and see the figure change.

## Contracts and boundaries

- Works in `web/e2e` only. A failure of the product goes back to whom built it; no test is weakened.
- The figures expected are calculated by the test from the rows it generates, not read from the product.

## Acceptance criteria covered

S-007/AC-1, AC-2, AC-8, AC-9, AC-10, AC-12, AC-13 together; SP-013/TC-2.

## Required tests

- UI: the journey in three engines, and once with the keyboard only. Every figure followed in one month equals the total of its list.
- At most 6 screenshots, in both themes and at 320 px, for the evidence of the cycle.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
