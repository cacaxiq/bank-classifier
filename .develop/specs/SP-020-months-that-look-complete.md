---
id: SP-020
title: Months that look complete and are not
type: fix
status: in progress
order: 16
wave: 12
depends_on: [SP-012, SP-013, SP-019]
story:
owners: [dev-backend, dev-frontend]
priority: 1
estimate: M
change: C-018
version: 3
external:
date: 2026-12-27
---

# SP-020 Months that look complete and are not

## Goal

When the statement of one account ends before that of another, "Evolução" and "Relatório" say so in the months concerned, name the account and lead to the import. A card that is no longer used stops being told, without the person having to declare anything.

## Scope

Included: accounts that stop before the others, in both report screens; the month in which a card begins, and a range that ends before it begins; the text above the chart; the list of months after a long gap; the message about a few rows found in another account.

Not included: a gap in the middle of the statements of an account (the note about card payments tells it, SP-019 Behavior 6); marking an account as closed by hand; any change to a figure.

## Behavior

Read [[0020-an-account-that-stops-is-told-from-its-own-movements]] and [[SP-013-evolution-over-time]], version 8. Where they differ, this spec wins.

**1. When an account is behind.** Calculated by Reporting at each reading, from all the accounts, whatever the period asked. For an account with movements:

- `E` is the date of its last movement.
- `R` is the last movement of the **checking** accounts, for a card; of **all the other** accounts, for a checking account. Without any, the account is not behind.

It is *behind* when both are true:

| | Card | Checking account |
|---|---|---|
| **It stopped** | `R − E` is 7 days or more | the same |
| **It is still used** | `R − E` is less than 90 days, **or** a card payment without its other side (the matching of SP-019 Behavior 6) left a checking account more than 50 days after `E` | `R − E` is less than 90 days, **or** it is the only checking account |

- **So a card that is no longer used** is told for at most 90 days. When the checking accounts reach 90 days after its last movement and nobody paid a bill after the last ones, nothing is marked any more, also in the months that were.
- 50 days: a bill can come up to 31 days after a purchase and be paid some 20 days later. An earlier payment can be of purchases that are here, so it proves nothing.
- When the evidence comes later (a payment on day 80), the months are marked again.
- Several cards: a payment without its other side cannot be given to one of them, so it counts for each card that stopped. Accepted: one of their statements is missing.
- Accepted: a card whose payments the product does not recognise is silent after 90 days. Its bills then count as spending, so those months do not look cheaper.
- Accepted: a movement with a wrong date in the future moves `R` or `E`.

**2. Which months are marked.** `in_doubt_from` is the month of `E` when 7 days or more are missing from it, counted from `E` to the last day of that month or to `R`, whichever comes first; otherwise the month after. Every month from there to the last month with data of all the accounts is marked.

Example: checking account until 31 August. Card until 30 May: June, July and August are marked, May is not (1 day). Card until 20 May: May is marked too (11 days).

**3. The answer.** `Summary` and `Evolution` gain `accounts_behind`, always there, empty when there are none: `account_id`, `account_name`, `account_type`, `last_movement_date`, `in_doubt_from`. Only those whose `in_doubt_from` is not after the end of the period asked. With `account_id` in the request it is empty: the ends of that account are told as today. The names are not logged.

**4. "Evolução".**
- A marked month is drawn as incomplete, with a note beside it in the table and above the drawing:

| Account | In the month where it stops | In the months after | What is drawn as incomplete |
|---|---|---|---|
| Card | "cartão até 20/05" | "sem compras do cartão"; "falta outro cartão" when another card has movements in that month | spending and the difference |
| Checking | "conta à ordem até 20/05" | "falta uma conta à ordem" | everything |

- With an income category followed, a card marks nothing and a checking account does.
- The same notes at the beginning, whatever the range: a month before the first movement of a card is marked also when the range ends before the card begins; and the month where the card begins is drawn as incomplete when its first movement is on day 8 or later. The dashed line stays only when the beginning is inside the range.
- The legend says "Pode estar incompleto" in place of "Mês incompleto".
- **Above the chart** the sentence that begins with "Os movimentos vão…" goes away: the drawing and the table say it. In its place, one for each account behind:
  - Card: "O cartão «{conta}» só tem movimentos até {data}: faltam as compras daí em diante."
  - Checking: "A conta «{conta}» só tem movimentos até {data}: faltam as receitas e as despesas daí em diante."
  - The button "Importar ficheiro", with that account chosen.
  - A detail to open, "E se já não a uso?" ("E se já não o uso?" for a card): "Este aviso desaparece sozinho cerca de três meses depois do último movimento." and, for a card, "desde que a conta à ordem não tenha mais pagamentos dele." Not offered for the only checking account.
- When a category is followed, these sentences are in its panel only. For an income category, only those of checking accounts.

**5. "Relatório".** In the block of what there is to know, when the month shown is marked by an account behind: "O cartão «{conta}» só tem movimentos até {data}: podem faltar compras deste mês." or "A conta «{conta}» só tem movimentos até {data}: podem faltar movimentos deste mês.", with the same button and detail. The figures do not change. "Movimentos" says nothing of this.

**6. "De" and "Até" always have the two months in use** among their options, also with a gap of more than 60 months in the data (board 66).

**7. A few rows in another account.** Without `confirmation_required`, "Se for coincidência, como a mesma comissão no mesmo dia, continue." is said only when 1 or 2 rows were found. From 3 rows on, the message has only how many entered and with which file, and what to do (board 67). When the confirmation is asked does not change.

## Acceptance criteria

- **SP-020/TC-1** — Given a checking account from January to 31 August and a card from 20 March to 30 May, whose bills were paid in the checking account every month until August, When "Evolução" is shown, Then June, July and August are drawn as incomplete, with "sem compras do cartão", May is not, and the card and 30/05 are named once above the chart, with the way to import into it.
- **SP-020/TC-2** — Given the same without any bill paid after June, Then with the checking account at 89 days from 30 May the months are marked, and at 90 days nothing is marked nor said; given a payment without its other side 50 days after 30 May, Then the same; given one at 51 days, Then the months are marked.
- **SP-020/TC-3** — Given an account that stopped 6 days before `R`, Then nothing is told; given 7 days, Then it is. Given a card until 20 May and the checking account until 31 August, Then May is marked too, with "cartão até 20/05".
- **SP-020/TC-4** — Given the only checking account 100 days behind the card, Then it is told; given one of two checking accounts 100 days behind, Then it is not; given 30 days, Then it is, and income is drawn as incomplete as well.
- **SP-020/TC-5** — Given TC-1, When "Relatório" shows July, Then the sentence names the card; When it shows April, Then it does not; with one account chosen in either screen, Then there is no sentence.
- **SP-020/TC-6** — Given TC-1, When the missing statement of the card is imported by the button, Then its account comes chosen and afterwards nothing is marked at the end.
- **SP-020/TC-7** — Given a card that begins on 20 March, When the range is January to February, Then both are marked; given the default range, Then March is drawn as incomplete too; given a card that begins on 7 March, Then March is not.
- **SP-020/TC-8** — Given one movement in January 1990 and four recent months, When "Evolução" opens, Then "De" and "Até" show the first and the last month of the table.
- **SP-020/TC-9** — Given a file with 14 of its 28 rows in another account, When it is previewed, Then the message does not speak of coincidence; given 2 of 28, Then it does.
- **SP-020/TC-10** — Given 20 000 transactions over 60 months, two checking accounts and two cards, Then the summary and the evolution answer in under 2 seconds (measured and reported).

## Contracts and data

- `accounts_behind` in `Summary` and `Evolution`; schema `AccountBehind`. Written by T-081, which also writes the contract of [[SP-008-manage-categories]].
- No migration, no new dependency, no new route.

## Tasks

1. [[T-081-contract-of-cycle-09]] — dev-backend
2. At the same time: [[T-082-which-accounts-are-behind]] — dev-backend · [[T-083-incomplete-months-on-the-report-screens]] — dev-frontend

## Tests

- Unit: the table of Behavior 1 at 6, 7, 89 and 90 days and at 50 and 51; Behavior 2 at 6 and 7 days, with `R` inside the same month, February of a leap year; which marks are drawn, for one card, two cards, checking, and with an income category.
- Business: TC-1 to TC-4, TC-10; one owner never sees the accounts of another; a deleted import moves `E` back; no name in the log.
- UI: TC-1, TC-5 to TC-9 — three engines.
- Accessibility: axe on both screens with the marks, at 320 px and in both themes; the note is read with the month in the table; the detail by keyboard.

## Depends on

- SP-012 and SP-013: the screens and the marks this spec completes.
- SP-019: the matching of card payments, and the message of Behavior 7.

## Revisions
<!-- append-only: version, date, what changed, why, change record -->

- **Version 1 — 2026-12-27.** New. Why: suggestions 6 and 7 of the review and findings 9, 10 and 11 of QA in cycle 08 (board 65, 66, 67). It is the first of cycle 09 because the owner meets it at the next import, by bringing one file and not the other. Change record: to be opened by the orchestrator.

- **Version 2 — 2026-12-27.** TC-9: the example "2 of 28" cannot appear, because one or two rows are told only when they are over half of the file (SP-019 Behavior 1); the example is "2 of 3". Found while building T-083.

- **Version 3 — 2026-12-27.** After QA of cycle 09; where this differs from the behavior above, this wins: an account is not behind when its latest import was made on the same day as, or after, the latest import of the accounts ahead of it and the gap between their last movements is at most 35 days; with more than one card, a month before a card begins is incomplete only when a card bill without its other side in any card was paid in it or up to 50 days after its end (`Evolution.months_before_card`); bills whose other side can still come, and empty cards, do not count. A card counts as replaced, and is not behind, when another card's movements begin from 35 days before to 35 days after its last movement and go on beyond it, unless a bill that no card matches, and whose other side can no longer come (15 days, SP-019), was paid after it. Why: a warning that can be false makes a person stop trusting the drawing. Decided by the team under the owner's autonomy grant.
