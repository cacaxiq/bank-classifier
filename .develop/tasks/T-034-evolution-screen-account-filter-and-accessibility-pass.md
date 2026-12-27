---
id: T-034
title: Evolution screen, account filter on the reports, accessibility pass
spec: SP-013
story: S-007
owner: dev-frontend
status: done
depends_on: [T-031, T-075, T-077]
date: 2026-12-26
---

# T-034 Evolution screen, account filter on the reports, accessibility pass

Spec: [[SP-013-evolution-over-time]] · Story: [[S-007-monthly-report-and-evolution]]

## What to do

- The screen "Evolução" as SP-013 Behavior 2 and 3.
- When T-032 is done: the proof of the account filter on both screens and the pass with keyboard and screen reader (Behavior 4 and 5), correcting what it finds.

## Contracts and boundaries

- Consumes `getEvolution` and `listMonthsWithData`; can start on the contract, before T-033 ends, and beside T-032, by another dev-frontend.
- Uses `MonthColumns` (T-031), the links of T-077 and the note of T-075. Changes none of them.
- Works in the new `screens/evolution`, `messages.evolution`, and adds the entry "Evolução" (`navigation.ts`, `App.tsx`: its own lines).

## Acceptance criteria covered

S-007/AC-9 to AC-13 (as seen); SP-013/TC-1, TC-2.

## Required tests

- Unit: the options and the limits of "De" and "Até"; which dates make a month incomplete; signs of the differences.
- UI: AC-9 to AC-12, AC-9 also with a history shorter than twelve months; TC-2 — three engines.
- Accessibility: AC-13 — axe on both screens, a scripted pass with the keyboard only, assertions on names, captions and announcements; TC-1. List the pass with a real screen reader for QA as not done by this task.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

**Done**
- `screens/EvolutionScreen.tsx`, `screens/evolution/` (`EvolutionPanels.tsx`, `range.ts`, `address.ts`), `messages.evolution`, the entry in `navigation.ts` and `App.tsx`. Behavior 2 and 3.
- **A year of the checking account and four months of the card**: the months before the card look cheap and were not. Besides the note, the drawing has a dashed line where the card begins, "Cartão desde 05/12/2025", also when a spending category is followed. Without the name of the card in the answer there is only the note.
- An address with more than 60 months, ends the wrong way round, or a category that cannot be followed is as if it did not have them. Chosen on the screen, more than 60 months is said under "De" and the figures stay.
- Account filter and keyboard pass on both screens. Corrected on the way: a long label in a table of blocks pushed the amount out of the row at 320 px; the focus ring on the featured figure was hard to see in the light theme.
- `e2e/first-account.spec.ts` and `gallery.spec.ts`: two more entries in the order of the navigation.

**Tests:** `range.test.ts` 12, `EvolutionScreen.test.tsx` 9; `e2e/reports.spec.ts`: AC-9 (short history with a gap), AC-10, AC-11, AC-12 on both screens, TC-2; AC-13 with the keyboard only: every link, button and select of both screens in the order of the page, in sight, with a ring of 2 px; names of tables, row and column headers, announcements. Gallery: TC-1 with 1, 2, 12 and 60 months, no label over another at 320, 375, 700 and 1280 px, letters of twice the size.

**Results** (own copy of the tree, release program built there with the back end of T-030 and T-033, Chromium only): `pnpm --dir web test --coverage` 574 passed, 98.7% of lines; `playwright test` 87 passed; `gallery:test` 42 passed; `lint` and `typecheck` (with `api:check`) clean; `sh scripts/secret-scan` passes. **Not steady:** with others building at the same time (load 11 to 13), 2 of 4 later unit runs in the shared tree had 1 and 3 failures, all long tests of SP-018 in `TransactionsScreen.test.tsx` that went over the 5 s limit of a test (SP-018/TC-1, TC-4, TC-5); the other two passed 574. TC-4 alone passes in 2.4 to 2.9 s. They are of another task and were not changed: they need a longer limit or less work.

**Evidence** in `.develop/cycles/08/evidence/`, from the gallery with invented data: `report-1280-light.png`, `report-320-dark.png`, `evolution-card-halfway-1280-light.png`, `evolution-category-1280-dark.png`, `evolution-320-light.png`, `evolution-1280-greyscale.png`.

- **Not verified:** Firefox and WebKit (not installed here); the pass with a real screen reader, for QA; print.
- **Skipped or deviated:** the dashed line of the card is not in the spec. "São precisos pelo menos dois meses…" is also shown when she chooses a range of one month.
- **Only the user can do:** none.

### After QA and review (cycle 08)

- **Where a card begins** (QA 1): one line for each card whose first movement is inside the range, from `Account.first_movement_date`, whatever is known of older bills; none for a checking account alone. Spending and the difference of the months before it have stripes in place of a full ground; income stays whole.
- **A month that is not over** (QA 3): cut outline and stripes, "Mês incompleto" with the same marks, "até 14/03" beside the month in the table and above the drawing. Only the end of the data in doubt is named, and never an end that is inside the data. The rule is the one of the spec, any day but the last (or, at the start, but the first): a file that ends on the 30th of a month of 31 days is marked too. For the PO.
- **A category followed** (QA 2): how many movements of its side have no category in the period, their total, and the way to them. One more reading, `getSummary` of the range.
- **Lows:** "Voltar à evolução" in a list opened here, before "Voltar ao relatório" (kept with the visit, not in the address); no card note, line or stripes for an income category; a range typed by hand outside the data, or too long, gives the default one; a gap of more than 60 months is left out of "De" and "Até", so a wrong date does not make a list of thousands.
- `year.spec.ts`, `accounts.spec.ts` and `reports.spec.ts` changed only where they held the old texts, and to follow the new ways.
- Not done, seen: a card whose file stops months before the checking account makes the later months look cheaper in the same way; nothing says so yet.

**Results** (own copy, release program with the back end as it is now, Chromium only): unit 600 passed, e2e 87 passed, gallery 42 passed; lint, typecheck, `api:check`, `sh scripts/secret-scan` pass. In an earlier run under load `card-month.spec.ts` failed once (the select "Conta" of "Movimentos" had lost the focus after a letter was typed) and then passed 6 of 6 alone and in the last full run: the cause was not found.
