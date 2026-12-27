---
id: "0002"
title: Modular monolith with three bounded contexts and one synchronous event
status: accepted
date: 2026-12-26
author: architect
---

# 0002 Modular monolith with three bounded contexts

## Context

The stories split into three kinds of work with different reasons to change: reading bank files ([[S-001-import-csv-and-see-totals-by-category]], [[S-002-excel-import-and-remembered-mapping]]), deciding categories ([[S-003-correct-a-category-and-teach-a-rule]], [[S-004-manage-categories-and-rules]]), and calculating figures ([[S-006-group-transactions-by-merchant]], [[S-007-monthly-report-and-evolution]]). The project is small and the team builds in parallel.

## Decision

One process, three modules: **Importing** (owns accounts, mappings, imports and the facts of transactions), **Categorization** (owns categories, rules and each transaction's category assignment), **Reporting** (owns nothing; reads one published read model, `categorized_transaction`). Clean architecture inside each: domain ← application ← adapters. Importing tells Categorization about new transactions with one domain event, `TransactionsImported`, delivered synchronously inside the unit of work of the import. Deleting everything is one application service over the two owning modules, not a fourth context.

## Alternatives

- **One module, one transaction table with a category column.** Least code. Rejected: file reading, rule logic and reporting would share one model and one set of files, so the devs could not work in parallel and the rule logic — the heart of the product — would not be testable in isolation.
- **Asynchronous event through a queue.** Rejected: 5 000 rows are categorized in well under a second; a queue adds a component and makes "the import shows categories at once" ([[S-001-import-csv-and-see-totals-by-category]] AC-4) harder. The handler is idempotent so the event can move to a queue later unchanged.
- **Reporting with its own stored copies.** Rejected in [[0006-figures-calculated-on-read]].

## Consequences

- An import and its category assignments are stored together or not at all.
- The read model is a contract between the three modules; changing it touches all of them.
- Module boundaries are where services could be cut later; nothing is built for that now.
