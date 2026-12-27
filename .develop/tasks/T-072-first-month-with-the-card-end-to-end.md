---
id: T-072
title: First month with the card, end to end
spec: SP-011
story: S-005
owner: dev-frontend
status: done
depends_on: [T-029, T-057, T-021]
date: 2026-12-27
---

# T-072 First month with the card, end to end

Spec: [[SP-011-credit-card-accounts-and-internal-transfers]] · Story: [[S-005-checking-and-card-without-double-counting]]

## What to do

The journey of the owner on the real program, with invented files: checking files that overlap, the second one with nothing asked; an account "Cartão de crédito" made in "Contas"; its file, with the sign proposed; a second card file with nothing asked; the bill payment in both accounts counted in neither side; the list filtered by account; the card import deleted and imported again.

## Contracts and boundaries

- Works in `e2e/`. Corrects only what the journey shows to be wrong in the screens of SP-007 and SP-011.

## Acceptance criteria covered

None alone: S-005/AC-1, AC-2, AC-4, AC-7, AC-9 and S-002/AC-4 together.

## Required tests

- UI, three engines: the journey, with the totals compared with the files after each step.
- Accessibility: axe at each new screen of the journey; "Contas" and the filter by keyboard.

## Delivery notes
- `e2e/card-month.spec.ts`: from an empty folder, two checking files that overlap, the card made in "Contas" by keyboard, two card files, the bill on both sides 13 days apart, the filter by keyboard, an import of the card deleted and imported again. After each step the totals, the block and every row are compared with the files, added up by the test.
- The journey passed at the first run; no screen had to be corrected.

### Tests
Real program (release build of the tree with T-020, T-028, T-065 and T-066 in review, own `CARGO_TARGET_DIR`), Chromium only.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 70 passed, 71 s for the whole suite (61 tests before the new files).
- `pnpm --dir web test --coverage`: 434 passed, 99% of lines. `gallery:test`: 36 passed, every new view in both themes, 1280 and 320 px.
- `pnpm --dir web typecheck`, `lint`, `api:check` and `sh scripts/secret-scan`: pass.
- UI: the journey, with axe at each new screen. It also checks the sentence about older bills, which appears when the older card file is deleted and goes when it is back.

### Not verified
- Firefox and WebKit (not installed here), Windows, macOS, a real screen reader. T-068 runs the three engines.

### Skipped or deviated
- None.

### Only the user can do
- None.

### After review, security and QA (cycle 07)
- The card files of the journey have five rows: with fewer the application no longer tells the sign.
- Each new test was seen to fail: on the code before the fix, or with its rule taken out.
- Results: end to end 75 passed in 47 s (Chromium only, real program with the back end in review); unit 453 passed; gallery 36 passed; typecheck, lint, `api:check` and secret scan pass. Not verified: as above.
