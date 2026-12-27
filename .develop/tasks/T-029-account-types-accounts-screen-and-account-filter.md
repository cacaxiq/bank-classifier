---
id: T-029
title: Account types, accounts screen and account filter
spec: SP-011
story: S-005
owner: dev-frontend
status: done
depends_on: [T-071]
date: 2026-12-26
---

# T-029 Account types, accounts screen and account filter

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

As SP-011 Behavior 1 and 5: account type in the account form; screen "Contas"; in "Movimentos" the account filter, the column "Conta", the label "Não contabilizado" and the block "Transferências internas (não contabilizadas)", with its sentence about the card, in place of the note of SP-004; the categories of the summary as links. The import screen is T-057.

## Contracts and boundaries

- Consumes: `account_id` filters, `Summary.internal_transfers`; all exist, so it does not wait for T-028.
- Adds the navigation entry "Contas". After T-071, which writes `TransactionsScreen` and `walk.ts` first: the account joins the category and the order as what starts the list again.

## Acceptance criteria covered

S-005/AC-1, AC-7, AC-9 (as seen); SP-011/TC-4, TC-5.

## Required tests

- UI: two accounts of each type; label and separate block; filter and column, together with the filter of SP-006; TC-4 — three engines.
- Accessibility: axe on "Contas" and the changed screens; label is text, not colour.

## Delivery notes
- Screen "Contas" (`AccountsScreen`, `screens/accounts/`), also used by the start while there is no movement. "Tipo de conta" is in the one form of the first run and of "Nova conta".
- "Movimentos": the filter "Conta" in the address, the column, "Não contabilizado", the block "Transferências internas (não contabilizadas)", and the categories of the summary as links that keep the account. The account joined the key of the list, in one place (`ListKey`, `isOf`).
- **Bills older than the card** (asked by the coordinator): when a card begins after the first movement of the totals, the block says from which date it has movements and that older payments are of purchases not imported yet. It is plain text, not a warning. It reads the summary of each card for its first date; if that fails the sentence is left out.
- Files: the above, `SummaryPanel`, `InternalTransfers`, `AccountFilter`, `address.ts`, `TransactionsPanel`, `CategoryTotals`, `Category`, `Field` (hint of `ChoiceField`), `Icon`, `navigation.ts`, `App.tsx`, `api/client.ts`, styles, gallery, `e2e/accounts.spec.ts`. `screens/accounts.tsx` became `screens/accounts/useAccounts.tsx`.

### Tests
Real program (release build of the tree with T-020, T-028, T-065 and T-066 in review, own `CARGO_TARGET_DIR`), Chromium only.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 70 passed, 71 s for the whole suite (61 tests before the new files).
- `pnpm --dir web test --coverage`: 434 passed, 99% of lines. `gallery:test`: 36 passed, every new view in both themes, 1280 and 320 px.
- `pnpm --dir web typecheck`, `lint`, `api:check` and `sh scripts/secret-scan`: pass.
- UI: `accounts.spec.ts`: two accounts of each type, one by keyboard; TC-4, TC-5, filter, column, "back" and reload.

### Not verified
- Firefox and WebKit (not installed here), Windows, macOS, a real screen reader. T-068 runs the three engines.

### Skipped or deviated
- Added, for the PO to confirm: two sentences in the block that say why the bill does not count, the sentence about older bills, the message after creating an account, the hint about the type of account.
- The sentence about older bills looks at dates only: it also shows when no bill is older, if other movements are.
- `ux/flows.md` still says that the type is only text in the first run, and lacks "Contas" and the type in the keyboard order. It is outside this brief: for dev-ux.

### Only the user can do
- None.

### After review, security and QA (cycle 07)
- **QA 3.** The sentence about older bills comes from `Summary.older_card_payments`, with the number and the sum, and says that spending is incomplete. The guess by dates is gone.
- **QA 5.** The account just created is chosen in "Importar" (`/importar?account_id=`), also from the empty list of an account.
- Each new test was seen to fail: on the code before the fix, or with its rule taken out.
- Results: end to end 75 passed in 47 s (Chromium only, real program with the back end in review); unit 453 passed; gallery 36 passed; typecheck, lint, `api:check` and secret scan pass. Not verified: as above.
