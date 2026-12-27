---
id: T-077
title: Movements behind a figure
spec: SP-012
story: S-007
owner: dev-frontend
status: done
depends_on: [T-073]
date: 2026-12-27
---

# T-077 Movements behind a figure

Spec: [[SP-012-monthly-report]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

- **First, and say so:** `screens/transactions/address.ts` with every filter of SP-012 Behavior 6 and 7 (T-032 and T-034 build their links with it), and the lines of `CategoryTotals` made from `CategoryTotal` moved out of `SummaryPanel` to a module of their own, with the links limited to a month, an account and, for what is uncategorized, a direction.
- The filters of "Movimentos", what is said above the list, the total in its sense, "Voltar ao relatório", "Resumo" out of the way, the group that is gone (Behavior 7).
- The percentages (Behavior 5): one function in `web/src/format`, used by the panel "Resumo"; T-032 uses it too.

## Contracts and boundaries

- Works in `TransactionsScreen`, `screens/transactions` (not `InternalTransfers`), `format`, `messages.transactions`, its own lines of `components.css` and of the gallery.
- `walk.ts`: the filters become part of what identifies a list. Its rules do not change.
- The same dev-frontend goes on to T-032.

## Acceptance criteria covered

S-007/AC-8 (the list); SP-012/TC-3 (in "Movimentos"), TC-4.

## Required tests

- Unit: percentages (99, 101, negative lines, "<1%", one line); the words of every filter; the sense of the total; an address with values that are not accepted.
- UI: each kind of link opened by its address; a correction that takes a movement out of the list changes the total; the walk of SP-018 with a month — three engines. Accessibility: axe.

## Delivery notes

**The first part is ready** (for T-032 and T-034), in `web/src`:
- `screens/transactions/address.ts`: `movementsOf({ categoryId, accountId, from, to, direction, countedAs, fixedCommitment, groupId })` makes every link of SP-012 Behavior 6; `limitsOf(URLSearchParams)` reads them back; `reportOf({ month, accountId })` is the address of the report of a month (`/relatorio?month=…&account_id=…`), used by "Voltar ao relatório".
- `screens/transactions/categoryLines.ts`: `categoryLines(totals, { accountId, from, to }, side)` makes the lines of `CategoryTotals`, with their links and shares. `side` (`out` or `in`) limits the link of what is uncategorized; without it, both sides.
- `format`: `formatShares(basisPoints[])`, the percentages that add up to 100 (`undefined` when the side is zero); `formatShare` stays for the share of fixed commitments in the income.

### What was done
- **The filters** of Behavior 7 in the address of "Movimentos", read by `limitsOf`; a value that is not accepted, or `from` after `to`, is ignored.
- **`LimitedTo`**, at the top of the list: what it is limited to, the total in the sense of the figure, "Voltar ao relatório" (one month only) and "Mostrar todos os movimentos". It is inside the panel of the list, so that whoever lands on its heading has it in sight. With any of the new filters "Resumo" is neither shown nor asked for. A category alone: as before, plus the total.
- **A group that is gone** (`404`): its text and the way to everything.
- **`walk.ts`**: every limit is part of what identifies a list; its rules did not change.
- **Percentages** (Behavior 5): `formatShares`, used by "Resumo" through `categoryLines`.
- "Resumo" also gives the note about the card when the account chosen has payments without purchases and no internal transfer of its own.
- `api/client.ts`: the filters of `listTransactions` and `getSummary`, `listMonths`, `getEvolution`; types generated again. T-073 left them to the front end.

### Texts that the spec does not give
"desde {mês}" and "até {mês}" (only one end), "Sem compromissos fixos" (`fixed_commitment=false` without `counted_as=spending`), "Não há movimentos nesta lista.", "Todos os movimentos desta lista têm categoria."

### Files
- `web/src`: `screens/TransactionsScreen.tsx`, `screens/transactions/{address,walk,categoryLines}.ts`, `screens/transactions/{LimitedTo,TransactionsPanel,SummaryPanel}.tsx`, `format/index.ts`, `messages/pt-PT.ts`, `styles/components.css`, `api/client.ts`, `api/schema.gen.ts`, with their tests.
- `web/e2e/behind-figure.spec.ts` (new), `web/e2e/statement.mjs` (whole dates); `web/gallery`; [[design-system]].

### Tests
- Unit: `address.test.ts`, `format.test.ts` (99, 101, negative lines, "<1%", one line, and 500 random sides), `TransactionsScreen.test.tsx` (each figure, its words and its total).
- UI: `behind-figure.spec.ts`, sums added up from the rows of the file. In Chromium every line of Behavior 6 passes, the group included since T-030.

### Not verified
- Firefox and WebKit are not installed here.

### Skipped or deviated
- In the list of a group, "Receitas e despesas" (`counted_as=counted`) is not said: beside "Movimentos como «…»" of what was spent it would confuse.

### Only the user can do
- None.

### After QA and review (cycle 08), by the dev of T-034

`categoryLines`: no shares when more was given back than spent on that side; a share too small for a basis point is "<1%". `LimitedTo`: "Voltar à evolução".
