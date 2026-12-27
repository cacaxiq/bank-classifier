---
id: T-022
title: Category create, change and delete
spec: SP-008
story: S-004
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: []
date: 2026-12-26
---

# T-022 Category create, change and delete

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

`CreateCategory`, `ChangeCategory`, `DeleteCategory` with their routes, as SP-008 Behavior 1 to 3: unique normalized names, fixed commitment only on spending, the protected system category, deletion with a receiving category in one unit of work, deleted rules returned. Follows the working assumptions of open points 2 and 3 — do not start before the PO has answered them. Extend the contract file.

## Contracts and boundaries

- Creates: `POST /api/categories`, `PATCH /api/categories/{id}`, `DELETE /api/categories/{id}?move_to=`; schemas `CategoryInput`, `CategoryChange`, `CategoryDeletion`; code `category_protected`.

## Acceptance criteria covered

S-004/AC-1 to AC-6 (API side).

## Required tests

- Unit: category invariants.
- Business: one per criterion; AC-4 on the summary before and after; AC-5 with manual and rule-assigned transactions and two rules.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
