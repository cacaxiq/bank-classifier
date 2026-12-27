---
id: "0006"
title: Category assignment is stored; totals, groups and reports are calculated on read
status: accepted
date: 2026-12-26
author: architect
---

# 0006 Figures calculated on read

## Context

A transaction's category changes when the person corrects it, or creates, changes or deletes a rule or a category ([[S-003-correct-a-category-and-teach-a-rule]], [[S-004-manage-categories-and-rules]]). Totals must update "at once" and every figure must equal the sum of the transactions behind it to the cent ([[S-007-monthly-report-and-evolution]] AC-8). Volume: 20 000 transactions.

## Decision

- Each transaction has exactly one stored category assignment with its source: `manual`, `rule` (and which rule) or `default`. Rules are applied when transactions are imported and re-applied, synchronously, to the affected non-manual transactions whenever a rule changes.
- Nothing derived from assignments is stored: totals by category, groups, monthly summaries and evolution are calculated from the transactions on each request. The group key is calculated on read too.

## Alternatives

- **Apply rules on every read, store only manual choices.** No re-application step. Rejected: every list and report would run all rules over all transactions, and "which rule decided this" and "how many changed" ([[S-003-correct-a-category-and-teach-a-rule]] AC-3) could not be answered.
- **Stored monthly totals, updated on every change.** Fastest reads. Rejected: a second copy of the truth that every correction, rule change, import and deletion must keep right — the classic source of totals that do not match their transactions. Not needed at this volume.

## Consequences

- A figure and its drill-down cannot disagree: both come from the same rows.
- Report time grows with the number of transactions; measured in the foundation against the 2-second target. If it is ever missed, stored totals can be added inside Reporting without changing its port.
- The definition of a group can change without migrating data.
