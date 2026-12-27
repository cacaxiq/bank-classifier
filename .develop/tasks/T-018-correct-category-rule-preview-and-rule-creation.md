---
id: T-018
title: Correct a category, rule preview and rule creation
spec: SP-006
story: S-003
owner: dev-backend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-052]
date: 2026-12-26
---

# T-018 Correct a category, rule preview and rule creation

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

- `CorrectCategory` (assignment becomes `manual`; returns the rule proposal), `PreviewRule`, `CreateRule` with the re-evaluation policy, as SP-006 Behavior 0 to 5, behind the routes of T-052. A new rule gets the owner's highest `sequence` plus one, in the same unit of work.
- The rule text of a description as a pure function (Behavior 1a), used for the proposal and later by SP-009; cut at 100 characters, and a proposal that is too short has a preview of zeros.
- The policy is a domain service: transactions set by hand are never touched; the others the rule matches are evaluated again against all rules, and the oldest matching rule decides ([[0011-rule-precedence-the-oldest-rule-wins]]).
- The preview breakdown (`match_count`, `applies_count`, `held_back` per older rule) and `held_back` on creation (Behavior 2 and 3). Open point 1 is resolved: the older rule wins.
- Measure TC-5 with a release build and report the times.

## Contracts and boundaries

- Fills the routes of T-052. Works in `categorization` (`core` and `app`) and, for the lookup of transactions by text, in `app/importing/store.rs`. No contract change: a flaw in it goes back to the architect.
- Rule text travels in bodies only.

## Acceptance criteria covered

S-003/AC-1 to AC-11 (API side); SP-006/TC-4, TC-5.

## Required tests

- Unit: re-evaluation policy (both creation orders); preview breakdown; sequence of a new rule; rule text (examples and property of Behavior 1a) and direction.
- Business: one test per criterion AC-1 to AC-11, synthetic descriptions; AC-4 and AC-7 through an import, AC-7 in both creation orders; AC-10 with 12 held-back transactions and with none; TC-4; another owner's transaction and category are `404` and `422`.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
