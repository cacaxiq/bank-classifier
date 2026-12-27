---
id: T-026
title: Rule change and delete with re-evaluation, list order
spec: SP-010
story: S-004
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-026 Rule change and delete with re-evaluation, list order

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

`ChangeRule` and `DeleteRule` with the re-evaluation of SP-010 Behavior 3 and 4 — the oldest matching rule decides, and a changed rule keeps its `sequence`; `held_back` in the answer of a change; the optional `rule_id` of `POST /rules/preview` (Behavior 2). `ListRules` exists since T-022: prove its order and `decided_count` against Behavior 1. Starting rules behave like own rules. Extend the contract file.

## Contracts and boundaries

- Creates: `PATCH /api/rules/{id}`, `DELETE /api/rules/{id}`; `RuleChange`; `rule_id` on `previewRule`.
- Uses: `GET /api/rules`, `RulePage` (T-022).

## Acceptance criteria covered

S-004/AC-7 to AC-10 (API side); SP-010/TC-1, TC-2.

## Required tests

- Unit: re-evaluation after change and after deletion; sequence kept; preview with `rule_id`.
- Business: one per criterion, AC-8 and AC-10 with and without a held-back result; TC-1, TC-2.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
