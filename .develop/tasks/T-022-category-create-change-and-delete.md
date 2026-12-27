---
id: T-022
title: Category create, change and delete
spec: SP-008
story: S-004
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-081]
date: 2026-12-26
---

# T-022 Category create, change and delete

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

- `CreateCategory`, `ChangeCategory` and `DeleteCategory` with their routes, as SP-008 Behavior 0 to 3a: unique normalized names, fixed commitment only on spending, the protected system category ("Por categorizar" only), change of kind with the mark cleared on leaving `spending`, deletion with a receiving category in one unit of work, with no re-evaluation of the moved transactions, deleted rules returned; movements received by "Por categorizar" become `default`, also those set by hand. `GET /rules` exists since T-058.
- The events of the three operations in `platform/logging.rs`: identifiers and counts, never a name.

## Contracts and boundaries

- The contract is there since T-081 and does not change. Fills: `POST /api/categories`, `PATCH /api/categories/{id}`, `DELETE /api/categories/{id}?move_to=`; schemas `CategoryInput`, `CategoryChange`, `CategoryDeletion`.
- Works in `categorization` (new modules, `http.rs`, `store.rs`) and in its own lines of `platform/logging.rs`, which T-064 and T-035 also write. Nothing in `reporting`.
- Names are cleaned of invisible characters as those of accounts (SP-015 Behavior 4). No migration.
- The same dev-backend goes on to T-078.

## Acceptance criteria covered

S-004/AC-1 to AC-6, AC-11 (API side); SP-008/TC-3.

## Required tests

- Unit: category invariants.
- Business: one per criterion; AC-4 on the summary before and after; AC-5 with manual and rule-assigned transactions and two rules, one of the moved transactions matching a remaining rule, with "Por categorizar" and with another category as the receiver; AC-11 on the summary before and after, for a starting and an own category; TC-3, with a real renaming.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
