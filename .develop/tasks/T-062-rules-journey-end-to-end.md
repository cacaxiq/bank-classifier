---
id: T-062
title: Rules, end to end
spec: SP-010
story: S-004
owner: dev-frontend
status: done
depends_on: [T-026, T-027, T-060, T-061]
date: 2026-12-27
---

# T-062 Rules, end to end

Spec: [[SP-010-manage-rules]] · Story: [[S-004-manage-categories-and-rules]]

## What to do

The journeys on the real program with the network blocked, and whatever is missing for the parts to work together:
- a wrong rule accepted with Enter, Enter; "Anular regra"; the right one; a second file whose movements arrive in the right category;
- a wrong rule found later: the held-back message, its link to "Regras", the older rule deleted, the movements where they should be;
- "Regras": search, create, change, delete;
- a movement sent back to "Por categorizar" and taken by a later rule. The test of `correction.spec.ts` that expects the contrary is rewritten, because the criterion is new.

## Contracts and boundaries

- Uses the real process. No change to the contract. May correct `TransactionsScreen` and `screens/rules`; T-063 starts after it.

## Acceptance criteria covered

S-004/AC-7 to AC-10, S-003/AC-12, SP-010/TC-3 to TC-5 (as seen).

## Required tests

- UI, three engines: the journeys; TC-4 after a reload with the dialog open; TC-5 with more than one page; thirty corrections by keyboard, the focus on the next movement after each; two tabs correcting the same place; no address holds a text.
- Accessibility: axe on every new state; the whole of "Regras" by keyboard.
- An engine that is not installed is reported as not verified, never as passed.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done
- `e2e/rules.spec.ts`: the undo and the next file; the wrong rule found later; "Regras" whole, and by keyboard only; TC-4 after a reload; TC-5 over two pages; thirty corrections by keyboard; two tabs; no text in an address. `e2e/movements.ts`: what these tests share with `correction.spec.ts`.
- `correction.spec.ts`: the movement sent back to "Por categorizar" is taken by a later rule. Changed for the new order, the new sentence and the new entries of the menu: `correction`, `first-account` and `journey`.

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
- None.

### Only the user can do
- Install Firefox and WebKit (`pnpm --dir web exec playwright install firefox webkit`) where they are to be verified.

### After the review and QA of cycle 06
- `rules.spec.ts`: three places with 60 movements each, corrected on several pages, in both orders, and a walk to the end that meets every one. Without the fix the walk in "Mais repetidos primeiro" misses ten; by date it already missed none, and the cases that did (going on early, after a failure, a rule on the pages before) are in the unit tests, which failed before. Also: the movement given back, and the message that names its rule.
- **Time of the browser tests**, on 4 cores, Chromium: 2 min 46 s and 4 min 02 s before (55 and 15 tests), about 42 s and 51 s now (60 and 36). They run in parallel, the gallery is split in 24 parts with the same views and checks, and the accessibility scan runs in the page itself with the same rules, which took most of the time. A test for each suite shows that the scan still sees what is wrong.
- Both suites ran three times in a row without a failure, after two tests that pressed a key too early were corrected; `rules`, `history`, `correction` and `checks` ran four more times each.

Now: 396 unit tests, 60 end to end and 36 of the gallery pass, Chromium only; lint, typecheck and secret scan clean.
