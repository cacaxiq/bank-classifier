---
id: T-062
title: Rules, end to end
spec: SP-010
story: S-004
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-026, T-027, T-060, T-061]
date: 2026-12-27
---

# T-062 Rules, end to end

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

The journeys on the real program with the network blocked, and whatever is missing for the parts to work together:
- a wrong rule accepted with Enter, Enter; "Anular regra"; the right one; a second file whose movements arrive in the right category;
- a wrong rule found later: the held-back message, its link to "Regras", the older rule deleted, the movements where they should be;
- "Regras": search, create, change, delete;
- a movement sent back to "Por categorizar" and taken by a later rule. The test of `correction.spec.ts` that expects the contrary is rewritten, because the criterion is new.

## Contracts and boundaries

- Uses the real process. No change to the contract. May correct `TransactionsScreen` and `screens/rules`; T-063 starts after it.

## Acceptance criteria covered

S-004/AC-7 to AC-10, S-003/AC-12, SP-010/TC-3 to TC-5 (as seen).

## Required tests

- UI, three engines: the journeys; TC-4 after a reload with the dialog open; TC-5 with more than one page; thirty corrections by keyboard, the focus on the next movement after each; two tabs correcting the same place; no address holds a text.
- Accessibility: axe on every new state; the whole of "Regras" by keyboard.
- An engine that is not installed is reported as not verified, never as passed.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
