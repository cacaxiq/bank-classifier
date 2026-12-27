---
id: T-063
title: Delete an import, end to end
spec: SP-016
story: S-008
owner: dev-frontend
status: done
depends_on: [T-056, T-062]
date: 2026-12-27
---

# T-063 Delete an import, end to end

Spec: [[SP-016-import-history-and-delete-an-import]] · Story: [[S-008-delete-my-data]]

## What to do

- The list that changed between two pages, in "Movimentos" (SP-016 Behavior 5): only for "Anterior" and "Seguinte".
- The journey on the real program: two files that overlap, a rule taught, the first import deleted, the second file imported again.

## Contracts and boundaries

- Works in `TransactionsScreen` after T-062 has finished with it. No change to the contract.

## Acceptance criteria covered

S-002/AC-10, S-008/AC-1 to AC-3 (as seen); SP-016/TC-2, TC-3.

## Required tests

- UI, three engines: the journey; cancel changes nothing; TC-2 with two windows; a page read again after a correction stays where it is.
- Accessibility: axe on the history and the dialog in the real program; the deletion by keyboard.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done
- Behavior 5 in `TransactionsScreen`: only for "Anterior" and "Seguinte"; the summary is read again too. A change made in the same window does not count as one made elsewhere.
- `e2e/history.spec.ts`: the journey with two files that overlap; the deletion by keyboard; an import that added nothing, one already gone, the last one; TC-2 with two windows, every movement seen once.

### Tests run

| Command | Result |
|---|---|
| `pnpm --dir web lint`, `typecheck` (with `api:check`) | clean |
| `pnpm --dir web test --coverage` | 381 passed, 99% of lines |
| `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e` | 55 passed, Chromium only, on the release program built from a copy of the tree in a folder of its own |
| `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web gallery:test` | 15 passed, Chromium only; axe in both themes at 1280 and 320 px |
| `sh scripts/secret-scan` | passed |

Screenshots, with invented data: `.develop/cycles/06/evidence/`.

### Not verified
- Firefox and WebKit: not installed here. macOS, Windows, a real phone, a real screen reader.

### Skipped or deviated
- Added: when the list starts again, the message "A lista mudou entretanto. Voltámos à primeira página para que não lhe escape nenhum movimento." Without it "Seguinte" seemed to do nothing.
- For the back end: the moment of an import is kept to the second and ties go by an identifier without order, so two imports in the same second can show in either order. The tests wait one second between them.

### Only the user can do
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

### After the review and QA of cycle 06
- The rule of when the list starts again moved to `walk.ts` (T-061). `history.spec.ts` has a movement whose import was deleted in another window.
- The wait between two imports ends at the next second of the clock, not after a fixed time.

Now: 396 unit tests, 60 end to end and 36 of the gallery pass, Chromium only; lint, typecheck and secret scan clean.
