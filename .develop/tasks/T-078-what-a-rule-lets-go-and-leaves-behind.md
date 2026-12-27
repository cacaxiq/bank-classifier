---
id: T-078
title: What a rule lets go and leaves behind
spec: SP-008
story: S-004
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-022]
date: 2026-12-27
---

# T-078 What a rule lets go and leaves behind

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

SP-008 Behavior 5, test-first: `released_count` in the preview of a change; `left_by_hand` in the answer of a change and of a deletion.

## Contracts and boundaries

- Works in `core/categorization/change.rs` and `correction.rs`, `categorization/rules_http.rs`. The contract is there since T-081.
- What was set by hand does not change. No migration.

## Acceptance criteria covered

SP-008/TC-1, TC-2 (API side).

## Required tests

- Unit and business: TC-1 as a property over generated rules and movements (the number equals what the change lets go); TC-2 with a category changed, a text narrowed, a text widened, a direction changed, a deletion.
- The time of a change and of a deletion with 20 000 movements, reported.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
