---
id: SP-021
title: Last corrections, from the reports of cycle 09
type: fix
status: in progress
order: 19
wave: 14
depends_on: [SP-008, SP-013, SP-014, SP-020]
story:
owners: [dev-backend, dev-database, dev-frontend]
priority: 1
estimate: S
change: C-021
version: 1
external:
date: 2026-12-27
---

# SP-021 Last corrections, from the reports of cycle 09

## Goal

The product does not stay silent when a bill proves that purchases are missing, does not invent bills after two categories are joined, marks a month of the checking account that was forgotten, and keeps a backup whole also when the store file is a link.

## Scope

Included: board 75, 76 and 77; finding 8 of QA; what other open pages show after everything is deleted. It also holds the contract of the whole cycle (T-086).

Not included, accepted in [[plan]] ("Reports of cycle 09"): finding 7 of QA and the other observations. No figure changes.

## Behavior

Read [[0020-an-account-that-stops-is-told-from-its-own-movements]] and [[SP-020-months-that-look-complete]], last version. Where they differ, this spec wins.

**1. A bill that proves that the card statement is old** (board 77). SP-020 version 3 says nothing when the latest import of the card is as recent as that of the checking account and at most 35 days are between their last movements. That stays, **except when there is a proof**:

- `E` is the last movement of the card, `R` the last movement of the checking accounts.
- *Proof*: a card payment that left a checking account, without its other side on **any** card (the matching that exists, up to 15 days), dated **after `E`** and **15 days or more before `R`**. By then its other side would be in a complete statement.
- With a proof, that silence does not apply. All the rest is as before: 7 days or more to be behind, a replaced card, the months marked.
- Several cards: the payment cannot be given to one of them, so it is a proof for each card that stopped and was not replaced. Accepted, as in SP-020 Behavior 1.
- Accepted: a card whose files never show the payment received is told each time its last movement is before a bill by this much. The note about payments without purchases already tells the same for it.

`AccountBehind` gains `unmatched_payment_date`: the date of the latest proof; absent without one, and always absent for a checking account. It is there whenever there is a proof, also when the card would be behind without it.

The sentences of SP-020 stay. With `unmatched_payment_date`, in both screens one more follows: "Em {data} foi paga uma conta do cartão que não está nos ficheiros que importou." And the detail "E se não faltar nada?" must not give an advice that does not work, because importing the same file again changes nothing. Its text is then: "O pagamento de {data} mostra que falta um extrato do cartão. O aviso desaparece quando importar o ficheiro que o tem."

**2. Which movements are card payments** (board 75). Replaces SP-019 Behavior 7. Joining "Pagamento do cartão de crédito" into "Transferência entre contas próprias" takes the rules with it, and then every transfer was taken for a card payment.

| Category, of kind internal transfer | Payments that leave a checking account and count |
|---|---|
| The one with the starting name "Pagamento do cartão de crédito" | All, as today |
| Any other to which a starting rule for card payments points now | Only the movements whose normalized description contains the text of one of those rules |

- Movements **on a card** in these categories go on being the other side, whatever their text: they can only answer a bill, never make one.
- So renaming keeps the note (SP-008/TC-3), and joining, in either direction or into a category of her own, does not make bills of transfers.
- Accepted: after a new name, a bill with another wording that she put there by hand is no longer told. Silence is better than a false note. The other way round, transfers joined **into** the category that keeps the starting name count as bills: the name says so.
- Categorization answers through its port with the categories and, for each, the texts or none. Reporting still reads no rule.

**3. A month of the checking account in the middle, without anything** (QA 8). `Evolution` gains `months_without_checking`, always there, the oldest first, at most 60: the months of the range in which **no** checking account has a movement, between two months that have, when the nearest month before and the nearest after have 5 or more each, all checking accounts together.
- The condition keeps out a savings account with one movement each quarter and a far, isolated movement (SP-020/TC-8).
- Empty when an account is asked, as the other marks.
- In "Evolução" the month is drawn as incomplete, everything in it, with the note "sem movimentos da conta à ordem". It stays there at zero (S-007/AC-11). No sentence above the chart: there are enough. "Relatório" does not change: there 0,00 € of income is the sign.
- Accepted: with two checking accounts, one of them forgotten in the middle is not told.

**4. A store file that is a link** (board 76, security C26). When `bank-classifier.sqlite` is a link to a file that exists, it is resolved **once**, before anything looks for the journal, the copy or the permissions, and from there on the store is the real file: its journal and the copy made before a migration are beside it. A link that leads nowhere is as today. The permissions of what a link leads to stay as they are (C25). "Definições" shows the folder where the real file is, because that is the one to copy.
- The link is resolved only when it is one: `canonicalize` on Windows gives a form of path that SQLite may refuse, so an ordinary file keeps its path untouched.

**5. After everything is deleted**, the message has one more sentence: "Se tiver outras páginas do programa abertas, feche-as: podem ainda mostrar o que foi eliminado."

## Acceptance criteria

- **SP-021/TC-1** — Given a checking account until 31 August and a card until 27 July, both imported on the same day, the bills until July with their other side and one of 5 August without it, When "Evolução" is shown, Then August is drawn as incomplete, the card and 27/07 are named, and the sentence and the detail speak of 05/08; "Relatório" says it in August and not in July.
- **SP-021/TC-2** — Given TC-1 with the payment on 16 August (15 days before `R`), Then it is told; on 17 August, Then it is not. Given both files until 31 August, the last purchase on 18 August and every bill with its other side, Then nothing is told.
- **SP-021/TC-3** — Given TC-1, When the same card file is imported again, Then it is still told and nothing advises to do that; When the card file until 31 August, with the other side of the payment, is imported, Then nothing is told.
- **SP-021/TC-4** — Given seven bills with their other side and seven transfers to a savings account, When "Pagamento do cartão de crédito" is joined into "Transferência entre contas próprias", or into an internal-transfer category of her own that has the transfers, Then no payment is told as missing and no card becomes behind; given one bill without its other side, Then it alone is told, before and after, with the same number and total.
- **SP-021/TC-5** — Given a checking account with 5 movements in April and 5 in June, none in May, and a card with purchases in May, When "Evolução" is shown, Then May is drawn as incomplete with "sem movimentos da conta à ordem"; given 4 in April, or a savings account with one movement each quarter, Then it is not.
- **SP-021/TC-6** — Given a store that is a link, a backup of 900 movements, and the program killed while it deletes an account, When the backup is put in the place of the real file and the program opens, Then it has exactly the content of the backup; the permissions of the real file did not change; and "delete everything" leaves neither a journal nor a copy beside it.
- **SP-021/TC-7** — Given two pages open, When everything is deleted in one, Then its message asks to close the others.

## Contracts and data

- [[T-086-contract-of-cycle-10]]: `AccountBehind.unmatched_payment_date`; `Evolution.months_without_checking`; and what [[SP-009-group-transactions-by-merchant]] and [[SP-005-excel-files-header-row-and-more-formats]] need.
- No migration, no new dependency, no new route here.

## Tasks

1. At the same time: [[T-086-contract-of-cycle-10]] — dev-backend · [[T-088-a-store-that-is-a-link]] — dev-database
2. After T-086, at the same time: [[T-087-proof-of-an-old-statement-and-card-payments]] — dev-backend · [[T-089-last-corrections-on-the-screens]] — dev-frontend

## Tests

- Unit: Behavior 1 at 14 and 15 days before `R`, the day of `E` and the day after, one and two cards, a replaced card; Behavior 3 at 4 and 5 movements, a gap of one and of three months, at the ends of the range.
- Business: TC-1 to TC-5; the models of cycle 09 (`sp020_model.rs`) follow the new rule; SP-008/TC-3 and SP-019/TC-7 pass unchanged. TC-6 with the real process, on systems that have links.
- UI: TC-1, TC-3, TC-5, TC-7 — three engines.
- Accessibility: axe on "Evolução" with the new note and sentence, both themes, 1280 and 320 px.

## Depends on

- SP-020 and SP-013: the marks and the sentences this spec corrects.
- SP-008: joining categories with their rules.
- SP-014: the journal of the store, and the deletion of everything.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** New. Why: finding 11 of QA, suggestion 5 of the review and C26 of security in cycle 09 (board 77, 75, 76), and finding 8 of QA. The alternative for Behavior 1, to read the end of the period that the file declares ("Data até"), needs a migration, is known for one bank only, and is outside the table, where the product promises to read nothing. For Behavior 2, only a warning in the dialog would leave the note false. For Behavior 4, refusing a link would stop a person whose program works today. Change record: to be opened by the orchestrator.
