---
id: T-080
title: A year of two accounts, end to end
spec: SP-013
story: S-007
owner: dev-frontend
status: done
depends_on: [T-032, T-034, T-075]
date: 2026-12-27
---

# T-080 A year of two accounts, end to end

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

The use that the owner will make, as one journey: a year of a checking account and nine months of a card, with invented data; correct some categories and teach a rule; "Relatório" from month to month; "Evolução", with one category and with one account; from a figure to its movements and back; correct one there and see the figure change.

## Contracts and boundaries

- Works in `web/e2e` only. A failure of the product goes back to whom built it; no test is weakened.
- The figures expected are calculated by the test from the rows it generates, not read from the product.

## Acceptance criteria covered

S-007/AC-1, AC-2, AC-8, AC-9, AC-10, AC-12, AC-13 together; SP-013/TC-2.

## Required tests

- UI: the journey in three engines, and once with the keyboard only. Every figure followed in one month equals the total of its list.
- At most 6 screenshots, in both themes and at 320 px, for the evidence of the cycle.

## Delivery notes

### What was done
Two journeys on the real program, over a year of a checking account (75 movements) and nine months of a card (44), invented.
- **The use of the owner:** both files imported on the screen; a rule for the rent (11 more movements) and a correction by hand; "Relatório" in each of the twelve months, every figure, category and place equal to the rows; in December every figure followed to its list, whose total is the same, and back; the same month for each account; "Evolução" with what is missing, one category with its differences, and the card alone; from the total of a category to its movement, corrected there, and both screens change.
- **With the keyboard only:** report, months, a figure, a correction, back, evolution, category, a month. The import before it uses the mouse.

The expected figures are added up by `year.ts` from the rows it generates.

### Files
- `web/e2e/year.ts`, `web/e2e/year.spec.ts`. Two screenshots in `cycles/08/evidence`: `one-warning-1280-light.png` (T-075) and `movements-behind-a-place-1280-light.png` (T-077).

### Tests
- Command: `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`, here in a copy of the tree with the program built from it.
- Whole browser suite: 87 passed in 1.8 minutes, Chromium, with other work on the computer. Gallery: 42 passed. Unit: 574 passed, 98.7% of lines. Types, lint and secret scan pass.
- Seen to fail: with the direction taken out of the request of the list, both journeys fail. The first version of the data let it pass, so December got money in without a category and a refund.

### Not verified
- Firefox and WebKit are not installed here: the journeys ran in one engine of the three. A real screen reader.

### Skipped or deviated
- No screenshot of the journey in both themes and at 320 px: the brief allowed two in all, and T-032 and T-034 have theirs. axe runs at 1280 px, light, in the journey; the other looks are in `reports.spec.ts`.

### Only the user can do
- Install Firefox and WebKit where they are to be verified: `pnpm --dir web exec playwright install firefox webkit`.
