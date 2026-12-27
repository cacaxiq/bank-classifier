---
id: T-050
title: First journey end to end, offline
spec: SP-004
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
