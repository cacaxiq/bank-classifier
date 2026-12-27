---
id: T-026
title: Rule change and delete with re-evaluation
spec: SP-010
story: S-004
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-058]
date: 2026-12-26
---

# T-026 Rule change and delete with re-evaluation

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

- `ChangeRule` and `DeleteRule` with the re-evaluation of SP-010 Behavior 3 and 4: the oldest matching rule decides, a changed rule keeps its `sequence`, `held_back` in the answer of a change. A deleted rule is removed after its transactions were given to others.
- The optional `rule_id` of the preview (Behavior 2).
- "Por categorizar" gives the movement back to the rules (Behavior 8, [[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]]): source `default` on that choice, and the policy protects `manual` only together with a category.
- Invisible characters in rule texts, in the proposal and in `normalize` (Behavior 10).

## Contracts and boundaries

- Fills the routes of T-058. Works in `categorization` (`core` and `app`), `core/shared/text.rs` and, if a lookup is missing, `app/importing/store.rs`, once T-059 has finished with it. Does not touch `reporting` (T-060).
- `sp006_rules.rs` expects a correction to "Por categorizar" to be `manual`: that test changes, because the criterion is new. No other test of SP-006 should need to.

## Acceptance criteria covered

S-004/AC-8, AC-9, AC-10, S-003/AC-12 (API side); SP-010/TC-1, TC-2, TC-3 (API side), TC-6.

## Required tests

- Unit: re-evaluation after a change and after a deletion; sequence kept; preview with `rule_id`; the policy with `manual` and no category; texts with invisible characters.
- Business: one per criterion, AC-8 and AC-10 with and without a held-back result; the preview of a change equals what the change does; the case of QA in "Tests" of the spec; a movement left `manual` in "Por categorizar" by an earlier version is taken by a new rule. Change and deletion of a rule that decides 2 000 of 20 000 transactions, with 200 rules: time, release build.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
