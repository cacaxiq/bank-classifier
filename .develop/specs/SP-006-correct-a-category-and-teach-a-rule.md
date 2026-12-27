---
id: SP-006
title: Correct a category and teach a rule
type: feature
status: accepted
order: 5
wave: 5
depends_on: [SP-004]
story: S-003
owners: [dev-backend, dev-frontend]
priority: 1
estimate: L
change: C-007
version: 7
external:
date: 2026-12-26
---

# SP-006 Correct a category and teach a rule

## Goal

Marta changes the category of a transaction in the list, the totals follow at once, and the product offers a rule built from the description; confirmed, the rule recategorizes the other matching transactions that no older rule decides, and applies to future imports. An older rule always wins: when it holds the new rule back, Marta is told so before and after confirming, and what to do about it. A category chosen by hand is never changed by a rule. From the summary she reaches the movements still without a category, which today are half of them and two thirds of the spending.

## Scope

Included: `PUT /transactions/{id}/category`, `POST /rules/preview`, `POST /rules`; the re-evaluation policy; the preview breakdown and the held-back message; the category control in "Movimentos", the rule proposal dialog and the "set by hand" mark; the list of what is still uncategorized, reached from the summary; the kind of each category line and the dates covered, in the summary itself.

Not included: listing, editing and deleting rules (SP-010); managing categories (SP-008); rules on amount, date or account; splitting a transaction; other filters of the list (SP-011 account, SP-012 the rest).

Open requirement point 1 is **resolved** (user decision, 2026-12-27 — see "Revisions" and [[plan]]): the older rule wins. This spec is no longer blocked.

## Behavior

Read [[architecture]] sections 1.3 (Categorization: rule, rule matching, re-evaluation policy), 3.2 (`Correction`, `RulePreview`, `HeldBack`, `RuleInput`, `RuleOutcome`), ADR [[0011-rule-precedence-the-oldest-rule-wins]] and [[prd]] assumption A4.

**0. Precedence — the older rule wins.** Matching is the one of SP-004 Behavior 1: among the rules that match a transaction, the **oldest** decides — the one with the lowest `sequence` — whatever the length of the texts. A rule created here is the newest rule of the owner: every rule that already exists, starting rules included, is older and wins over it. A rule held back by an older one is still created and kept; it starts to apply when the older rule is changed so that it no longer matches, or is deleted (SP-010).

**1. Correcting** — `PUT /api/transactions/{id}/category` `{category_id}`. The transaction's assignment becomes that category with source `manual` and no rule. Unknown transaction or category: `404 not_found`. Answer: the transaction and, except when the category is "Por categorizar", a `rule_proposal`: `text` = the **rule text** of its description (Behavior 1a); `direction` = the transaction's own direction (`in` or `out`); `preview` = the result of Behavior 2 for that text and direction. The corrected transaction is now set by hand, so it is never among the transactions the preview counts ("other" transactions). Choosing the category it already has still marks it `manual`.

**1a. Rule text of a description** (pure function in `core`, also used by SP-009). Real descriptions carry a card number, a reference or a date that changes from one purchase to the next ("COMPRA 4821 GINASIO FITUP PORTO"); a rule with the whole text would match only itself. In this order:
1. the first number with four or more digits ends the name of the operation: only what comes after it is considered; without such a number, the whole description is;
2. split what remains at every sequence of digits and remove punctuation and spaces at both ends of each piece;
3. the result is the **first** piece with three or more letters. When that piece has only three letters, or there is none, the result is the whole description.

"PAG SERV 20151 / 123 456 VODAFONE" → "VODAFONE"; "COMPRA 4821 LIDL 123 PORTO" → "LIDL"; "COMPRA 4821 BAR 12" → itself, because "BAR" alone would also catch "BARBEARIA". *(Version 6.)* On the owner's real files this asks for 11, 48 and 87 corrections to bring what is uncategorized to 25%, 10% and 0%, against 10, 44 and 83 before: accepted, because a rule that catches too much costs more than one more correction. Known limit: "PAG SERV 12 VODAFONE" still gives "PAG SERV"; the examples in the dialog show it.

A result of more than 100 characters, the limit of a rule, is cut at 100 and trimmed. When the normalized result has fewer than 3 characters it is proposed all the same, `preview` is then all zeros with `held_back` empty, and the dialog asks for a longer text (Behavior 6).

The result is always found, unbroken, in the description, so the rule always matches the transaction it came from. Examples: "COMPRA 4821 GINASIO FITUP PORTO" → "GINASIO FITUP PORTO"; "PAG BXVAL- 0000 VIAVERDE" → "VIAVERDE"; "CAFE CENTRAL" → "CAFE CENTRAL"; "12345" → "12345". It is a proposal: the person edits it before confirming. Checked on real rows whose description repeats with other numbers: the whole description matches all the others of its set for 55% of the rows, the rule text for 100%.

*Since cycle 10 (version of the text for short numbers and for groups):*
- **Which part is the name.** With a number of four digits or more, what is before it is the operation and the first name after it is proposed: `COMPRA 1234 FNAC 3 COIMBRA` gives `FNAC`. With only shorter numbers, the beginning is the name (`CAFE 12 LISBOA` gives `CAFE`), unless it is found in more than a quarter of the other places, or begins the description of any other place before a long number, or the name after the number has only three letters and another place begins in the same way: then it is an operation, and what follows is the name (`COMPRA 77 LOJA AZUL` gives `LOJA AZUL`).
- **What follows the name**, a city or a payment method, is never preferred to it, even when it takes fewer movements today: the rule would take the shops of that city that come later.
- **From a group**, the text must also be in every movement of the group. How many others it takes decides only whether the whole description, where the list above proposes it, is better than the name; when nothing but an operation is common to all, the whole description is proposed and the screen says how many stay out.
- **Limits, accepted:** with no other place in the store nothing tells an operation from a shop, and the longer part is proposed; a shop of three letters or fewer is never proposed alone, from a group either (`BAR` would take `BARBEARIA`): it goes with the words that follow it when all the group has them (`GAP 3 COIMBRA`), otherwise the whole description is proposed, and the screen says what stays out; an operation found in few other places is taken for the name, and a shop that appears with long and with short numbers can give the city. The dialog always shows what the rule takes, and the text can be changed there.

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

**4a. Since version 6.** Preview answers (in the proposal and in `POST /api/rules/preview`) carry `examples`: up to five distinct descriptions that would change, `description` and `count`, the most numerous first, then alphabetical. The preview accepts an optional `category_id`. A rule to "Por categorizar", or whose text has no letter and no digit, is refused as `validation_failed`.

**5. Set by hand.** An assignment with source `manual` is never touched by creating, changing or re-applying any rule. This includes the transaction Marta has just corrected when the rule she then confirms is held back by an older rule that matches that transaction: it keeps the category she chose and stays `manual` (S-003/AC-11).

**6. Interface — "Movimentos".**
- Each row's category is a select listing all categories, grouped under "Despesas", "Receitas", "Transferências internas" and "Por categorizar", with an accessible name that includes the transaction's description. Changing it saves at once; the row shows the new category, and the list and the summary are fetched again. While it is saved the select is busy. When it cannot be saved, the row goes back to the category it had and a message of kind *danger* appears above the list; no dialog opens.
- A row whose source is `manual` shows the text mark "Definida manualmente" (text or an icon with that accessible name — never colour alone).
- After a successful change the dialog "Criar uma regra?" opens — except when the chosen category is "Por categorizar", which proposes no rule. It shows "Movimento corrigido" with the description of that movement, then the sentence "Aplicar esta categoria a todos os movimentos cuja descrição contém:", a text field pre-filled with the proposal and editable, the choice "Aplica-se a" — "Entradas", "Saídas", "Ambas" — pre-set to the transaction's direction, the **preview block**, and the buttons "Criar regra" and "Não criar regra".
- Preview block, refreshed (preview request, shortly after typing stops) whenever text or direction changes, in a region that announces its changes:
  - "Esta regra corresponde a N outros movimentos existentes." (`match_count`)
  - "A passam para a categoria «Categoria»." (`applies_count`, with the category Marta chose), and under it **which**: up to five of their descriptions (`examples`), the most repeated first, with "K movimentos" beside a repeated one, then "E mais M." for the rest
  - only when `held_back` is not empty: "H não mudam, porque uma regra mais antiga já os decide:" (H = the sum) followed by a list with one item per older rule — "«texto» → Categoria: K movimentos" — and the sentence "Uma regra mais antiga tem sempre prioridade."
- "Criar regra": on success the dialog closes, the list and summary reload and a message is announced and **stays on screen until Marta closes it** (it is not a message that disappears by itself):
  - nothing held back: "Regra criada. N movimentos foram alterados." (`changed_count`) — and nothing else;
  - nothing changed and nothing held back: "Regra guardada. Vai aplicar-se aos próximos movimentos que importar."; nothing changed because of an older rule: "Regra guardada. Nenhum movimento mudou.", then the reason below;
  - something held back: "Regra criada. N movimentos foram alterados." followed, for each entry of `held_back`, by "K movimentos que correspondem não foram alterados, porque a regra mais antiga «texto» → Categoria já os decide." and then, once, "Uma regra mais antiga tem sempre prioridade. Se quiser mudar esses movimentos, corrija-os um a um na lista." (one movement: "Se quiser mudar esse movimento, corrija-o na lista."). SP-010, which delivers the screen "Regras", adds the other way out, with a link: change or delete the older rule.
- With fewer than 3 characters the rule is not created and the field shows "O texto da regra tem de ter pelo menos 3 caracteres."; with signs only, "O texto da regra tem de ter letras ou algarismos."
- "Não criar regra" (or closing the dialog): nothing else changes — only that one transaction was changed.
- When the rule cannot be created, the dialog stays open with what she typed and a message of kind *danger*.
- Focus moves into the dialog when it opens and back to the row's select when it closes; when that row is no longer in the list, to the heading of the list.
- Singular and plural forms ("1 movimento", "2 movimentos") come from the text catalogue; rule texts and category names are always rendered as text.

**7. What is still uncategorized.** The note of the summary "N movimentos ainda não têm categoria. Já contam nos totais." gains the link "Categorizar estes movimentos" ("Categorizar este movimento" for one), to `/movimentos?category_id=<id of the uncategorized category>`.
- With `category_id` in the address the list is asked with it (the parameter exists since SP-004), starting at its first page; the summary still covers everything. Above the table: "Só a categoria «nome»" and the link "Mostrar todos os movimentos", which removes the parameter. The number beside the heading is that of the filtered list. The focus goes to the heading of the list. It works for the id of any category; an unknown one gives an empty list.
- A movement that gets another category, by hand or by the rule just created, leaves the filtered list, because the same page is read again. When that page no longer exists, the last one is shown. So nothing is skipped by going on to the next page.
- Empty, for the uncategorized category: "Todos os movimentos têm categoria."; for another: "Não há movimentos nesta categoria." Both with "Mostrar todos os movimentos".

**8. The summary says what the screen needs.** `GET /reports/summary` gains:
- `category_kind` in each line of `income_by_category` and `spending_by_category`. The screen takes the kind and the id of the uncategorized line from there, and never compares names;
- `first_movement_date` and `last_movement_date`: the dates of the oldest and of the newest transaction in the scope of the summary, internal transfers included; both absent when there is none. They take the place of the extra readings of the list that the screen makes today to write "De … a …": a visit asks once for the list, once for the summary and once for the categories.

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
- **S-003/AC-10** — Given the rule "CONTINENTE" → Supermercado exists and decides 12 transactions that contain "CONTINENTE COMBUSTIVEL", When Marta confirms a new rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível, Then the rule is created, those 12 transactions stay in Supermercado, and a message in pt-PT tells her so: that 12 matching transactions were not changed because the older rule "CONTINENTE" → Supermercado already decides them, that an older rule always wins, and what she can do about it: correct those transactions one by one and, from the moment the rules list exists (SP-010), change or delete the older rule there. When no matching transaction is held back by an older rule, no such message is shown. *(Added 2026-12-27; revised the same day after QA.)*
- **S-003/AC-11** — Given Marta changed by hand the category of a transaction that an older rule matches, When the rule she then confirms is held back by that older rule (AC-10), Then the transaction she corrected keeps the category she chose and stays marked as set by hand. *(Added 2026-12-27.)*

- **SP-006/TC-1** — Given movements in "Por categorizar", When she presses "Categorizar estes movimentos", Then the list shows only those, as many as the note says; When one of them gets a category and a rule that takes two others is confirmed, Then the three leave the list and both numbers go down by three; When she presses "Mostrar todos os movimentos", Then every movement is there. No address holds text of a movement.
- **SP-006/TC-2** — Given any set of transactions, Then each line of the summary has the kind of its category, also after "Por categorizar" has another name in the store, and the two dates are those of the oldest and the newest transaction in scope; without transactions they are absent. Opening "Movimentos" sends one request for the list.
- **SP-006/TC-3** — Given an answer that fails, When a category is changed, Then the row shows the category it had, a message says that it was not saved, and no dialog opens; When creating the rule fails, Then the dialog keeps what she typed.
- **SP-006/TC-4** — Given a description of 300 letters and one that is "12", When each gets a category, Then the first proposal has 100 characters or fewer and matches its own description, and the second is refused by the dialog until the text has 3 characters.
- **SP-006/TC-5** — Given 20 000 transactions and 200 rules, When a category is corrected and a rule that matches 2 000 of them is created, Then each answer takes under 2 seconds (measured and reported, not a gate).

S-003/AC-6 is proved here for rule creation; SP-010 repeats the proof for changing and deleting a rule as its own technical criterion. The second half of S-003/AC-7 ("created in the opposite order") is proved here with two rules of the person; the first half also holds with a starting rule as the older one.

## Contracts and data

- `CategoryTotal.category_kind`; `Summary.first_movement_date` and `last_movement_date`.
- Adds `correctCategory`, `previewRule`, `createRule` and the schemas `Correction`, `RulePreview`, `HeldBack`, `RuleInput`, `Rule` (with `sequence` and `decided_count`), `RuleOutcome` (with `held_back`), `RuleDirection`; error code `rule_text_too_short`.
- Writes `category_assignments` (source `manual`, `rule`) and `rules` (origin `own`, `sequence` = highest of the owner + 1). The column `rules.sequence` exists since migration 0001 (SP-002); no migration here.

## Tasks

1. [[T-052-contract-of-corrections-and-rules]] — dev-backend
2. At the same time: [[T-018-correct-category-rule-preview-and-rule-creation]] — dev-backend · [[T-019-category-control-and-rule-proposal-dialog]] — dev-frontend · [[T-053-rule-proposal-dialog-and-held-back-message]] — dev-frontend
3. [[T-054-correction-and-rule-journey-end-to-end]] — dev-frontend

After T-052 the three tasks touch different files: `categorization` and its port in `importing/store.rs`; `TransactionsScreen` and `screens/transactions`; `screens/rules`. In `messages/pt-PT.ts`, the styles, the gallery and [[design-system]] each writes only its own block.

**Same cycle as [[SP-015-safe-updates-explained-refusals-and-home-screen]]**, which works in `platform`, in `core/importing` and in the home screen. Only `platform/logging.rs` and `platform/http.rs` could meet: T-052 finishes its lines there before T-044 starts.

## Tests

- Unit: precedence in the re-evaluation policy — manual untouched; an older matching rule keeps its transaction whatever the text lengths; the same two rules in the opposite order give the opposite result; preview breakdown (`match_count` = `applies_count` + held back; grouping by the oldest matching rule; ordered oldest first); sequence of a new rule; rule text (the examples of Behavior 1a; property: always contained in the normalized description) and direction.
- Business: one per criterion AC-1 to AC-11 through the API, with synthetic descriptions. AC-4 and AC-7 by importing a synthetic file after creating the rules, AC-7 in both creation orders and also for a transaction that already exists. AC-2: the preview for "CONTINENTE COMBUSTIVEL" with the older rule "CONTINENTE" present returns the older rule's text, category and count. AC-10: 12 synthetic transactions stay in the older rule's category, `changed_count` does not include them, `held_back` names the older rule with 12; and a second case with nothing held back returns an empty `held_back`. TC-1 (the filter and its count), TC-2, TC-4, TC-5. AC-11: the corrected transaction stays `manual` in the chosen category after the held-back rule is created.
- UI: the correction, the dialog in both outcomes, the preview block updating as the text is shortened (with and without an older rule), the persistent held-back message with its exact pt-PT sentences and its absence when nothing is held back, the validation message, the manual mark, TC-1, TC-3 — three engines.
- Accessibility: axe on the list with the dialog open and with the held-back message shown; dialog operated by keyboard; focus handling; preview changes and messages announced; the message can be closed by keyboard.

## Depends on

- SP-004: rule matching, assignments, the transaction list and the summary this spec changes.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: rule precedence is "the older rule wins" (lowest `sequence`), replacing "the longest text wins, then the most recent" and the working assumption for open point 1; the "Blocked by open requirement point 1" note is withdrawn. Behavior 0 added; Behavior 1 to 5 rewritten for the new precedence; the preview now returns a breakdown (`match_count`, `applies_count`, `held_back` with the text, category and count of each older rule) instead of one number; rule creation returns `held_back` and the interface shows a persistent held-back message in pt-PT. Criteria: S-003/AC-2, AC-3, AC-4 revised and AC-7 rewritten (copied again from the story); S-003/AC-10 and AC-11 added — the spec now carries AC-1 to AC-11. Contracts: `RulePreview`, `HeldBack`, `Rule.sequence`, `Rule.decided_count` (was `match_count`), `RuleOutcome.held_back`. Tests extended accordingly. Why: the user decided open point 1 — what is already defined has priority — and the PO wrote the wording and the message. Design: [[0011-rule-precedence-the-oldest-rule-wins]], [[architecture]] revision 4. Tasks updated: T-018, T-019. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: the proposed rule text is the part of the description that names the place, without card or reference numbers (Behavior 1a), instead of the whole description. S-003/AC-2 is met as written ("pre-filled from the transaction's description"); no criterion changed. Why: in real exports almost every purchase carries a number, and accepting the proposal as it came would create a rule that never applies again. Task updated: T-018. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence, from 6 to 7, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 5 — 2026-12-27.** What changed: comes right after SP-004 (order 5, was 7), in the same cycle as SP-015; it needs no migration, so it does not depend on it. Added: the way from the note of the summary to what is uncategorized (Behavior 7, TC-1); the kind of each line and the dates covered in the summary (Behavior 8, TC-2); what happens when saving fails (TC-3); the limits of the proposed text (1a, TC-4); a measure (TC-5). No story criterion changed. Contract first, then three tasks side by side; estimate from M to L. Why: with the owner's files 51% of the movements and 67% of the spending arrive uncategorized; QA finding 4 and the observation of security on repeated readings of the list, cycle 04; the note of T-014 on `category_kind`. Tasks: T-052, T-053, T-054 new; T-018, T-019 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed, after the checks of cycle 05: the dialog shows which movements a rule changes; no rule is proposed or accepted for "Por categorizar"; a rule text needs a letter or a digit; the proposed text is narrower (Behavior 1a); the messages say what the person can do today; S-003/AC-10 revised with the story. Why: a person understood how many movements would change, not which, and a wrong rule cannot be undone before SP-010. Decided by the team under the owner's autonomy grant.

- **Version 7 — 2026-12-27.** What changed: Behavior 1a, the proposed text for short numbers and for groups. Reason: QA of cycle 10, findings 1 and 2: a group could propose `COMPRA`, which takes nearly everything. No criterion of S-003 changes. Decided by the orchestrator as product owner, the exception for a common operation included.
