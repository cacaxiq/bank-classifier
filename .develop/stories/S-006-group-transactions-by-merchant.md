---
id: S-006
title: Group transactions by merchant or description
status: pending          # pending | in progress | accepted
priority: 6
mvp: true
change:
date: 2026-12-26
---

# S-006 Group transactions by merchant or description

As Marta, I want payments to the same place shown as one line with how many times and how much, so that I can see which places take most of my money.

## Acceptance criteria

- **AC-1** — Given transactions "COMPRA 1234 PINGO DOCE GAIA" on 3 March for 20,00 €, "COMPRA 9876 PINGO DOCE GAIA" on 10 March for 35,50 € and "Compra 5521 Pingo Doce Gaia" on 17 March for 12,00 €, When Marta opens the groups view for March, Then they appear as one group with 3 transactions and a total of 67,50 €.
- **AC-2** — Given the groups view, When it is shown, Then each group shows a name taken from the common description, the number of transactions, the total, the average per transaction and the category (or "várias" when its transactions are in more than one), ordered by total from largest to smallest.
- **AC-3** — Given the groups view, When Marta chooses a period (one month, a range of months, or everything), an account and money out or money in, Then the groups and their figures reflect only the transactions that fit.
- **AC-4** — Given a group, When Marta opens it, Then she sees its transactions with date, full original description, amount and account.
- **AC-5** — Given transactions in internal-transfer categories, When the groups view is shown, Then they are not included.
- **AC-6** — Given a description that occurs only once in the period, When the groups view is shown, Then it appears as a group of 1 transaction.
- **AC-7** — Given a group whose transactions are in "Por categorizar", When Marta chooses a category for the group, Then the rule proposal of [[S-003-correct-a-category-and-teach-a-rule]] is opened pre-filled with the group's name.

## Out of scope

- Merging or renaming groups by hand; recognising that two differently written descriptions are the same merchant.
- Detection of recurring payments.

## Notes

- Two descriptions belong to the same group when they are equal after ignoring upper/lower case, accents, repeated spaces and sequences of digits (terminal or reference numbers, dates). This is the PO's definition for the MVP; real files may show it needs adjusting — if so, it comes back as a requirement change, not a silent tweak.
- Depends on [[S-001-import-csv-and-see-totals-by-category]].
