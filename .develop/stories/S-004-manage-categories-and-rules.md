---
id: S-004
title: Manage categories and rules
status: pending          # pending | in progress | accepted
priority: 4
mvp: true
change:
date: 2026-12-26
---

# S-004 Manage categories and rules

As Marta, I want to see and change the categories and the rules the product uses, for income as well as spending, so that the report speaks my language and I can undo a rule that was wrong.

## Acceptance criteria

- **AC-1** — Given the product as delivered, When Marta opens the categories screen, Then she sees every category with its kind — "Receita", "Despesa" or "Transferência interna" — whether it is marked as "compromisso fixo", and how many transactions it holds; the starting categories of [[prd]] section 9 are all there.
- **AC-2** — Given the categories screen, When Marta creates a category with a name and a kind, Then it becomes available wherever a category can be chosen; a name that already exists (ignoring case and accents) is refused with a message.
- **AC-3** — Given a category, When Marta renames it, Then every transaction, rule and report shows the new name.
- **AC-4** — Given a spending category, When Marta marks or unmarks it as "compromisso fixo", Then the report's split between fixed commitments and other spending changes accordingly; the option is not offered for income or internal-transfer categories.
- **AC-5** — Given a category that holds transactions or is used by rules, When Marta deletes it, Then she must first choose the category that receives them (default "Por categorizar"), and after confirming, the transactions are moved and the rules that pointed to it are listed and deleted.
- **AC-6** — Given the category "Por categorizar", When Marta tries to delete it or change its kind, Then the product does not allow it and says why; renaming it is still allowed.
- **AC-7** — Given the product as delivered and after some corrections, When Marta opens the rules screen, Then she sees every rule — starting rules and her own alike — with its text, whether it applies to money in, money out or both, its category, and how many transactions it currently matches; she can search the list by text or category.
- **AC-8** — Given a rule, When Marta changes its text or its category, Then the transactions matched by the rule that were not set by hand are re-categorized, and she is told how many changed.
- **AC-9** — Given a rule, When Marta deletes it after confirming, Then the transactions it had categorized (not set by hand) are re-evaluated against the remaining rules and go to "Por categorizar" when none matches.
- **AC-10** — Given the rules screen, When Marta creates a rule directly (text, direction, category), Then it behaves exactly like one created from a correction.

## Out of scope

- Sub-categories, icons and colours chosen by the person, merging categories other than through deletion.
- Import or export of categories and rules.

## Notes

- "Kind" decides how a category counts in reports: income, spending, or not counted (internal transfer) — see [[S-005-checking-and-card-without-double-counting]].
- Depends on [[S-003-correct-a-category-and-teach-a-rule]].
