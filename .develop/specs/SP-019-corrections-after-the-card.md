---
id: SP-019
title: Corrections after the card
type: fix
status: in progress
order: 13
wave: 9
depends_on: [SP-007, SP-011, SP-016]
story:
owners: [dev-backend, dev-frontend]
priority: 1
estimate: M
change: C-015
version: 3
external:
date: 2026-12-27
---

# SP-019 Corrections after the card

## Goal

When a file went into the wrong account, the program leads the person out of it instead of naming the wrong account as the right one; it says one thing at a time; and it tells which card payments have no purchases here without blaming a card it is not sure of.

## Scope

Included: the check of a file against the other accounts and its message; what the import screen shows while that message waits; the sign cleared with the amount column; the note about card payments without purchases.

Not included: moving an import to another account; matching payments with statements for good; the header without known names (SP-005).

## Behavior

Read [[SP-011-credit-card-accounts-and-internal-transfers]] version 8, which this spec replaces where they differ.

**1. When a file is found in another account.** `n` is the number of rows of the file that the other account holds and the chosen one does not, counted as today (as read, or with the contrary sign when both sides are there); `N` is all the rows that were read. The account with the largest `n` is told.

| Rows found | Answer | Import |
|---|---|---|
| `n` is 3 or more, and more than half of `N` | `found_in_other_account` with `confirmation_required: true` | `409 found_in_other_account` until `other_account_confirmed` is `true` |
| `n` is 3 or more, up to half of `N` | the same, with `false` | goes on |
| `n` is 1 or 2, and more than half of `N` | the same, with `false` | goes on |
| anything else | absent | goes on |

So a file of one or two rows (the same fee on the same day in two accounts) never stops the person, and an overlap below half is told. Accepted: a short file with three or more transfers between own accounts, in both directions and with the same text, still asks for one tick.

**2. Which import it was.** `found_in_other_account` also has `import_id`, `import_file_name` and `imported_at`: the import of that account that holds most of those rows; on a tie, the newest. Nothing of it is logged but the identifier.

**3. The message says what is known, not whose fault it is.** The program cannot know which of the two accounts is wrong, so it gives the way out of both. With `confirmation_required`, a warning:
- Title: "As linhas deste ficheiro já estão na conta «{conta encontrada}»."
- "{n} das {N} linhas entraram com o ficheiro «{ficheiro}», importado em {data}." (singular: "1 das {N} linhas entrou…"). When that import does not hold all of the `n` rows: "A maior parte delas entrou…".
- "Se este ficheiro é de «{conta escolhida}», o engano foi nessa importação: elimine-a primeiro no Histórico e volte aqui para importar este ficheiro." with the link "Abrir o Histórico".
- "Se este ficheiro é de «{conta encontrada}», troque a conta em «1. Ficheiro», em cima."
- "Se o importar aqui sem fazer nada disto, os mesmos movimentos ficam contados duas vezes."
- The box: "Confirmo que são movimentos diferentes e quero importá-los também nesta conta".

Without it, a message *info* with the same title in the singular or the plural ("1 linha deste ficheiro já está…", "{n} linhas deste ficheiro já estão…"), the three sentences and the link, and no box. Names of accounts and files go inside `<bdi>`.

**4. One thing at a time.** When the first reading of a file brings `confirmation_required: true`, step 2 shows its heading, this warning with its box, and "Importar" disabled. The columns, the message that the format changed, the sign and the readings appear when she ticks the box, and stay if she unticks it. With columns already in sight (another column chosen, or the answer `409`), nothing is hidden: the warning comes first in the step. The focus stays on the box, and what appeared is announced ("Já pode ver como o ficheiro vai ser lido.").

**5. The sign that changes with the amount column.** Choosing another amount column clears the sign, because the new column can have another. When that changes what the box or the choice showed, a sentence says so beside it, announced: "Escolheu outra coluna do montante. Indique outra vez se, nela, os valores positivos são despesas." It goes away when she touches the sign or when a sentence about the sign proposed takes its place.

**6. Card payments whose purchases are not here.** `Summary.older_card_payments` keeps its name; `card_account_id`, `card_account_name` and `card_first_movement_date` become optional and come together.
- *Unanswered*: a payment that left a checking account and has no other side on **any** card account, by the matching that exists (same amount, up to 15 days).
- `F` is the latest first movement, and `L` the latest last movement, of the card accounts that have movements. Without any, the field is absent, as today: another sentence says that the card statement is missing.
- Counted: the unanswered payments dated before `F`, or at least 15 days before `L`. A payment later than that can have its other side in a statement still to come.
- *Sure*: there is exactly one card account and every counted payment, whatever the filter, is before `F`. The three fields of the card come, with the text of today.
- Otherwise they are absent, and the text is: "{count} pagamentos do cartão, no total de {total}, não têm o outro lado nos extratos de cartão que importou. As compras que pagaram podem não estar aqui, e as despesas dessa altura podem estar incompletas. Se for o caso, importe os extratos que faltam ou crie em «Contas» o cartão que falta." (singular: "1 pagamento do cartão, de {total}, não tem…").
- The period and the account asked limit what is counted, as today. With a card account asked, the payments of the checking accounts are counted.
- Accepted: a payment that has its other side on the card, but paid purchases from before the statement begins, is not told. Nothing in the files shows it.

**7. The category of card payments, whatever its name.** It is every category of kind internal transfer to which a **starting** rule with one of the texts that the starting data gives to card payments points now, and the one that has the starting name. So the note survives a new name (SP-008), and follows a rule that she points at a category of her own. When she renames it and also deletes or changes those rules, the note goes silent: accepted, because the alternative is a migration. Categorization answers the question through a port; Reporting does not read the rules.

**8. The note is one component**, used by "Movimentos" and, in the same cycle, by "Relatório" and "Evolução".

## Acceptance criteria

- **SP-019/TC-1** — Given a checking file imported into the card account and then sent to the checking account, When it is previewed, Then the message names the account that has the rows, the file and the date of that import, says to delete it first in "Histórico" and links there, and nothing says that the file belongs to the card; When she deletes that import and sends the file again, Then nothing is asked and each movement is counted once.
- **SP-019/TC-2** — Given a file with 6 of 14 rows in another account, When it is previewed, Then the 6 rows, the account and the import are told, no confirmation is asked, and it can be imported.
- **SP-019/TC-3** — Given a file of one row, and another of two, that are also in another account, Then no confirmation is asked; given three of three, Then it is, and importing without it answers `409` and stores nothing.
- **SP-019/TC-4** — Given a checking file already imported, sent to a card account with a remembered mapping of other columns, When step 2 opens, Then only the warning of the other account is shown; When she ticks the box, Then the columns and the other messages appear.
- **SP-019/TC-5** — Given a checking account with "os valores positivos são despesas" ticked, When she chooses another amount column, Then the box is clear and a sentence, announced, says to indicate it again.
- **SP-019/TC-6** — Given one card with older bills, When a second card account is created, without movements, Then the number and the sum are still told, without naming a card; given one card and the monthly bills of another that has no account, Then the note counts those of both without naming a card; given one card whose bills all have their other side, Then there is no note.
- **SP-019/TC-7** — Given the store with the category of card payments under another name, Then the answer of TC-6 is the same; given its starting rules pointed at another category of kind internal transfer, Then the payments placed there are counted.

## Contracts and data

- `ImportPreview.found_in_other_account`: `confirmation_required`, `import_id`, `import_file_name`, `imported_at`. `OlderCardPayments`: the three fields of the card optional. [[T-073-contract-of-the-reports-and-of-the-corrections]] writes them, together with the contract of SP-012 and SP-013, so that the contract file and the generated types change once.
- No migration.

## Tasks

1. [[T-073-contract-of-the-reports-and-of-the-corrections]] — dev-backend
2. At the same time:
   - [[T-074-which-import-has-the-rows-of-a-file]] — dev-backend
   - [[T-075-one-warning-at-a-time-on-the-import-screen]] — dev-frontend
   - [[T-076-card-payments-without-purchases]] — dev-backend

## Tests

- Unit: the table of Behavior 1 at its limits (2 and 3 rows, exactly half); the import with most rows; Behavior 6 with one card, two, one empty, one never registered, at 14 and 15 days from `L`.
- Business: TC-1 to TC-3, TC-6, TC-7.
- UI: TC-1 whole, with the deletion in between; TC-4; TC-5. Three engines.
- Accessibility: axe on step 2 with the warning alone and with the rest; the focus and the announcement of Behavior 4 and 5.

## Depends on

- SP-007 and SP-011: the remembered mapping, the sign, the check of the other accounts and the note, corrected here.
- SP-016: "Histórico", where the wrong import is deleted.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** New. Why: findings 8, 9 and 10 of QA and suggestions 6, 7 and 8 of the review in cycle 07 (board 51 to 56). It comes before the reports because the owner loads both accounts first, and a movement counted twice, or purchases missing without a word, would make every report wrong. Change record: to be opened by the orchestrator.

- **Version 2 — 2026-12-27.** Behavior 2: `found_in_other_account` also gives `import_row_count`, how many of the rows found came with the import it names. Why: the text of Behavior 3 for an import that holds only part of them needs it. Found by the front end while building T-075.

- **Version 3 — 2026-12-27.** After the checks of cycle 08: `found_in_other_account` gives `import_count`, how many imports hold any of the rows found, and the warning names one import only when it brought them all or most; a row dated before 1990-01-01 or more than one year after today is left out as `date_unreadable`; the columns of a wrong file are forgotten when its import is deleted, also when another import was made in the same second. Decided by the team under the owner's autonomy grant.
