---
id: SP-009
title: Group transactions by merchant or description
type: feature
status: in progress
order: 20
wave: 14
depends_on: [SP-006, SP-012]
story: S-006
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change: C-022
version: 10
external:
date: 2026-12-26
---

# SP-009 Group transactions by merchant or description

## Goal

Payments to the same place appear as one line — how many times, how much in total and on average — so Marta sees which places take most of her money, and can categorize a whole group through a rule.

## Scope

Included: `GET /reports/groups`; the screens "Grupos" and group detail; categorizing an uncategorized group through the rule proposal of SP-006.

Not included: merging or renaming groups by hand; recognising two differently written descriptions as one merchant; detecting recurring payments.

## Behavior

Read [[architecture]] sections 3.1 (nothing derived from a description in an address), 3.2 (`Group`, `GroupPage`), 5.2 and the note of [[S-006-group-transactions-by-merchant]].

**1. Group key, `group_id` in `GET /transactions` and `top_spending_groups`** — built by [[SP-012-monthly-report]] (Behavior 2). The key changes here in one case, for "Relatório" too:

**1a. When a number is all that says who was paid.** "MBWAY ‹A›" and "MBWAY ‹B›", where ‹A› and ‹B› are two mobile numbers, are two people, and are today one place, "MBWAY" (board 60).
- *Kept in the key and in the name:* a Portuguese mobile number (nine digits together that begin with 91, 92, 93 or 96, also right after `351`, `+351` or `00351`, which are kept as well), or the entity of a payment of services (five digits, then `/` or spaces, then nine digits: the five are kept; the nine, and the `/` or spaces before them, are not. So the two ways of writing it are one place).
- *Only when no name follows it:* after the number there is no piece without digits with three letters or more, as in the rule text of SP-006 Behavior 1a. So "COMPRA 1234 PINGO DOCE GAIA" and "TRF MBWAY ‹A› JOANA" do not change.
- In every other case the key also leaves out pieces that have neither letters nor digits after the digits are gone: "COMPRA 05/03 ZARA" and "COMPRA ZARA" are one place.
- `rule_text` of such a group is the description from after the last digit before the number kept, or from its beginning, to the end of that number: "MBWAY ‹A›", "PAG SERV 12345". A rule with it takes all the transactions of the group.
- Accepted: a shop whose name is followed by a reference of nine digits that begins like a mobile number becomes several places. How many places the owner's files have before and after is reported, as counts only.

**2. `GET /api/reports/groups`** — parameters `direction` (required: `out` or `in`), optional `from`, `to`, `account_id`, `limit`, `offset`. Over the transactions that fit, **excluding every transaction in a category of kind internal transfer**, one group per key:
- `group_id`: the id of the group's most recent transaction (ties by id) — opaque to the interface;
- `name`: the original description of that transaction with sequences of digits removed and spaces collapsed (case and accents kept; the whole description when nothing with a letter is left);
- `rule_text` (new in `Group`, here and in `top_spending_groups`): the text that SP-006 Behavior 1a proposes for a **group** (since cycle 10: a name that is in every transaction of the group, not only in the most recent), or the one of Behavior 1a here;
- `transaction_count`; `total_cents` (money out: minus the sum of the amounts; money in: the sum); `average_cents` = total divided by count, rounded half away from zero;
- `category_id` and `category_name` when all its transactions are in one category; absent otherwise (the interface shows "várias").
Ordered by total, largest first, then name. A description that occurs once is a group of one.

**3. and 4.** Moved to SP-012, with the key.

**5. Screen "Grupos"** (navigation entry).
- Filters: "Período" — "Um mês", "Intervalo de meses" (from, to) or "Tudo"; months are chosen from lists, as in "Evolução"; "Conta" — "Todas as contas" or one account; "Saídas" / "Entradas". Default: Tudo, all accounts, Saídas. The filters are in the screen address as months, an account id and an enumerated value.
- Table: Grupo (name), N.º de movimentos, Total, Média por movimento, Categoria (or "várias"); largest total first; paginated. Empty: "Não há movimentos neste período."
- A group name opens the detail screen (address carries `group_id` and the filters): heading with the group name, the figures, and the table Data, Descrição (full original text), Montante, Conta.
- When **all** transactions of a group are in "Por categorizar", its row and its detail offer "Escolher categoria" (when only some are, the detail offers it, and says how many have none); before and after creating the rule the screen says how many movements of the group stay out and how many of others it takes (`group_left_out_count`, QA of cycle 10, finding 1). It is a select of categories and then the rule dialog of SP-006, with the text pre-filled with the group's `rule_text` and the direction pre-set from the Saídas/Entradas filter. Confirming creates the rule (which categorizes the group's transactions through the normal re-evaluation); declining changes nothing. Afterwards the message is the one of SP-006 and SP-010, with what an older rule holds back and "Anular regra", and the list is read again; the focus goes to the name of the group, or to the heading when the group is no longer on the page. No movement was corrected here, so the sentence about the movement corrected is not said.
- A `group_id` whose movement was deleted meanwhile: as in "Movimentos" (SP-012 Behavior 7), said to be gone, with the way back to "Grupos".

## Acceptance criteria

- **S-006/AC-1** — Given transactions "COMPRA 1234 PINGO DOCE GAIA" on 3 March for 20,00 €, "COMPRA 9876 PINGO DOCE GAIA" on 10 March for 35,50 € and "Compra 5521 Pingo Doce Gaia" on 17 March for 12,00 €, When Marta opens the groups view for March, Then they appear as one group with 3 transactions and a total of 67,50 €.
- **S-006/AC-2** — Given the groups view, When it is shown, Then each group shows a name taken from the common description, the number of transactions, the total, the average per transaction and the category (or "várias" when its transactions are in more than one), ordered by total from largest to smallest.
- **S-006/AC-3** — Given the groups view, When Marta chooses a period (one month, a range of months, or everything), an account and money out or money in, Then the groups and their figures reflect only the transactions that fit.
- **S-006/AC-4** — Given a group, When Marta opens it, Then she sees its transactions with date, full original description, amount and account.
- **S-006/AC-5** — Given transactions in internal-transfer categories, When the groups view is shown, Then they are not included.
- **S-006/AC-6** — Given a description that occurs only once in the period, When the groups view is shown, Then it appears as a group of 1 transaction.
- **S-006/AC-7** — Given a group whose transactions are in "Por categorizar", When Marta chooses a category for the group, Then the rule proposal of [[S-003-correct-a-category-and-teach-a-rule]] is opened pre-filled with the part of the group's description that names the place, without card or reference numbers, so that the rule matches the group's transactions. *(Revised 2026-12-27.)*
- **SP-009/TC-1** — Given any request of this spec and any screen address, Then no query parameter or path segment contains text derived from a description; the contract test fails on a free-text query parameter.
- **SP-009/TC-2** — Given "MBWAY ‹A›" twice, "MBWAY ‹B›" once and payments of services to two entities, one of them with two references, When the groups and "Relatório" are shown, Then there are four places, with 2, 1, 2 and 1 transactions, each figure equal to its list; When a rule is created from each group, Then it takes all the transactions of its group and none of another.
- **SP-009/TC-3** — Given 20 000 transactions over 24 months in two accounts, When the groups are asked with everything, in each direction, Then the answer comes in under 2 seconds (measured and reported).

## Contracts and data

- Written by [[T-086-contract-of-cycle-10]] (SP-021), before this spec starts: `listGroups`, `GroupPage`; `rule_text`, `average_cents`, `category_id` and `category_name` in `Group`.
- Reads `categorized_transactions` only.

## Tasks

At the same time, after T-086: [[T-024-group-calculation-groups-api-and-group-filter]] — dev-backend, after T-087 · [[T-025-groups-screen-detail-and-categorize-a-group]] — dev-frontend

## Tests

- Unit: group key (case, accents, digits, spaces, a description of digits only; Behavior 1a at its limits: 8, 9 and 10 digits, each beginning, a name before and after); totals, average rounding, single or mixed category.
- Business: AC-1 to AC-6 with synthetic transactions; the sum of a group's list equals its total; after an import is deleted (SP-016) its movements are in no group; TC-1; TC-2; TC-3.
- UI: filters, table, detail and AC-7 (dialog pre-filled with "PINGO DOCE GAIA" for the group "COMPRA PINGO DOCE GAIA", rule created, **all** the group's transactions now categorized, then "Anular regra") — three engines, on Linux and on the machines of [[SP-017-a-program-the-owner-can-open]].
- Accessibility: axe on both screens, light and dark, 1280 and 320 px; filters and table by keyboard.

## Depends on

- SP-006: the rule text function, the rule proposal dialog and rule creation that AC-7 opens.
- SP-012: the group key, the `group_id` filter, and the list of a group in "Movimentos".

**Real files (assumption A1) — checked on 2026-12-27.** The definition is kept. On the checking account the groups are 38% as many as the rows (47% without removing digits) and 74% of the rows are in a group of two or more; on the card, 63% and 54%. The number a purchase carries (the card's last digits) disappears from the key, as intended. Dropping leading operation words or "CONTACTLESS" was tried and changes nothing on these files, so it is not done. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: S-006/AC-7 copied again as revised — the rule proposal opens with the group's `rule_text`, not its name; the key of a description without letters is defined. Why: the group's name has the card number removed from its middle, so a rule with that text matches only 27% of the real rows that are in a group of two or more; the rule text matches all of them. Tasks updated: T-024, T-025. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 9 to 10, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: only the place in the sequence (order 10, wave 7): the card comes first, and Excel last ([[plan]]). Dependencies and content are the same.

- **Version 5 — 2026-12-27.** What changed: order 12, wave 8; the groups after an import is deleted are tested here, because deletion now comes first (SP-016). "Most repeated first" for what is uncategorized is in SP-010 Behavior 9; the groups stay ordered by total. Task updated: T-024. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed: only the place in the sequence (order 14): SP-017 and SP-018 come first ([[plan]]). Wave, dependencies and content are the same.

- **Version 7 — 2026-12-27.** What changed: order 17, wave 11, after the reports. The group key, `group_id` in the list and the ten largest groups are built by SP-012, which needs them; this spec keeps the screens, `GET /reports/groups` and categorizing a whole group, and all the criteria of S-006. Why: the owner asked for the reports first, and the list that starts with what repeats most (SP-010) already gives one rule for many movements. Tasks updated: T-024, T-025. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 8 — 2026-12-27.** What changed: order 19, wave 14 (cycle 10); Behavior 1a and TC-2: the number stays when it is all that says who was paid (board 60, suggestion 3 of the review in cycle 08). Why: "Onde gastou mais" could show several people as one place. The note of S-006 that defines a group is revised (story version 2); no criterion changed. The alternative, a list of operation words such as "MBWAY" whose number is kept, depends on the wording of each bank. Tasks updated: T-024, T-025. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 9 — 2026-12-27.** What changed: ready to build. Order 20; the contract is written by T-086, with that of the whole cycle, instead of by T-024; the two ways of writing a payment of services are one place; what is said after a rule is made from a group, and when the group is gone; TC-3, because PRD §6 asks it of every report screen; both themes and the systems where the tests run. No story criterion changed. Tasks updated: T-024, T-025. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 10 — 2026-12-27.** What changed: Behavior 2, the text proposed for a group, and Behavior 5, what the screen says of the movements that stay out. Reason: QA of cycle 10, findings 1 and 2, and the blocking finding of the review. No criterion of S-006 changes.
