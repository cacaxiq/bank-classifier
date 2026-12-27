---
id: S-005
title: Checking account and credit card without double counting
status: pending          # pending | in progress | accepted
priority: 5
mvp: true
change:
date: 2026-12-26
---

# S-005 Checking account and credit card without double counting

As Marta, I want to keep my checking account and my credit card side by side, so that card purchases appear as spending and the card bill I pay from the checking account is not counted a second time.

## Acceptance criteria

- **AC-1** — Given the product, When Marta creates an account, Then she chooses its type — "Conta à ordem" or "Cartão de crédito" — and can have several accounts of each type, each with its own name, its own files and its own remembered mapping.
- **AC-2** — Given a credit card file in which purchases are written as positive amounts, When Marta maps it, Then the product proposes that positive amounts are spending when most of the amounts are positive, a preview shows before anything is imported how the first rows will be read (money out / money in), she can change the choice, and it is remembered with the mapping. *(Revised 2026-12-27.)*
- **AC-3** — Given the starting rules, When a checking-account file is imported with a line such as "PAGAMENTO CARTAO CREDITO" for `-300,00`, Then it is placed in "Pagamento do cartão de crédito", a category of kind "Transferência interna".
- **AC-4** — Given a month in which the card account has purchases totalling 300,00 € and the checking account has other spending of 700,00 € plus a card bill payment of 300,00 € in an internal-transfer category, When Marta sees the totals for that month, Then total spending is 1 000,00 €, not 1 300,00 €.
- **AC-5** — Given the card file contains a line for the payment received (the bill being settled), When it is placed in an internal-transfer category, Then it is not counted as income.
- **AC-6** — Given a transfer of 500,00 € from one of Marta's checking accounts to another, both imported, When both lines are in "Transferência entre contas próprias", Then neither income nor spending changes because of them.
- **AC-7** — Given transactions in internal-transfer categories, When Marta views the transaction list, Then they remain visible, are labelled as not counted, and their total is shown separately from income and spending.
- **AC-8** — Given a refund of 20,00 € on the card account (money in), When it is categorized in a spending category, Then it reduces that category's spending for the month instead of appearing as income.
- **AC-9** — Given several accounts, When Marta views transactions or totals, Then she can see all accounts together or filter by one account, and each transaction shows which account it belongs to.

## Out of scope

- Automatic matching of the bill payment with the card statement total; warning when they differ.
- Installment plans on the card shown as a schedule; card credit limit and interest calculations.
- Savings, loan and investment accounts.

## Notes

- Double counting is avoided by the *kind* of the category, which the person controls ([[S-004-manage-categories-and-rules]]). If the bill payment is left in a spending category, it is counted — the list in AC-7 is how the person checks.
- Follows assumption A9 in the PRD. The wording of the bill-payment line differs per bank; the starting rules cover the wording of AC-3 and those seen in real exports of both accounts. In those exports the same payment is booked 2 to 13 days apart on the card and on the checking account: a future automatic matching needs the equal amount and a window of days, never the same date.
- Depends on [[S-002-excel-import-and-remembered-mapping]].
