---
id: T-011
title: Import screen — file, columns, result
spec: SP-003
story: S-001
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-041, T-042]
date: 2026-12-26
---

# T-011 Import screen — file, columns, result

Spec: [[SP-003-import-a-csv-statement]] · Story: [[S-001-import-csv-and-see-totals-by-category]]

## What to do

Screen "Importar" in three steps exactly as SP-003 Behavior 9: account and file; the preview table with the three column selects — already chosen when the preview proposes a mapping, and always changeable — the sentence with the number of ignored lines, and "Como vai ser lido"; the result with the rejected rows and their reasons. A file over the limit is refused without sending it. The file stays in memory and is sent again at each step. Messages by error code from the catalogue. Texts from the file rendered as text only, inside `<bdi>`. Copy, plurals and focus: [[flows]], "Import". The file field is new in `web/src/components`, as described there.

## Contracts and boundaries

- Works from the generated types of T-041 with an API replaced by the test; the real one is met in T-043.
- Consumes: `POST /api/imports/preview`, `POST /api/imports`, `GET /api/accounts`.
- Sets `ready` on the navigation entry "Importar" and adds the main action "Importar ficheiro" to the home screen "Contas".

## Acceptance criteria covered

S-001/AC-2, AC-3, AC-7, AC-8, AC-9, AC-12, AC-13, AC-14 (as seen by the person); SP-003/TC-6 (interface).

## Required tests

- Unit: step state; mapping proposed and not proposed; an answer to an earlier choice dropped; one request on a double press; message for each code; file over the limit not sent; singular and plural.
- Accessibility: the three steps in the gallery, with axe in both themes; table captions; errors announced and linked.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
