---
id: T-057
title: Sign of a card file on the import screen
spec: SP-011
story: S-005
owner: dev-frontend
status: done
depends_on: [T-021, T-028]
date: 2026-12-27
---

# T-057 Sign of a card file on the import screen

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

In the import screen, as SP-011 Behavior 2 and 2a: the checkbox "Neste ficheiro, os valores positivos são despesas", already checked when proposed, with its sentence; "Saída" or "Entrada" beside each amount of "Como vai ser lido", following the checkbox; the choice in the mapping in words; the new sentence of the money-in confirmation.

## Contracts and boundaries

- Consumes: `ColumnMapping.positive_is_spending`, proposed and remembered. Does not touch "Contas" or "Movimentos" (T-029).

## Acceptance criteria covered

S-005/AC-2 (as seen); SP-011/TC-3 (as seen).

## Required tests

- UI, three engines, on the real program: a card file into a card account with the proposal accepted, then a second one with nothing asked; the checkbox cleared; the same file into a checking account.
- Accessibility: axe on the step; the checkbox and its sentence read together; the change of the reading announced.

## Delivery notes
- The checkbox with its sentence, checked when proposed; "Saída" or "Entrada" in sight beside each amount; "Nestas linhas: N saídas e M entradas.", announced when it changes; the sign in the mapping in words; the new sentence of the confirmation.
- The sentence of the proposal goes away when she clears the box, because it would no longer be true.
- Files: `ColumnsStep`, `ReadingTable`, `RememberedStep`, `MoneyInWarning`, `Amount` (`named`), `messages/pt-PT.ts`, styles, gallery, `e2e/mapping.spec.ts`, `e2e/journey.spec.ts`.

### Tests
Real program (release build of the tree with T-020, T-028, T-065 and T-066 in review, own `CARGO_TARGET_DIR`), Chromium only.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 70 passed, 71 s for the whole suite (61 tests before the new files).
- `pnpm --dir web test --coverage`: 434 passed, 99% of lines. `gallery:test`: 36 passed, every new view in both themes, 1280 and 320 px.
- `pnpm --dir web typecheck`, `lint`, `api:check` and `sh scripts/secret-scan`: pass.
- UI: a card file accepted as proposed, a second one with nothing asked, the box cleared by keyboard, the same file in a checking account: stopped.

### Not verified
- Firefox and WebKit (not installed here), Windows, macOS, a real screen reader. T-068 runs the three engines.

### Skipped or deviated
- The line with the count of each side is an addition: it is what announces the change.

### Only the user can do
- None.

### After review, security and QA (cycle 07)
- **QA 2.** `sign_undecided`: "Despesas" or "Dinheiro recebido", neither chosen, and nothing is read or imported before. With columns chosen by hand the sign is asked of the application and not assumed.
- **Review 3.** When the layout changed and the sign proposed is not the one remembered, she is told.
- A checking file never imported before, in a card account: the application proposes "negative is spending" and asks for nothing. **No confirmation stops her there**; a sentence says that it looks like a checking statement and names the account chosen.
- Each new test was seen to fail: on the code before the fix, or with its rule taken out.
- Results: end to end 75 passed in 47 s (Chromium only, real program with the back end in review); unit 453 passed; gallery 36 passed; typecheck, lint, `api:check` and secret scan pass. Not verified: as above.
