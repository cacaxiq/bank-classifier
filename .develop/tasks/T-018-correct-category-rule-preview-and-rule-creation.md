---
id: T-018
title: Correct a category, rule preview and rule creation
spec: SP-006
story: S-003
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-018 Correct a category, rule preview and rule creation

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

- `CorrectCategory` (assignment becomes `manual`; returns the rule proposal), `PreviewRule`, `CreateRule` with the re-evaluation policy, as SP-006 Behavior 1 to 5.
- The policy is a domain service: transactions set by hand are never touched; the others the rule matches are evaluated again against all rules.
- Follows the working assumption of open point 1 — do not start before the PO has answered it.
- Extend the contract file.

## Contracts and boundaries

- Creates: `PUT /api/transactions/{id}/category`, `POST /api/rules/preview`, `POST /api/rules`; schemas `Correction`, `RuleInput`, `Rule`, `RuleOutcome`; code `rule_text_too_short`.
- Rule text travels in bodies only.

## Acceptance criteria covered

S-003/AC-1 to AC-9 (API side).

## Required tests

- Unit: re-evaluation policy; proposal text and direction.
- Business: one test per criterion AC-1 to AC-9, synthetic descriptions; AC-4 and AC-7 through an import.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
