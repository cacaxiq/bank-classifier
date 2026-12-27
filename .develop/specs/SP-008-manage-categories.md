---
id: SP-008
title: Manage categories
type: feature
status: in progress
order: 17
wave: 12
depends_on: [SP-006, SP-010, SP-019]
story: S-004
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change: C-019
version: 10
external:
date: 2026-12-26
---

# SP-008 Manage categories

## Goal

Marta sees every category with its kind, its fixed-commitment mark and how many transactions it holds, and can create, rename, mark, change the kind of and delete categories — with "Por categorizar", the only system category, protected. And a rule that she changes or deletes tells her what it leaves behind.

## Scope

Included: `POST /categories`, `PATCH /categories/{id}`, `DELETE /categories/{id}`; the screen "Categorias"; what a rule lets go and leaves behind, in "Regras".

Not included: the rest of the rules screen and `GET /rules`, which exist since SP-010; sub-categories, icons, colours, merging other than through deletion; import or export of categories.

## Behavior

Read [[architecture]] sections 1.3 (Category), 3.2 (`CategoryInput`, `CategoryChange`, `CategoryDeletion`, `RulePage`) and [[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]].

**0. One system category.** "Por categorizar" is the only one (`is_system` true). Every other category, starting or created by the person, can be renamed, marked, change kind and be deleted.

**1. Create** — `POST /api/categories` `{name, kind, fixed_commitment?}`. Name trimmed, 1–60 characters, unique for the owner comparing normalized text (`409 name_taken`). Kind `income`, `spending` or `internal_transfer` — never `uncategorized`. `fixed_commitment: true` only with kind `spending` (`422 validation_failed`). The new category is available at once wherever a category is chosen.

**2. Change** — `PATCH /api/categories/{id}` with any of `name`, `kind`, `fixed_commitment`.
- Rename: same rules as create; every transaction, rule and report shows the new name because they refer to the category by identity. Allowed for "Por categorizar" too.
- Fixed commitment: only for kind `spending`; otherwise `422 validation_failed`.
- Kind — allowed for every category except the system one, to `income`, `spending` or `internal_transfer`. The category's transactions and rules stay where they are, with the same source, and every total and report counts them by the new kind from the next read. Leaving `spending` clears the fixed-commitment mark in the same change; asking for the mark together with another kind is `422 validation_failed`. All the transactions of the category count differently, so the number the confirmation states is its `transaction_count`; the server changes at once and the confirmation belongs to the interface.
- System category ("Por categorizar"): changing its kind is refused with `409 category_protected`.

**3. Delete** — `DELETE /api/categories/{id}?move_to=<category id>`.
- "Por categorizar": `409 category_protected`.
- `move_to` must be another existing category of the owner (`422 validation_failed`); the interface proposes "Por categorizar".
- In one unit of work: the category's transactions move to the receiving category; the rules that pointed to the deleted category are deleted; the category is deleted. **All** of them go to the receiving category and to no other: nothing is evaluated against the remaining rules at that moment. An assignment set by hand stays `manual`, unless the receiving category is "Por categorizar"; every other one becomes source `default` (no rule decides it) and stays there until a rule created or changed later matches it, which re-categorizes it in the normal way (SP-006, SP-010).
- Answer: `moved_transactions` and the list of `deleted_rules`.

**3a. Rules of a category** — the confirmation lists them with `GET /api/rules?category_id=`, built by SP-010 (Behavior 1), oldest first.

**4. Screen "Categorias"** (navigation entry).
- One table per kind, under the headings "Despesas", "Receitas", "Transferências internas" and "Por categorizar": Nome, Tipo ("Despesa", "Receita", "Transferência interna"), Compromisso fixo, N.º de movimentos, actions. The Tipo of "Por categorizar" reads "Por categorizar (conta como receita ou despesa conforme o sinal)", and no fixed-commitment control is offered for it.
- "Compromisso fixo" is a checkbox, present only in rows of kind Despesa, saved when toggled.
- "Nova categoria": Nome, Tipo (three options), and for Despesa the fixed-commitment checkbox; "Já existe uma categoria com esse nome." on a taken name.
- "Mudar o nome" edits the name in place with the same validation.
- "Mudar o tipo" (every row except "Por categorizar"): the person picks one of the other two kinds and a confirmation dialog opens — "Mudar o tipo da categoria «X» de Receita para Transferência interna? N movimentos passam a contar de forma diferente nos totais e relatórios. Os movimentos e as regras ficam nesta categoria." When the category is marked and leaves Despesa, also: "A marca «Compromisso fixo» será removida." Buttons "Mudar tipo" / "Cancelar"; nothing is sent before "Mudar tipo", and cancelling leaves everything as it was. Afterwards the row appears in the table of its new kind and "Tipo alterado." is announced.
- "Eliminar": a confirmation dialog — "Serão movidos N movimentos e eliminadas R regras da categoria «X»." — with the select "Mover os movimentos para" (default "Por categorizar"), the list of rules that will be deleted (texto → categoria), and "Eliminar categoria" / "Cancelar". Cancelling changes nothing. Afterwards: "Categoria eliminada. N movimentos movidos, R regras eliminadas."
- Both dialogs fetch the category again when they open, so the counts they state are the current ones.
- For "Por categorizar" the delete action and the kind are not offered; its row says "Esta categoria não pode ser eliminada nem mudar de tipo, porque recebe os movimentos que nenhuma regra reconhece." Renaming is offered.

**5. What a rule lets go, and what it leaves behind** ("Regras" and "Anular regra").
- `RulePreview.released_count`, always there with `rule_id` and absent without it: the movements that the rule decides now and that, as it would be, it would not decide any more. The dialog shows it for every change ("N movimentos deixam esta regra"), in place of the number it works out by itself today for some.
- `RuleOutcome` of a change and `RuleDeletion` gain `left_by_hand`, absent when there are none: `transaction_count` and up to 5 `examples` (as in the preview) of the movements **set by hand, in the category that the rule had, with the text and the direction it had**. After a change, only those that the rule as it is now would not put in that category: when it has another category, or when its text or direction no longer takes them. A rule that only takes more says nothing.
- The message of what was done adds: "N movimentos que escolheu à mão continuam em «C»." with the examples and the link "Ver os movimentos de «C»" (`category_id`). It covers the movement that the wrong rule began with, and the others corrected before the rule. Undoing at once ("Anular regra") keeps its own sentence about the movement corrected, with "Devolver o movimento", and does not repeat it when it is the only one left.
- The store does not keep which movement a rule began with, and needs no migration for this.

**6. Card payments.** Renaming "Pagamento do cartão de crédito" does not silence the note about payments without purchases (SP-019 Behavior 7). Changing its kind does what the confirmation says: its movements are counted, and the note goes.

## Acceptance criteria

- **S-004/AC-1** — Given the product as delivered, When Marta opens the categories screen, Then she sees every category with its kind — "Receita", "Despesa" or "Transferência interna" — whether it is marked as "compromisso fixo", and how many transactions it holds; the starting categories of [[prd]] section 9 are all there. "Por categorizar" is none of the three kinds: its kind is shown as "Por categorizar (conta como receita ou despesa conforme o sinal)" and the fixed-commitment mark is not offered for it. *(Clarified 2026-12-27.)*
- **S-004/AC-2** — Given the categories screen, When Marta creates a category with a name and a kind, Then it becomes available wherever a category can be chosen; a name that already exists (ignoring case and accents) is refused with a message.
- **S-004/AC-3** — Given a category, When Marta renames it, Then every transaction, rule and report shows the new name.
- **S-004/AC-4** — Given a spending category, When Marta marks or unmarks it as "compromisso fixo", Then the report's split between fixed commitments and other spending changes accordingly; the option is not offered for income or internal-transfer categories.
- **S-004/AC-5** — Given a category that holds transactions or is used by rules, When Marta deletes it, Then she must first choose the category that receives them (default "Por categorizar"), and after confirming, the transactions are moved and the rules that pointed to it are listed: when the receiving category is another one than "Por categorizar" they go there too, with their age, unless she chooses to delete them; into "Por categorizar" they are deleted. A transaction decided by a rule that moved stays decided by it. All its transactions go to the category she chose and to no other: they are not re-evaluated against the remaining rules at that moment. Those set by hand stay marked as set by hand, except when the receiving category is "Por categorizar"; those and all the others that no moved rule decides are from then on transactions that no rule decides, so a rule created or changed later that matches them re-categorizes them in the normal way ([[S-003-correct-a-category-and-teach-a-rule]] AC-3, AC-7; AC-8 here). The confirmation states how many transactions will be moved and how many rules deleted, and nothing changes if she cancels. *(Clarified 2026-12-27; version 2, 2026-12-27: the exception for "Por categorizar".)*
- **S-004/AC-6** — Given the category "Por categorizar", When Marta tries to delete it or change its kind, Then the product does not allow it and says why; renaming it is still allowed.
- **S-004/AC-11** — Given any category other than "Por categorizar", starting or her own, When Marta changes its kind (for example "Outras receitas" from "Receita" to "Transferência interna"), Then a confirmation states how many transactions will count differently in totals and reports; after confirming, the category's transactions and rules stay where they are and every total and report counts them by the new kind; when the category leaves the kind "Despesa" its "compromisso fixo" mark is removed, and the confirmation says so; nothing changes if she cancels. *(Added 2026-12-27.)*

- **SP-008/TC-1** — Given a rule that decides movements, When a change of its text, direction or both is previewed, Then `released_count` is the number that leave it, and saving it lets go exactly those; also when it takes others at the same time.
- **SP-008/TC-2** — Given a movement put by hand in a wrong category and the rule made from it, When that rule is given another category, or deleted, in "Regras", Then the message says that 1 movement chosen by hand stays in the category, names it and links there; given a change that only takes more movements, Then nothing is said.
- **SP-008/TC-3** — Given card payments without purchases, When their category gets another name, Then the note still has the same number and sum.

S-004/AC-4 and AC-11 are checked here on the summary's `fixed_commitments_cents` and `other_spending_cents`, and on its income, spending and internal-transfer figures (SP-004); the monthly report (SP-012) shows the same figures.

## Contracts and data

- Adds `createCategory`, `changeCategory`, `deleteCategory`, schemas `CategoryInput`, `CategoryChange`, `CategoryDeletion`; error codes `name_taken`, `category_protected`; `RulePreview.released_count`; `left_by_hand` in `RuleOutcome` and `RuleDeletion`. Written by [[T-081-contract-of-cycle-09]] (SP-020), so that the screens start at once.
- Writes `categories`, `category_assignments`, `rules`.

## Tasks

1. At the same time: [[T-022-category-create-change-and-delete]] — dev-backend · [[T-023-categories-screen]] — dev-frontend
2. [[T-078-what-a-rule-lets-go-and-leaves-behind]] — dev-backend
3. [[T-079-what-a-rule-leaves-behind-in-regras]] — dev-frontend

## Tests

- Unit: category invariants (unique normalized name, fixed commitment only on spending and cleared on leaving it, system category protected).
- Business: AC-1 to AC-6 and AC-11 through the API; AC-4 asserted on the summary before and after; AC-5 with a category holding manual and rule-assigned transactions and two rules: all move to the chosen category even when a remaining rule matches them, manual stays `manual` (and becomes `default` when the receiver is "Por categorizar"), the others become `default`, and a rule created afterwards that matches takes only the latter; `GET /api/rules?category_id=` lists the two rules oldest first before the deletion. AC-11 with a starting and an own category: the summary before and after, transactions, sources and rules unchanged, the mark cleared on leaving spending.
- Business: TC-1 as a property over generated rules; TC-2; TC-3.
- UI: TC-2; a category created is offered in the list of movements and in the form of "Regras", and a renamed one shows there; create, rename, mark, delete with move (counts and rules in the dialog; cancel changes nothing), change of kind (count, sentence about the mark present only when it applies; cancel changes nothing), and the protected category — three engines.
- Accessibility: axe on the screen and both dialogs; keyboard only; errors linked to fields.

## Depends on

- SP-019: the category of card payments found without its name (TC-3).
- SP-010: `GET /rules`, for the rules that a deletion removes, and the screen "Regras", where new and renamed categories must show.
- SP-006: rules exist and assignments have a source, which deletion must respect; the category select of the list must show new and renamed categories.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: criterion S-004/AC-11 added (change of kind, with a confirmation that states how many transactions count differently) and S-004/AC-1 and AC-5 copied again as clarified — the spec now carries S-004/AC-1 to AC-6 and AC-11; the delete confirmation states what will be moved and deleted, and moved transactions are explicitly not re-evaluated at that moment; the change-of-kind dialog added to the screen; "Por categorizar" stated as the only system category; `GET /rules` moves here from SP-010, because the confirmation lists the rules and SP-010 comes later (a gap in version 1); the "Blocked by open requirement points 2, 3 and 4" note is withdrawn — the PO confirmed the three working assumptions. No schema change. Design: [[architecture]] revision 4 (section 1.3, Category). Tasks updated: T-022, T-023. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 8 to 9, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence (order 9, wave 7): the card comes first, and Excel last ([[plan]]). Dependencies and content are the same.

- **Version 5 — 2026-12-27.** What changed: order 11, wave 8; depends on SP-010, which now comes first and builds `GET /rules`. S-004/AC-5 copied again as revised: movements that "Por categorizar" receives are open to rules, also those set by hand. The proof that "Regras" shows new and renamed categories is here. Tasks updated: T-022, T-023. Change record: to be opened by the orchestrator. The spec had not started.

- **To take in when this spec is prepared (from cycle 06; the second point added on 2026-12-27):** `RulePreview` with `rule_id` gains `released_count`, how many movements the rule decides now and would lose, and "Regras" shows it for every change.

  - A wrong rule that is changed or deleted later, in "Regras", leaves the movement it began with in the wrong category, set by hand, and nothing says so (QA finding 1, second look). The store does not keep which movement a rule began with, and it needs no migration: the answer of a change and of a deletion gains the movements **set by hand, in the category the rule had, that match the text and direction it had**, as a count and at most 5 examples, and the message offers them: "N movimentos escolhidos à mão continuam em «C»", with a link to that category in "Movimentos". It also covers the others she corrected before making the rule.

- **Version 6 — 2026-12-27.** What changed: order 13; the second point above. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 7 — 2026-12-27.** To take in when this spec is prepared: the category of card payments is found by its starting name, so renaming it must not silence the figure of older card bills (SP-011). Decided by the team under the owner's autonomy grant.

- **Version 8 — 2026-12-27.** Prepared for cycle 08. What changed: order 16, wave 10. The points noted by versions 6 and 7 are now Behavior 5 and 6, TC-1 to TC-3: what a changed rule lets go is counted by the application (`released_count`); a rule changed or deleted says which movements chosen by hand stay where it had put them (`left_by_hand`); a new name does not silence the note about card payments, whose calculation is in SP-019. A change of a rule that only widens its text says nothing, because those movements are where the rule still puts them. The contract is written by T-022, after T-073, so that this spec can pass to the next cycle without leaving operations that do nothing. No story criterion changed. Tasks: T-078, T-079 new; T-022, T-023 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 9 — 2026-12-27.** Ready for cycle 09. What changed: order 17, wave 12; the contract is written by T-081, together with that of SP-020, and T-023 no longer waits for T-022. Behavior and criteria are those of version 8. Tasks updated: T-022, T-023, T-078, T-079. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 10 — 2026-12-27.** S-004/AC-5 copied again as revised: the rules go with the movements when the receiving category is not "Por categorizar", unless the person chooses to delete them. Deleting the category of the card payments says that card purchases and the bill would then both count as spending. Decided by the team under the owner's autonomy grant.
