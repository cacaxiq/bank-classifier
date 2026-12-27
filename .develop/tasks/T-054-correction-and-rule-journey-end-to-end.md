---
id: T-054
title: Correction and rule, end to end
spec: SP-006
story: S-003
owner: dev-frontend
status: done
depends_on: [T-018, T-019, T-053]
date: 2026-12-27
---

# T-054 Correction and rule, end to end

Spec: [[SP-006-correct-a-category-and-teach-a-rule]] · Story: [[S-003-correct-a-category-and-teach-a-rule]]

## What to do

- Put the dialog and the message of T-053 in "Movimentos": opened after a correction that was saved; after either outcome the list and the summary are read again and the focus goes where Behavior 6 says.
- The journey on the real program with the network blocked: import a synthetic file with the wording of the real export, reach what is uncategorized from the summary, correct one, shorten the rule, confirm; then import a second file and see its movements arrive with the category.

## Contracts and boundaries

- Uses the real process. No change to the contract.

## Acceptance criteria covered

S-003/AC-1 to AC-6, AC-8 to AC-11 (as seen); SP-006/TC-1, TC-3.

## Required tests

- UI, three engines: the journey; both outcomes of the dialog; a rule held back, with the exact sentences; TC-1 with more than one page of uncategorized movements, down to an empty list; a correction that fails and a rule that fails.
- Accessibility: axe on the list with the dialog open and with the message shown; the whole correction by keyboard; focus when the row has left the list.
- An engine that is not installed is reported as not verified, never as passed.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- The dialog and the message in `TransactionsScreen`. The list and the summary are read again after the correction and after either outcome. Corrections made one right after the other are offered in turn. The message stays in sight above the list while she scrolls.
- Focus: back to the row or, when it has left, to the heading without scrolling; one Tab goes on.
- For each movement: three actions by pointer (open, choose, "Criar regra"); by keyboard the first letters, Enter, Enter, Tab.

### Tests

Real program built from the tree in a copy, with its own target folder, after T-018 was in review.
- `e2e`: **42 passed** (7 new in `correction.spec.ts`, one in `first-account.spec.ts`); the 7 repeated three times, 21 passed.
- `test --coverage`: **332 passed**, 99.37% of lines. `gallery:test`: **12 passed**. `lint` and `typecheck` clean.
- `journey.spec.ts` changed: the category of a row is now read from the option chosen in the select.
- Six corrections in a row far down a list of 45: the next movement is within 10 px of where the corrected one was.

### Not verified
- Firefox and WebKit: not installed here, so the "three engines" are met only in Chromium.
- A real screen reader, a real phone, and the native list of macOS.

### Skipped or deviated
- The screenshots in `cycles/05/evidence` are of the gallery: the real components with invented data.

### Only the user can do
- None.

### After review and QA of cycle 05

- A second correction that had to wait opens without its old numbers and asks for new ones at once ("A carregar…" until they arrive). Tests in `TransactionsScreen.test.tsx` and on the real program; seen to fail with the old numbers kept.
- Screenshots of the proposal and of the message replaced; new: `regra-proposta-descricoes-compridas-*`, `regra-guardada-para-depois-*`.
- Tests: `test --coverage` **337 passed**, 99.38% of lines; `e2e` on the real program, built from the tree in a copy, **44 passed**; `gallery:test` **13 passed**; `lint`, `typecheck` clean. Chromium only: Firefox, WebKit and a real screen reader stay unverified.
