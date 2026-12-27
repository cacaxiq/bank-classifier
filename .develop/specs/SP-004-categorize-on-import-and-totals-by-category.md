---
id: SP-004
title: Categorize on import and show transactions with totals by category
type: feature
status: in progress
order: 4
wave: 4
depends_on: [SP-003]
story: S-001
owners: [dev-backend, dev-frontend]
priority: 1
estimate: L
change: C-006
version: 6
external:
date: 2026-12-26
---

# SP-004 Categorize on import and show transactions with totals by category

## Goal

An imported file arrives categorized by the starting rules, and Marta sees her transactions and a summary — total per category, income, spending and the difference — that equals the file to the cent. Two mistakes that would make those totals wrong, and that nothing can undo before SP-014, no longer get through in silence: the same movements imported twice, and a file whose purchases would enter as money in. This completes the first journey (S-001), offline.

## Scope

Included: rule matching with its precedence; assignment of a category to every imported transaction; `GET /transactions` (filters by account, period, category, direction, what it counts as); `GET /reports/summary` for everything imported; the screen "Movimentos" with the list and the summary; duplicates skipped by count; the confirmation of a file that is mostly money in; the import screen changed for both; the measured performance test.

Not included: remembering the mapping and the import history (SP-007); reading a card file with its sign inverted (SP-011); undoing an import (SP-014); changing a category or creating rules (SP-006); groups — `top_spending_groups` in the summary stays an empty list until SP-009; the account filter in the interface and the labelling of internal transfers (SP-011); the monthly report (SP-012).

## Behavior

Read [[architecture]] sections 1.3 (Import; Categorization, rule matching), 3.2 (`Transaction`, `TransactionPage`, `Summary`, `CategoryTotal`, `ImportPreview`, `StatementUpload`), 4.3, 5.2 and ADRs [[0006-figures-calculated-on-read]], [[0011-rule-precedence-the-oldest-rule-wins]], [[0012-duplicates-by-count-without-the-row-balance]], [[0016-a-file-that-is-mostly-money-in-is-confirmed]].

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

**5. Screen "Movimentos"** at `/movimentos` (navigation entry; `/` shows the same screen once an account has a movement, and the accounts or the first run until then). In the result step of the import, "Ver movimentos" takes the place of "Ver contas" (SP-003 Behavior 9) as the main action; the result stays until she presses it, because it names the rows left out.
- Summary, above the list, under the heading "Resumo": two tables — "Despesas por categoria" and "Receitas por categoria" (Categoria, Total) — and three figures: "Total de receitas", "Total de despesas", "Receitas menos despesas" (negative with a minus sign, never by colour alone) with the dates covered under it, "De 02/03/2026 a 30/03/2026" or "Em 05/03/2026". It is not called "Saldo": QA found it would be taken for the bank balance. When there are internal transfers, a note says how many movements are in neither total and why: "N movimentos não contam nos totais: são pagamentos do cartão ou dinheiro entre as suas contas. As compras com o cartão ainda não aparecem aqui."
- List under "Movimentos": table with Data (`dd/mm/aaaa`), Descrição (always rendered as text), Montante (`1 234,56 €`, right-aligned), Categoria; 50 per page with "Anterior" / "Seguinte" and "N movimentos".
- Empty state: "Ainda não há movimentos. Importe um ficheiro de extrato." with the action to import.

**6. Offline.** The complete first journey — start, create the account, upload, map, import, see list and summary — runs end to end with every request to a host other than the loopback address blocked and failing the test.

**7. Performance** (architecture §5, measured, not a gate): a synthetic file of 5 000 rows is imported and categorized in under 10 s; the summary and the first page of the list answer in under 2 s with 20 000 transactions over 24 months. The test reports the times in the delivery notes.

**8. Duplicates — compared by count.** Two rows are *equal* when they have the same movement date, the same amount in cents and the same description (the stored text, compared exactly), in the **same account**. For each set of equal rows among the readable rows of the file being imported:
- *m* = how many rows of the file are in the set;
- *n* = how many equal transactions the account already holds, from earlier imports, counted before this import adds anything;
- the first min(*m*, *n*) rows of the set, in file order, are **skipped**: not stored, counted in `skipped_count`; the remaining *m − n* rows (none when *n* ≥ *m*) are **added**.

So: on a first import *n* is 0 and rows equal to each other inside the file are all kept (two coffees stay two); the account holds one and the file has two → one skipped, one added; the account holds two and the file has three → one added; the account holds three and the file has two → none added; importing the same file a second time adds nothing. The judgement is a pure function — the rows of the file and, per set, the number *n* — and the lookup is one grouped count over the account's transactions within the date range of the file. The rows are compared as they are read: the description already without surrounding or repeated spaces. *n* counts what the account holds **now**: after an import is deleted (SP-014) its transactions no longer count. `added + skipped + rejected` equals the data rows read. A file whose readable rows are all skipped is a valid import with `added_count: 0`.

**The row balance is not used and not stored**, although the checking-account export has one ([[0012-duplicates-by-count-without-the-row-balance]]): counting already gives the right answer, the card export has no balance, and a balance depends on the order in which the bank lists the rows of a day, so using it could add a movement twice. The rows of a file are never assumed to be in date order.

The rows skipped get no transaction, no assignment and no place in the event. The rows are compared inside the import's unit of work, so two imports sent at the same moment cannot both add the same row.

**9. A file that is mostly money in is confirmed.** *Mostly money in* means: of the readable rows of the **whole file** whose amount is not zero, read with the mapping in use, more than half are money in. It is one pure function over the rows as read, whatever the type of the account.
- The preview returns `mostly_money_in` (true or false) whenever it returns `interpreted_rows`.
- `POST /imports` of such a file without the form part `money_in_confirmed` equal to `true` is refused with `409 money_in_unconfirmed`, after the check for `no_readable_rows` and before anything is stored. With it, the file is imported as read. For any other file the part is ignored; a value other than `true` or `false` is `422 validation_failed`.
- It catches the card export (purchases positive) and a "Débito" column chosen alone. It never inverts a sign: reading a card file is SP-011, which keeps this check for the amounts after its own choice of sign.

**10. Screen "Importar", what changes.** Layout and copy: [[flows]], "Import".
- *Colunas*: "Como vai ser lido" comes **before** the raw table "Primeiras linhas do ficheiro".
- When `mostly_money_in` is true, right after "Como vai ser lido": a message of kind *warning*, "A maioria destes movimentos vai entrar como dinheiro recebido." and "Num extrato de cartão de crédito, as compras costumam ter valores positivos e seriam contadas como receitas. Os extratos de cartão ainda não podem ser lidos corretamente: não importe este. O mesmo acontece se escolheu só a coluna dos débitos. Uma importação não pode ser anulada.", and the checkbox "Confirmo que são entradas de dinheiro nesta conta". "Importar" is disabled until it is checked. Changing a column clears it. The message is announced. **Since version 6** the text under the title is: "Não importe se for um extrato de cartão de crédito: ainda não é possível lê-lo corretamente e as compras seriam contadas como receitas." · "Não importe se escolheu só a coluna dos débitos: as despesas seriam contadas como receitas." · "Confirme só se for mesmo dinheiro que entrou nesta conta, como um ordenado. Uma importação não pode ser anulada."
- *Resultado*: "N movimentos importados."; under it "Conta: «nome» · Ficheiro: «nome»"; when rows were skipped, "M movimentos já existiam nesta conta e não foram importados outra vez."; then the rows left out, as today. With nothing added the title is "Nenhum movimento novo.", in a message of kind *info*.
- Leaving the screen while an import runs does not stop it. When its answer arrives, the screen then shown ("Movimentos" or the accounts) reads its data again.

## Acceptance criteria

- **S-001/AC-4** — Given the starting rules delivered with the product, When a file is imported that contains the descriptions "COMPRA CONTINENTE MATOSINHOS" with amount `-45,10` and "TRF ORDENADO EMPRESA X" with amount `1.500,00`, Then the first is shown in a spending category ("Supermercado") and the second in an income category ("Salário").
- **S-001/AC-5** — Given an imported transaction whose description matches no rule, When the list is shown, Then it appears in the category "Por categorizar".
- **S-001/AC-6** — Given the import has finished, When Marta looks at the result, Then she sees the list of transactions (date as `dd/mm/aaaa`, description, amount as `1 234,56 €`, category) and a summary with the total per category, total income, total spending and their difference, and the sum of the category totals equals the sum of the amounts in the file to the cent.
- **S-001/AC-10** — Given the computer has no internet connection, When Marta performs all the steps above, Then everything works and the product makes no request to any external address.
- **SP-004/TC-1** — Given any set of transactions, Then `balance_cents` equals `sum_cents` of `/transactions?counted_as=counted`, each category total equals the `sum_cents` of the list filtered by that category (sign as §5.2), and the shares of each side add up to 10 000.
- **SP-004/TC-2** — Given two rules that match the same description, one text containing the other, When a file with that description is imported, Then the transaction has the category of the rule with the lower `sequence`; with the two sequences exchanged, the category of the other.
- **SP-004/TC-3** — Given a synthetic file with the structure and the operation wording of the real export and invented names, When it is imported with the starting rules, Then "COM.MAN.CONTA PACOTE", "IMPOSTO SELO" and "JUR DEVEDORES" are in "Comissões bancárias", "LEV ATM 0000 RUA INVENTADA" in "Levantamentos", "VIS PAGAMENTO CARTAO DE CREDITO" in "Pagamento do cartão de crédito", "TRF DE VENCIMENTO" (money in) in "Salário", "PAG BXVAL- 0000 VIAVERDE" in "Transportes e combustível", and "TRF P/ NOME INVENTADO", "TRF MB WAY P/ NOME INVENTADO" and "COMPRA 0000 LOJA INVENTADA" in "Por categorizar".
- **S-002/AC-6** — Given the file for 1–31 March was imported, When Marta imports a file for 15 March–15 April into the same account, Then the transactions of 15–31 March already present (same date, amount and description) are not added again, and she is told how many were added and how many were skipped as already present.
- **S-002/AC-7** — Given one file contains two rows with the same date, amount and description (two coffees on the same day), When it is imported for the first time, Then both are kept.
- **S-002/AC-11** — Given the account already holds, from earlier imports, one transaction of 20 March, `-1,20`, "CAFE CENTRAL", When Marta imports a file that contains two rows with that same date, amount and description, Then one is skipped as already present and one is added: of *m* equal rows in a file, as many are skipped as the account already holds (*n*) and the remaining *m − n* are added. Importing the same file a second time adds nothing. *(Added 2026-12-27.)*
- **S-002/AC-12** — Given several exports of the same account whose periods overlap, one of them with two different movements that have the same date, amount and description, When Marta imports all of them, in any order, Then the account holds each movement exactly once and both of those two movements are there. *(Added 2026-12-27.)*
- **SP-004/TC-4** — Given a synthetic file with the structure of the real credit card export (purchases positive, one payment negative), or a file whose "Débito" column alone, with positive values, is chosen as the amount, When it is previewed, Then `mostly_money_in` is true and in the interface "Importar" stays disabled until she confirms; When it is sent to the API without the confirmation, Then the answer is `409 money_in_unconfirmed` and nothing is stored; with it, the rows are imported as read. Given a file with as many rows of money in as of money out, or more of money out, Then nothing is asked.
- **SP-004/TC-5** — Given a file without a balance column that has two rows identical in every column, When it is imported twice, Then the first import adds both and the second adds none. *(Was SP-007/TC-3.)*
- **SP-004/TC-6** — Given two accounts, When the same file is imported into each, Then a transaction of one is never a duplicate for the other. *(Was part of SP-007/TC-1.)*
- **SP-004/TC-7** — Given a file already imported, When she imports it again, Then the result says "Nenhum movimento novo." and how many already existed, and the list and the summary do not change.
- **SP-004/TC-8** — Given a slow answer, When "Importar" is double-clicked or Enter is held on it, Then one request is sent; When she goes to "Movimentos" before the answer arrives, Then the new movements appear there when it does.
- **SP-004/TC-9** — Given the step *Colunas*, Then "Como vai ser lido" comes before the raw table; given the result, Then it names the account and the file.

## Contracts and data

- `ImportPreview.mostly_money_in`; `StatementUpload.money_in_confirmed`; problem code `money_in_unconfirmed` (409). `Import.skipped_count` exists and is now filled.
- Reads `transactions` of the account for the duplicate check: one count per (movement date, amount, description) within the dates of the file, over the index that exists. **No migration**, so this spec does not depend on SP-015.
- Adds `listTransactions`, `getSummary` and the schemas `Transaction`, `TransactionPage`, `Summary`, `CategoryTotal`, `Direction`, `AssignmentSource`, `Month`.
- Reads `categorized_transactions`; writes `category_assignments` (source `rule`).

## Tasks

1. [[T-047-contract-of-lists-summary-and-safe-import]] — dev-backend
2. At the same time: [[T-012-rule-matching-and-category-assignment-on-import]], [[T-013-transactions-list-summary-and-performance-test]] and [[T-048-duplicates-by-count-and-money-in-check]] — dev-backend; [[T-014-transactions-screen-with-summary-and-offline-journey]] and [[T-049-import-screen-safe-import]] — dev-frontend
3. [[T-050-first-journey-end-to-end-offline]] — dev-frontend

T-047 fixes the contract, the generated types and the wiring; after it the five tasks touch different files: `core/categorization`, `reporting`, `importing`, the screen "Movimentos" and the import screen. In the message catalogue each front-end task writes only in its own block.

## Tests

- Unit: rule matching — containment ignoring case and accents, direction, the oldest wins whether its text is the shorter or the longer, the result does not depend on the order in which the rules are given, no match; summary calculations including refunds, internal transfers, uncategorized by sign; largest-remainder rounding.
- Business: AC-4, AC-5, AC-6 (a synthetic file whose amounts are summed by the test and compared with the summary to the cent), TC-1 (property-style, several generated sets), TC-2 (rules written directly to the store of the test), TC-3.
- Unit: duplicate judgement by count — for *m* in the file and *n* held: (2, 0) → 2 added; (2, 1) → 1 skipped, 1 added; (3, 2) → 1 added; (2, 3) → 0 added; (1, 1) → 0 added; the skipped rows are the first of the set in file order; sets do not affect each other. *Mostly money in*: majority, exactly half, zeros left out, one row.
- Business, safe import: S-002/AC-6 (two synthetic files with overlapping periods, counts asserted), S-002/AC-7, S-002/AC-11 (the story's example, then the same file again), S-002/AC-12 (three synthetic files with the structure of the real export, overlapping two by two, one with two equal movements inside the overlap and different balances; imported in all six orders, each time into a new account), TC-4 to TC-7.
- Optional, real files: `real_samples` (SP-003) also imports all the checking-account files of the folder into one account, in the order of the folder and in the reverse order, and asserts that the number of transactions equals the number of different (date, amount, description, balance) rows, counted by the test itself, and that importing any of them again adds nothing. A card file is asserted to be refused without the confirmation; it is then imported with it, to assert only that a second import adds nothing. Counts only, no content.
- UI, safe import: TC-4, TC-7, TC-8 and TC-9.
- UI: AC-6 as seen; AC-10 — the whole of journey J1 with the network blocked, in three engines.
- Accessibility: axe on "Movimentos" and on the changed steps of "Importar", the confirmation by keyboard; tables with captions; pagination by keyboard.
- Performance: Behavior 7.

## Depends on

- SP-003: imported transactions, the `TransactionsImported` event, and the preview, the import and the screen that this spec makes safe.

**Real overlapping files — checked on 2026-12-27.** Four exports of one checking account cover one year and overlap: 78 of their 476 rows repeat a row of another file, identical in every column. By count, the account ends with the 398 different movements in all 24 orders of import, and the two pairs of equal but different movements are both kept. One case no rule can tell apart: a later file that covers a day already imported but lists only a second, new, equal purchase and not the first — it is skipped. Exports by period list whole days, so it was not seen.

**A file imported before this spec** keeps "Por categorizar" on all its movements, and importing it again now adds nothing. Real statements should therefore wait for this spec.

**Real files (assumption A1) — checked on 2026-12-27.** With the starting list of SP-002 version 3, about half of the rows of the real exports arrive categorized (49% checking account, 54% credit card; the first list gave 14% and 9%). The rest is in "Por categorizar" by design and is what SP-006 and SP-009 are for. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: rule matching takes the **oldest** matching rule (lowest `sequence`) instead of the longest text and then the most recent; starting rules apply in the order of the starting list; new technical criterion SP-004/TC-2; unit tests changed accordingly. No story criterion changed. Why: user decision on open point 1 — what is already defined has priority. Design: [[0011-rule-precedence-the-oldest-rule-wins]], [[architecture]] revision 4. Task updated: T-012. Record: [[discovery]] "Requirement points resolved (2026-12-27)" and [[prd]] change history, version 2. Change record: to be opened by the orchestrator (type `change-request`). No spec other than SP-001 had started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: SP-004/TC-3 added, with the wording of real exports and invented names; the note on real files now gives the measured coverage. Rule matching, figures and screens are unchanged. Why: the starting rules changed (SP-002 version 3). Task updated: T-012. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 4 — 2026-12-27.** What changed: Behavior 5 says how the person gets from the result of an import to the list ("shown after an import" could be read as leaving the result, with the rows left out, unseen). `TransactionLookup` is created here, by its first user. No criterion changed. Tasks updated: T-012, T-014.

- **Version 5 — 2026-12-27.** What changed: safe import. Duplicates by count come forward from SP-007, unchanged, with S-002/AC-6, AC-7, AC-11, AC-12 and SP-007/TC-3 (now TC-5) and half of SP-007/TC-1 (now TC-6); a file that is mostly money in needs a confirmation ([[0016-a-file-that-is-mostly-money-in-is-confirmed]]); the reading comes before the raw table and the result names account and file. TC-4 to TC-9 added. The contract is fixed first and five tasks can run side by side. Estimate from M to L. Why: QA findings 1, 2, 4, 5, 6 and 10 and review suggestion 5 of cycle 03 — neither mistake can be undone before SP-014, and both make the totals of this spec wrong. QA finding 9 (three clicks fired by a script in one instant) gets no work of its own: a person cannot do it, and the second import now adds nothing. Tasks: T-047 to T-050 new; T-012, T-013, T-014 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed: the texts of the figures and of the money-in message, after QA of cycle 04. Rules, figures and criteria unchanged. Reason: the numbers were right and the words around them were not. Decided by the team under the owner's autonomy grant.
