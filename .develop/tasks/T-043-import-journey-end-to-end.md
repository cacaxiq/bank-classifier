---
id: T-043
title: Import journey end to end
spec: SP-003
story: S-001
owner: dev-frontend
status: done
depends_on: [T-010, T-011]
date: 2026-12-27
---

# T-043 Import journey end to end

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

The screen of T-011 against the real API of T-010, in the running product: the journeys below as end-to-end tests, and the defects they show, fixed. A small builder in `web/e2e` joins invented values into a file of the real structure (UTF-16 little endian without a mark, lines above the header, footer) in a temporary folder; nothing is committed as a file.

## Contracts and boundaries

- Consumes: everything of this spec. Changes no contract; a contract problem goes back to T-010.

## Acceptance criteria covered

S-001/AC-2, AC-3, AC-7, AC-8, AC-9, AC-12, AC-13, AC-14 through the interface; SP-003/TC-5 (a step of the import), TC-6.

## Required tests

- UI, three engines: import with the proposed columns, without touching the selects; a file with unknown header names, mapped by hand; one proposed choice changed; rows left out with their reasons; each error message; accents intact; the lines above the header nowhere on the page; the number of movements on the home screen afterwards; the program stopped during step 2.
- Accessibility: axe on each step; the whole import with the keyboard only.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `e2e/import.spec.ts` (9 journeys) and `e2e/statement.mjs`, which joins invented values into a file of the real structure in a temporary folder removed at the end. The program stopped during step 2 is in `e2e/stopped-program.spec.ts`.
- No defect of the contract or of the back end was found.

### Tests

- `pnpm --dir web lint`, `typecheck`: clean. `pnpm --dir web test`: **276 passed**; coverage 100% of lines, 96.23% of branches.
- `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: **25 passed**, and again with each test three times (75). It ran in a copy of the working folder with a release build of its own, so as not to replace the files the back-end dev was using. `gallery:test`: **8 passed**.
- Covers through the interface S-001/AC-2, 3, 7, 8, 9, 12, 13, 14 and SP-003/TC-5, TC-6; axe on every step in light and dark at 1280 and 320 px; the import with the keyboard only.
- `sh scripts/secret-scan`: passed.
- Pictures of the real program with invented data: `.develop/cycles/03/evidence/`.

### Not verified
- Firefox and WebKit: not installed here, so "three engines" is open.
- The owner's real files through the interface: never opened here. T-010 read them through the API.

### Skipped or deviated
- `mapping_required` and `not_found` are not provoked in the browser: the screen always sends a mapping. The component tests cover the generic message.

### Only the user can do
- None.
