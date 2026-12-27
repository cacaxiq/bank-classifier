---
id: T-012
title: Rule matching and category assignment on import
spec: SP-004
story: S-001
owner: dev-backend
status: done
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

### Done

- `core/categorization/matching.rs`: `RuleMatcher`, pure; it orders by `sequence` itself. `assignment.rs`: `AssignCategories` applies the rules, source `rule` with the rule id or `default`; ports `TransactionLookup` (new, implemented in `app/importing/store.rs`) and `RuleRepository::list`.
- Handling the event again changes nothing, and an assignment made by hand stays.

### Tests

- Unit: `matching.rs` (4), `platform/application.rs` (the event handled twice). Business: `sp004_categorize.rs`: AC-4, AC-5, TC-2, TC-3.
- `s001_ac3` of SP-003 expected all its rows in "Por categorizar"; one of them, "ORDENADO", now has a rule, so it expects two and that all three have an assignment.
- Real files, release program, counts only: checking account 196 of 398 by rule (**49.2%**), 202 uncategorized. Card, confirmed and read as it is, 30 of 67 (**44.8%**), 37 uncategorized; with the signs inverted in memory 36 of 67 (53.7%), the 54% of the spec, which SP-011 will give.
- Checks of the whole back end: see T-013.

### Not verified
- Windows and macOS.

### Skipped or deviated
- None.

### Only the user can do
- None.
