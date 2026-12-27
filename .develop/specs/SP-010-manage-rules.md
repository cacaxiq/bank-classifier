---
id: SP-010
title: Manage rules
type: feature
status: pending          # pending | in progress | accepted
order: 11
wave: 8
depends_on: [SP-006, SP-008]
story: S-004
owners: [dev-backend, dev-frontend]
priority: 3
estimate: S
change:
version: 4
external:
date: 2026-12-26
---

# SP-010 Manage rules

## Goal

Marta sees every rule the product uses — the starting ones and her own — from the oldest to the newest, which is the order in which they win, and can search, create, change and delete them; each change recategorizes the transactions that were not set by hand, and she is told when an older rule holds a rule back.

## Scope

Included: the use of `GET /rules` (delivered by SP-008), `PATCH /rules/{id}`, `DELETE /rules/{id}`; `rule_id` on `POST /rules/preview`; the screen "Regras", including creating a rule directly (through `POST /rules` of SP-006) and the held-back message on create and change.

Not included: rules on amount, date or account; wildcards; import or export of rules; who changed a rule and when; changing a rule's age or reordering rules — the order is the creation order and nothing else.

## Behavior

Read [[architecture]] sections 1.3 (Rule, rule matching, re-evaluation policy), 3.1 (no free text in an address), 3.2 (`Rule`, `RulePage`, `RuleChange`, `RulePreview`, `RuleOutcome`) and ADR [[0011-rule-precedence-the-oldest-rule-wins]].

**0. Precedence** is the one of SP-004 and SP-006 and no other: among the rules that match a transaction the oldest decides (lowest `sequence`). **A rule keeps its age when it is edited**: changing its text, direction or category never changes its `sequence` or its creation time.

**1. List** — `GET /api/rules`, delivered by SP-008 and unchanged here, with optional `category_id`, `limit`, `offset`; ordered by `sequence`, **oldest first** — the order in which rules win; starting rules therefore come first, in the order of the starting list. Each rule: text, direction, category id and name, origin (`starting` or `own`), `sequence` and `decided_count` — the number of transactions whose current category **comes from this rule** (assignment source `rule` naming it). Transactions set by hand, or decided by an older rule that also matches, are not counted, so a rule entirely held back by an older one shows 0. There is no text parameter: search is done by the interface.

**2. Preview of a change** — `POST /api/rules/preview` of SP-006 gains the optional `rule_id`: the candidate text and direction are evaluated in the place and at the age of that rule (the rule's own stored text is ignored; rules with a lower `sequence` are the older ones, and a newer rule never holds it back). Unknown rule: `404 not_found`. Without `rule_id` the behaviour is that of SP-006 (the candidate is the newest).

**3. Change** — `PATCH /api/rules/{id}` with any of `text`, `direction`, `category_id`; validation as in creation (SP-006). In one unit of work the rule is updated — `sequence` untouched — and every transaction not set by hand that the rule **decided before** or **matches now** is evaluated again against all current rules: the oldest matching rule decides, and "Por categorizar" with source `default` when none matches. Answer: the rule, `changed_count` (transactions whose category changed) and `held_back` — as in SP-006 Behavior 3: the transactions the rule now matches that an older rule decides, grouped by that older rule. Unknown rule: `404`.

**4. Delete** — `DELETE /api/rules/{id}`: the rule is removed and every transaction it had categorized (source `rule` naming it; never those set by hand) is evaluated again against the remaining rules — the oldest that matches decides — or goes to "Por categorizar" with source `default` when none matches. Example: after deleting "CONTINENTE" → Supermercado, a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" passes to the newer rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível. Answer: `changed_count`.

**5. Create directly** — the form of this screen calls `POST /api/rules` of SP-006 unchanged: same validation, the rule is the newest, same preview before confirming, same `held_back` afterwards.

**6. Starting rules** behave exactly like the person's own: they can be changed and deleted. They are the oldest rules, ordered among themselves by their position in the starting list (SP-002).

**7. Screen "Regras"** (navigation entry).
- The interface loads all rules (page after page), in the server's order, and keeps them in memory. Above the table: "As regras estão ordenadas da mais antiga para a mais recente. Quando várias regras correspondem ao mesmo movimento, aplica-se a mais antiga." Controls: "Procurar" (text; filters the loaded list on rule text and category name, ignoring case and accents; the text is never put in the address or sent to the server) and "Categoria" (select). Filtering never changes the order.
- Table: Ordem (the rule's position in the whole list, 1 = the oldest; unchanged by filtering), Texto ("descrição contém …"), Aplica-se a ("Entradas", "Saídas", "Ambas"), Categoria, N.º de movimentos (`decided_count`; column header explained as "Movimentos que esta regra decide"), actions "Alterar" and "Eliminar". There is no control to reorder. Empty search: "Nenhuma regra corresponde à procura."
- "Nova regra" and "Alterar" use one form: Texto, Aplica-se a, Categoria, and the **preview block of SP-006 Behavior 6** (match count, how many take the category, and the older rules that hold transactions back with their counts) from the preview request — with `rule_id` when changing; validation message of SP-006 for fewer than 3 characters.
- After saving: "Regra guardada. N movimentos foram alterados." When `held_back` is not empty the **held-back message of SP-006 Behavior 6** follows, in the same words, staying on screen until closed: for each older rule "K movimentos que correspondem não foram alterados, porque a regra mais antiga «texto» → Categoria já os decide.", then "Uma regra mais antiga tem sempre prioridade. Para que a nova regra se aplique a esses movimentos, altere ou elimine a regra mais antiga na lista de regras." — on "Alterar" the words "a nova regra" read "esta regra". When nothing is held back, no such message.
- This spec also adds to the held-back message shown in "Movimentos" (SP-006 version 6) the sentence "Ou altere ou elimine a regra mais antiga na lista de regras.", where "lista de regras" is a link to this screen.
- "Eliminar": confirmation "Eliminar a regra «texto»? Os movimentos que ela categorizou voltam a ser avaliados pelas outras regras; aplica-se a mais antiga que corresponder." → "Regra eliminada. N movimentos foram alterados."

## Acceptance criteria

Copied from [[S-004-manage-categories-and-rules]] as clarified on 2026-12-27.

- **S-004/AC-7** — Given the product as delivered and after some corrections, When Marta opens the rules screen, Then she sees every rule — starting rules and her own alike — with its text, whether it applies to money in, money out or both, its category, and how many transactions it currently **decides** — those whose category comes from this rule; transactions set by hand, or decided by an older rule that also matches, are not counted, so a rule entirely held back by an older one shows 0. The list is shown from the oldest rule to the newest, which is the order in which rules win ([[S-003-correct-a-category-and-teach-a-rule]] AC-7); she can search the list by text or category. *(Clarified 2026-12-27.)*
- **S-004/AC-8** — Given a rule, When Marta changes its text or its category, Then every transaction not set by hand that the rule decided before, or matches now, is re-evaluated against all rules — the oldest matching rule decides, and "Por categorizar" when none matches — and she is told how many changed. The rule keeps its age. When transactions it now matches stay with an older rule, she is told so as in [[S-003-correct-a-category-and-teach-a-rule]] AC-10. *(Clarified 2026-12-27.)*
- **S-004/AC-9** — Given a rule, When Marta deletes it after confirming, Then the transactions it had categorized (not set by hand) are re-evaluated against the remaining rules — the oldest that matches decides — and go to "Por categorizar" when none matches. Example: after deleting "CONTINENTE" → Supermercado, a transaction "COMPRA CONTINENTE COMBUSTIVEL MAIA" passes to the newer rule "CONTINENTE COMBUSTIVEL" → Transportes e combustível. *(Clarified 2026-12-27.)*
- **S-004/AC-10** — Given the rules screen, When Marta creates a rule directly (text, direction, category), Then it behaves exactly like one created from a correction: same validation, same precedence (it is the newest rule), same count shown before confirming and same message when an older rule holds it back ([[S-003-correct-a-category-and-teach-a-rule]] AC-2, AC-3, AC-7, AC-8, AC-10). *(Clarified 2026-12-27.)*
- **SP-010/TC-1** — Given a transaction set by hand that a rule matches, When that rule is changed or deleted, Then the transaction's category and source do not change.
- **SP-010/TC-2** — Given a rule, When its text, direction or category is changed, Then its `sequence` and its place in the list are the same as before, and a transaction that it and a newer rule both match is still decided by it.

## Contracts and data

- Uses `listRules` and `RulePage` of SP-008 (ordered by `sequence`). Adds `changeRule`, `deleteRule`, `RuleChange`; `rule_id` on `previewRule`; `changeRule` answers `RuleOutcome` with `held_back`. `Rule` carries `sequence` and `decided_count`. No `q` parameter (architecture §3.2, F4).
- Writes `rules` (never `sequence` or `created_at`), `category_assignments`.

## Tasks

- [[T-026-rule-list-change-and-delete-with-re-evaluation]] — dev-backend
- [[T-027-rules-screen]] — dev-frontend

## Tests

- Unit: re-evaluation after change (decided before or matches now; oldest matching rule decides) and after deletion (falls to the oldest remaining rule that matches, or to uncategorized); a changed rule keeps its sequence; preview with `rule_id` (older rules hold back, newer ones do not).
- Business: AC-7 to AC-10, TC-1 and TC-2 through the API. AC-7: order of the list (starting rules first in the order of the starting list, then own rules by creation) and `decided_count` — 0 for a rule entirely held back, manual transactions not counted. AC-8: a change that makes the rule match transactions an older rule decides returns them in `held_back` and leaves them where they are; a change that makes an older rule stop matching releases its transactions to the next oldest rule. AC-9 with the story's example. AC-10 by comparing a rule created here with one created from a correction on the same synthetic data, including the held-back case.
- UI: order shown and kept while searching by text and by category; create, change (held-back message shown and absent), delete — three engines; the address never contains the search text; the link from the message in "Movimentos" opens this screen.
- Accessibility: axe on the screen, form, message and dialog; keyboard only.

## Depends on

- SP-006: rule creation, the preview with its breakdown, the held-back message and the re-evaluation policy with "the older rule wins".
- SP-008: the rule list operation, the categories screen and category changes — the rule form must offer categories the person created or renamed, and the two screens share the management area of the navigation.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: precedence reused from SP-006 version 2 — the oldest rule wins; the list is ordered oldest first (was: by text) and shows `decided_count` with its clarified meaning (was `match_count`); a rule keeps its age (`sequence`) when edited — new technical criterion SP-010/TC-2; change and direct creation return and show the held-back message; the preview accepts `rule_id` so that a change is previewed at the rule's own age; the delete example of the story added; the words "lista de regras" of SP-006's message become a link here; `GET /rules` is delivered by SP-008, whose delete confirmation needs it first. Criteria: S-004/AC-7, AC-8, AC-9, AC-10 copied again from the story as clarified. Why: user decision on open point 1 and the PO's confirmations R1 (a rule's count is what it decides; list oldest first). Design: [[0011-rule-precedence-the-oldest-rule-wins]], [[architecture]] revision 4. Tasks updated: T-026, T-027. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 10 to 11, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence (order 11, wave 8): the wave moves with SP-008 ([[plan]]). Dependencies and content are the same.
