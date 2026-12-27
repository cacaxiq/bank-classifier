---
id: T-026
title: Rule list, change and delete with re-evaluation
spec: SP-010
story: S-004
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-026 Rule list, change and delete with re-evaluation

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

`ListRules` (with `match_count` as defined in SP-010 Behavior 1, no text parameter), `ChangeRule`, `DeleteRule` with the re-evaluation of Behavior 2 and 3. Starting rules behave like own rules. Extend the contract file.

## Contracts and boundaries

- Creates: `GET /api/rules`, `PATCH /api/rules/{id}`, `DELETE /api/rules/{id}`; `RulePage`, `RuleChange`.

## Acceptance criteria covered

S-004/AC-7 to AC-10 (API side); SP-010/TC-1.

## Required tests

- Unit: re-evaluation after change and after deletion.
- Business: one per criterion; TC-1.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
