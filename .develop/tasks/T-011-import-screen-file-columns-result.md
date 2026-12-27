---
id: T-011
title: Import screen — file, columns, result
spec: SP-003
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-010]
date: 2026-12-26
---

# T-011 Import screen — file, columns, result

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

Screen "Importar" in three steps exactly as SP-003 Behavior 9: account and file; the preview table with the three column selects — already chosen when the preview proposes a mapping, and always changeable — the sentence with the number of ignored lines, and "Como vai ser lido"; the result with the rejected rows and their reasons. The file stays in memory and is sent again at each step. Messages by error code from the catalogue. Descriptions rendered as text only.

## Contracts and boundaries

- Consumes: `POST /api/imports/preview`, `POST /api/imports`, `GET /api/accounts`.
- Adds the navigation entry "Importar" and the home action "Importar ficheiro".

## Acceptance criteria covered

S-001/AC-2, AC-3, AC-7, AC-8, AC-9, AC-12, AC-13, AC-14 (as seen by the person).

## Required tests

- Unit: step state; message for each code.
- UI: the three steps with a synthetic file of the real structure (UTF-16, built by the test in a temporary folder) imported without touching the selects, a file with unknown header names, each error, accents intact — three engines.
- Accessibility: axe per step; keyboard only; table captions; errors announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
