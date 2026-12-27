---
id: T-057
title: Sign of a card file on the import screen
spec: SP-011
story: S-005
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-021, T-028]
date: 2026-12-27
---

# T-057 Sign of a card file on the import screen

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

In the import screen, as SP-011 Behavior 2 and 2a: the checkbox "Neste ficheiro, os valores positivos são despesas", already checked when proposed, with its sentence; "Saída" or "Entrada" beside each amount of "Como vai ser lido", following the checkbox; the choice in the mapping in words; the new sentence of the money-in confirmation.

## Contracts and boundaries

- Consumes: `ColumnMapping.positive_is_spending`, proposed and remembered. Does not touch "Contas" or "Movimentos" (T-029).

## Acceptance criteria covered

S-005/AC-2 (as seen); SP-011/TC-3 (as seen).

## Required tests

- UI, three engines, on the real program: a card file into a card account with the proposal accepted, then a second one with nothing asked; the checkbox cleared; the same file into a checking account.
- Accessibility: axe on the step; the checkbox and its sentence read together; the change of the reading announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
