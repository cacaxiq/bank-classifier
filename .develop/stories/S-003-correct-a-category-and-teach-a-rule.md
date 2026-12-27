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
- **AC-2** — Given Marta has just changed a category, When the change is saved, Then the product proposes a rule "descrição contém …" pre-filled from the transaction's description, with the text editable (for example shortened to "GINASIO FITUP"), and shows before she confirms: how many other existing transactions that text matches, how many of them would take the new category, and — when some would not, because an older rule already decides them — the text and category of each such older rule with its number of transactions (AC-10). *(Revised 2026-12-27.)*
- **AC-3** — Given the proposed rule, When Marta confirms it, Then every other existing transaction whose description contains that text — ignoring upper/lower case and accents — whose category was not chosen by hand, and which no older rule matches (AC-7), takes the new category, and she is told how many were changed. A matching transaction that an older rule also matches keeps its category and is not counted as changed. *(Revised 2026-12-27.)*
- **AC-4** — Given a confirmed rule, When a later file is imported with a description containing that text, Then the transaction arrives already in the rule's category, unless an older rule also matches it (AC-7). *(Revised 2026-12-27.)*
- **AC-5** — Given the proposed rule, When Marta declines it, Then only that one transaction is changed and no rule is created.
- **AC-6** — Given a transaction whose category Marta chose by hand, When any rule is later created, changed or re-applied that would match it, Then its category does not change, and the list marks it as set by hand.
- **AC-7** — Given two rules match the same description — "CONTINENTE" → Supermercado, which already existed, and "CONTINENTE COMBUSTIVEL" → Transportes e combustível, created afterwards — When a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" is imported, or already exists without a category chosen by hand, Then it has the category of the **older** rule (Supermercado): what was defined first wins, whatever the length of the texts. With the two rules created in the opposite order, it has "Transportes e combustível". *(Rewritten 2026-12-27 — user decision; replaces "the longer text wins".)*
- **AC-8** — Given Marta edits the proposed rule text to fewer than 3 characters or leaves it empty, When she tries to confirm, Then the rule is not created and a message explains why.
- **AC-9** — Given a rule proposed from a transaction that is money in, When Marta confirms it, Then by default it applies only to money in (and likewise for money out), and she can change that before confirming.
- **AC-10** — Given the rule "CONTINENTE" → Supermercado exists and decides 12 transactions that contain "CONTINENTE COMBUSTIVEL", When Marta confirms a new rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível, Then the rule is created, those 12 transactions stay in Supermercado, and a message in pt-PT tells her so: that 12 matching transactions were not changed because the older rule "CONTINENTE" → Supermercado already decides them, that an older rule always wins, and what she can do about it: correct those transactions one by one and, from the moment the rules list exists (SP-010), change or delete the older rule there. When no matching transaction is held back by an older rule, no such message is shown. *(Added 2026-12-27; revised the same day after QA.)*
- **AC-11** — Given Marta changed by hand the category of a transaction that an older rule matches, When the rule she then confirms is held back by that older rule (AC-10), Then the transaction she corrected keeps the category she chose and stays marked as set by hand. *(Added 2026-12-27.)*
- **AC-12** — Given a transaction in any category, set by hand or not, When Marta chooses "Por categorizar" for it, Then it has no category and is not marked as set by hand; no rule takes it at that moment, and a rule created or changed afterwards that matches it gives it a category in the normal way (AC-3, AC-7). This is the one choice AC-6 does not protect: taking a category away is not choosing one. *(Version 3, 2026-12-27.)*

## Out of scope

- Rules on amount, date or account; rules with wildcards or patterns.
- Splitting a transaction across categories.
- Any AI or external service (user decision).

## Notes

- Rule behaviour follows assumption A4 in the PRD.
- **Precedence (user decision, 2026-12-27):** when several rules match a transaction — same text test, and the rule's direction fits the transaction — the oldest one decides. "Older" means created earlier; changing a rule's text, direction or category does not change its age. The starting rules are older than every rule the person creates and are ordered among themselves by their position in the starting list (data), so a more specific starting rule must be placed before a more general one. A rule held back by an older one is still kept: it starts to apply as soon as the older rule is changed so that it no longer matches, or is deleted ([[S-004-manage-categories-and-rules]] AC-8, AC-9). The earlier definitions "the longer text wins" and "equal length: most recently created wins" are withdrawn.
- **Version 3 (2026-12-27):** AC-12 added; no other criterion changed. Why: in the checks of cycle 05 a movement sent back to "Por categorizar" stayed set by hand, so no later rule could take it, and nothing said so. Decided by the team under the owner's autonomy grant; built by SP-010.
- Depends on [[S-001-import-csv-and-see-totals-by-category]].
