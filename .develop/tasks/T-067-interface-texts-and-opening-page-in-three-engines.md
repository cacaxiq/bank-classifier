---
id: T-067
title: Interface texts, and the opening page in three engines
spec: SP-017
story:
owner: dev-frontend
status: done
depends_on: [T-065]
date: 2026-12-27
---

# T-067 Interface texts, and the opening page in three engines

Spec: [[SP-017-a-program-the-owner-can-open]]

## What to do

SP-017 Behavior 11: the two screens that speak of a terminal. The end-to-end test that opens `session.html` as a file (TC-1).

## Contracts and boundaries

- Works in `messages/pt-PT.ts` (`openFromStart`, `notResponding`), the tests of both screens, `e2e/start.spec.ts`, `e2e/stopped-program.spec.ts` and the harness. Not in `api/client.ts` nor `Shell`.
- The harness must work on Windows and macOS: no command of a shell, folders that are still in use when they are removed.

## Acceptance criteria covered

SP-017/TC-1 (the page).

## Required tests

- UI: TC-1; both screens. The engines missing here are proved by T-068.
- Accessibility: axe on both screens and on `session.html`.

## Delivery notes
- The two texts of Behavior 11. `notResponding.newAddress` is now `openAgain`.
- Harness: `BANK_CLASSIFIER_E2E_PROGRAM` names the program to test, **for T-068 to run the suite on the delivered file**; folders still in use on Windows are tried again when removed; the default data folder is joined by the rules of each system; its tests no longer assume Linux paths. No shell command is used.
- Files: `messages/pt-PT.ts`, both screens, `e2e/harness.*`, `e2e/statement.mjs`, `e2e/start.spec.ts`, `e2e/stopped-program.spec.ts`.

### Tests
Real program (release build of the tree with T-020, T-028, T-065 and T-066 in review, own `CARGO_TARGET_DIR`), Chromium only.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: 70 passed, 71 s for the whole suite (61 tests before the new files).
- `pnpm --dir web test --coverage`: 434 passed, 99% of lines. `gallery:test`: 36 passed, every new view in both themes, 1280 and 320 px.
- `pnpm --dir web typecheck`, `lint`, `api:check` and `sh scripts/secret-scan`: pass.
- UI: TC-1 opens `session.html` as a file and sees the product with the token gone from the address; without the redirect, its link leads there; axe on it and on both screens.

### Not verified
- Firefox and WebKit (not installed here), Windows, macOS, a real screen reader. T-068 runs the three engines.

### Skipped or deviated
- None. Noticed: `errors.unexpected` still ends in "abra o novo endereço"; Behavior 11 names two screens only, so it was left.

### Only the user can do
- None.

### After review, security and QA (cycle 07)
- **QA 7, review 5.** `errors.unexpected` no longer speaks of a new address.
- Each new test was seen to fail: on the code before the fix, or with its rule taken out.
- Results: end to end 75 passed in 47 s (Chromium only, real program with the back end in review); unit 453 passed; gallery 36 passed; typecheck, lint, `api:check` and secret scan pass. Not verified: as above.
