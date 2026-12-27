---
id: SP-011
title: Credit card accounts and internal transfers without double counting
type: feature
status: pending          # pending | in progress | accepted
order: 12
wave: 7
depends_on: [SP-004, SP-007]
story: S-005
owners: [dev-backend, dev-frontend]
priority: 2
estimate: M
change:
version: 4
external:
date: 2026-12-26
---

# SP-011 Credit card accounts and internal transfers without double counting

## Goal

Marta keeps a checking account and a credit card side by side: card purchases count as spending, the card bill paid from the checking account is an internal transfer and is not counted a second time, and she can look at all accounts together or one at a time.

## Scope

Included: choosing the account type and having several accounts (screen "Contas"); "positive amounts are spending" in the mapping, proposed from the file, with its preview; the account filter and account column; the "not counted" label and the separate total for internal transfers; tests that the totals count once.

Not included: matching the bill payment with the card statement (out of the MVP, [[prd]] §5 — see Behavior 4); installment schedules, credit limit, interest; savings, loan and investment accounts; deleting an account (SP-014).

## Behavior

Read [[architecture]] sections 1.1 (Amount: negative is money out in every account type), 3.2 (`ColumnMapping.positive_is_spending`), 5.2 and [[prd]] assumption A9.

**1. Accounts.** The account form now has "Tipo de conta": "Conta à ordem" or "Cartão de crédito" (the API has accepted both since SP-002). New screen "Contas" (navigation entry): table Nome, Tipo, N.º de movimentos, whether a mapping is remembered ("Mapeamento guardado": Sim/Não), and "Nova conta". Any number of accounts of each type; names unique. Each account has its own imports and its own remembered mapping (SP-007).

**2. Positive amounts are spending.** With `amount_mode: signed`, the mapping option `positive_is_spending: true` inverts the sign of every amount as it is read, so that a purchase written `45,10` is stored as -4510 (money out) and a payment written `-300,00` is stored as 30000 (money in). It is not offered with debit and credit columns. In the *Colunas* step it is the checkbox "Neste ficheiro, os valores positivos são despesas"; "Como vai ser lido" shows for each row "Saída" or "Entrada" beside the amount, and changes as the checkbox is toggled. The choice is stored with the mapping and shown in the remembered-mapping summary.

**2a. The sign is proposed, never applied in silence.** The two real exports of the same bank have opposite signs: in the checking account a purchase is negative, in the card it is positive. So, for an account of type `credit_card` and `amount_mode: signed`, `proposed_mapping.positive_is_spending` is true when more than half of the readable, non-zero amounts of the **whole file** (not of the sample) are positive, and false otherwise. For an account of type `checking` it is always false. In a card file most rows are purchases, so the majority says how purchases are written (more than nine rows in ten in the real export). When the proposal is true the checkbox is already checked, under the sentence "Neste ficheiro a maioria dos valores é positiva: vão ser lidos como despesas. Confirme na pré-visualização." With a remembered mapping the remembered choice is used and nothing is proposed. The interface always shows "Saída" or "Entrada" on the first rows before "Importar", including a row of each sign when the file has both (the preview adds, after the 10 sample rows, the first readable row of a sign that is missing among them). A file sent to the wrong account is caught by SP-004 Behavior 9, which is judged on the amounts **after** this choice of sign: a card file read with the proposal accepted is mostly money out and nothing is asked; in a checking account, or with the checkbox cleared, the confirmation is asked. Its second sentence changes, because card files can now be read: "Num extrato de cartão de crédito, as compras costumam ter valores positivos e seriam contadas como receitas. Se é um extrato de cartão, importe-o numa conta do tipo «Cartão de crédito» com «Neste ficheiro, os valores positivos são despesas» escolhido."

**3. Starting rules.** The starting data of SP-002 holds `PAGAMENTO CARTAO CREDITO`, `PAGAMENTO CARTAO DE CREDITO` and `NO CARTAO DE CREDITO` → "Pagamento do cartão de crédito" (kind internal transfer, direction both), so they catch both sides: the line on the checking account ("VIS PAGAMENTO CARTAO DE CREDITO", money out) and the payment received on the card ("PAGAMENTO CARTAO DE CREDITO", negative in the file, money in once the sign is inverted). A checking-account line "PAGAMENTO CARTAO CREDITO" for `-300,00` arrives in that category.

**4. Counting once** (calculations of SP-004, proved here). Transactions in categories of kind internal transfer count in neither income nor spending, whatever their sign and account: the bill payment on the checking account, the payment received on the card account, and both lines of a transfer between own accounts. A money-in transaction in a spending category (a refund) reduces that category's total and the spending total; it is not income. The two sides of a bill payment are booked on different days — 2 to 13 days apart in the real files, sometimes in different months. That changes no total, because each side is left out by its own category and none needs the other. Nothing is matched automatically (a future matching would need the equal amount and a window of days, never the same date): the person controls it through the category's kind, and a bill payment left in a spending category is counted.

**5. Interface — "Movimentos".**
- Filter "Conta": "Todas as contas" (default) or one account; it applies to the list and to the summary. The list gains the column "Conta".
- A row in an internal-transfer category carries the text label "Não contabilizado".
- The summary gains, apart from income and spending, the block "Transferências internas (não contabilizadas)": number of movements, total of entradas and total of saídas. It is shown only when there are any.
- The account filter is in the screen address as the account id.

## Acceptance criteria

- **S-005/AC-1** — Given the product, When Marta creates an account, Then she chooses its type — "Conta à ordem" or "Cartão de crédito" — and can have several accounts of each type, each with its own name, its own files and its own remembered mapping.
- **S-005/AC-2** — Given a credit card file in which purchases are written as positive amounts, When Marta maps it, Then the product proposes that positive amounts are spending when most of the amounts are positive, a preview shows before anything is imported how the first rows will be read (money out / money in), she can change the choice, and it is remembered with the mapping. *(Revised 2026-12-27.)*
- **S-005/AC-3** — Given the starting rules, When a checking-account file is imported with a line such as "PAGAMENTO CARTAO CREDITO" for `-300,00`, Then it is placed in "Pagamento do cartão de crédito", a category of kind "Transferência interna".
- **S-005/AC-4** — Given a month in which the card account has purchases totalling 300,00 € and the checking account has other spending of 700,00 € plus a card bill payment of 300,00 € in an internal-transfer category, When Marta sees the totals for that month, Then total spending is 1 000,00 €, not 1 300,00 €.
- **S-005/AC-5** — Given the card file contains a line for the payment received (the bill being settled), When it is placed in an internal-transfer category, Then it is not counted as income.
- **S-005/AC-6** — Given a transfer of 500,00 € from one of Marta's checking accounts to another, both imported, When both lines are in "Transferência entre contas próprias", Then neither income nor spending changes because of them.
- **S-005/AC-7** — Given transactions in internal-transfer categories, When Marta views the transaction list, Then they remain visible, are labelled as not counted, and their total is shown separately from income and spending.
- **S-005/AC-8** — Given a refund of 20,00 € on the card account (money in), When it is categorized in a spending category, Then it reduces that category's spending for the month instead of appearing as income.
- **S-005/AC-9** — Given several accounts, When Marta views transactions or totals, Then she can see all accounts together or filter by one account, and each transaction shows which account it belongs to.

- **SP-011/TC-1** — Given a synthetic card file with the structure of the real export (positive purchases, one negative payment) and the checking-account file with the same payment booked 13 days later, in the next month, When both are imported with the proposals accepted, Then both payment lines are in "Pagamento do cartão de crédito", and in neither month does the payment count as income or spending.
- **SP-011/TC-2** — Given a card account, When a file with mostly positive amounts is previewed, Then `positive_is_spending` is proposed true and a purchase is shown as money out; with mostly negative amounts it is proposed false; and for the same files in a checking account it is false.
- **SP-011/TC-3** — Given a synthetic card file with mostly positive amounts, When it is imported into a card account with the proposal accepted, Then no confirmation is asked; When it is sent to a checking account, or to the card account with the checkbox cleared, without the confirmation, Then the answer is `409 money_in_unconfirmed` and nothing is stored.

S-005/AC-4 and AC-8 speak of a month: they are proved on `GET /reports/summary` with `from` = `to` (available since SP-004) and seen in the monthly report screen when SP-012 lands.

## Contracts and data

- No new operation. Fills `ImportPreview.proposed_mapping.positive_is_spending`. Uses `ColumnMapping.positive_is_spending`, `AccountInput.type`, the `account_id` parameters and `Summary.internal_transfers` already in the contract.
- `column_mappings.positive_is_spending` is written; nothing else changes in the store.

## Tasks

- [[T-028-positive-is-spending-and-counting-once-tests]] — dev-backend
- [[T-029-account-types-accounts-screen-and-account-filter]] — dev-frontend

## Tests

- Unit: sign inversion; sign proposal (majority, tie, zeros, all of one sign); summary with internal transfers and refunds.
- Business: AC-2 (preview and remembered choice), AC-3, AC-4 (the story's figures exactly: 300,00 + 700,00 + 300,00 → 1 000,00), AC-5, AC-6, AC-8, AC-9 at the API, TC-1, TC-2, TC-3 — all with synthetic files for two accounts.
- Optional, real files: `real_samples` (SP-003) tells the two kinds of file apart by the presence of the column `Saldo`, imports each into an account of its type with the proposals accepted, and asserts that the sign is proposed true for the card files and false for the others, and that every "Pagamento do cartão de crédito" line of the checking account inside the period of the card file has a line of the opposite amount on the card at most 15 days before it. Counts only, no content.
- UI: AC-1 (two accounts of each type), AC-2 (checkbox and preview), AC-7 (label and separate block), AC-9 (filter and column) — three engines.
- Accessibility: axe on "Contas" and on the changed screens; the label is text, not colour.

## Depends on

- SP-004: the summary calculations and the list this spec filters and labels.
- SP-007: the remembered mapping per account, which now also remembers the sign choice.

**Real files (assumption A1) — checked on 2026-12-27.** The user's bank does export the card as CSV, with the same encoding and separator as the checking account, the header on line 11, no balance column and the opposite sign. All the bill payments of both exports fall in "Pagamento do cartão de crédito" with the starting rules, and each one on the checking account within the card's period has its pair on the card. Not seen: the card of another bank, a card file with negative purchases, a refund. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: the sign is proposed for card accounts from the majority of the amounts and always shown before importing (Behavior 2a; S-005/AC-2 copied again as revised); three starting rules cover both sides of the bill payment in the wording seen; it is stated that the two sides are booked on different days and that no total depends on it; TC-1 and TC-2 added. Why: a real card export arrived and its sign is the opposite of the checking account's. Tasks updated: T-028, T-029. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 11 to 12, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: the confirmation of a file that is mostly money in, built by SP-004, is judged after the choice of sign and its text now says how to import a card; TC-3 added. Why: QA finding 1 of cycle 03 ([[0016-a-file-that-is-mostly-money-in-is-confirmed]]). Tasks updated: T-028, T-029. Change record: to be opened by the orchestrator. The spec had not started.
