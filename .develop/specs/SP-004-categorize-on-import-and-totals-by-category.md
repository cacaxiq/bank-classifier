---
id: SP-004
title: Categorize on import and show transactions with totals by category
type: feature
status: pending          # pending | in progress | accepted
order: 4
wave: 4
depends_on: [SP-003]
story: S-001
owners: [dev-backend, dev-frontend]
priority: 1
estimate: M
change:
version: 4
external:
date: 2026-12-26
---

# SP-004 Categorize on import and show transactions with totals by category

## Goal

An imported file arrives categorized by the starting rules, and Marta sees her transactions and a summary — total per category, income, spending and the difference — that equals the file to the cent. This completes the first journey (S-001), offline.

## Scope

Included: rule matching with its precedence; assignment of a category to every imported transaction; `GET /transactions` (filters by account, period, category, direction, what it counts as); `GET /reports/summary` for everything imported; the screen "Movimentos" with the list and the summary; the measured performance test.

Not included: changing a category or creating rules (SP-006); groups — `top_spending_groups` in the summary stays an empty list until SP-009; the account filter in the interface and the labelling of internal transfers (SP-011); the monthly report (SP-012).

## Behavior

Read [[architecture]] sections 1.3 (Categorization, rule matching), 3.2 (`Transaction`, `TransactionPage`, `Summary`, `CategoryTotal`), 4.3, 5.2 and ADRs [[0006-figures-calculated-on-read]], [[0011-rule-precedence-the-oldest-rule-wins]].

**1. Rule matching** (pure domain service in `core`). A rule matches a transaction when the transaction's normalized description contains the rule's normalized text and the rule's direction is `both` or equals the transaction's direction. Among the matching rules the **oldest** decides — the one with the lowest `sequence` — whatever the length of the texts. Starting rules are the oldest, in the order of the starting list (SP-002); the service orders by `sequence`, never by creation time or by the order in which rules happen to be read. No match: the "Por categorizar" category.

**2. Assigning on import.** The handler of `TransactionsImported`, in the import's unit of work, loads the owner's rules once, oldest first, and gives each new transaction one assignment: source `rule` with the winning rule's id and category, or source `default` with "Por categorizar". Running it again gives the same result. With the starting rules of SP-002, "COMPRA CONTINENTE MATOSINHOS" (-45,10) goes to "Supermercado" and "TRF ORDENADO EMPRESA X" (1.500,00) to "Salário". Transactions imported before this spec keep their `default` assignment; no re-evaluation of old data is built here.

**3. `GET /api/transactions`.** Parameters, all optional: `account_id`, `from`, `to` (months, inclusive), `category_id`, `direction`, `fixed_commitment`, `counted_as`, `limit`, `offset`. `counted_as`: `income` = categories of kind income plus uncategorized money in; `spending` = categories of kind spending plus uncategorized money out; `counted` = both; `internal_transfer`. Order: movement date, newest first, then row number. Answer: the page, `total_count` and `sum_cents` — the sum of **all** matching transactions, not of the page. Each item: ids, account name, movement date, description, amount in cents, direction, category id, name and kind, assignment source. (`group_id` filter arrives with SP-009.)

**4. `GET /api/reports/summary`** (optional `from`, `to`, `account_id`; without a period it covers everything). Calculated on read from `categorized_transactions`, never stored, exactly as architecture §5.2:
- total of an income category = sum of its amounts; total of a spending category = minus the sum of its amounts (a refund reduces it);
- internal-transfer transactions count on neither side; their count, money in and money out are reported apart;
- uncategorized transactions count by sign and are reported apart too (count, in, out) and as a line "Por categorizar" on each side that has any;
- income = income categories + uncategorized in; spending = spending categories + uncategorized out; balance = income − spending = the sum of the amounts of all transactions that are not internal transfers;
- each category line has its share of its side in basis points, rounded by largest remainder so a side adds up to exactly 10 000 (a side with total zero has no shares);
- fixed commitments = total of spending categories marked so; other spending = spending − fixed commitments; their share of income is absent when income is zero;
- categories with no transaction in the period are not listed; lines are ordered by total, largest first.

**5. Screen "Movimentos"** (navigation entry; the home screen once transactions exist). In the result step of the import, "Ver movimentos" takes the place of "Ver contas" (SP-003 Behavior 9) as the main action; the result stays until she presses it, because it names the rows left out.
- Summary, above the list, under the heading "Resumo": two tables — "Despesas por categoria" and "Receitas por categoria" (Categoria, Total) — and three figures: "Total de receitas", "Total de despesas", "Saldo" (negative with a minus sign, never by colour alone).
- List under "Movimentos": table with Data (`dd/mm/aaaa`), Descrição (always rendered as text), Montante (`1 234,56 €`, right-aligned), Categoria; 50 per page with "Anterior" / "Seguinte" and "N movimentos".
- Empty state: "Ainda não há movimentos. Importe um ficheiro de extrato." with the action to import.

**6. Offline.** The complete first journey — start, create the account, upload, map, import, see list and summary — runs end to end with every request to a host other than the loopback address blocked and failing the test.

**7. Performance** (architecture §5, measured, not a gate): a synthetic file of 5 000 rows is imported and categorized in under 10 s; the summary and the first page of the list answer in under 2 s with 20 000 transactions over 24 months. The test reports the times in the delivery notes.

## Acceptance criteria

- **S-001/AC-4** — Given the starting rules delivered with the product, When a file is imported that contains the descriptions "COMPRA CONTINENTE MATOSINHOS" with amount `-45,10` and "TRF ORDENADO EMPRESA X" with amount `1.500,00`, Then the first is shown in a spending category ("Supermercado") and the second in an income category ("Salário").
- **S-001/AC-5** — Given an imported transaction whose description matches no rule, When the list is shown, Then it appears in the category "Por categorizar".
- **S-001/AC-6** — Given the import has finished, When Marta looks at the result, Then she sees the list of transactions (date as `dd/mm/aaaa`, description, amount as `1 234,56 €`, category) and a summary with the total per category, total income, total spending and their difference, and the sum of the category totals equals the sum of the amounts in the file to the cent.
- **S-001/AC-10** — Given the computer has no internet connection, When Marta performs all the steps above, Then everything works and the product makes no request to any external address.
- **SP-004/TC-1** — Given any set of transactions, Then `balance_cents` equals `sum_cents` of `/transactions?counted_as=counted`, each category total equals the `sum_cents` of the list filtered by that category (sign as §5.2), and the shares of each side add up to 10 000.
- **SP-004/TC-2** — Given two rules that match the same description, one text containing the other, When a file with that description is imported, Then the transaction has the category of the rule with the lower `sequence`; with the two sequences exchanged, the category of the other.
- **SP-004/TC-3** — Given a synthetic file with the structure and the operation wording of the real export and invented names, When it is imported with the starting rules, Then "COM.MAN.CONTA PACOTE", "IMPOSTO SELO" and "JUR DEVEDORES" are in "Comissões bancárias", "LEV ATM 0000 RUA INVENTADA" in "Levantamentos", "VIS PAGAMENTO CARTAO DE CREDITO" in "Pagamento do cartão de crédito", "TRF DE VENCIMENTO" (money in) in "Salário", "PAG BXVAL- 0000 VIAVERDE" in "Transportes e combustível", and "TRF P/ NOME INVENTADO", "TRF MB WAY P/ NOME INVENTADO" and "COMPRA 0000 LOJA INVENTADA" in "Por categorizar".

## Contracts and data

- Adds `listTransactions`, `getSummary` and the schemas `Transaction`, `TransactionPage`, `Summary`, `CategoryTotal`, `Direction`, `AssignmentSource`, `Month`.
- Reads `categorized_transactions`; writes `category_assignments` (source `rule`).

## Tasks

- [[T-012-rule-matching-and-category-assignment-on-import]] — dev-backend
- [[T-013-transactions-list-summary-and-performance-test]] — dev-backend
- [[T-014-transactions-screen-with-summary-and-offline-journey]] — dev-frontend

## Tests

- Unit: rule matching — containment ignoring case and accents, direction, the oldest wins whether its text is the shorter or the longer, the result does not depend on the order in which the rules are given, no match; summary calculations including refunds, internal transfers, uncategorized by sign; largest-remainder rounding.
- Business: AC-4, AC-5, AC-6 (a synthetic file whose amounts are summed by the test and compared with the summary to the cent), TC-1 (property-style, several generated sets), TC-2 (rules written directly to the store of the test), TC-3.
- UI: AC-6 as seen; AC-10 — the whole of journey J1 with the network blocked, in three engines.
- Accessibility: axe on "Movimentos"; tables with captions; pagination by keyboard.
- Performance: Behavior 7.

## Depends on

- SP-003: imported transactions and the `TransactionsImported` event.

**Real files (assumption A1) — checked on 2026-12-27.** With the starting list of SP-002 version 3, about half of the rows of the real exports arrive categorized (49% checking account, 54% credit card; the first list gave 14% and 9%). The rest is in "Por categorizar" by design and is what SP-006 and SP-009 are for. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: rule matching takes the **oldest** matching rule (lowest `sequence`) instead of the longest text and then the most recent; starting rules apply in the order of the starting list; new technical criterion SP-004/TC-2; unit tests changed accordingly. No story criterion changed. Why: user decision on open point 1 — what is already defined has priority. Design: [[0011-rule-precedence-the-oldest-rule-wins]], [[architecture]] revision 4. Task updated: T-012. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: SP-004/TC-3 added, with the wording of real exports and invented names; the note on real files now gives the measured coverage. Rule matching, figures and screens are unchanged. Why: the starting rules changed (SP-002 version 3). Task updated: T-012. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: Behavior 5 says how the person gets from the result of an import to the list ("shown after an import" could be read as leaving the result, with the rows left out, unseen). `TransactionLookup` is created here, by its first user. No criterion changed. Tasks updated: T-012, T-014.
