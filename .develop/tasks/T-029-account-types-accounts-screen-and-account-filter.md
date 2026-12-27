---
id: T-029
title: Account types, accounts screen and account filter
spec: SP-011
story: S-005
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-071]
date: 2026-12-26
---

# T-029 Account types, accounts screen and account filter

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

As SP-011 Behavior 1 and 5: account type in the account form; screen "Contas"; in "Movimentos" the account filter, the column "Conta", the label "Não contabilizado" and the block "Transferências internas (não contabilizadas)", with its sentence about the card, in place of the note of SP-004; the categories of the summary as links. The import screen is T-057.

## Contracts and boundaries

- Consumes: `account_id` filters, `Summary.internal_transfers`; all exist, so it does not wait for T-028.
- Adds the navigation entry "Contas". After T-071, which writes `TransactionsScreen` and `walk.ts` first: the account joins the category and the order as what starts the list again.

## Acceptance criteria covered

S-005/AC-1, AC-7, AC-9 (as seen); SP-011/TC-4, TC-5.

## Required tests

- UI: two accounts of each type; label and separate block; filter and column, together with the filter of SP-006; TC-4 — three engines.
- Accessibility: axe on "Contas" and the changed screens; label is text, not colour.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
