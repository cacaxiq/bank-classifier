---
id: S-003
title: Correct a category and teach a rule
status: pending          # pending | in progress | accepted
priority: 3
mvp: true
change:
date: 2026-12-26
---

# S-003 Correct a category and teach a rule

As Marta, I want to fix a wrongly categorized transaction and have the product learn from it, so that I correct each merchant once instead of every month.

## Acceptance criteria

- **AC-1** — Given a transaction "COMPRA 4821 GINASIO FITUP PORTO" in "Por categorizar", When Marta changes its category to "Lazer e cultura", Then the transaction shows the new category and the totals by category are updated at once.
- **AC-2** — Given Marta has just changed a category, When the change is saved, Then the product proposes a rule "descrição contém …" pre-filled from the transaction's description, with the text editable (for example shortened to "GINASIO FITUP"), and shows how many other existing transactions that text matches before she confirms.
- **AC-3** — Given the proposed rule, When Marta confirms it, Then every other existing transaction whose description contains that text — ignoring upper/lower case and accents — and whose category was not chosen by hand takes the new category, and she is told how many were changed.
- **AC-4** — Given a confirmed rule, When a later file is imported with a description containing that text, Then the transaction arrives already in the rule's category.
- **AC-5** — Given the proposed rule, When Marta declines it, Then only that one transaction is changed and no rule is created.
- **AC-6** — Given a transaction whose category Marta chose by hand, When any rule is later created, changed or re-applied that would match it, Then its category does not change, and the list marks it as set by hand.
- **AC-7** — Given two rules match the same description ("CONTINENTE" → Supermercado and "CONTINENTE COMBUSTIVEL" → Transportes e combustível), When a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" is imported, Then it takes the category of the rule with the longer text.
- **AC-8** — Given Marta edits the proposed rule text to fewer than 3 characters or leaves it empty, When she tries to confirm, Then the rule is not created and a message explains why.
- **AC-9** — Given a rule proposed from a transaction that is money in, When Marta confirms it, Then by default it applies only to money in (and likewise for money out), and she can change that before confirming.

## Out of scope

- Rules on amount, date or account; rules with wildcards or patterns.
- Splitting a transaction across categories.
- Any AI or external service (user decision).

## Notes

- Rule behaviour follows assumption A4 in the PRD. Tie between rules of equal length: the most recently created wins.
- Depends on [[S-001-import-csv-and-see-totals-by-category]].
