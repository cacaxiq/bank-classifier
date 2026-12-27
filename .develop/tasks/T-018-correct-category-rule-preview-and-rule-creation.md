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

- `CorrectCategory` (assignment becomes `manual`; returns the rule proposal), `PreviewRule`, `CreateRule` with the re-evaluation policy, as SP-006 Behavior 0 to 5. A new rule gets the owner's highest `sequence` plus one, in the same unit of work.
- The rule text of a description as a pure function (Behavior 1a), used for the proposal and later by SP-009.
- The policy is a domain service: transactions set by hand are never touched; the others the rule matches are evaluated again against all rules, and the oldest matching rule decides ([[0011-rule-precedence-the-oldest-rule-wins]]).
- The preview breakdown (`match_count`, `applies_count`, `held_back` per older rule) and `held_back` on creation (Behavior 2 and 3). Open point 1 is resolved: the older rule wins.
- Extend the contract file.

## Contracts and boundaries

- Creates: `PUT /api/transactions/{id}/category`, `POST /api/rules/preview`, `POST /api/rules`; schemas `Correction`, `RulePreview`, `HeldBack`, `RuleInput`, `Rule` (with `sequence`, `decided_count`), `RuleOutcome`; code `rule_text_too_short`.
- Rule text travels in bodies only.

## Acceptance criteria covered

S-003/AC-1 to AC-11 (API side).

## Required tests

- Unit: re-evaluation policy (both creation orders); preview breakdown; sequence of a new rule; rule text (examples and property of Behavior 1a) and direction.
- Business: one test per criterion AC-1 to AC-11, synthetic descriptions; AC-4 and AC-7 through an import, AC-7 in both creation orders; AC-10 with 12 held-back transactions and with none.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
