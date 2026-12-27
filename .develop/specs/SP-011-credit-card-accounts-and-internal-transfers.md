---
id: SP-011
title: Credit card accounts and internal transfers without double counting
type: feature
status: in progress
order: 12
wave: 8
depends_on: [SP-004, SP-006, SP-007]
story: S-005
owners: [dev-backend, dev-frontend]
priority: 1
estimate: M
change: C-014
version: 8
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

**2. Positive amounts are spending.** With `amount_mode: signed`, the mapping option `positive_is_spending: true` inverts the sign of every amount as it is read, so that a purchase written `45,10` is stored as -4510 (money out) and a payment written `-300,00` is stored as 30000 (money in). It takes the place of today's refusal of any value but `false`. In the *Colunas* step it is the checkbox "Neste ficheiro, os valores positivos são despesas"; "Como vai ser lido" shows for each row "Saída" or "Entrada" beside the amount, and changes as the checkbox is toggled. The choice is stored with the mapping and shown in the remembered-mapping summary.

**2a. The sign is proposed, never applied in silence.** The two real exports of the same bank have opposite signs: in the checking account a purchase is negative, in the card it is positive. So, for an account of type `credit_card` and `amount_mode: signed`, `proposed_mapping.positive_is_spending` is true when more than half of the readable, non-zero amounts of the **whole file** (not of the sample) are positive, and false otherwise. For an account of type `checking` it is always false. In a card file most rows are purchases, so the majority says how purchases are written (more than nine rows in ten in the real export). When the proposal is true the checkbox is already checked, under the sentence "Neste ficheiro a maioria dos valores é positiva: vão ser lidos como despesas. Confirme na pré-visualização." With a remembered mapping the remembered choice is used and nothing is proposed. The interface always shows "Saída" or "Entrada" on the first rows before "Importar", including a row of each sign when the file has both (the preview adds, after the 10 sample rows, the first readable row of a sign that is missing among them). A file sent to the wrong account is caught by SP-004 Behavior 9, which is judged on the amounts **after** this choice of sign: a card file read with the proposal accepted is mostly money out and nothing is asked; in a checking account, or with the checkbox cleared, the confirmation is asked. Its sentence about cards changes, because card files can now be read: "Se for um extrato de cartão de crédito, importe-o numa conta do tipo «Cartão de crédito» com «Neste ficheiro, os valores positivos são despesas» escolhido: sem isso, as compras seriam contadas como receitas." The other sentences stay.

**3. Starting rules.** The starting data of SP-002 holds `PAGAMENTO CARTAO CREDITO`, `PAGAMENTO CARTAO DE CREDITO` and `NO CARTAO DE CREDITO` → "Pagamento do cartão de crédito" (kind internal transfer, direction both), so they catch both sides: the line on the checking account ("VIS PAGAMENTO CARTAO DE CREDITO", money out) and the payment received on the card ("PAGAMENTO CARTAO DE CREDITO", negative in the file, money in once the sign is inverted). A checking-account line "PAGAMENTO CARTAO CREDITO" for `-300,00` arrives in that category.

**4. Counting once** (calculations of SP-004, proved here). Transactions in categories of kind internal transfer count in neither income nor spending, whatever their sign and account: the bill payment on the checking account, the payment received on the card account, and both lines of a transfer between own accounts. A money-in transaction in a spending category (a refund) reduces that category's total and the spending total; it is not income. The two sides of a bill payment are booked on different days — 2 to 13 days apart in the real files, sometimes in different months. That changes no total, because each side is left out by its own category and none needs the other. Nothing is matched automatically (a future matching would need the equal amount and a window of days, never the same date): the person controls it through the category's kind, and a bill payment left in a spending category is counted.

**5. Interface — "Movimentos".**
- Filter "Conta": "Todas as contas" (default) or one account; it applies to the list and to the summary. The list gains the column "Conta".
- A row in an internal-transfer category carries the text label "Não contabilizado".
- The summary gains, apart from income and spending, the block "Transferências internas (não contabilizadas)": number of movements, total of entradas and total of saídas. It is shown only when there are any, and takes the place of the note "N movimentos não contam nos totais…" of SP-004.
- While there are internal transfers and no account of type "Cartão de crédito" has a movement, the block ends with "As compras com o cartão só aparecem aqui depois de importar o extrato do cartão." As soon as one has, the sentence goes away.
- The account filter is in the screen address as `account_id`, beside the `category_id` of SP-006; both apply to the list, and the summary follows the account only. Another account starts the list again at its first page (SP-018 Behavior 1 and 3).
- Each category in "Despesas por categoria" and "Receitas por categoria" is a link to its movements, with the account chosen: `category_id` and `account_id` in the address. The line above the list says which category it is, as today, with "Mostrar todos os movimentos".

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
- **SP-011/TC-4** — Given a bill payment in the checking account and no card movements, When "Movimentos" is shown, Then the block says that card purchases appear after importing the card statement; given an imported card file, Then it does not.
- **SP-011/TC-5** — Given an account chosen and movements of a category in two accounts, When she follows the category in the summary, Then the list has only those of that category and account, and "Mostrar todos os movimentos" keeps the account.

S-005/AC-4 and AC-8 speak of a month: they are proved on `GET /reports/summary` with `from` = `to` (available since SP-004) and seen in the monthly report screen when SP-012 lands.

## Contracts and data

- No new operation. Fills `ImportPreview.proposed_mapping.positive_is_spending`. Uses `ColumnMapping.positive_is_spending`, `AccountInput.type`, the `account_id` parameters and `Summary.internal_transfers` already in the contract.
- `column_mappings.positive_is_spending` is written; nothing else changes in the store.

## Tasks

1. At the same time: [[T-028-positive-is-spending-and-counting-once-tests]] — dev-backend · [[T-029-account-types-accounts-screen-and-account-filter]] — dev-frontend
2. [[T-057-sign-of-a-card-file-on-the-import-screen]] — dev-frontend
3. [[T-072-first-month-with-the-card-end-to-end]] — dev-frontend

No contract task: every operation and field exists. T-029 works in "Contas" and "Movimentos", T-057 in the import screen.

## Tests

- Unit: sign inversion; sign proposal (majority, tie, zeros, all of one sign); summary with internal transfers and refunds.
- Business: AC-2 (preview and remembered choice), AC-3, AC-4 (the story's figures exactly: 300,00 + 700,00 + 300,00 → 1 000,00), AC-5, AC-6, AC-8, AC-9 at the API, TC-1, TC-2, TC-3 — all with synthetic files for two accounts.
- Optional, real files: `real_samples` (SP-003) tells the two kinds of file apart by the presence of the column `Saldo`, imports each into an account of its type with the proposals accepted, and asserts that the sign is proposed true for the card files and false for the others, and that every "Pagamento do cartão de crédito" line of the checking account inside the period of the card file has a line of the opposite amount on the card at most 15 days before it. Counts only, no content.
- UI: AC-1 (two accounts of each type), AC-2 (checkbox and preview), AC-7 (label and separate block), AC-9 (filter and column), TC-4, TC-5; the journey of T-072 — three engines.
- Accessibility: axe on "Contas" and on the changed screens; the label is text, not colour.

## Depends on

- SP-004: the summary calculations and the list this spec filters and labels.
- SP-006: the list with its category control and its first filter in the address, which this spec extends.
- SP-007: the remembered mapping per account, which now also remembers the sign choice.

**Real files (assumption A1) — checked on 2026-12-27.** The user's bank does export the card as CSV, with the same encoding and separator as the checking account, the header on line 11, no balance column and the opposite sign. All the bill payments of both exports fall in "Pagamento do cartão de crédito" with the starting rules, and each one on the checking account within the card's period has its pair on the card. Not seen: the card of another bank, a card file with negative purchases, a refund. Fixtures are synthetic.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 2 — 2026-12-27.** What changed: the sign is proposed for card accounts from the majority of the amounts and always shown before importing (Behavior 2a; S-005/AC-2 copied again as revised); three starting rules cover both sides of the bill payment in the wording seen; it is stated that the two sides are booked on different days and that no total depends on it; TC-1 and TC-2 added. Why: a real card export arrived and its sign is the opposite of the checking account's. Tasks updated: T-028, T-029. Record: [[bank-export-formats]] and [[prd]] change history, version 3. Change record: to be opened by the orchestrator (type `change-request`). The spec had not started, so nothing built is affected.

- **Version 3 — 2026-12-27.** What changed: only the place in the sequence, from 11 to 12, because [[SP-015-safe-updates-explained-refusals-and-home-screen]] comes after SP-004. Wave, dependencies and content are the same.

- **Version 4 — 2026-12-27.** What changed: the confirmation of a file that is mostly money in, built by SP-004, is judged after the choice of sign and its text now says how to import a card; TC-3 added. Why: QA finding 1 of cycle 03 ([[0016-a-file-that-is-mostly-money-in-is-confirmed]]). Tasks updated: T-028, T-029. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 5 — 2026-12-27.** What changed: comes right after SP-007 (order 8, was 12) and before the Excel work of SP-005; depends on SP-006 too, whose list it extends. The refusal of the sign option with debit and credit columns moves to SP-005, which creates those columns. The texts follow what SP-004 shows since its version 6; the sentence about card purchases goes away once there is a card file (TC-4). No story criterion changed. Why: the owner has a card export and the screen says that card purchases do not appear; the owner's bank exports CSV. QA finding 6 of cycle 04 (accounts not named) is Behavior 5 and S-005/AC-9, as before. Tasks: T-057 new; T-028, T-029 updated. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 6 — 2026-12-27.** What changed: only the place in the sequence (order 10, wave 8). It comes after SP-016 on purpose, so that a card file read the wrong way can be deleted; it does not depend on it. Content is the same.

- **Version 7 — 2026-12-27.** What changed: order 12, in the same cycle as SP-007, whose tasks come first. The tasks of both pass one gate: if SP-007 is sent back, so is this one. Added: the categories of the summary lead to their movements (Behavior 5, TC-5; QA, second look of cycle 06), here because T-029 changes that panel; the journey end to end (T-072 new). No story criterion changed. Tasks updated: T-028, T-029, T-057. Change record: to be opened by the orchestrator. The spec had not started.

- **Version 8 — 2026-12-27.** After the checks of cycle 07; where this differs from the behavior above, this wins:
  - The sign of a card file is proposed only with 5 or more amounts and at least 3 in 4 on one side. Otherwise neither side is chosen and the import waits for the person's choice (`sign_undecided`, `422 sign_required`). A proposed sign that differs from the remembered one is said.
  - When most rows of a file already exist in another account, the preview says which and how many, and the import waits for a confirmation (`409 found_in_other_account`, `other_account_confirmed`). A checking file that is in no account yet is not noticed this way.
  - The sentence about older card bills appears only when there are any, with their number and sum (`older_card_payments`), and only with one card account. Decided by the team under the owner's autonomy grant.
