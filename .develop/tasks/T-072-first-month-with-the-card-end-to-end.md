---
id: T-072
title: First month with the card, end to end
spec: SP-011
story: S-005
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-029, T-057, T-021]
date: 2026-12-27
---

# T-072 First month with the card, end to end

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

The journey of the owner on the real program, with invented files: checking files that overlap, the second one with nothing asked; an account "Cartão de crédito" made in "Contas"; its file, with the sign proposed; a second card file with nothing asked; the bill payment in both accounts counted in neither side; the list filtered by account; the card import deleted and imported again.

## Contracts and boundaries

- Works in `e2e/`. Corrects only what the journey shows to be wrong in the screens of SP-007 and SP-011.

## Acceptance criteria covered

None alone: S-005/AC-1, AC-2, AC-4, AC-7, AC-9 and S-002/AC-4 together.

## Required tests

- UI, three engines: the journey, with the totals compared with the files after each step.
- Accessibility: axe at each new screen of the journey; "Contas" and the filter by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
