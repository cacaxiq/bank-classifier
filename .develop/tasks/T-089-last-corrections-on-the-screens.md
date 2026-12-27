---
id: T-089
title: Last corrections on the screens
spec: SP-021
story:
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-086]
date: 2026-12-27
---

# T-089 Last corrections on the screens

Spec: [[SP-021-last-corrections]]

## What to do

SP-021 Behavior 1 (the sentence and the detail, in "Evolução" and "Relatório"), 3 (the mark and its note) and 5 (one sentence after everything is deleted).

## Contracts and boundaries

- Consumes `unmatched_payment_date` and `months_without_checking`. Starts on the contract; the end-to-end tests need T-087.
- Works in `screens/evolution`, `screens/report`, the message of the deletion, and its own lines of `messages/pt-PT.ts` (`evolution`, `report`, `settings`). When it ends, the same agent goes on with T-025.

## Acceptance criteria covered

SP-021/TC-1, TC-3, TC-5 (as seen), TC-7.

## Required tests

- Unit: the detail for each of its cases, with one and two cards.
- UI and accessibility as in the spec, three engines.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
