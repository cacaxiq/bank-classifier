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

- **AC-1** — Given the product as delivered, When Marta opens the categories screen, Then she sees every category with its kind — "Receita", "Despesa" or "Transferência interna" — whether it is marked as "compromisso fixo", and how many transactions it holds; the starting categories of [[prd]] section 9 are all there. "Por categorizar" is none of the three kinds: its kind is shown as "Por categorizar (conta como receita ou despesa conforme o sinal)" and the fixed-commitment mark is not offered for it. *(Clarified 2026-12-27.)*
- **AC-2** — Given the categories screen, When Marta creates a category with a name and a kind, Then it becomes available wherever a category can be chosen; a name that already exists (ignoring case and accents) is refused with a message.
- **AC-3** — Given a category, When Marta renames it, Then every transaction, rule and report shows the new name.
- **AC-4** — Given a spending category, When Marta marks or unmarks it as "compromisso fixo", Then the report's split between fixed commitments and other spending changes accordingly; the option is not offered for income or internal-transfer categories.
- **AC-5** — Given a category that holds transactions or is used by rules, When Marta deletes it, Then she must first choose the category that receives them (default "Por categorizar"), and after confirming, the transactions are moved and the rules that pointed to it are listed: when the receiving category is another one than "Por categorizar" they go there too, with their age, unless she chooses to delete them; into "Por categorizar" they are deleted. A transaction decided by a rule that moved stays decided by it. All its transactions go to the category she chose and to no other: they are not re-evaluated against the remaining rules at that moment. Those set by hand stay marked as set by hand, except when the receiving category is "Por categorizar"; those and all the others that no moved rule decides are from then on transactions that no rule decides, so a rule created or changed later that matches them re-categorizes them in the normal way ([[S-003-correct-a-category-and-teach-a-rule]] AC-3, AC-7; AC-8 here). The confirmation states how many transactions will be moved and how many rules deleted, and nothing changes if she cancels. *(Clarified 2026-12-27; version 2, 2026-12-27: the exception for "Por categorizar".)*
- **AC-6** — Given the category "Por categorizar", When Marta tries to delete it or change its kind, Then the product does not allow it and says why; renaming it is still allowed.
- **AC-7** — Given the product as delivered and after some corrections, When Marta opens the rules screen, Then she sees every rule — starting rules and her own alike — with its text, whether it applies to money in, money out or both, its category, and how many transactions it currently **decides** — those whose category comes from this rule; transactions set by hand, or decided by an older rule that also matches, are not counted, so a rule entirely held back by an older one shows 0. The list is shown from the oldest rule to the newest, which is the order in which rules win ([[S-003-correct-a-category-and-teach-a-rule]] AC-7); she can search the list by text or category. *(Clarified 2026-12-27.)*
- **AC-8** — Given a rule, When Marta changes its text or its category, Then every transaction not set by hand that the rule decided before, or matches now, is re-evaluated against all rules — the oldest matching rule decides, and "Por categorizar" when none matches — and she is told how many changed. The rule keeps its age. When transactions it now matches stay with an older rule, she is told so as in [[S-003-correct-a-category-and-teach-a-rule]] AC-10. *(Clarified 2026-12-27.)*
- **AC-9** — Given a rule, When Marta deletes it after confirming, Then the transactions it had categorized (not set by hand) are re-evaluated against the remaining rules — the oldest that matches decides — and go to "Por categorizar" when none matches. Example: after deleting "CONTINENTE" → Supermercado, a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" passes to the newer rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível. *(Clarified 2026-12-27.)*
- **AC-10** — Given the rules screen, When Marta creates a rule directly (text, direction, category), Then it behaves exactly like one created from a correction: same validation, same precedence (it is the newest rule), same count shown before confirming and same message when an older rule holds it back ([[S-003-correct-a-category-and-teach-a-rule]] AC-2, AC-3, AC-7, AC-8, AC-10). *(Clarified 2026-12-27.)*
- **AC-11** — Given any category other than "Por categorizar", starting or her own, When Marta changes its kind (for example "Outras receitas" from "Receita" to "Transferência interna"), Then a confirmation states how many transactions will count differently in totals and reports; after confirming, the category's transactions and rules stay where they are and every total and report counts them by the new kind; when the category leaves the kind "Despesa" its "compromisso fixo" mark is removed, and the confirmation says so; nothing changes if she cancels. *(Added 2026-12-27.)*

## Out of scope

- Sub-categories, icons and colours chosen by the person, merging categories other than through deletion.
- Import or export of categories and rules.

## Notes

- "Kind" decides how a category counts in reports: income, spending, or not counted (internal transfer) — see [[S-005-checking-and-card-without-double-counting]].
- Rule precedence is the one of [[S-003-correct-a-category-and-teach-a-rule]] (older rule wins); this story does not define another.
- **Version 2 (2026-12-27):** AC-5, the movements received by "Por categorizar" are open to rules again, as in [[S-003-correct-a-category-and-teach-a-rule]] AC-12. Otherwise deleting a category would leave movements without a category that no rule could ever take. Decided by the team under the owner's autonomy grant.
- Depends on [[S-003-correct-a-category-and-teach-a-rule]].

- **Version 3 — 2026-12-27.** AC-5: joining two categories keeps the rules. Why: QA of cycle 09, joining "Supermercado" into another category deleted its 17 rules, and the next month's shops came uncategorized. Decided by the team under the owner's autonomy grant.
