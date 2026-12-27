---
id: SP-006
title: Correct a category and teach a rule
type: feature
status: pending          # pending | in progress | accepted
order: 7
wave: 5
depends_on: [SP-004]
story: S-003
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 4
external:
date: 2026-12-26
---

# SP-006 Correct a category and teach a rule

## Goal

Marta changes the category of a transaction in the list, the totals follow at once, and the product offers a rule built from the description; confirmed, the rule recategorizes the other matching transactions that no older rule decides, and applies to future imports. An older rule always wins: when it holds the new rule back, Marta is told so before and after confirming, and what to do about it. A category chosen by hand is never changed by a rule.

## Scope

Included: `PUT /transactions/{id}/category`, `POST /rules/preview`, `POST /rules`; the re-evaluation policy; the preview breakdown and the held-back message; the category control in "Movimentos", the rule proposal dialog and the "set by hand" mark.

Not included: listing, editing and deleting rules (SP-010); managing categories (SP-008); rules on amount, date or account; splitting a transaction.

Open requirement point 1 is **resolved** (user decision, 2026-12-27 — see "Revisions" and [[plan]]): the older rule wins. This spec is no longer blocked.

## Behavior

Read [[architecture]] sections 1.3 (Categorization: rule, rule matching, re-evaluation policy), 3.2 (`Correction`, `RulePreview`, `HeldBack`, `RuleInput`, `RuleOutcome`), ADR [[0011-rule-precedence-the-oldest-rule-wins]] and [[prd]] assumption A4.

**0. Precedence — the older rule wins.** Matching is the one of SP-004 Behavior 1: among the rules that match a transaction, the **oldest** decides — the one with the lowest `sequence` — whatever the length of the texts. A rule created here is the newest rule of the owner: every rule that already exists, starting rules included, is older and wins over it. A rule held back by an older one is still created and kept; it starts to apply when the older rule is changed so that it no longer matches, or is deleted (SP-010).

**1. Correcting** — `PUT /api/transactions/{id}/category` `{category_id}`. The transaction's assignment becomes that category with source `manual` and no rule. Unknown transaction or category: `404 not_found`. Answer: the transaction and a `rule_proposal`: `text` = the **rule text** of its description (Behavior 1a); `direction` = the transaction's own direction (`in` or `out`); `preview` = the result of Behavior 2 for that text and direction. The corrected transaction is now set by hand, so it is never among the transactions the preview counts ("other" transactions). Choosing the category it already has still marks it `manual`.

**1a. Rule text of a description** (pure function in `core`, also used by SP-009). Real descriptions carry a card number, a reference or a date that changes from one purchase to the next ("COMPRA 4821 GINASIO FITUP PORTO"); a rule with the whole text would match only itself. In this order:
1. if the description begins with one or two words without digits followed by a word of exactly four digits, drop that beginning (`COMPRA 4821 `, `LEV ATM 0000 `);
2. split what remains at every sequence of digits and remove punctuation and spaces at both ends of each piece;
3. the result is the longest piece with at least three letters (the first, when equal); when there is none, the whole description.

The result is always found, unbroken, in the description, so the rule always matches the transaction it came from. Examples: "COMPRA 4821 GINASIO FITUP PORTO" → "GINASIO FITUP PORTO"; "PAG BXVAL- 0000 VIAVERDE" → "VIAVERDE"; "CAFE CENTRAL" → "CAFE CENTRAL"; "12345" → "12345". It is a proposal: the person edits it before confirming. Checked on real rows whose description repeats with other numbers: the whole description matches all the others of its set for 55% of the rows, the rule text for 100%.

**2. Previewing** — `POST /api/rules/preview` `{text, direction}` changes nothing and returns:
- `match_count` — the owner's transactions, **not set by hand**, whose normalized description contains the normalized text and whose direction fits;
- `applies_count` — those of them that would take the new rule's category: the ones no older rule matches;
- `held_back` — the others, grouped by the older rule that decides them (the oldest rule that matches each): one entry per such rule with `rule_id`, `text`, `category_id`, `category_name` and `transaction_count`, ordered from the oldest rule. Empty when nothing is held back.

`match_count` always equals `applies_count` plus the sum of `held_back[].transaction_count`. The candidate is evaluated as the newest rule: every existing rule counts as older. Text is sent in the body, never in the address. Normalized text shorter than 3 characters: `422 rule_text_too_short`. (SP-010 adds the optional `rule_id`, to preview a change to an existing rule at that rule's own age.)

**3. Creating a rule** — `POST /api/rules` `{text, direction, category_id}`. Validation: normalized text 3 to 100 characters (`422 rule_text_too_short` below 3); direction `in`, `out` or `both`; existing category (`422 validation_failed`). The rule is stored with origin `own`, its creation time, and `sequence` = one more than the highest sequence among the owner's rules, in the same unit of work (so it is the newest). Then the re-evaluation policy runs in that unit of work: every transaction the new rule matches and that is **not** set by hand is evaluated again against all current rules — the oldest matching rule decides. Answer `201` with:
- the rule;
- `changed_count` — the transactions whose category actually changed;
- `held_back` — as in Behavior 2, calculated after the change: the matching transactions that an older rule decides. They keep that rule's category and are not counted as taken by the new rule.

In the ordinary case a held-back transaction was already in the older rule's category, so it is not in `changed_count` (S-003/AC-3, AC-10). One edge follows from [[S-004-manage-categories-and-rules]] AC-5: a transaction left "decided by no rule" by a category deletion (source `default`) although an older rule matches it. Re-evaluation "in the normal way" gives it to that older rule: its category changes, so it is counted in `changed_count`, and it is listed in `held_back` too. The figures are each true; they are not required to add up to `match_count`.

**4. Later imports** use the new rule through the assignment of SP-004: an imported transaction takes the category of the oldest rule that matches it, so it arrives in the new rule's category unless an older rule also matches.

**5. Set by hand.** An assignment with source `manual` is never touched by creating, changing or re-applying any rule. This includes the transaction Marta has just corrected when the rule she then confirms is held back by an older rule that matches that transaction: it keeps the category she chose and stays `manual` (S-003/AC-11).

**6. Interface — "Movimentos".**
- Each row's category is a select listing all categories, grouped under "Despesas", "Receitas", "Transferências internas" and "Por categorizar", with an accessible name that includes the transaction's description. Changing it saves at once; the row shows the new category and the summary is fetched again.
- A row whose source is `manual` shows the text mark "Definida manualmente" (text or an icon with that accessible name — never colour alone).
- After a successful change the dialog "Criar uma regra?" opens: the sentence "Aplicar esta categoria a todos os movimentos cuja descrição contém:", a text field pre-filled with the proposal and editable, the choice "Aplica-se a" — "Entradas", "Saídas", "Ambas" — pre-set to the transaction's direction, the **preview block**, and the buttons "Criar regra" and "Não criar regra".
- Preview block, refreshed (preview request, shortly after typing stops) whenever text or direction changes, in a region that announces its changes:
  - "Esta regra corresponde a N outros movimentos existentes." (`match_count`)
  - "A passam para a categoria «Categoria»." (`applies_count`, with the category Marta chose)
  - only when `held_back` is not empty: "H não mudam, porque uma regra mais antiga já os decide:" (H = the sum) followed by a list with one item per older rule — "«texto» → Categoria: K movimentos" — and the sentence "Uma regra mais antiga tem sempre prioridade."
- "Criar regra": on success the dialog closes, the list and summary reload and a message is announced and **stays on screen until Marta closes it** (it is not a message that disappears by itself):
  - nothing held back: "Regra criada. N movimentos foram alterados." (`changed_count`) — and nothing else;
  - something held back: "Regra criada. N movimentos foram alterados." followed, for each entry of `held_back`, by "K movimentos que correspondem não foram alterados, porque a regra mais antiga «texto» → Categoria já os decide." and then, once, "Uma regra mais antiga tem sempre prioridade. Para que a nova regra se aplique a esses movimentos, altere ou elimine a regra mais antiga na lista de regras." Until SP-010 delivers the screen "Regras" the last sentence is text only; SP-010 makes "lista de regras" a link to it.
- With fewer than 3 characters the rule is not created and the field shows "O texto da regra tem de ter pelo menos 3 caracteres."
- "Não criar regra" (or closing the dialog): nothing else changes — only that one transaction was changed.
- Focus moves into the dialog when it opens and back to the row's select when it closes.
- Singular and plural forms ("1 movimento", "2 movimentos") come from the text catalogue; rule texts and category names are always rendered as text.

## Acceptance criteria

Copied from [[S-003-correct-a-category-and-teach-a-rule]] as revised on 2026-12-27.

- **S-003/AC-1** — Given a transaction "COMPRA 4821 GINASIO FITUP PORTO" in "Por categorizar", When Marta changes its category to "Lazer e cultura", Then the transaction shows the new category and the totals by category are updated at once.
- **S-003/AC-2** — Given Marta has just changed a category, When the change is saved, Then the product proposes a rule "descrição contém …" pre-filled from the transaction's description, with the text editable (for example shortened to "GINASIO FITUP"), and shows before she confirms: how many other existing transactions that text matches, how many of them would take the new category, and — when some would not, because an older rule already decides them — the text and category of each such older rule with its number of transactions (AC-10). *(Revised 2026-12-27.)*
- **S-003/AC-3** — Given the proposed rule, When Marta confirms it, Then every other existing transaction whose description contains that text — ignoring upper/lower case and accents — whose category was not chosen by hand, and which no older rule matches (AC-7), takes the new category, and she is told how many were changed. A matching transaction that an older rule also matches keeps its category and is not counted as changed. *(Revised 2026-12-27.)*
- **S-003/AC-4** — Given a confirmed rule, When a later file is imported with a description containing that text, Then the transaction arrives already in the rule's category, unless an older rule also matches it (AC-7). *(Revised 2026-12-27.)*
- **S-003/AC-5** — Given the proposed rule, When Marta declines it, Then only that one transaction is changed and no rule is created.
- **S-003/AC-6** — Given a transaction whose category Marta chose by hand, When any rule is later created, changed or re-applied that would match it, Then its category does not change, and the list marks it as set by hand.
- **S-003/AC-7** — Given two rules match the same description — "CONTINENTE" → Supermercado, which already existed, and "CONTINENTE COMBUSTIVEL" → Transportes e combustível, created afterwards — When a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" is imported, or already exists without a category chosen by hand, Then it has the category of the **older** rule (Supermercado): what was defined first wins, whatever the length of the texts. With the two rules created in the opposite order, it has "Transportes e combustível". *(Rewritten 2026-12-27 — user decision; replaces "the longer text wins".)*
- **S-003/AC-8** — Given Marta edits the proposed rule text to fewer than 3 characters or leaves it empty, When she tries to confirm, Then the rule is not created and a message explains why.
- **S-003/AC-9** — Given a rule proposed from a transaction that is money in, When Marta confirms it, Then by default it applies only to money in (and likewise for money out), and she can change that before confirming.
- **S-003/AC-10** — Given the rule "CONTINENTE" → Supermercado exists and decides 12 transactions that contain "CONTINENTE COMBUSTIVEL", When Marta confirms a new rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível, Then the rule is created, those 12 transactions stay in Supermercado, and a message in pt-PT tells her so: that 12 matching transactions were not changed because the older rule "CONTINENTE" → Supermercado already decides them, that an older rule always wins, and that to make the new rule apply she must change or delete the older rule in the rules list. When no matching transaction is held back by an older rule, no such message is shown. *(Added 2026-12-27.)*
- **S-003/AC-11** — Given Marta changed by hand the category of a transaction that an older rule matches, When the rule she then confirms is held back by that older rule (AC-10), Then the transaction she corrected keeps the category she chose and stays marked as set by hand. *(Added 2026-12-27.)*

S-003/AC-6 is proved here for rule creation; SP-010 repeats the proof for changing and deleting a rule as its own technical criterion. The second half of S-003/AC-7 ("created in the opposite order") is proved here with two rules of the person; the first half also holds with a starting rule as the older one.

## Contracts and data

- Adds `correctCategory`, `previewRule`, `createRule` and the schemas `Correction`, `RulePreview`, `HeldBack`, `RuleInput`, `Rule` (with `sequence` and `decided_count`), `RuleOutcome` (with `held_back`), `RuleDirection`; error code `rule_text_too_short`.
- Writes `category_assignments` (source `manual`, `rule`) and `rules` (origin `own`, `sequence` = highest of the owner + 1). The column `rules.sequence` exists since migration 0001 (SP-002); no migration here.

## Tasks

- [[T-018-correct-category-rule-preview-and-rule-creation]] — dev-backend
- [[T-019-category-control-and-rule-proposal-dialog]] — dev-frontend

## Tests

- Unit: precedence in the re-evaluation policy — manual untouched; an older matching rule keeps its transaction whatever the text lengths; the same two rules in the opposite order give the opposite result; preview breakdown (`match_count` = `applies_count` + held back; grouping by the oldest matching rule; ordered oldest first); sequence of a new rule; rule text (the examples of Behavior 1a; property: always contained in the normalized description) and direction.
- Business: one per criterion AC-1 to AC-11 through the API, with synthetic descriptions. AC-4 and AC-7 by importing a synthetic file after creating the rules, AC-7 in both creation orders and also for a transaction that already exists. AC-2: the preview for "CONTINENTE COMBUSTIVEL" with the older rule "CONTINENTE" present returns the older rule's text, category and count. AC-10: 12 synthetic transactions stay in the older rule's category, `changed_count` does not include them, `held_back` names the older rule with 12; and a second case with nothing held back returns an empty `held_back`. AC-11: the corrected transaction stays `manual` in the chosen category after the held-back rule is created.
- UI: the correction, the dialog in both outcomes, the preview block updating as the text is shortened (with and without an older rule), the persistent held-back message with its exact pt-PT sentences and its absence when nothing is held back, the validation message, the manual mark — three engines.
- Accessibility: axe on the list with the dialog open and with the held-back message shown; dialog operated by keyboard; focus handling; preview changes and messages announced; the message can be closed by keyboard.

## Depends on

- SP-004: rule matching, assignments, the transaction list and the summary this spec changes.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: rule precedence is "the older rule wins" (lowest `sequence`), replacing "the longest text wins, then the most recent" and the working assumption for open point 1; the "Blocked by open requirement point 1" note is withdrawn. Behavior 0 added; Behavior 1 to 5 rewritten for the new precedence; the preview now returns a breakdown (`match_count`, `applies_count`, `held_back` with the text, category and count of each older rule) instead of one number; rule creation returns `held_back` and the interface shows a persistent held-back message in pt-PT. Criteria: S-003/AC-2, AC-3, AC-4 revised and AC-7 rewritten (copied again from the story); S-003/AC-10 and AC-11 added — the spec now carries AC-1 to AC-11. Contracts: `RulePreview`, `HeldBack`, `Rule.sequence`, `Rule.decided_count` (was `match_count`), `RuleOutcome.held_back`. Tests extended accordingly. Why: the user decided open point 1 — what is already defined has priority — and the PO wrote the wording and the message. Design: [[0011-rule-precedence-the-oldest-rule-wins]], [[architecture]] revision 4. Tasks updated: T-018, T-019. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: the proposed rule text is the part of the description that names the place, without card or reference numbers (Behavior 1a), instead of the whole description. S-003/AC-2 is met as written ("pre-filled from the transaction's description"); no criterion changed. Why: in real exports almost every purchase carries a number, and accepting the proposal as it came would create a rule that never applies again. Task updated: T-018. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence, from 6 to 7, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.
