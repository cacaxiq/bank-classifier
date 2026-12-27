---
id: T-050
title: First journey end to end, offline
spec: SP-004
story: S-001
owner: dev-frontend
status: done
depends_on: [T-012, T-013, T-014, T-048, T-049]
date: 2026-12-27
---

# T-050 First journey end to end, offline

Spec: [[SP-004-categorize-on-import-and-totals-by-category]] · Stories: [[S-001-import-csv-and-see-totals-by-category]], [[S-002-excel-import-and-remembered-mapping]]

## What to do

- The end-to-end test of the whole first journey with the network blocked (SP-004 Behavior 6): start, create the account, upload, import, list and summary; then the same file again.
- An import whose screen was left: when its answer arrives, the screen shown reads its data again (Behavior 10, last point).
- With everything in, run the measured test of Behavior 7 again and report the times.

## Contracts and boundaries

- Uses the real process. The signal that an import ended lives in the module that calls the API.

## Acceptance criteria covered

S-001/AC-4, AC-5, AC-6 (as seen), AC-10; SP-004/TC-4, TC-7, TC-8.

## Required tests

- UI, three engines: journey J1 from a fresh data folder, the figures on screen equal to the sums of the synthetic file; the same file twice; a card file refused until confirmed; double click and Enter held with a slow answer; leaving during an import.
- An engine that is not installed is reported as not verified, never as passed.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->

### Done

- `web/e2e/journey.spec.ts`, 8 tests on the real program with the network blocked: the whole journey J1 from an empty folder, with every figure compared with the sums the test makes of its own file, and the same file again; an overlapping file; a card file by keyboard; the column of debits alone; double click and Enter held with a slow answer; leaving to "Movimentos" and to the start during an import.
- The signal that an import ended: `onImportStored` in `web/src/api/client.ts`. "Movimentos" and the accounts read again when it comes; a reading that fails then changes nothing in the accounts.
- `web/e2e/importing.ts`: what the two files of tests share.

### Tests

- In a copy of the working folder, with a release build of its own of the code of T-012, T-013 and T-048 in review: `BANK_CLASSIFIER_E2E_ENGINES=chromium pnpm --dir web e2e`: **33 passed**; `journey.spec.ts` three times over: **24 passed**.
- Behavior 7, release, 20 000 movements over 24 months: first page of the list **0.17 s**, summary **0.07 s** (target 2 s); 5 000 rows imported beside them **0.16 s** (target 10 s).
- `sh scripts/secret-scan`: passed.
- Screenshots of the real program, invented data: `.develop/cycles/04/evidence/`. Only `movimentos-quase-tudo-por-categorizar` is from the gallery.

### Not verified
- Firefox and WebKit: not installed here, so the "three engines" of the spec are met only in Chromium.
- A real screen reader and a real phone.

### Skipped or deviated
- An import that fails after she left the screen is not told anywhere: the spec speaks only of the answer that brings movements.
- Under a system without UTF-8 (`LANG` empty, as here) the browser does not open a file on the disk whose name has an accent; with `LC_ALL=C.UTF-8` it does. The journey gives that file to the browser in memory. Not a fault of the product.

### Only the user can do
- None.
