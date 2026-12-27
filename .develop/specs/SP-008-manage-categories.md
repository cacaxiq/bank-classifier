---
id: SP-008
title: Manage categories
type: feature
status: pending          # pending | in progress | accepted
order: 8
wave: 6
depends_on: [SP-006]
story: S-004
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 1
external:
date: 2026-12-26
---

# SP-008 Manage categories

## Goal

Marta sees every category with its kind, its fixed-commitment mark and how many transactions it holds, and can create, rename, mark and delete categories — with "Por categorizar" protected.

## Scope

Included: `POST /categories`, `PATCH /categories/{id}`, `DELETE /categories/{id}`; the screen "Categorias".

Not included: the rules screen (SP-010); sub-categories, icons, colours, merging other than through deletion; import or export of categories.

**Blocked by open requirement points 2, 3 and 4** (see [[plan]]): changing a category's kind; the source of transactions moved by a deletion; how the kind of "Por categorizar" is labelled. The working assumptions below are the design's; the spec does not start until the PO answers.

## Behavior

Read [[architecture]] sections 1.3 (Category), 3.2 (`CategoryInput`, `CategoryChange`, `CategoryDeletion`).

**1. Create** — `POST /api/categories` `{name, kind, fixed_commitment?}`. Name trimmed, 1–60 characters, unique for the owner comparing normalized text (`409 name_taken`). Kind `income`, `spending` or `internal_transfer` — never `uncategorized`. `fixed_commitment: true` only with kind `spending` (`422 validation_failed`). The new category is available at once wherever a category is chosen.

**2. Change** — `PATCH /api/categories/{id}` with any of `name`, `kind`, `fixed_commitment`.
- Rename: same rules as create; every transaction, rule and report shows the new name because they refer to the category by identity. Allowed for "Por categorizar" too.
- Fixed commitment: only for kind `spending`; otherwise `422 validation_failed`.
- Kind — **working assumption for open point 2:** allowed for any category that is not the system one; changing away from `spending` clears the fixed-commitment mark; transactions stay in the category and are counted by its new kind from the next read.
- System category ("Por categorizar"): changing its kind is refused with `409 category_protected`.

**3. Delete** — `DELETE /api/categories/{id}?move_to=<category id>`.
- "Por categorizar": `409 category_protected`.
- `move_to` must be another existing category of the owner (`422 validation_failed`); the interface proposes "Por categorizar".
- In one unit of work: the category's transactions move to the receiving category; the rules that pointed to the deleted category are deleted; the category is deleted. **Working assumption for open point 3:** an assignment set by hand stays `manual` in the receiving category; every other assignment becomes source `default` in the receiving category and stays there until some rule change re-evaluates it.
- Answer: `moved_transactions` and the list of `deleted_rules`.

**4. Screen "Categorias"** (navigation entry).
- One table per kind, under the headings "Despesas", "Receitas", "Transferências internas" and "Por categorizar": Nome, Tipo ("Despesa", "Receita", "Transferência interna"), Compromisso fixo, N.º de movimentos, actions. **Working assumption for open point 4:** the system category's Tipo reads "Por categorizar (conta como receita ou despesa conforme o sinal)".
- "Compromisso fixo" is a checkbox, present only in rows of kind Despesa, saved when toggled.
- "Nova categoria": Nome, Tipo (three options), and for Despesa the fixed-commitment checkbox; "Já existe uma categoria com esse nome." on a taken name.
- "Mudar o nome" edits the name in place with the same validation.
- "Eliminar": a confirmation dialog — "A categoria «X» tem N movimentos e R regras." — with the select "Mover os movimentos para" (default "Por categorizar"), the list of rules that will be deleted (texto → categoria), and "Eliminar categoria" / "Cancelar". Afterwards: "Categoria eliminada. N movimentos movidos, R regras eliminadas."
- For "Por categorizar" the delete action and the kind are not offered; its row says "Esta categoria não pode ser eliminada nem mudar de tipo, porque recebe os movimentos que nenhuma regra reconhece." Renaming is offered.

## Acceptance criteria

- **S-004/AC-1** — Given the product as delivered, When Marta opens the categories screen, Then she sees every category with its kind — "Receita", "Despesa" or "Transferência interna" — whether it is marked as "compromisso fixo", and how many transactions it holds; the starting categories of [[prd]] section 9 are all there.
- **S-004/AC-2** — Given the categories screen, When Marta creates a category with a name and a kind, Then it becomes available wherever a category can be chosen; a name that already exists (ignoring case and accents) is refused with a message.
- **S-004/AC-3** — Given a category, When Marta renames it, Then every transaction, rule and report shows the new name.
- **S-004/AC-4** — Given a spending category, When Marta marks or unmarks it as "compromisso fixo", Then the report's split between fixed commitments and other spending changes accordingly; the option is not offered for income or internal-transfer categories.
- **S-004/AC-5** — Given a category that holds transactions or is used by rules, When Marta deletes it, Then she must first choose the category that receives them (default "Por categorizar"), and after confirming, the transactions are moved and the rules that pointed to it are listed and deleted.
- **S-004/AC-6** — Given the category "Por categorizar", When Marta tries to delete it or change its kind, Then the product does not allow it and says why; renaming it is still allowed.

S-004/AC-4 is checked here on the summary's `fixed_commitments_cents` and `other_spending_cents` (SP-004); the monthly report screen (SP-012) shows the same figures.

## Contracts and data

- Adds `createCategory`, `changeCategory`, `deleteCategory`, schemas `CategoryInput`, `CategoryChange`, `CategoryDeletion`; error codes `name_taken`, `category_protected`.
- Writes `categories`, `category_assignments`, `rules`.

## Tasks

- [[T-022-category-create-change-and-delete]] — dev-backend
- [[T-023-categories-screen]] — dev-frontend

## Tests

- Unit: category invariants (unique normalized name, fixed commitment only on spending, system category protected).
- Business: AC-1 to AC-6 through the API; AC-4 asserted on the summary before and after; AC-5 with a category holding manual and rule-assigned transactions and two rules.
- UI: create, rename, mark, delete with move, and the protected category — three engines.
- Accessibility: axe on the screen and the dialog; keyboard only; errors linked to fields.

## Depends on

- SP-006: rules exist and assignments have a source, which deletion must respect; the category select of the list must show new and renamed categories.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
