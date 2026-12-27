---
id: T-014
title: Transactions screen with summary
spec: SP-004
story: S-001
owner: dev-frontend
status: done
depends_on: [T-047]
date: 2026-12-26
---

# T-014 Transactions screen with summary

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

Screen "Movimentos" as SP-004 Behavior 5: the summary ("Despesas por categoria", "Receitas por categoria", the three totals) and the paginated list; empty state; the home screen once an account has a movement. Built against the contract of T-047, with answers made by the tests; the journey on the real process is T-050.

## Contracts and boundaries

- Consumes: `GET /api/transactions`, `GET /api/reports/summary`.
- Turns on the navigation entry "Movimentos" (`/movimentos`). Does not touch the import screen (T-049).

## Acceptance criteria covered

S-001/AC-4, AC-5, AC-6 (as seen; proved on the real process by T-050).

## Required tests

- Unit: summary, list, pages and empty state with answers made by the test; `/` with and without movements.
- Accessibility: axe; table captions; pagination by keyboard; negative balance not by colour alone.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `web/src/screens/TransactionsScreen.tsx`, `screens/transactions/` and `screens/answer.ts`; route `/movimentos`, navigation entry ready, `/` shows it once an account has a movement.
- New components, in the gallery and in [[design-system]]: `CategoryTotals` (a table with a bar in each line, one colour for each side; name, share and total always written), `Pages`, `Failure`; `Table` with `narrow="brief"` and `"keep"`.
- Every state: loading, no movement, one page, many pages, a page that fails (the rows stay), nothing readable, most of it uncategorised, very long descriptions.
- `web/src/api/schema.gen.ts` generated from the contract of T-047.

### Tests

- `pnpm --dir web test --coverage`: **297 passed**, 100% of lines, 96.17% of branches. `lint`, `typecheck` clean. New here: `TransactionsScreen.test.tsx` (10).
- `gallery:test`: **8 passed**; six views of "Movimentos", axe in both themes at 1280 and 320 px.
- Shown to fail with a fault put in, one at a time: signal of the import ignored, focus after a change of page, kind of the uncategorised line, repeated request of a page that failed.
- On the real program: T-050.

### Not verified
- Firefox and WebKit: not installed here, so the "three engines" of the spec are met only in Chromium.
- A real screen reader and a real phone.

### Skipped or deviated
- Beyond the wording of the spec: the share of each line ("12%") and its bar, "Página 2 de 13", "Sem contar 1 transferência interna" under the balance (the totals would otherwise not match the list), "7 movimentos ainda não têm categoria. Já contam nos totais.", "Ainda não há despesas." and "Ainda não há receitas.".
- The summary does not say which line is the uncategorised one, and that category can be renamed, so the screen also reads `GET /categories` for its id. `category_kind` in `CategoryTotal` would save it: for the architect.
- The filters are of later specs, so "nothing in the filter" does not exist yet.
- Once there are movements nothing leads to the accounts until SP-011 delivers "Contas", as the spec says.
- [[flows]], "First run", needs the navigation link "Movimentos" in the keyboard order: not my file.

### Only the user can do
- None.

### After review and QA of cycle 04

- "Saldo" is now "Receitas menos despesas", with "De 02/03/2026 a 30/03/2026" under it ("Em 05/03/2026" when all are of one day; nothing without movements). The newest date is in the first page and the oldest in the last: nothing more is asked when everything fits in one page, one movement (`limit=1`) when it does not, and nothing again on a change of page. They are read again when an import changes the number of movements. No contract change.
- Under the figures, only when there is such a movement: "1 movimento não conta nos totais: é um pagamento do cartão ou dinheiro entre as suas contas. As compras com o cartão ainda não aparecem aqui." / "N movimentos não contam nos totais: são pagamentos do cartão ou dinheiro entre as suas contas. As compras com o cartão ainda não aparecem aqui." It takes the place of "Sem contar N transferências internas".
- Tests written first and seen to fail. `pnpm --dir web test`: **302 passed**; `e2e`: **34 passed** (Chromium, real program built in a copy); `gallery:test`: **8 passed**; `lint`, `typecheck`, `secret-scan` clean. Screenshots replaced.
- **Not verified:** Firefox and WebKit; a real screen reader and a real phone.
- **Skipped or deviated:** none.
- **Only the user can do:** none.
