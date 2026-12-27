---
id: T-025
title: Groups screen, group detail and categorizing a group
spec: SP-009
story: S-006
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-086, T-089]
date: 2026-12-26
---

# T-025 Groups screen, group detail and categorizing a group

Spec: [[SP-009-group-transactions-by-merchant]] · Story: [[S-006-group-transactions-by-merchant]]

## What to do

Screens "Grupos" and group detail as SP-009 Behavior 5: period, account and direction filters kept in the address as months, ids and enumerated values; the table; the detail; "Escolher categoria" for an uncategorized group opening the rule dialog of SP-006 pre-filled with the group's `rule_text`; afterwards the message with "Anular regra".

## Contracts and boundaries

- Starts on the contract, before T-024 ends; its end-to-end tests need T-024. After T-089, by the same agent. Does not touch the import screen, which T-017 changes at the same time.
- Consumes: `listGroups`, `listTransactions?group_id=`, the rule dialog component.
- Adds the navigation entry "Grupos". Months are chosen from lists, as in "Evolução" (T-034).

## Acceptance criteria covered

S-006/AC-1 to AC-7 (as seen).

## Required tests

- UI: filters, table, detail, AC-7 and undoing the rule, a group that is gone — three engines; assert no description text in any address.
- Accessibility: axe on both screens; filters and table by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
