---
id: T-029
title: Account types, accounts screen and account filter
spec: SP-011
story: S-005
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-028]
date: 2026-12-26
---

# T-029 Account types, accounts screen and account filter

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

As SP-011 Behavior 1, 2 and 5: account type in the account form; screen "Contas"; the checkbox "Neste ficheiro, os valores positivos são despesas", already checked when proposed, with its sentence, with "Saída"/"Entrada" in the preview and in the remembered-mapping summary; the new text of the money-in confirmation (Behavior 2a); in "Movimentos" the account filter, the column "Conta", the label "Não contabilizado" and the block "Transferências internas (não contabilizadas)".

## Contracts and boundaries

- Consumes: `account_id` filters, `Summary.internal_transfers`, the mapping option.
- Adds the navigation entry "Contas".

## Acceptance criteria covered

S-005/AC-1, AC-2, AC-7, AC-9 (as seen).

## Required tests

- UI: two accounts of each type; checkbox and preview; label and separate block; filter and column — three engines.
- Accessibility: axe on "Contas" and the changed screens; label is text, not colour.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
