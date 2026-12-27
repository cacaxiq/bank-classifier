---
id: SP-010
title: Manage rules and undo what was taught
type: feature
status: in progress
order: 7
wave: 6
depends_on: [SP-006]
story: S-004
owners: [dev-backend, dev-frontend]
priority: 1
estimate: L
change: C-009
version: 6
external:
date: 2026-12-26
---

# SP-010 Manage rules and undo what was taught

## Goal

Nothing Marta teaches is final. She sees every rule, the starting ones and her own, from the oldest to the newest, which is the order in which they win, and can search, create, change and delete them. She can undo a rule in the message that says it was created, ask again for a rule she declined, and give a movement back to the rules. She starts with the descriptions that repeat most.

## Scope

Included: `GET /rules`, `PATCH /rules/{id}`, `DELETE /rules/{id}`; `rule_id` on `POST /rules/preview`; the screen "Regras", with creating a rule directly; "Anular regra" in the message of a rule just created; "Criar regra" on a movement set by hand; what choosing "Por categorizar" means; `order` on `GET /transactions`; invisible characters in rule texts.

Not included: managing categories (SP-008); rules on amount, date or account; wildcards; import or export of rules; who changed a rule and when; reordering rules; undoing a change or a deletion of a rule; undoing a correction (she chooses another category in the row).

## Behavior

Read [[architecture]] sections 1.3 (Rule, category assignment, re-evaluation policy), 3.1 (no free text in an address), 3.2 (`Rule`, `RulePage`, `RuleChange`, `RulePreview`, `RuleOutcome`, `listTransactions`), [[0011-rule-precedence-the-oldest-rule-wins]] and [[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]]. Everything of [[SP-006-correct-a-category-and-teach-a-rule]] holds, except what Behavior 8 replaces.

**0. Precedence** is the one of SP-004 and SP-006 and no other: among the rules that match a transaction the oldest decides (lowest `sequence`). **A rule keeps its age when it is edited**: changing its text, direction or category never changes its `sequence` or its creation time. Starting rules behave exactly like the person's own.

**1. List** — `GET /api/rules`, with optional `category_id`, `limit`, `offset`; ordered by `sequence`, oldest first. Each rule: text, direction, category id and name, origin (`starting` or `own`), `sequence` and `decided_count`: the transactions whose assignment has source `rule` naming it. Transactions set by hand, or decided by an older rule that also matches, are not counted. There is no text parameter: search is done by the interface.

**2. Preview of a change** — `POST /api/rules/preview` gains the optional `rule_id`: the candidate is evaluated in the place and at the age of that rule. Its own stored text is ignored; only rules with a lower `sequence` hold it back. `applies_count` is then what the changed rule would decide, including what it decides already, and `examples` are of those. Unknown rule: `404 not_found`. Without `rule_id` nothing changes.

**3. Change** — `PATCH /api/rules/{id}` with any of `text`, `direction`, `category_id`; validation as in creation, the refusal of "Por categorizar" included. In one unit of work the rule is updated, `sequence` untouched, and every transaction open to rules that the rule **decided before** or **matches now** is evaluated again against all current rules: the oldest that matches decides; none gives "Por categorizar" with source `default`. Answer: `RuleOutcome`, with `changed_count` and `held_back` as in SP-006 Behavior 3. Unknown rule: `404`.

**4. Delete** — `DELETE /api/rules/{id}`: in one unit of work, every transaction the rule had categorized (source `rule` naming it) is evaluated again against the remaining rules, and the rule is removed. Answer: `changed_count`. Unknown rule: `404`. Example: after deleting "CONTINENTE" → Supermercado, "COMPRA CONTINENTE COMBUSTIVEL MAIA" passes to the newer rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível. Log: `rule_changed`, `rule_deleted`, identifiers and counts only.

**5. Create directly** — `POST /api/rules` of SP-006, unchanged.

**6. Screen "Regras"**, at `/regras` (navigation entry).
- All rules are loaded, page after page, in the server's order, and kept in memory. Above the table: "As regras estão ordenadas da mais antiga para a mais recente. Quando várias regras correspondem ao mesmo movimento, aplica-se a mais antiga." Controls: "Procurar" (filters on rule text and category name, ignoring case and accents; never in the address, never sent) and "Categoria" (select). Filtering never changes the order.
- Table: Ordem (position in the whole list, 1 = the oldest; unchanged by filtering), Texto, Aplica-se a ("Entradas", "Saídas", "Ambas"), Categoria, N.º de movimentos (`decided_count`, header explained as "Movimentos que esta regra decide"), "Alterar" and "Eliminar". Empty search: "Nenhuma regra corresponde à procura."
- "Nova regra" and "Alterar" open one form: Texto, Aplica-se a, Categoria (every category but "Por categorizar"; empty at first for a new rule: "Escolha uma categoria."), and the preview block of SP-006 Behavior 6. On "Alterar" it is asked with `rule_id`, its second line reads "A ficam na categoria «Categoria».", and below it: "Os movimentos que deixarem de corresponder voltam a ser avaliados pelas outras regras." Validation and failure as in the dialog of SP-006.
- After saving: "Regra guardada. N movimentos foram alterados."; none, on a change: "Regra guardada. Nenhum movimento mudou."; on a new rule: the sentence of SP-006 for that case. When `held_back` is not empty the held-back message of SP-006 follows, ending in "Uma regra mais antiga tem sempre prioridade. Para que a nova regra se aplique a esses movimentos, altere ou elimine a regra mais antiga." ("esta regra" on a change). It stays until she closes it.
- "Eliminar": `ConfirmDialog` "Eliminar a regra «texto»? Os movimentos que ela categorizou voltam a ser avaliados pelas outras regras; aplica-se a mais antiga que corresponder." → "Regra eliminada. N movimentos foram alterados."
- A rule that is no longer there (`404`): "Esta regra já não existe.", and the list is read again.

**7. In "Movimentos": undo, and ask again.**
- The message of a rule just created gains the button **"Anular regra"**: it deletes that rule (Behavior 4), without another question. The message then reads "Regra anulada. N movimentos foram alterados. O movimento que corrigiu mantém a categoria que escolheu.", and the list and the summary are read again. The focus goes to the heading of the list. When it fails the message stays, with "Não foi possível anular a regra. Tente de novo."; a `404` counts as done, with 0. Only the last rule created can be undone here; the others, in "Regras".
- The held-back text of that message ends with "Ou altere ou elimine a regra mais antiga na lista de regras.", "lista de regras" being a link to `/regras`.
- A row marked "Definida manualmente" has the button **"Criar regra"** (accessible name "Criar regra a partir de «descrição»"). It sends the category the row already has, whose answer brings a new proposal (SP-006 Behavior 1), and opens the same dialog. No new operation.

**8. "Por categorizar" gives the movement back to the rules** ([[0017-choosing-por-categorizar-gives-the-movement-back-to-the-rules]]; replaces "source `manual`" of SP-006 Behavior 1 for this category only).
- `PUT /transactions/{id}/category` with the uncategorized category stores source `default`: no mark, no proposal. Nothing is evaluated at that moment; otherwise the rule she disagreed with would put its category back. Import and the change of an unrelated rule do not touch it.
- A rule created or changed later that matches it evaluates it in the normal way, and is counted in the preview.
- A movement that an earlier version left in "Por categorizar" with source `manual` is open to rules too: the policy protects a `manual` assignment only when it has a category. No migration. The interface never shows the mark, nor "Criar regra", on a movement without a category.

**9. Most repeated first** — `GET /api/transactions` gains `order`: `newest` (default, as today) or `most_repeated`. The transactions that fit the filters are put in sets with the same normalized rule text (SP-006 Behavior 1a) and the same direction; the largest set comes first, then by that text, then money out before money in; inside a set, newest first. `total_count`, `sum_cents` and the pages are as before. In "Movimentos", the list of what is uncategorized has the select "Ordenar por": "Mais repetidos primeiro" (chosen at first) and "Mais recentes primeiro". Changing it starts at the first page. Other lists do not have it.

**10. Invisible characters.** A rule text loses the invisible and direction characters that names lose (SP-015 Behavior 4) before it is counted, checked and stored; the proposal too. Control characters are still refused. `normalize` drops them as well, so a description with one inside still matches. A movement imported earlier keeps the comparison text it has; importing it again after deleting its import (SP-016) renews it.

## Acceptance criteria

Copied from [[S-004-manage-categories-and-rules]] and [[S-003-correct-a-category-and-teach-a-rule]].

- **S-004/AC-7** — Given the product as delivered and after some corrections, When Marta opens the rules screen, Then she sees every rule — starting rules and her own alike — with its text, whether it applies to money in, money out or both, its category, and how many transactions it currently **decides** — those whose category comes from this rule; transactions set by hand, or decided by an older rule that also matches, are not counted, so a rule entirely held back by an older one shows 0. The list is shown from the oldest rule to the newest, which is the order in which rules win ([[S-003-correct-a-category-and-teach-a-rule]] AC-7); she can search the list by text or category. *(Clarified 2026-12-27.)*
- **S-004/AC-8** — Given a rule, When Marta changes its text or its category, Then every transaction not set by hand that the rule decided before, or matches now, is re-evaluated against all rules — the oldest matching rule decides, and "Por categorizar" when none matches — and she is told how many changed. The rule keeps its age. When transactions it now matches stay with an older rule, she is told so as in [[S-003-correct-a-category-and-teach-a-rule]] AC-10. *(Clarified 2026-12-27.)*
- **S-004/AC-9** — Given a rule, When Marta deletes it after confirming, Then the transactions it had categorized (not set by hand) are re-evaluated against the remaining rules — the oldest that matches decides — and go to "Por categorizar" when none matches. Example: after deleting "CONTINENTE" → Supermercado, a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" passes to the newer rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível. *(Clarified 2026-12-27.)*
- **S-004/AC-10** — Given the rules screen, When Marta creates a rule directly (text, direction, category), Then it behaves exactly like one created from a correction: same validation, same precedence (it is the newest rule), same count shown before confirming and same message when an older rule holds it back ([[S-003-correct-a-category-and-teach-a-rule]] AC-2, AC-3, AC-7, AC-8, AC-10). *(Clarified 2026-12-27.)*
- **S-003/AC-12** — Given a transaction in any category, set by hand or not, When Marta chooses "Por categorizar" for it, Then it has no category and is not marked as set by hand; no rule takes it at that moment, and a rule created or changed afterwards that matches it gives it a category in the normal way (AC-3, AC-7). This is the one choice AC-6 does not protect: taking a category away is not choosing one. *(Version 3, 2026-12-27.)*
- **SP-010/TC-1** — Given a transaction set by hand that a rule matches, When that rule is changed or deleted, Then the transaction's category and source do not change.
- **SP-010/TC-2** — Given a rule, When its text, direction or category is changed, Then its `sequence` and its place in the list are the same as before, and a transaction that it and a newer rule both match is still decided by it.
- **SP-010/TC-3** — Given a rule just created that took three movements from "Por categorizar", When she presses "Anular regra", Then the rule is gone, the three are in "Por categorizar" again, the movement she corrected keeps its category, and a later import is not touched by that rule; When the request fails, Then the rule is there and the message says so.
- **SP-010/TC-4** — Given a rule she declined, or a page reloaded with the dialog open, When she presses "Criar regra" on that row, Then the dialog opens with the proposal and current numbers; rows not set by hand do not have the button.
- **SP-010/TC-5** — Given uncategorized movements of three places that occur 5, 3 and 1 times with different reference numbers, When she opens them from the summary, Then the five come first and the single one last, over more than one page too; When she chooses "Mais recentes primeiro", Then they go by date. With 20 000 transactions a page takes under 2 seconds (measured and reported).
- **SP-010/TC-6** — Given a rule text with U+200B inside, Then the rule is stored without it and matches a description without it, and one imported afterwards with it; a text that is only such characters is `rule_text_too_short`.

## Contracts and data

- Adds `listRules`, `changeRule`, `deleteRule`, `RulePage`, `RuleChange`; `rule_id` on `previewRule`; `order` (`newest`, `most_repeated`) on `listTransactions`. No new error code. No `q` parameter (architecture §3.2, F4).
- Writes `rules` (never `sequence` or `created_at`) and `category_assignments`. No migration, no new dependency.

## Tasks

1. [[T-058-contract-of-rules-and-of-the-list-order]] — dev-backend
2. At the same time: [[T-026-rule-list-change-and-delete-with-re-evaluation]] — dev-backend · [[T-060-most-repeated-first]] — dev-backend · [[T-027-rules-screen]] — dev-frontend · [[T-061-undo-ask-again-and-order-in-movements]] — dev-frontend
3. [[T-062-rules-journey-end-to-end]] — dev-frontend

**Same cycle as [[SP-016-import-history-and-delete-an-import]].** Who touches which file is in [[plan]], "Cycle 06".

## Tests

- Unit: re-evaluation after a change (decided before or matches now) and after a deletion; a changed rule keeps its sequence; preview with `rule_id` (older rules hold back, newer ones do not); the policy with `manual` and no category; order by repetition (ties, both directions); rule text and `normalize` with invisible characters.
- Business: one per criterion through the API. AC-7: order and `decided_count`, 0 for a rule entirely held back. AC-8: a change that matches what an older rule decides reports it in `held_back`; one that makes an older rule stop matching releases its transactions. AC-9 with the story's example. AC-10 by comparing a rule created directly with one created from a correction. AC-12: after leaving a category given by hand, and one given by a rule that still matches; then a later rule takes it. **The case of QA:** a wrong rule, the right one after it, held back; the wrong one deleted; the movements there are and the ones of the next import take the right category.
- Changed on purpose, because the criterion is new: `sp006_rules.rs` (the correction to "Por categorizar" is `manual`) and `correction.spec.ts` ("a later rule leaves it alone").
- UI, three engines: order kept while searching by text and by category; create, change, delete; TC-3 to TC-5; the link from "Movimentos"; no address contains the search text; thirty corrections by keyboard with the focus on the next movement after each. An engine that is not installed is reported as not verified.
- Accessibility: axe on the screen, form, messages and dialog; keyboard only; the undo announced.

## Depends on

- SP-006: rule creation, the preview, the held-back message, the re-evaluation policy and the list this spec extends.

It does not need SP-008: `GET /rules` is built here, and the form offers whatever categories exist. SP-008 proves that a category created or renamed shows in "Regras".

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: precedence reused from SP-006 version 2 — the oldest rule wins; the list is ordered oldest first (was: by text) and shows `decided_count` with its clarified meaning (was `match_count`); a rule keeps its age (`sequence`) when edited — new technical criterion SP-010/TC-2; change and direct creation return and show the held-back message; the preview accepts `rule_id` so that a change is previewed at the rule's own age; the delete example of the story added; the words "lista de regras" of SP-006's message become a link here; `GET /rules` is delivered by SP-008, whose delete confirmation needs it first. Criteria: S-004/AC-7, AC-8, AC-9, AC-10 copied again from the story as clarified. Why: user decision on open point 1 and the PO's confirmations R1 (a rule's count is what it decides; list oldest first). Design: [[0011-rule-precedence-the-oldest-rule-wins]], [[architecture]] revision 4. Tasks updated: T-026, T-027. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 10 to 11, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence (order 11, wave 8): the wave moves with SP-008 ([[plan]]). Dependencies and content are the same.

- **Version 5 — 2026-12-27.** What changed: comes next (order 7, wave 6; was 11, wave 8) and no longer depends on SP-008: `GET /rules` comes back here and SP-008 uses it. Added: undo of a rule just created (Behavior 7, TC-3), asking again for a declined rule (TC-4), "Por categorizar" gives the movement back to the rules (Behavior 8, S-003/AC-12), most repeated first (Behavior 9, TC-5), invisible characters in rule texts (Behavior 10, TC-6); the wording of a change that changes nothing and of a rule that is gone. Estimate from S to L. Why: a wrong rule wins over every later one and could not be undone, and the owner is waiting for this to correct the real movements (QA findings 1, 2, 6 and 7, observation of security, cycle 05). Tasks: T-058, T-060, T-061, T-062 new; T-026, T-027 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed, after the review and QA of cycle 06; where this differs from the behavior above, this wins:
  - After a correction that changed the list, "Seguinte" and "Anterior" go to its first page with one sentence saying why, so that no movement is skipped (SP-006 Behavior 7).
  - The rule-created message names the rule: "Regra «X» → C criada. N movimentos foram alterados." After a later correction without a rule it reads "Regra criada antes: «X» → C."
  - After "Anular regra": "… O movimento que corrigiu, «D», mantém a categoria que escolheu, «C». Se também estava errada, devolva-o a «Por categorizar».", with the button "Devolver o movimento".
  - Deleting a rule: "Não é possível desfazer a eliminação.", "Os movimentos com categoria escolhida à mão ficam como estão." and, for a rule that came with the product, "Esta regra veio com a aplicação: se a criar de novo, passa a contar como a mais recente." The number it decides is read when the dialog opens.
  - The preview of a change says how many movements leave the rule only when the new text is narrower or matches nothing; the general case needs `released_count` in `RulePreview` and goes to the next spec that touches rules (SP-008).
  Decided by the team under the owner's autonomy grant.
