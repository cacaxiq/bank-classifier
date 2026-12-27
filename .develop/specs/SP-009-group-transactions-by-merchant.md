---
id: SP-009
title: Group transactions by merchant or description
type: feature
status: pending          # pending | in progress | accepted
order: 14
wave: 8
depends_on: [SP-006]
story: S-006
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 6
external:
date: 2026-12-26
---

# SP-009 Group transactions by merchant or description

## Goal

Payments to the same place appear as one line — how many times, how much in total and on average — so Marta sees which places take most of her money, and can categorize a whole group through a rule.

## Scope

Included: the group calculation; `GET /reports/groups`; the `group_id` filter of `GET /transactions`; `top_spending_groups` in the summary; the screens "Grupos" and group detail; categorizing an uncategorized group through the rule proposal of SP-006.

Not included: merging or renaming groups by hand; recognising two differently written descriptions as one merchant; detecting recurring payments.

## Behavior

Read [[architecture]] sections 3.1 (nothing derived from a description in an address), 3.2 (`Group`, `GroupPage`), 5.2 and the note of [[S-006-group-transactions-by-merchant]].

**1. Group key** (pure function in `core`, calculated on read, never stored and never sent to the interface): the normalized description with every sequence of digits removed and spaces collapsed. "COMPRA 1234 PINGO DOCE GAIA", "COMPRA 9876 PINGO DOCE GAIA" and "Compra 5521 Pingo Doce Gaia" have the key `compra pingo doce gaia`. When nothing with a letter is left (a description that is only a reference number) the key is the normalized description itself, so such rows are not all put in one group.

**2. `GET /api/reports/groups`** — parameters `direction` (required: `out` or `in`), optional `from`, `to`, `account_id`, `limit`, `offset`. Over the transactions that fit, **excluding every transaction in a category of kind internal transfer**, one group per key:
- `group_id`: the id of the group's most recent transaction (ties by id) — opaque to the interface;
- `name`: the original description of that transaction with sequences of digits removed and spaces collapsed (case and accents kept; the whole description when nothing with a letter is left);
- `rule_text`: the rule text (SP-006 Behavior 1a) of that same transaction's description;
- `transaction_count`; `total_cents` (money out: minus the sum of the amounts; money in: the sum); `average_cents` = total divided by count, rounded half away from zero;
- `category_id` and `category_name` when all its transactions are in one category; absent otherwise (the interface shows "várias").
Ordered by total, largest first, then name. A description that occurs once is a group of one.

**3. `GET /api/transactions?group_id=<transaction id>`** — limits the list to the transactions whose group key equals that transaction's, combined with the other filters. Unknown id: `404 not_found`.

**4. Summary.** `top_spending_groups` now holds the 10 groups with the highest money-out total for the summary's period and account (same calculation as 2).

**5. Screen "Grupos"** (navigation entry).
- Filters: "Período" — "Um mês" (month field), "Intervalo de meses" (from, to) or "Tudo"; "Conta" — "Todas as contas" or one account; "Saídas" / "Entradas". Default: Tudo, all accounts, Saídas. The filters are in the screen address as months, an account id and an enumerated value.
- Table: Grupo (name), N.º de movimentos, Total, Média por movimento, Categoria (or "várias"); largest total first; paginated. Empty: "Não há movimentos neste período."
- A group name opens the detail screen (address carries `group_id` and the filters): heading with the group name, the figures, and the table Data, Descrição (full original text), Montante, Conta.
- When **all** transactions of a group are in "Por categorizar", its row and its detail offer "Escolher categoria": a select of categories and then the rule dialog of SP-006, with the text pre-filled with the group's `rule_text` and the direction pre-set from the Saídas/Entradas filter. Confirming creates the rule (which categorizes the group's transactions through the normal re-evaluation); declining changes nothing.

## Acceptance criteria

- **S-006/AC-1** — Given transactions "COMPRA 1234 PINGO DOCE GAIA" on 3 March for 20,00 €, "COMPRA 9876 PINGO DOCE GAIA" on 10 March for 35,50 € and "Compra 5521 Pingo Doce Gaia" on 17 March for 12,00 €, When Marta opens the groups view for March, Then they appear as one group with 3 transactions and a total of 67,50 €.
- **S-006/AC-2** — Given the groups view, When it is shown, Then each group shows a name taken from the common description, the number of transactions, the total, the average per transaction and the category (or "várias" when its transactions are in more than one), ordered by total from largest to smallest.
- **S-006/AC-3** — Given the groups view, When Marta chooses a period (one month, a range of months, or everything), an account and money out or money in, Then the groups and their figures reflect only the transactions that fit.
- **S-006/AC-4** — Given a group, When Marta opens it, Then she sees its transactions with date, full original description, amount and account.
- **S-006/AC-5** — Given transactions in internal-transfer categories, When the groups view is shown, Then they are not included.
- **S-006/AC-6** — Given a description that occurs only once in the period, When the groups view is shown, Then it appears as a group of 1 transaction.
- **S-006/AC-7** — Given a group whose transactions are in "Por categorizar", When Marta chooses a category for the group, Then the rule proposal of [[S-003-correct-a-category-and-teach-a-rule]] is opened pre-filled with the part of the group's description that names the place, without card or reference numbers, so that the rule matches the group's transactions. *(Revised 2026-12-27.)*
- **SP-009/TC-1** — Given any request of this spec and any screen address, Then no query parameter or path segment contains text derived from a description; the contract test fails on a free-text query parameter.

## Contracts and data

- Adds `listGroups`, `Group` (with `rule_text`), `GroupPage`; the `group_id` parameter of `listTransactions`; fills `Summary.top_spending_groups`.
- Reads `categorized_transactions` only.

## Tasks

- [[T-024-group-calculation-groups-api-and-group-filter]] — dev-backend
- [[T-025-groups-screen-detail-and-categorize-a-group]] — dev-frontend

## Tests

- Unit: group key (case, accents, digits, spaces, a description of digits only); totals, average rounding, single or mixed category.
- Business: AC-1 to AC-6 with synthetic transactions; the sum of a group's list equals its total; after an import is deleted (SP-016) its movements are in no group; TC-1.
- UI: filters, table, detail and AC-7 (dialog pre-filled with "PINGO DOCE GAIA" for the group "COMPRA PINGO DOCE GAIA", rule created, **all** the group's transactions now categorized) — three engines.
- Accessibility: axe on both screens; filters and table by keyboard.

## Depends on

- SP-006: the rule text function, the rule proposal dialog and rule creation that AC-7 opens; the transaction list and summary of SP-004 that this spec extends.

**Real files (assumption A1) — checked on 2026-12-27.** The definition is kept. On the checking account the groups are 38% as many as the rows (47% without removing digits) and 74% of the rows are in a group of two or more; on the card, 63% and 54%. The number a purchase carries (the card's last digits) disappears from the key, as intended. Dropping leading operation words or "CONTACTLESS" was tried and changes nothing on these files, so it is not done. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-006/AC-7 copied again as revised — the rule proposal opens with the group's `rule_text`, not its name; the key of a description without letters is defined. Why: the group's name has the card number removed from its middle, so a rule with that text matches only 27% of the real rows that are in a group of two or more; the rule text matches all of them. Tasks updated: T-024, T-025. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 9 to 10, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence (order 10, wave 7): the card comes first, and Excel last ([[plan]]). Dependencies and content are the same.

- **Version 5 — 2026-12-27.** What changed: order 12, wave 8; the groups after an import is deleted are tested here, because deletion now comes first (SP-016). "Most repeated first" for what is uncategorized is in SP-010 Behavior 9; the groups stay ordered by total. Task updated: T-024. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed: only the place in the sequence (order 14): SP-017 and SP-018 come first ([[plan]]). Wave, dependencies and content are the same.
