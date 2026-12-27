---
id: T-079
title: What a rule leaves behind, in "Regras"
spec: SP-008
story: S-004
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-023, T-078]
date: 2026-12-27
---

# T-079 What a rule leaves behind, in "Regras"

Spec: [[SP-008-manage-categories]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

SP-008 Behavior 5 in the interface: the number that leaves, in the dialog; the movements chosen by hand that stay, in the messages after a change, after a deletion and after "Anular regra".

## Contracts and boundaries

- Works in `screens/rules` and `messages.rules`. `RuleCreatedMessage` is used by "Movimentos": its properties do not change.

## Acceptance criteria covered

SP-008/TC-1, TC-2 (as seen).

## Required tests

- Unit: each message, singular and plural, with and without what stays; not said twice with the movement just corrected.
- UI: TC-2 — three engines. Accessibility: axe; the link by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
