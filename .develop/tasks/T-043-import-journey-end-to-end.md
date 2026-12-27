---
id: T-043
title: Import journey end to end
spec: SP-003
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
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
