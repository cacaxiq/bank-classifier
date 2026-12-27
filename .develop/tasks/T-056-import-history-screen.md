---
id: T-056
title: Import history screen with deletion
spec: SP-016
story: S-008
owner: dev-frontend
status: pending         # pending | in-progress | in-review | in-qa | done | blocked
depends_on: [T-059]
date: 2026-12-27
---

# T-056 Import history screen with deletion

Spec: [[SP-016-import-history-and-delete-an-import]] · Story: [[S-008-delete-my-data]]

## What to do

The screen "Histórico de importações" at `/historico`, with its empty state, its pages, "Eliminar" and its confirmation (SP-016 Behavior 4), and the new sentence of the import screen (Behavior 6; `journey.spec.ts` expects the old one).

## Contracts and boundaries

- Consumes: `listImports`, `deleteImport`. One line in `App.tsx` and one in `navigation.ts`; its own functions in `api/client.ts`. Does not touch "Movimentos".
- In `messages/pt-PT.ts`: a new block `history`, and one sentence of the block `import`.

## Acceptance criteria covered

S-002/AC-10, S-008/AC-1, AC-3 (as seen), proved on the real program by T-063.

## Required tests

- Unit: table, pages, empty state, failure; local date and time; content of the dialog for none, one and several movements; cancel sends nothing; deleting the last row of the last page; an import that is gone; the focus.
- Accessibility: axe in the gallery on the screen and the dialog; pages and deletion by keyboard; the result announced.

## Delivery notes
<!-- filled in by the dev: what was done, files, how to run the tests, open items -->
