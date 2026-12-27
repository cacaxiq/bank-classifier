---
id: T-012
title: Rule matching and category assignment on import
spec: SP-004
story: S-001
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-047]
date: 2026-12-26
---

# T-012 Rule matching and category assignment on import

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

- Rule matching as a pure domain service in `core/categorization` (SP-004 Behavior 1), test-first: the oldest matching rule decides — lowest `sequence` ([[0011-rule-precedence-the-oldest-rule-wins]]).
- `AssignCategories`: the handler of `TransactionsImported` now applies the owner's rules — source `rule` with the rule id, or `default` — in the import's unit of work, idempotent.
- Check that the starting rules give the AC-4 result.

## Contracts and boundaries

- Consumes: `RuleRepository`; writes `AssignmentRepository`. Creates the port `TransactionLookup` (description and direction of transactions), provided by Importing.
- No endpoint. Works only in `categorization`.

## Acceptance criteria covered

S-001/AC-4, AC-5 (assignment); SP-004/TC-2, TC-3.

## Required tests

- Unit: containment ignoring case and accents, direction, oldest wins whatever the text lengths, independent of the order the rules are given in, no match.
- Business: AC-4, AC-5, TC-2 and TC-3 by importing a synthetic file.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
