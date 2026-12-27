---
id: SP-006
title: Correct a category and teach a rule
type: feature
status: pending          # pending | in progress | accepted
order: 6
wave: 5
depends_on: [SP-004]
story: S-003
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 1
external:
date: 2026-12-26
---

# SP-006 Correct a category and teach a rule

## Goal

Marta changes the category of a transaction in the list, the totals follow at once, and the product offers a rule built from the description; confirmed, the rule recategorizes the other matching transactions and applies to future imports. A category chosen by hand is never changed by a rule.

## Scope

Included: `PUT /transactions/{id}/category`, `POST /rules/preview`, `POST /rules`; the re-evaluation policy; the category control in "Movimentos", the rule proposal dialog and the "set by hand" mark.

Not included: listing, editing and deleting rules (SP-010); managing categories (SP-008); rules on amount, date or account; splitting a transaction.

**Blocked by open requirement point 1** (see [[plan]]): S-003/AC-3 against AC-7 when a new rule matches a transaction that a longer existing rule also matches. The working assumption below is the design's; the spec does not start until the PO answers.

## Behavior

Read [[architecture]] sections 1.3 (Categorization), 3.2 (`Correction`, `RuleInput`, `RuleOutcome`) and [[prd]] assumption A4.

**1. Correcting** — `PUT /api/transactions/{id}/category` `{category_id}`. The transaction's assignment becomes that category with source `manual` and no rule. Unknown transaction or category: `404 not_found`. Answer: the transaction and a `rule_proposal`: `text` = the transaction's description with repeated spaces collapsed; `direction` = the transaction's own direction (`in` or `out`); `match_count` = how many **other** transactions that text and direction would match (see 2). Choosing the category it already has still marks it `manual`.

**2. Previewing** — `POST /api/rules/preview` `{text, direction}` changes nothing and returns `match_count`: the owner's transactions, not set by hand, whose normalized description contains the normalized text and whose direction fits. Text is sent in the body, never in the address. Normalized text shorter than 3 characters: `422 rule_text_too_short`.

**3. Creating a rule** — `POST /api/rules` `{text, direction, category_id}`. Validation: normalized text 3 to 100 characters (`422 rule_text_too_short` below 3); direction `in`, `out` or `both`; existing category (`422 validation_failed`). The rule is stored with origin `own` and its creation time. Then the re-evaluation policy runs in the same unit of work: every transaction the new rule matches and that is **not** set by hand is evaluated again against all current rules (matching of SP-004: longest text wins, then most recent). Answer `201` with the rule and `changed_count` — the transactions whose category actually changed. **Working assumption for open point 1:** a transaction that an existing longer rule also matches keeps the longer rule's category and is not counted as changed.

**4. Later imports** use the new rule through the assignment of SP-004; nothing else is needed.

**5. Set by hand.** An assignment with source `manual` is never touched by creating, changing or re-applying any rule.

**6. Interface — "Movimentos".**
- Each row's category is a select listing all categories, grouped under "Despesas", "Receitas", "Transferências internas" and "Por categorizar", with an accessible name that includes the transaction's description. Changing it saves at once; the row shows the new category and the summary is fetched again.
- A row whose source is `manual` shows the text mark "Definida manualmente" (text or an icon with that accessible name — never colour alone).
- After a successful change the dialog "Criar uma regra?" opens: the sentence "Aplicar esta categoria a todos os movimentos cuja descrição contém:", a text field pre-filled with the proposal and editable, the choice "Aplica-se a" — "Entradas", "Saídas", "Ambas" — pre-set to the transaction's direction, the line "Esta regra aplica-se a N outros movimentos existentes." refreshed (preview request, shortly after typing stops) whenever text or direction changes, and the buttons "Criar regra" and "Não criar regra".
- "Criar regra": on success the dialog closes, the message "Regra criada. N movimentos foram alterados." is announced, the list and summary reload. With fewer than 3 characters the rule is not created and the field shows "O texto da regra tem de ter pelo menos 3 caracteres."
- "Não criar regra" (or closing the dialog): nothing else changes — only that one transaction was changed.
- Focus moves into the dialog when it opens and back to the row's select when it closes.

## Acceptance criteria

- **S-003/AC-1** — Given a transaction "COMPRA 4821 GINASIO FITUP PORTO" in "Por categorizar", When Marta changes its category to "Lazer e cultura", Then the transaction shows the new category and the totals by category are updated at once.
- **S-003/AC-2** — Given Marta has just changed a category, When the change is saved, Then the product proposes a rule "descrição contém …" pre-filled from the transaction's description, with the text editable (for example shortened to "GINASIO FITUP"), and shows how many other existing transactions that text matches before she confirms.
- **S-003/AC-3** — Given the proposed rule, When Marta confirms it, Then every other existing transaction whose description contains that text — ignoring upper/lower case and accents — and whose category was not chosen by hand takes the new category, and she is told how many were changed.
- **S-003/AC-4** — Given a confirmed rule, When a later file is imported with a description containing that text, Then the transaction arrives already in the rule's category.
- **S-003/AC-5** — Given the proposed rule, When Marta declines it, Then only that one transaction is changed and no rule is created.
- **S-003/AC-6** — Given a transaction whose category Marta chose by hand, When any rule is later created, changed or re-applied that would match it, Then its category does not change, and the list marks it as set by hand.
- **S-003/AC-7** — Given two rules match the same description ("CONTINENTE" → Supermercado and "CONTINENTE COMBUSTIVEL" → Transportes e combustível), When a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" is imported, Then it takes the category of the rule with the longer text.
- **S-003/AC-8** — Given Marta edits the proposed rule text to fewer than 3 characters or leaves it empty, When she tries to confirm, Then the rule is not created and a message explains why.
- **S-003/AC-9** — Given a rule proposed from a transaction that is money in, When Marta confirms it, Then by default it applies only to money in (and likewise for money out), and she can change that before confirming.

S-003/AC-6 is proved here for rule creation; SP-010 repeats the proof for changing and deleting a rule as its own technical criterion.

## Contracts and data

- Adds `correctCategory`, `previewRule`, `createRule` and the schemas `Correction`, `RuleInput`, `Rule`, `RuleOutcome`, `RuleDirection`; error code `rule_text_too_short`.
- Writes `category_assignments` (source `manual`, `rule`) and `rules` (origin `own`).

## Tasks

- [[T-018-correct-category-rule-preview-and-rule-creation]] — dev-backend
- [[T-019-category-control-and-rule-proposal-dialog]] — dev-frontend

## Tests

- Unit: re-evaluation policy (manual untouched; longer existing rule keeps its transaction; tie by creation time); proposal text and direction.
- Business: one per criterion AC-1 to AC-9 through the API, with synthetic descriptions; AC-4 and AC-7 by importing a synthetic file after creating the rules.
- UI: the correction, the dialog in both outcomes, the count updating as the text is shortened, the validation message, the manual mark — three engines.
- Accessibility: axe on the list with the dialog open; dialog operated by keyboard; focus handling; messages announced.

## Depends on

- SP-004: rule matching, assignments, the transaction list and the summary this spec changes.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
