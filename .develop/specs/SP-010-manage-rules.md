---
id: SP-010
title: Manage rules
type: feature
status: pending          # pending | in progress | accepted
order: 10
wave: 7
depends_on: [SP-006, SP-008]
story: S-004
owners: [dev-backend, dev-frontend]
priority: 3
estimate: S
change:
version: 1
external:
date: 2026-12-26
---

# SP-010 Manage rules

## Goal

Marta sees every rule the product uses — the starting ones and her own — and can search, create, change and delete them; each change recategorizes the transactions that were not set by hand.

## Scope

Included: `GET /rules`, `PATCH /rules/{id}`, `DELETE /rules/{id}`; the screen "Regras", including creating a rule directly (through `POST /rules` of SP-006).

Not included: rules on amount, date or account; wildcards; import or export of rules; who changed a rule and when.

## Behavior

Read [[architecture]] sections 1.3 (Rule, re-evaluation policy), 3.1 (no free text in an address), 3.2 (`Rule`, `RulePage`, `RuleChange`).

**1. List** — `GET /api/rules` with optional `category_id`, `limit`, `offset`; ordered by text. Each rule: text, direction, category id and name, origin (`starting` or `own`) and `match_count` — the number of transactions whose current category was decided by this rule. (A rule hidden behind a longer one therefore shows the transactions it actually decides, which is what the person can verify in the list.) There is no text parameter: search is done by the interface.

**2. Change** — `PATCH /api/rules/{id}` with any of `text`, `direction`, `category_id`; validation as in creation (SP-006). In one unit of work the rule is updated and every transaction that the rule matched before **or** matches now, and that is not set by hand, is evaluated again against all current rules. Answer: the rule and `changed_count` (transactions whose category changed). Unknown rule: `404`.

**3. Delete** — `DELETE /api/rules/{id}`: the rule is removed and every transaction it had categorized (source `rule` naming it; never those set by hand) is evaluated again against the remaining rules — to another rule's category, or to "Por categorizar" with source `default`. Answer: `changed_count`.

**4. Starting rules** behave exactly like the person's own: they can be changed and deleted.

**5. Screen "Regras"** (navigation entry).
- The interface loads all rules (page after page) and keeps them in memory. Controls: "Procurar" (text; filters the loaded list on rule text and category name, ignoring case and accents; the text is never put in the address or sent to the server) and "Categoria" (select).
- Table: Texto ("descrição contém …"), Aplica-se a ("Entradas", "Saídas", "Ambas"), Categoria, N.º de movimentos, actions "Alterar" and "Eliminar". Empty search: "Nenhuma regra corresponde à procura."
- "Nova regra" and "Alterar" use one form: Texto, Aplica-se a, Categoria; the line "Aplica-se a N movimentos existentes." from the preview request; validation message of SP-006 for fewer than 3 characters. After saving: "Regra guardada. N movimentos foram alterados."
- "Eliminar": confirmation "Eliminar a regra «texto»? Os movimentos que ela categorizou voltam a ser avaliados pelas outras regras." → "Regra eliminada. N movimentos foram alterados."

## Acceptance criteria

- **S-004/AC-7** — Given the product as delivered and after some corrections, When Marta opens the rules screen, Then she sees every rule — starting rules and her own alike — with its text, whether it applies to money in, money out or both, its category, and how many transactions it currently matches; she can search the list by text or category.
- **S-004/AC-8** — Given a rule, When Marta changes its text or its category, Then the transactions matched by the rule that were not set by hand are re-categorized, and she is told how many changed.
- **S-004/AC-9** — Given a rule, When Marta deletes it after confirming, Then the transactions it had categorized (not set by hand) are re-evaluated against the remaining rules and go to "Por categorizar" when none matches.
- **S-004/AC-10** — Given the rules screen, When Marta creates a rule directly (text, direction, category), Then it behaves exactly like one created from a correction.
- **SP-010/TC-1** — Given a transaction set by hand that a rule matches, When that rule is changed or deleted, Then the transaction's category and source do not change.

## Contracts and data

- Adds `listRules`, `changeRule`, `deleteRule`, `RulePage`, `RuleChange`. No `q` parameter (architecture §3.2, F4).
- Writes `rules`, `category_assignments`.

## Tasks

- [[T-026-rule-list-change-and-delete-with-re-evaluation]] — dev-backend
- [[T-027-rules-screen]] — dev-frontend

## Tests

- Unit: re-evaluation after change (matched before or now) and after deletion (falls to the next rule or to uncategorized).
- Business: AC-7 to AC-10 and TC-1 through the API; AC-10 by comparing a rule created here with one created from a correction on the same synthetic data.
- UI: search by text and by category, create, change, delete — three engines; the address never contains the search text.
- Accessibility: axe on the screen, form and dialog; keyboard only.

## Depends on

- SP-006: rule creation, preview and the re-evaluation policy.
- SP-008: the categories screen and category changes — the rule form must offer categories the person created or renamed, and the two screens share the management area of the navigation.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->
